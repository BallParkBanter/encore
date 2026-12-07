//! The player screen (encore #1): the picture, the controls floating over it, the line with
//! its bubble, the resume chip, the waiting and can't-play cards, full screen and turning,
//! and the battery behaviours (#2, #3, #4). Sizes are Backroom 0.5.0's player in the
//! Homefront look, in Burnt copper (docs/mockup-specs/encore-0.1.0.md).
//!
//! Everything lives in one [`Free`] (`root`) that the window lays out turned by 90 degrees
//! while a wide video fills the upright phone (rotation lock on, backroom #9), so taps and
//! drags land where they look.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use nura_player::behind::{Behind, Event, Sample, BAD_WINDOWS};
use nura_player::engine::{self, Decoded, Engine, Ev, Opts};
use nura_player::positions::Entry;
use nura_player::power::Blank;
use nura_player::rule::{self, Verdict};
use nura_player::stream::{self, Stalls};
use nura_player::turn::{self, Change, Scene, Turn};
use nura_player::{clock, Orient};
use nura_ui::free::{place, rgba, rrect};
use nura_ui::Free;

use crate::app::App;
use crate::icon::Icon;
use crate::sheet::Sheet;
use crate::source::Source;
use crate::ui::{circ, hbox, label, vbox};
use crate::{demo, dev};

/// Pieces and their rects (x, y, w, h) for the checks.
pub type Geom = Vec<(&'static str, (f32, f32, f32, f32))>;

pub const SPEEDS: [f64; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
/// Controls hide this long after play or a seek.
const HIDE_MS: u64 = 3000;
/// The "Picked up at" chip stays this long.
const CHIP_MS: u64 = 6000;
/// Saved this often while playing (a crash loses at most this much).
const SAVE_US: i64 = 10_000_000;
/// Decoding stops this long after the window hides (#2); drawing stops at once.
const HIDDEN_VID_MS: u64 = 2000;
/// The waiting card shows after this long waiting (no flash on a short wait).
const BUF_CARD_US: i64 = 800_000;
/// Controls quiet for the falling-behind check.
const UI_QUIET_US: i64 = 1_000_000;

/// The played part of the line: a lighter copper than the accent, 3.25:1 over a bright video
/// (the accent #C8692E is 2.05:1; encore #1, 2026-12-07).
const LINE: (u8, u8, u8) = (0xF1, 0x8E, 0x55);
const TXT: (u8, u8, u8) = (0xFE, 0xF8, 0xF4);
const AMBER: (u8, u8, u8) = (0xFF, 0xB3, 0x40);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Loading,
    Playing,
    /// Too heavy for this phone (the play rule): the card, "Play anyway".
    Heavy,
    /// Failed to open or lost the connection.
    Failed,
}

pub struct Player {
    app: Weak<App>,
    me: RefCell<Weak<Player>>,
    pub root: Free,
    pub src: Source,
    // top bar (upright)
    top: gtk::Box,
    sub: gtk::Label,
    // floating top (full screen)
    f_back: gtk::Button,
    f_name: gtk::Label,
    f_exit: gtk::Button,
    // middle
    back10: gtk::Button,
    play: gtk::Button,
    play_icon: Icon,
    fwd10: gtk::Button,
    // the line pill
    pill: gtk::Box,
    t_left: gtk::Label,
    line: Free,
    t_right: gtk::Label,
    mute_icon: Icon,
    fs: gtk::Button,
    pill_more: gtk::Button,
    // chips, bubble, cards
    chip: gtk::Box,
    chip_text: gtk::Label,
    bubble: gtk::Box,
    bubble_t: gtk::Label,
    bubble_s: gtk::Label,
    spinner: Free,
    bufcard: gtk::Box,
    buf_text: gtk::Label,
    buf_bar: Free,
    card: gtk::Box,
    card_title: gtk::Label,
    card_text: gtk::Label,
    card_main: gtk::Button,
    card_other: gtk::Button,
    hint: gtk::Button,
    pub sheet: Rc<Sheet>,
    // state
    pub engine: RefCell<Option<Rc<Engine>>>,
    mode: Cell<Mode>,
    resume: Cell<Option<f64>>,
    pos: Cell<f64>,
    dur: Cell<f64>,
    loaded_to: Cell<f64>,
    playing: Cell<bool>,
    at_end: Cell<bool>,
    muted: Cell<bool>,
    pub speed: Cell<f64>,
    pub looping: Cell<bool>,
    shown: Cell<bool>,
    ctl: Cell<f64>,
    ctl_anim: RefCell<Option<adw::TimedAnimation>>,
    hide_timer: RefCell<Option<glib::SourceId>>,
    chip_timer: RefCell<Option<glib::SourceId>>,
    tick: RefCell<Option<glib::SourceId>>,
    scrub: Cell<Option<f64>>,
    scrub_sent: Cell<i64>,
    turn: Cell<Turn>,
    /// Picture rect in root coordinates.
    pic: Cell<(f64, f64, f64, f64)>,
    size: Cell<(f64, f64)>,
    buffering_since: Cell<Option<i64>>,
    stalls: RefCell<Stalls>,
    watch: Cell<Behind>,
    hidden: Cell<bool>,
    hidden_timer: RefCell<Option<glib::SourceId>>,
    paused_by_blank: Cell<bool>,
    last_save: Cell<i64>,
    stats: Cell<(u64, i64)>,
    ui_at: Cell<i64>,
    decided: Cell<bool>,
    closing: Cell<bool>,
    spin: Cell<f64>,
    pub decoded: RefCell<Option<Decoded>>,
    pub last_error: RefCell<String>,
}

fn txt(a: f32) -> gdk::RGBA {
    rgba(TXT.0, TXT.1, TXT.2, a)
}

fn float_class(w: &impl IsA<gtk::Widget>, solid: bool) {
    w.add_css_class(if solid { "flsolid" } else { "fl" });
}

fn skip_button(icon: &str, px: i32, ic: i32, tip: &str) -> gtk::Button {
    let (b, i) = circ(icon, px, ic, 1.9, &["circ", "fl"], tip);
    b.set_child(None::<&gtk::Widget>);
    let o = gtk::Overlay::new();
    o.set_child(Some(&i));
    let n = label("10", &["skip-n"]);
    n.set_halign(gtk::Align::Center);
    n.set_valign(gtk::Align::Center);
    // The mockup sets the "10" 42 % down instead of 50 %: 8 % of its own height lower.
    n.set_margin_top(2);
    n.set_can_target(false);
    o.add_overlay(&n);
    b.set_child(Some(&o));
    b
}

impl Player {
    pub fn new(app: &Rc<App>, src: Source, resume: Option<f64>) -> Rc<Player> {
        let root = Free::new();
        root.add_css_class("player");
        root.set_focusable(true);

        // Top bar: back, name and "Videos · 1080p · 1.1 GB", the ... button.
        let top = hbox(4, &["vtop"]);
        let (back, _) = circ("back", 44, 24, 2.4, &["back"], "Back");
        top.append(&back);
        let tt = vbox(1, &[]);
        tt.set_hexpand(true);
        tt.set_valign(gtk::Align::Center);
        let title = label(&src.name, &["vt"]);
        title.set_xalign(0.0);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let sub = label(&src.sub_line(&[]), &["vs"]);
        sub.set_xalign(0.0);
        sub.set_ellipsize(gtk::pango::EllipsizeMode::End);
        tt.append(&title);
        tt.append(&sub);
        top.append(&tt);
        let (more_top, _) = circ("dots", 36, 18, 3.2, &["rb"], "More");
        more_top.set_valign(gtk::Align::Center);
        more_top.set_margin_end(10);
        top.append(&more_top);

        // Full screen: back circle, name chip, exit circle.
        let (f_back, _) = circ("back", 44, 22, 2.4, &["circ", "fl", "tint"], "Back");
        let f_name = label(&src.name, &["namechip", "fl"]);
        f_name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let (f_exit, _) = circ("fsx", 44, 20, 2.2, &["circ", "fl"], "Leave full screen");

        let back10 = skip_button("rew", 48, 26, "Back 10 seconds");
        let fwd10 = skip_button("fwd", 48, 26, "Ahead 10 seconds");
        let (play, play_icon) = circ("play", 72, 30, 2.0, &["circ", "fl"], "Play or pause");

        // The line pill: time, line, time left, sound, full screen (or ... in full screen).
        let pill = hbox(10, &["scrub", "fl"]);
        pill.set_margin_start(14);
        let t_left = label("0:00", &["tm"]);
        t_left.set_size_request(40, -1);
        t_left.set_xalign(0.0);
        let line = Free::new();
        line.set_hexpand(true);
        line.set_size_request(-1, 36);
        let t_right = label("-0:00", &["tm", "r"]);
        t_right.set_size_request(44, -1);
        t_right.set_xalign(1.0);
        let (mute, mute_icon) = circ("spk", 36, 21, 2.0, &["pb"], "Sound on or off");
        let (fs, _) = circ("fs", 36, 20, 2.2, &["pb"], "Full screen");
        let (pill_more, _) = circ("dots", 36, 21, 3.2, &["pb"], "More");
        pill_more.set_visible(false);
        for w in [
            t_left.upcast_ref::<gtk::Widget>(),
            line.upcast_ref(),
            t_right.upcast_ref(),
            mute.upcast_ref(),
            fs.upcast_ref(),
            pill_more.upcast_ref(),
        ] {
            pill.append(w);
        }
        // The pill's own padding is 0 6 0 14: the box margin can't paint the background, so
        // the padding sits in CSS terms on the children's ends.
        pill.set_margin_start(0);
        t_left.set_margin_start(14);
        fs.set_margin_end(6);
        pill_more.set_margin_end(6);

        let chip = hbox(0, &["chip", "flsolid"]);
        let chip_text = label("", &[]);
        let chip_btn = gtk::Button::with_label("Start over");
        chip_btn.add_css_class("chip-btn");
        chip.append(&chip_text);
        chip.append(&label("\u{a0} \u{b7} \u{a0}", &[]));
        chip.append(&chip_btn);
        chip.set_visible(false);

        let bubble = vbox(0, &["bubble", "flsolid"]);
        let bubble_t = label("0:00", &["bubble-t"]);
        let bubble_s = label("of 0:00", &["bubble-s"]);
        bubble.append(&bubble_t);
        bubble.append(&bubble_s);
        bubble.set_visible(false);
        bubble.set_can_target(false);

        let spinner = Free::fixed(64, 64);
        spinner.add_css_class("circ");
        float_class(&spinner, false);
        spinner.set_visible(false);
        spinner.set_can_target(false);

        // The waiting card (weak connection).
        let bufcard = vbox(0, &["bufcard", "flsolid"]);
        let brow = hbox(10, &[]);
        let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        dot.add_css_class("dot");
        dot.set_valign(gtk::Align::Center);
        brow.append(&dot);
        let bt = label("Slow connection, loading ahead", &["buf-t"]);
        bt.set_xalign(0.0);
        brow.append(&bt);
        bufcard.append(&brow);
        let buf_text = label("", &["buf-p"]);
        buf_text.set_xalign(0.0);
        buf_text.set_wrap(true);
        buf_text.set_margin_start(18);
        buf_text.set_margin_top(6);
        buf_text.set_margin_bottom(10);
        bufcard.append(&buf_text);
        let buf_bar = Free::new();
        buf_bar.set_size_request(-1, 6);
        buf_bar.set_margin_start(18);
        bufcard.append(&buf_bar);
        bufcard.set_visible(false);
        bufcard.set_can_target(false);

        // The can't-play card.
        let card = vbox(0, &["card", "flsolid"]);
        let warn = Icon::new("warn", 34, 2.0);
        warn.add_css_class("warn");
        warn.set_halign(gtk::Align::Center);
        card.append(&warn);
        let card_title = label("", &["card-t"]);
        card_title.set_margin_top(10);
        card_title.set_margin_bottom(6);
        card_title.set_wrap(true);
        card_title.set_justify(gtk::Justification::Center);
        card.append(&card_title);
        let card_text = label("", &["card-p"]);
        card_text.set_wrap(true);
        card_text.set_justify(gtk::Justification::Center);
        card_text.set_margin_bottom(6);
        card.append(&card_text);
        let card_main = gtk::Button::new();
        card_main.add_css_class("pill");
        card_main.add_css_class("acc");
        card_main.set_margin_top(8);
        let card_other = gtk::Button::with_label("Play anyway");
        card_other.add_css_class("pill");
        card_other.add_css_class("gr");
        card_other.set_margin_top(8);
        card.append(&card_main);
        card.append(&card_other);
        card.set_visible(false);

        let hint = gtk::Button::with_label("Playing slowly? Open With\u{2026}");
        hint.add_css_class("hint");
        hint.add_css_class("flsolid");
        hint.add_css_class("chip-btn");
        hint.set_visible(false);

        for w in [
            top.upcast_ref::<gtk::Widget>(),
            f_back.upcast_ref(),
            f_name.upcast_ref(),
            f_exit.upcast_ref(),
            back10.upcast_ref(),
            play.upcast_ref(),
            fwd10.upcast_ref(),
            spinner.upcast_ref(),
            bufcard.upcast_ref(),
            chip.upcast_ref(),
            hint.upcast_ref(),
            pill.upcast_ref(),
            bubble.upcast_ref(),
            card.upcast_ref(),
        ] {
            root.add(w);
        }

        let p = Rc::new(Player {
            app: Rc::downgrade(app),
            me: RefCell::default(),
            sheet: Sheet::new(),
            root,
            src,
            top,
            sub,
            f_back,
            f_name,
            f_exit,
            back10,
            play,
            play_icon,
            fwd10,
            pill,
            t_left,
            line,
            t_right,
            mute_icon,
            fs,
            pill_more,
            chip,
            chip_text,
            bubble,
            bubble_t,
            bubble_s,
            spinner,
            bufcard,
            buf_text,
            buf_bar,
            card,
            card_title,
            card_text,
            card_main,
            card_other,
            hint,
            engine: RefCell::default(),
            mode: Cell::new(Mode::Loading),
            resume: Cell::new(resume),
            pos: Cell::new(resume.unwrap_or(0.0)),
            dur: Cell::new(0.0),
            loaded_to: Cell::new(0.0),
            playing: Cell::new(false),
            at_end: Cell::new(false),
            muted: Cell::new(false),
            speed: Cell::new(1.0),
            looping: Cell::new(false),
            shown: Cell::new(true),
            ctl: Cell::new(1.0),
            ctl_anim: RefCell::default(),
            hide_timer: RefCell::default(),
            chip_timer: RefCell::default(),
            tick: RefCell::default(),
            scrub: Cell::new(None),
            scrub_sent: Cell::new(0),
            turn: Cell::new(Turn::default()),
            pic: Cell::new((0.0, 0.0, 0.0, 0.0)),
            size: Cell::new((0.0, 0.0)),
            buffering_since: Cell::new(None),
            stalls: RefCell::default(),
            watch: Cell::new(Behind::new()),
            hidden: Cell::new(false),
            hidden_timer: RefCell::default(),
            paused_by_blank: Cell::new(false),
            last_save: Cell::new(0),
            stats: Cell::new((0, 0)),
            ui_at: Cell::new(0),
            decided: Cell::new(false),
            closing: Cell::new(false),
            spin: Cell::new(0.0),
            decoded: RefCell::default(),
            last_error: RefCell::default(),
        });
        p.me.replace(Rc::downgrade(&p));
        p.sheet.attach(&p);
        p.wire(back, more_top, mute, chip_btn);
        p
    }

    // ------------------------------------------------------------------ wiring

    fn wire(self: &Rc<Self>, back: gtk::Button, more_top: gtk::Button, mute: gtk::Button, chip_btn: gtk::Button) {
        let w = Rc::downgrade(self);
        let on = move |f: fn(&Rc<Player>)| {
            let w = w.clone();
            move |_: &gtk::Button| {
                if let Some(p) = w.upgrade() {
                    f(&p);
                }
            }
        };
        back.connect_clicked(on(|p| p.back()));
        self.f_back.connect_clicked(on(|p| p.back()));
        self.f_exit.connect_clicked(on(|p| p.leave_fullscreen()));
        more_top.connect_clicked(on(|p| p.open_sheet()));
        self.pill_more.connect_clicked(on(|p| p.open_sheet()));
        self.play.connect_clicked(on(|p| p.toggle()));
        self.back10.connect_clicked(on(|p| p.skip(-10.0)));
        self.fwd10.connect_clicked(on(|p| p.skip(10.0)));
        mute.connect_clicked(on(|p| p.toggle_mute()));
        self.fs.connect_clicked(on(|p| p.fullscreen_button()));
        chip_btn.connect_clicked(on(|p| p.start_over()));
        // The whole chip starts over (a bigger target than the two words).
        let cg = gtk::GestureClick::new();
        cg.connect_pressed(|g, _, _, _| {
            g.set_state(gtk::EventSequenceState::Claimed);
        });
        let w = Rc::downgrade(self);
        cg.connect_released(move |_, _, _, _| {
            if let Some(p) = w.upgrade() {
                p.start_over();
            }
        });
        self.chip.add_controller(cg);
        self.hint.connect_clicked(on(|p| p.open_with()));
        self.card_main.connect_clicked(on(|p| p.card_main_clicked()));
        self.card_other.connect_clicked(on(|p| p.card_other_clicked()));

        // Layout and drawing.
        let w = Rc::downgrade(self);
        self.root.on_layout(move |_, wd, ht| {
            if let Some(p) = w.upgrade() {
                p.layout(wd as f64, ht as f64);
            }
        });
        let w = Rc::downgrade(self);
        self.root.on_draw_under(move |r, s| {
            let Some(p) = w.upgrade() else { return };
            s.append_color(&rgba(0, 0, 0, 1.0), &graphene::Rect::new(0.0, 0.0, r.width() as f32, r.height() as f32));
            let e = p.engine.borrow().clone();
            if let Some(e) = e {
                let (x, y, pw, ph) = p.pic.get();
                if pw > 0.0 {
                    s.save();
                    s.translate(&graphene::Point::new(x as f32, y as f32));
                    e.paintable().snapshot(s.upcast_ref::<gdk::Snapshot>(), pw, ph);
                    s.restore();
                    // Waiting for the network: the picture at half brightness (mockup phone 6).
                    if p.buffering_since.get().is_some() && p.mode.get() == Mode::Playing {
                        s.append_color(
                            &rgba(0, 0, 0, 0.5),
                            &graphene::Rect::new(x as f32, y as f32, pw as f32, ph as f32),
                        );
                    }
                }
            }
        });
        let w = Rc::downgrade(self);
        self.line.on_draw_under(move |l, s| {
            if let Some(p) = w.upgrade() {
                p.draw_line(l, s);
            }
        });
        let w = Rc::downgrade(self);
        self.spinner.on_draw_over(move |f, s| {
            if let Some(p) = w.upgrade() {
                p.draw_spinner(f, s);
            }
        });
        let w = Rc::downgrade(self);
        self.buf_bar.on_draw_under(move |f, s| {
            let Some(p) = w.upgrade() else { return };
            let (wd, ht) = (f.width() as f32, f.height() as f32);
            s.append_border(&rrect(0.0, 0.0, wd as f64, ht as f64, 3.0), &[0.0; 4], &[txt(0.16); 4]);
            let tr = rrect(0.0, 0.0, wd as f64, ht as f64, 3.0);
            s.push_rounded_clip(&tr);
            s.append_color(&txt(0.16), &graphene::Rect::new(0.0, 0.0, wd, ht));
            let frac = p.buffer_frac() as f32;
            s.append_color(&rgba(AMBER.0, AMBER.1, AMBER.2, 1.0), &graphene::Rect::new(0.0, 0.0, wd * frac, ht));
            s.pop();
        });

        // Taps on the picture show or hide the controls; a swipe down closes.
        let click = gtk::GestureClick::new();
        let w = Rc::downgrade(self);
        click.connect_released(move |_, n, _, _| {
            let Some(p) = w.upgrade() else { return };
            if n == 1 {
                p.tapped();
            }
        });
        self.root.add_controller(click);
        let drag = gtk::GestureDrag::new();
        let w = Rc::downgrade(self);
        drag.connect_drag_end(move |_, dx, dy| {
            let Some(p) = w.upgrade() else { return };
            if dy > 110.0 && dy > dx.abs() * 2.0 && p.scrub.get().is_none() && !p.sheet.is_open() {
                p.back();
            }
        });
        self.root.add_controller(drag);

        // The line: tap jumps, drag scrubs with the bubble.
        let ld = gtk::GestureDrag::new();
        let w = Rc::downgrade(self);
        ld.connect_drag_begin(move |g, x, _| {
            let Some(p) = w.upgrade() else { return };
            g.set_state(gtk::EventSequenceState::Claimed);
            p.scrub_to(x, true);
        });
        let w = Rc::downgrade(self);
        ld.connect_drag_update(move |g, dx, _| {
            let Some(p) = w.upgrade() else { return };
            if let Some((x, _)) = g.start_point() {
                p.scrub_to(x + dx, true);
            }
        });
        let w = Rc::downgrade(self);
        ld.connect_drag_end(move |g, dx, _| {
            let Some(p) = w.upgrade() else { return };
            if let Some((x, _)) = g.start_point() {
                p.scrub_to(x + dx, false);
            }
            p.end_scrub();
        });
        self.line.add_controller(ld);

        // Tilt (backroom #9): only while this player is on screen and the window in front.
        if let Some(app) = self.app.upgrade() {
            let w = Rc::downgrade(self);
            app.tilt.on_tilt(move |o| {
                if let Some(p) = w.upgrade() {
                    p.tilted(o);
                }
            });
        }
    }

    // ------------------------------------------------------------------ start and events

    pub fn start(self: &Rc<Self>) {
        self.set_mode(Mode::Loading);
        self.spin_on();
        let scale = self.root.scale_factor().max(1);
        let mut extra = stream::cache_options(false);
        // Subtitles next to the video (Lake at dusk.en.srt): loaded as tracks, shown only when
        // picked. Their look: Encore's text color with a soft outline.
        for (k, v) in [
            ("sub-auto", "fuzzy"),
            ("sub-font", "Adwaita Sans"),
            ("sub-color", "#FEF8F4"),
            ("sub-border-color", "#000000C0"),
            ("sub-border-size", "2.5"),
            ("sub-shadow-offset", "1"),
            ("sub-margin-y", "40"),
        ] {
            extra.push((k.to_string(), v.to_string()));
        }
        if let Some(o) = dev::demo_var("ENCORE_DEMO_MPV_OPTS") {
            for kv in o.split(',') {
                if let Some((k, v)) = kv.split_once('=') {
                    extra.push((k.to_string(), v.to_string()));
                }
            }
        }
        let opts = Opts {
            muted: self.muted.get(),
            speed: self.speed.get(),
            looping: self.looping.get(),
            client_name: "Encore".into(),
            start: self.resume.get(),
            extra,
        };
        let w = Rc::downgrade(self);
        let r = Engine::start(
            &self.src.open,
            &opts,
            scale,
            Box::new(move |ev| {
                if let Some(p) = w.upgrade() {
                    p.on_event(ev);
                }
            }),
        );
        match r {
            Ok(e) => {
                let w = Rc::downgrade(self);
                e.paintable().connect_invalidate_contents(move |_| {
                    if let Some(p) = w.upgrade() {
                        p.root.queue_draw();
                    }
                });
                let w = Rc::downgrade(self);
                e.paintable().connect_invalidate_size(move |_| {
                    if let Some(p) = w.upgrade() {
                        p.root.queue_allocate();
                    }
                });
                self.engine.replace(Some(e));
                self.start_tick();
            }
            Err(why) => {
                tracing::warn!("video: {why}");
                self.last_error.replace(why.clone());
                self.fail(&why);
            }
        }
        self.sync_tilt();
    }

    fn on_event(self: &Rc<Self>, ev: Ev) {
        match ev {
            Ev::Loaded => {
                if let Some(e) = self.engine.borrow().clone() {
                    if let Some(d) = e.duration() {
                        self.dur.set(d);
                    }
                }
                self.sheet.refresh();
            }
            Ev::Reconfig => {
                let d = self.engine.borrow().as_ref().and_then(|e| e.decoded());
                if let Some(d) = d {
                    self.decoded.replace(Some(d.clone()));
                    self.update_sub_line();
                    if !self.decided.replace(true) {
                        self.decide(&d);
                    }
                }
                self.root.queue_allocate();
            }
            Ev::Restarted => {
                if self.mode.get() == Mode::Loading && self.decided.get() {
                    self.set_mode(Mode::Playing);
                }
                self.root.queue_draw();
            }
            Ev::Frame => {}
            Ev::Failed(why) => {
                tracing::warn!("video: {}: {why}", self.src.name);
                self.last_error.replace(why.clone());
                self.fail(&why);
            }
        }
    }

    /// The play rule on what the decoder reports: play, or the "too heavy" card.
    fn decide(self: &Rc<Self>, d: &Decoded) {
        match rule::verdict_decoded(d) {
            Verdict::TooHeavy(why) if dev::demo_var("ENCORE_DEMO_PLAY_ANY").is_none() => {
                tracing::info!("video: {}: too heavy ({why})", self.src.name);
                self.heavy(d);
            }
            _ => self.begin(),
        }
    }

    fn begin(self: &Rc<Self>) {
        self.set_mode(Mode::Playing);
        self.set_playing(true);
        if let Some(t) = self.resume.get() {
            self.show_chip(t);
        }
        self.poke();
    }

    fn heavy(self: &Rc<Self>, d: &Decoded) {
        let e = self.engine.borrow().clone();
        let hdr = e.as_ref().and_then(|e| e.get_string("video-params/gamma")).is_some_and(|g| g == "hlg" || g == "pq");
        let short = d.width.min(d.height);
        let what = if short >= 2000 { "4K".to_string() } else { format!("{short}p") };
        let what = if hdr { format!("{what} HDR") } else { what };
        let fps = d.fps.unwrap_or(rule::DEFAULT_FPS).round();
        let load = rule::decode_load(&d.codec, d.width, d.height, d.fps);
        let times = if load < 2.5 { "about twice".to_string() } else { format!("about {} times", load.round()) };
        self.card_title.set_label("Too heavy for this phone");
        self.card_text.set_label(&format!(
            "This video is {what} at {fps} frames a second, {times} what this phone can play smoothly. It would stutter."
        ));
        self.set_card_buttons(true, "Play anyway");
        self.set_mode(Mode::Heavy);
    }

    fn fail(self: &Rc<Self>, why: &str) {
        self.set_playing(false);
        let lost = self.src.remote
            && ["network", "timeout", "loading failed", "connection", "tcp", "http"]
                .iter()
                .any(|k| why.to_lowercase().contains(k));
        if lost {
            self.card_title.set_label("Lost the connection");
            self.card_text.set_label("Encore keeps your place. Try again when the connection is back.");
        } else if why.contains("libmpv is missing") {
            self.card_title.set_label("Encore can't play videos here");
            self.card_text.set_label("The video engine (libmpv) is missing from this install.");
        } else {
            self.card_title.set_label("Encore can't play this one");
            self.card_text.set_label(
                "The file may be damaged, or in a format this phone has no decoder for. Another app may play it.",
            );
        }
        self.set_card_buttons(true, "Try again");
        self.set_mode(Mode::Failed);
        self.save(false);
    }

    fn set_card_buttons(&self, open_with_main: bool, other: &str) {
        let row = hbox(8, &[]);
        row.set_halign(gtk::Align::Center);
        if open_with_main {
            row.append(&Icon::new("open", 18, 2.2));
        }
        row.append(&label("Open With\u{2026}", &[]));
        self.card_main.set_child(Some(&row));
        self.card_other.set_label(other);
    }

    fn card_main_clicked(self: &Rc<Self>) {
        self.open_with();
    }

    fn card_other_clicked(self: &Rc<Self>) {
        match self.mode.get() {
            Mode::Heavy => {
                tracing::info!("video: {}: play anyway", self.src.name);
                self.begin();
            }
            Mode::Failed => self.retry(),
            _ => {}
        }
    }

    /// Try again (lost connection): a fresh engine at the saved place.
    fn retry(self: &Rc<Self>) {
        if let Some(e) = self.engine.borrow_mut().take() {
            e.release();
        }
        let t = self.pos.get();
        self.resume.set((t > 0.0).then_some(t));
        self.decided.set(false);
        self.start();
    }

    // ------------------------------------------------------------------ the clock

    fn start_tick(self: &Rc<Self>) {
        if let Some(id) = self.tick.borrow_mut().take() {
            id.remove();
        }
        let w = Rc::downgrade(self);
        let id = glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
            let Some(p) = w.upgrade() else { return glib::ControlFlow::Break };
            p.on_tick();
            glib::ControlFlow::Continue
        });
        self.tick.replace(Some(id));
    }

    fn on_tick(self: &Rc<Self>) {
        let Some(e) = self.engine.borrow().clone() else { return };
        if self.scrub.get().is_none() {
            if let Some(t) = e.position() {
                self.pos.set(t);
            }
        }
        if let Some(d) = e.duration() {
            self.dur.set(d);
        }
        self.loaded_to.set(e.get_double("demuxer-cache-time").unwrap_or(self.pos.get()));
        // keep-open: mpv pauses on the last frame; Loop is mpv's own loop-file.
        if self.playing.get() && !self.looping.get() && e.at_end() {
            self.finished();
        }
        self.watch_buffering(&e);
        self.update_texts();
        self.line.queue_draw();
        self.watch_behind(&e);
        let now = glib::monotonic_time();
        if self.playing.get() && now - self.last_save.get() >= SAVE_US {
            self.save(false);
        }
        if self.sheet.is_open() {
            self.sheet.refresh_info();
        }
        self.stats_line(&e, now);
    }

    fn watch_buffering(self: &Rc<Self>, e: &Engine) {
        let waiting = e.get_flag("paused-for-cache").unwrap_or(false)
            || (self.mode.get() == Mode::Loading && self.src.remote && e.get_flag("seeking") != Some(false));
        let now = glib::monotonic_time();
        match (waiting, self.buffering_since.get()) {
            (true, None) => {
                self.buffering_since.set(Some(now));
                if e.get_flag("paused-for-cache").unwrap_or(false) {
                    let wait = self.stalls.borrow_mut().stalled(now as f64 / 1e6);
                    e.set_double("cache-pause-wait", wait);
                    tracing::info!(
                        "video: waiting for the network (stall {}, waits {wait} s)",
                        self.stalls.borrow().count()
                    );
                }
                self.spin_on();
                // Say why it stopped: controls stay up while waiting.
                self.cancel_hide();
                self.show_controls(true);
                self.root.queue_draw();
            }
            (false, Some(_)) => {
                self.buffering_since.set(None);
                self.bufcard.set_visible(false);
                self.unsettle();
                self.root.queue_draw();
                self.poke();
            }
            _ => {}
        }
        let show_card = self.buffering_since.get().is_some_and(|t| now - t >= BUF_CARD_US) && self.src.remote;
        if show_card {
            let cached = e.get_double("demuxer-cache-duration").unwrap_or(0.0);
            let wait = e.get_double("cache-pause-wait").unwrap_or(stream::WAIT_FIRST_S);
            let speed = e.get_double("cache-speed").unwrap_or(0.0);
            let vbr = e.get_double("video-bitrate").unwrap_or(0.0);
            let mut t = format!("Starts again at {wait:.0} s loaded. {cached:.0} s so far.");
            if speed > 0.0 {
                t.push_str(&format!("\nConnection {}", stream::mbit(speed)));
                if vbr > 0.0 {
                    t.push_str(&format!(", video needs {:.0}.", vbr / 1e6));
                } else {
                    t.push('.');
                }
            }
            self.buf_text.set_label(&t);
            self.buf_bar.queue_draw();
            if !self.bufcard.is_visible() {
                self.bufcard.set_visible(true);
                self.root.queue_allocate();
            }
        }
        self.update_visibility();
    }

    fn buffer_frac(&self) -> f64 {
        let e = self.engine.borrow().clone();
        let Some(e) = e else { return 0.0 };
        let cached = e.get_double("demuxer-cache-duration").unwrap_or(0.0);
        let wait = e.get_double("cache-pause-wait").unwrap_or(stream::WAIT_FIRST_S).max(0.1);
        (cached / wait).clamp(0.0, 1.0)
    }

    fn unsettle(&self) {
        let mut w = self.watch.get();
        w.unsettle(glib::monotonic_time());
        self.watch.set(w);
        self.ui_at.set(glib::monotonic_time());
    }

    /// The less-eager falling-behind check (backroom #10): the video keeps playing and a
    /// small "Playing slowly?" hint shows.
    fn watch_behind(&self, e: &Engine) {
        let mut w = self.watch.get();
        if w.done() || self.hidden.get() {
            return;
        }
        let Some(t) = e.position() else { return };
        let h = e.health();
        let now = glib::monotonic_time();
        let fps = h.fps.unwrap_or(rule::DEFAULT_FPS);
        let near_end = self.dur.get() > 0.0 && self.dur.get() - t < 2.0;
        let steady = self.playing.get()
            && !h.buffering
            && !h.seeking
            && self.scrub.get().is_none()
            && !self.sheet.is_open()
            && now - self.ui_at.get() >= UI_QUIET_US
            && (h.cached >= 1.0 || near_end);
        let s = Sample { now_us: now, pos: t, dropped: h.dropped, fps, speed: self.speed.get(), steady };
        let ev = w.tick(&s);
        self.watch.set(w);
        match ev {
            Some(Event::KeepsUp { dropped, frames, played }) => {
                tracing::info!("video: keeps up ({dropped} of {frames:.0} frames dropped over {played:.1} s)")
            }
            Some(Event::Behind { n, dropped, frames, .. }) => {
                tracing::info!("video: behind in window {n} of {BAD_WINDOWS} ({dropped} of {frames:.0} dropped)");
                if n >= BAD_WINDOWS {
                    self.hint.set_visible(true);
                    self.root.queue_allocate();
                }
            }
            None => {}
        }
    }

    fn finished(self: &Rc<Self>) {
        self.at_end.set(true);
        self.set_playing(false);
        self.show_controls(true);
        self.save(false);
    }

    // ------------------------------------------------------------------ controls

    fn set_playing(&self, on: bool) {
        let e = self.engine.borrow().clone();
        if let Some(e) = e.as_ref() {
            if on && self.at_end.replace(false) {
                e.seek(0.0, true);
            }
            e.set_pause(!on);
        }
        self.playing.set(on && e.is_some());
        self.play_icon.set_name(if self.playing.get() { "pause" } else { "play" });
        self.sync_awake();
        if !on {
            self.save(false);
        }
        self.unsettle();
    }

    /// The idle inhibit (#4): only while playing in a window that is in front.
    fn sync_awake(&self) {
        if let Some(app) = self.app.upgrade() {
            let on = self.playing.get() && !self.hidden.get() && !self.closing.get();
            app.awake.set(on, "Playing a video");
        }
    }

    pub fn toggle(self: &Rc<Self>) {
        if self.mode.get() != Mode::Playing {
            return;
        }
        self.paused_by_blank.set(false);
        self.set_playing(!self.playing.get());
        self.poke();
    }

    pub fn skip(self: &Rc<Self>, d: f64) {
        if self.mode.get() != Mode::Playing {
            return;
        }
        let dur = self.dur.get();
        let mut t = self.pos.get() + d;
        if dur > 0.0 {
            t = t.min(dur - 0.5);
        }
        self.seek(t.max(0.0), true);
        self.poke();
    }

    fn seek(&self, t: f64, exact: bool) {
        let Some(e) = self.engine.borrow().clone() else { return };
        self.at_end.set(false);
        e.seek(t, exact);
        self.pos.set(t);
        self.update_texts();
        self.line.queue_draw();
        self.unsettle();
    }

    pub fn toggle_mute(self: &Rc<Self>) {
        let on = !self.muted.get();
        self.muted.set(on);
        if let Some(e) = self.engine.borrow().as_ref() {
            e.set_flag("mute", on);
        }
        self.mute_icon.set_name(if on { "mute" } else { "spk" });
        self.poke();
    }

    pub fn set_speed(self: &Rc<Self>, s: f64) {
        self.speed.set(s);
        if let Some(e) = self.engine.borrow().as_ref() {
            e.set_double("speed", s);
        }
        self.unsettle();
    }

    pub fn set_loop(self: &Rc<Self>, on: bool) {
        self.looping.set(on);
        if let Some(e) = self.engine.borrow().as_ref() {
            e.set_string("loop-file", if on { "inf" } else { "no" });
        }
    }

    pub fn start_over(self: &Rc<Self>) {
        if !self.chip.is_visible() && self.pos.get() > 1.0 && dev::demo_var("ENCORE_DEMO_STEPS").is_none() {
            return;
        }
        tracing::info!("video: start over");
        self.hide_chip();
        self.seek(0.0, true);
        if !self.playing.get() {
            self.set_playing(true);
        }
        self.poke();
    }

    fn show_chip(self: &Rc<Self>, t: f64) {
        self.chip_text.set_label(&format!("Picked up at {}", clock(t)));
        self.chip.set_visible(true);
        self.root.queue_allocate();
        if let Some(id) = self.chip_timer.borrow_mut().take() {
            id.remove();
        }
        let w = Rc::downgrade(self);
        let id = glib::timeout_add_local_once(std::time::Duration::from_millis(CHIP_MS), move || {
            if let Some(p) = w.upgrade() {
                p.chip_timer.borrow_mut().take();
                p.hide_chip();
            }
        });
        self.chip_timer.replace(Some(id));
    }

    fn hide_chip(&self) {
        if let Some(id) = self.chip_timer.borrow_mut().take() {
            id.remove();
        }
        self.chip.set_visible(false);
    }

    pub fn chip_visible(&self) -> bool {
        self.chip.is_visible()
    }

    pub fn open_with(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else { return };
        if self.playing.get() {
            self.set_playing(false);
        }
        if self.src.is_url() {
            gtk::UriLauncher::new(&self.src.open).launch(Some(&app.window), gtk::gio::Cancellable::NONE, |r| {
                if let Err(e) = r {
                    tracing::info!("open with: {e}");
                }
            });
        } else {
            let l = gtk::FileLauncher::new(Some(&self.src.file()));
            l.set_always_ask(true);
            l.launch(Some(&app.window), gtk::gio::Cancellable::NONE, |r| {
                if let Err(e) = r {
                    tracing::info!("open with: {e}");
                }
            });
        }
    }

    // ------------------------------------------------------------------ the line

    fn line_frac(&self, x: f64) -> f64 {
        let w = self.line.width() as f64;
        if w <= 0.0 {
            return 0.0;
        }
        (x / w).clamp(0.0, 1.0)
    }

    fn scrub_to(self: &Rc<Self>, x: f64, live: bool) {
        if self.mode.get() != Mode::Playing || self.dur.get() <= 0.0 {
            return;
        }
        let f = self.line_frac(x);
        let t = f * self.dur.get();
        if live {
            let first = self.scrub.get().is_none();
            self.scrub.set(Some(f));
            if first {
                self.hide_chip();
                self.update_visibility();
            }
            self.pos.set(t);
            self.bubble.set_visible(true);
            self.show_controls(true);
            self.cancel_hide();
            // Live seeks to key frames, at most every 120 ms.
            let now = glib::monotonic_time();
            if first || now - self.scrub_sent.get() > 120_000 {
                self.scrub_sent.set(now);
                if let Some(e) = self.engine.borrow().as_ref() {
                    e.seek(t, false);
                }
            }
            self.update_texts();
            self.line.queue_draw();
            self.root.queue_allocate();
        } else {
            self.seek(t, true);
        }
    }

    fn end_scrub(self: &Rc<Self>) {
        self.scrub.set(None);
        self.update_visibility();
        self.bubble.set_visible(false);
        self.line.queue_draw();
        self.poke();
    }

    fn draw_line(&self, l: &Free, s: &gtk::Snapshot) {
        let (w, h) = (l.width() as f64, l.height() as f64);
        let scrubbing = self.scrub.get().is_some();
        let th = if scrubbing { 8.0 } else { 4.0 };
        let y = (h - th) / 2.0;
        let dur = self.dur.get();
        let f = if dur > 0.0 { (self.pos.get() / dur).clamp(0.0, 1.0) } else { 0.0 };
        let lf = if dur > 0.0 { (self.loaded_to.get() / dur).clamp(0.0, 1.0) } else { 0.0 };
        let r = th / 2.0;
        s.push_rounded_clip(&rrect(0.0, y, w, th, r));
        s.append_color(&txt(0.18), &graphene::Rect::new(0.0, y as f32, w as f32, th as f32));
        s.append_color(&txt(0.40), &graphene::Rect::new(0.0, y as f32, (w * lf.max(f)) as f32, th as f32));
        s.pop();
        // The played part: rounded at both ends like the mockup's .pos.
        if f > 0.0 {
            s.push_rounded_clip(&rrect(0.0, y, (w * f).max(th), th, r));
            s.append_color(
                &rgba(LINE.0, LINE.1, LINE.2, 1.0),
                &graphene::Rect::new(0.0, y as f32, (w * f).max(th) as f32, th as f32),
            );
            s.pop();
        }
        // The thumb with its shadow (0 1 4 black 40 %).
        let d = if scrubbing { 22.0 } else { 14.0 };
        let cx = w * f;
        let cy = h / 2.0;
        let rr = rrect(cx - d / 2.0, cy - d / 2.0, d, d, d / 2.0);
        s.append_outset_shadow(&rr, &rgba(0, 0, 0, 0.4), 0.0, 1.0, 0.0, 4.0);
        s.push_rounded_clip(&rr);
        s.append_color(
            &txt(1.0),
            &graphene::Rect::new((cx - d / 2.0) as f32, (cy - d / 2.0) as f32, d as f32, d as f32),
        );
        s.pop();
    }

    fn draw_spinner(&self, f: &Free, s: &gtk::Snapshot) {
        let (w, h) = (f.width() as f32, f.height() as f32);
        let c = graphene::Point::new(w / 2.0, h / 2.0);
        let b = gsk::PathBuilder::new();
        b.add_circle(&c, 13.0);
        let ring = b.to_path();
        let st = gsk::Stroke::new(3.5);
        s.append_stroke(&ring, &st, &txt(0.18));
        let a0 = self.spin.get() as f32;
        let b = gsk::PathBuilder::new();
        let pt = |a: f32| graphene::Point::new(c.x() + 13.0 * a.cos(), c.y() + 13.0 * a.sin());
        let p0 = pt(a0);
        b.move_to(p0.x(), p0.y());
        let steps = 12;
        for i in 1..=steps {
            let p = pt(a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32);
            b.line_to(p.x(), p.y());
        }
        st.set_line_cap(gsk::LineCap::Round);
        s.append_stroke(
            &b.to_path(),
            &st,
            &gdk::RGBA::new(0xC8 as f32 / 255.0, 0x69 as f32 / 255.0, 0x2E as f32 / 255.0, 1.0),
        );
    }

    fn spin_on(self: &Rc<Self>) {
        let w = Rc::downgrade(self);
        self.spinner.add_tick_callback(move |sp, _| {
            let Some(p) = w.upgrade() else { return glib::ControlFlow::Break };
            if !sp.is_visible() {
                return glib::ControlFlow::Break;
            }
            p.spin.set((p.spin.get() + 0.12) % std::f64::consts::TAU);
            sp.queue_draw();
            glib::ControlFlow::Continue
        });
    }

    // ------------------------------------------------------------------ show and hide

    fn tapped(self: &Rc<Self>) {
        if self.sheet.is_open() {
            return;
        }
        let on = !self.shown.get();
        self.show_controls(on);
        if on {
            self.poke();
        }
    }

    /// Show the controls and hide them again 3 s later while playing.
    pub fn poke(self: &Rc<Self>) {
        self.ui_at.set(glib::monotonic_time());
        self.show_controls(true);
        self.cancel_hide();
        if !self.playing.get() || self.scrub.get().is_some() || self.sheet.is_open() {
            return;
        }
        let w = Rc::downgrade(self);
        let id = glib::timeout_add_local_once(std::time::Duration::from_millis(HIDE_MS), move || {
            if let Some(p) = w.upgrade() {
                p.hide_timer.borrow_mut().take();
                if p.playing.get() && p.scrub.get().is_none() && !p.sheet.is_open() {
                    p.show_controls(false);
                }
            }
        });
        self.hide_timer.replace(Some(id));
    }

    fn cancel_hide(&self) {
        if let Some(id) = self.hide_timer.borrow_mut().take() {
            id.remove();
        }
    }

    pub fn show_controls(&self, on: bool) {
        if self.shown.replace(on) == on {
            return;
        }
        self.ui_at.set(glib::monotonic_time());
        let from = self.ctl.get();
        let to = if on { 1.0 } else { 0.0 };
        if let Some(a) = self.ctl_anim.borrow_mut().take() {
            a.skip();
        }
        let root = self.root.clone();
        let target = {
            let w = self.self_weak();
            adw::CallbackAnimationTarget::new(move |v| {
                if let Some(p) = w.upgrade() {
                    p.ctl.set(v);
                    p.apply_ctl();
                }
            })
        };
        let a = adw::TimedAnimation::new(&root, from, to, 180, target);
        a.set_easing(adw::Easing::EaseOutCubic);
        // Hiding is instant: fading ten floating pieces with shadows over a playing video cost
        // the Nura VM copy 3 dropped frames each time (2026-12-07); showing still fades in.
        if demo::shot_pending() || !on {
            a.set_duration(0);
        }
        a.play();
        self.ctl_anim.replace(Some(a));
        self.apply_ctl();
        self.update_visibility();
    }

    fn self_weak(&self) -> Weak<Player> {
        self.me.borrow().clone()
    }

    fn controls(&self) -> Vec<gtk::Widget> {
        vec![
            self.top.clone().upcast(),
            self.f_back.clone().upcast(),
            self.f_name.clone().upcast(),
            self.f_exit.clone().upcast(),
            self.back10.clone().upcast(),
            self.play.clone().upcast(),
            self.fwd10.clone().upcast(),
            self.pill.clone().upcast(),
            self.hint.clone().upcast(),
        ]
        // The "Picked up at" chip is not here: it stays its full 6 s even when the controls
        // hide (Bo, encore #1: auto-resume with a few-second Start over chip).
    }

    fn apply_ctl(&self) {
        let v = self.ctl.get();
        // Touchable as soon as they are asked for (a quick second tap during the fade lands on
        // the button, not on the picture).
        let on = self.shown.get();
        for w in self.controls() {
            w.set_opacity(v);
            w.set_can_target(on);
        }
    }

    /// Which pieces show for the mode, full screen or not.
    fn update_visibility(&self) {
        let full = self.turn.get().fullscreen();
        let mode = self.mode.get();
        let playing_mode = mode == Mode::Playing;
        let waiting = self.buffering_since.get().is_some() || mode == Mode::Loading;
        self.top.set_visible(!full);
        self.f_back.set_visible(full);
        self.f_name.set_visible(full);
        self.f_exit.set_visible(full);
        self.fs.set_visible(!full);
        self.pill_more.set_visible(full);
        // Scrubbing shows only the line and its bubble (mockup phone 4).
        let middle = playing_mode && !waiting && self.scrub.get().is_none();
        self.back10.set_visible(middle);
        self.play.set_visible(middle);
        self.fwd10.set_visible(middle);
        self.spinner.set_visible(waiting && matches!(mode, Mode::Loading | Mode::Playing));
        self.pill.set_visible(matches!(mode, Mode::Playing | Mode::Loading));
        self.card.set_visible(matches!(mode, Mode::Heavy | Mode::Failed));
        if !playing_mode {
            self.bufcard.set_visible(false);
        }
    }

    fn set_mode(&self, m: Mode) {
        self.mode.set(m);
        if m != Mode::Playing {
            self.hint.set_visible(false);
            self.hide_chip();
        }
        if matches!(m, Mode::Heavy | Mode::Failed) {
            self.show_controls(true);
        }
        self.update_visibility();
        self.root.queue_allocate();
        self.root.queue_draw();
    }

    fn update_texts(&self) {
        let (t, d) = (self.pos.get(), self.dur.get());
        self.t_left.set_label(&clock(t));
        self.t_right.set_label(&format!("-{}", clock((d - t).max(0.0))));
        self.bubble_t.set_label(&clock(t));
        self.bubble_s.set_label(&format!("of {}", clock(d)));
    }

    fn update_sub_line(&self) {
        let Some(d) = self.decoded.borrow().clone() else { return };
        let short = d.width.min(d.height);
        let res = if short >= 2000 {
            "4K".to_string()
        } else if short > 0 {
            format!("{short}p")
        } else {
            String::new()
        };
        let extra = if self.src.is_url() { vec!["Streaming".to_string(), res] } else { vec![res] };
        self.sub.set_label(&self.src.sub_line(&extra));
    }

    // ------------------------------------------------------------------ layout

    /// The window lays the player out (turned while a wide video fills the upright screen).
    /// A window that turns by itself (rotation lock off, a desktop) goes full screen when wide.
    pub fn place_in_host(self: &Rc<Self>, w: f64, h: f64) {
        if self.root.parent().is_none() {
            return;
        }
        let mut t = self.turn.get();
        let c = t.window_resized(w, h, !self.closing.get());
        self.turn.set(t);
        if c != Change::default() {
            // Not inside the allocation: the window's state changes on the next turn of the loop.
            let me = Rc::downgrade(self);
            glib::idle_add_local_once(move || {
                if let Some(p) = me.upgrade() {
                    p.apply(c);
                }
            });
        }
        turn::place_turned(&self.root, w, h, self.rotation());
    }

    pub fn rotation(&self) -> i32 {
        self.turn.get().rotation(!self.closing.get())
    }

    pub fn fullscreen(&self) -> bool {
        self.turn.get().fullscreen()
    }

    fn layout(&self, w: f64, h: f64) {
        self.size.set((w, h));
        let full = self.turn.get().fullscreen();
        // The picture: fit inside the area, centered.
        let (vw, vh) = self
            .engine
            .borrow()
            .as_ref()
            .map(|e| e.paintable())
            .map(|p| (p.intrinsic_width() as f64, p.intrinsic_height() as f64))
            .filter(|(a, b)| *a > 0.0 && *b > 0.0)
            .unwrap_or((16.0, 9.0));
        let s = (w / vw).min(h / vh);
        let (pw, ph) = (vw * s, vh * s);
        let (px, py) = ((w - pw) / 2.0, (h - ph) / 2.0);
        self.pic.set((px, py, pw, ph));
        let land = w > h;

        // Top: the bar (upright, not full screen) or the floating back/name/exit.
        place(&self.top, 0.0, 0.0, w, 56.0);
        place(&self.f_back, 12.0, 12.0, 44.0, 44.0);
        let name_w = (self.f_name.measure(gtk::Orientation::Horizontal, -1).1 as f64).min(w - 64.0 - 68.0);
        place(&self.f_name, 64.0, 16.0, name_w, 36.0);
        place(&self.f_exit, w - 56.0, 12.0, 44.0, 44.0);

        // Middle buttons, centered on the picture (upright) or the screen (full screen).
        let (cx, cy) = if full && land { (w / 2.0, h / 2.0 - 8.0) } else { (w / 2.0, py + ph / 2.0) };
        let skip = if full && land { 56.0 } else { 48.0 };
        let gap = if full && land { 8.0 } else { 16.0 };
        place(&self.play, cx - 36.0, cy - 36.0, 72.0, 72.0);
        place(&self.back10, cx - 36.0 - gap - skip, cy - skip / 2.0, skip, skip);
        place(&self.fwd10, cx + 36.0 + gap, cy - skip / 2.0, skip, skip);
        place(&self.spinner, cx - 32.0, cy - 32.0, 64.0, 64.0);

        // The pill: 12 from the sides and 16 above the bottom (upright, the home bar is under
        // the window), 96 from the sides and 14 from the bottom turned.
        let (side, bottom) = if full && land {
            (96.0, 14.0)
        } else if full {
            (12.0, 14.0 + 24.0)
        } else {
            (12.0, 16.0)
        };
        let pill_y = h - bottom - 52.0;
        place(&self.pill, side, pill_y, w - 2.0 * side, 52.0);

        // The chip and the hint, centered, 54 above the pill top.
        for c in [self.chip.upcast_ref::<gtk::Widget>(), self.hint.upcast_ref()] {
            let cw = c.measure(gtk::Orientation::Horizontal, -1).1 as f64;
            let chh = c.measure(gtk::Orientation::Vertical, cw as i32).1 as f64;
            place(c, (w - cw) / 2.0, pill_y - 54.0, cw, chh);
        }

        // The bubble over the thumb, 72 above the pill top.
        let bw = (self.bubble.measure(gtk::Orientation::Horizontal, -1).1 as f64).max(64.0);
        let bh = self.bubble.measure(gtk::Orientation::Vertical, bw as i32).1 as f64;
        let thumb_x = self
            .line
            .compute_point(
                &self.root,
                &graphene::Point::new((self.line.width() as f64 * self.scrub.get().unwrap_or(0.0)) as f32, 0.0),
            )
            .map(|p| p.x() as f64)
            .unwrap_or(w / 2.0);
        let bx = (thumb_x - bw / 2.0).clamp(side, w - side - bw);
        place(&self.bubble, bx, pill_y - 72.0, bw, bh);

        // The waiting card: 20 from the sides, 28 under the picture (upright).
        let cw = (w - 40.0).min(440.0);
        let bch = self.bufcard.measure(gtk::Orientation::Vertical, cw as i32).1 as f64;
        let by = if full && land { pill_y - 12.0 - bch } else { (py + ph + 28.0).min(pill_y - 12.0 - bch) };
        place(&self.bufcard, (w - cw) / 2.0, by, cw, bch);

        // The can't-play card: 20 from the sides, at 366 of 746 upright.
        let ch = self.card.measure(gtk::Orientation::Vertical, cw as i32).1 as f64;
        let cy = if land { ((h - ch) / 2.0).max(8.0) } else { (366.0 * h / 746.0).min(h - ch - 16.0).max(64.0) };
        place(&self.card, (w - cw) / 2.0, cy, cw, ch);

        self.sheet.layout(&self.root, w, h);
    }

    // ------------------------------------------------------------------ full screen and turning

    fn scene(&self) -> Scene {
        let (ww, wh) = self.host_size();
        let video_wide = self
            .decoded
            .borrow()
            .as_ref()
            .map(|d| {
                let rot = self.engine.borrow().as_ref().and_then(|e| e.get_int("video-params/rotate")).unwrap_or(0);
                if rot % 180 == 90 {
                    d.height > d.width
                } else {
                    d.width > d.height
                }
            })
            .unwrap_or(true);
        Scene { on: !self.closing.get(), host_upright: wh > ww, video_wide, closing: self.closing.get() }
    }

    fn host_size(&self) -> (f64, f64) {
        self.app.upgrade().map(|a| (a.host.width() as f64, a.host.height() as f64)).unwrap_or((360.0, 746.0))
    }

    fn apply(&self, c: Change) {
        if let Some(on) = c.fullscreen {
            if !on {
                self.sheet.close();
            }
            if let Some(app) = self.app.upgrade() {
                if !demo::keep_window_size() {
                    if on {
                        app.window.fullscreen();
                    } else {
                        app.window.unfullscreen();
                    }
                }
            }
        } else if c.relayout {
            self.sheet.close();
        }
        if c.relayout || c.fullscreen.is_some() {
            self.update_visibility();
            if let Some(app) = self.app.upgrade() {
                app.host.queue_allocate();
            }
            self.root.queue_allocate();
        }
    }

    pub fn fullscreen_button(self: &Rc<Self>) {
        let mut t = self.turn.get();
        let c = if t.fullscreen() { t.leave() } else { t.full_from_button(self.scene()) };
        self.turn.set(t);
        self.apply(c);
        self.poke();
    }

    pub fn leave_fullscreen(self: &Rc<Self>) {
        let mut t = self.turn.get();
        let c = t.leave();
        self.turn.set(t);
        self.apply(c);
        self.poke();
    }

    pub fn tilted(self: &Rc<Self>, o: Orient) {
        let mut t = self.turn.get();
        let c = t.tilted(o, self.scene());
        self.turn.set(t);
        tracing::debug!("video: tilt {o:?} -> {c:?}, turn {}, host {:?}", self.rotation(), self.host_size());
        self.apply(c);
    }

    fn sync_tilt(&self) {
        if let Some(app) = self.app.upgrade() {
            app.tilt.set_wanted(!self.hidden.get() && !self.closing.get());
        }
    }

    pub fn tilt_held(&self) -> bool {
        self.app.upgrade().is_some_and(|a| a.tilt.holding())
    }

    // ------------------------------------------------------------------ the sheet

    pub fn open_sheet(self: &Rc<Self>) {
        self.cancel_hide();
        self.show_controls(true);
        self.sheet.open();
    }

    pub fn sheet_closed(self: &Rc<Self>) {
        self.poke();
    }

    pub fn pos(&self) -> f64 {
        self.pos.get()
    }

    pub fn dur(&self) -> f64 {
        self.dur.get()
    }

    pub fn app(&self) -> Option<Rc<App>> {
        self.app.upgrade()
    }

    // ------------------------------------------------------------------ battery (#2, #3)

    /// The window was hidden or came back (#2): stop drawing at once, stop decoding video after
    /// 2 s, keep the sound; give the idle inhibit and the sensor back.
    pub fn set_hidden(self: &Rc<Self>, hidden: bool) {
        if self.hidden.replace(hidden) == hidden {
            return;
        }
        if let Some(id) = self.hidden_timer.borrow_mut().take() {
            id.remove();
        }
        let e = self.engine.borrow().clone();
        if hidden {
            if let Some(e) = e.as_ref() {
                e.set_drawing(false);
            }
            let w = Rc::downgrade(self);
            let id = glib::timeout_add_local_once(std::time::Duration::from_millis(HIDDEN_VID_MS), move || {
                if let Some(p) = w.upgrade() {
                    p.hidden_timer.borrow_mut().take();
                    if let Some(e) = p.engine.borrow().as_ref() {
                        e.set_video_decoding(false);
                    }
                }
            });
            self.hidden_timer.replace(Some(id));
            self.save(false);
        } else if let Some(e) = e.as_ref() {
            e.set_video_decoding(true);
            e.set_drawing(true);
            self.unsettle();
        }
        tracing::info!("video: window {}", if hidden { "hidden: drawing off, sound on" } else { "shown: drawing on" });
        self.sync_awake();
        self.sync_tilt();
    }

    /// The screen went off or locked (#3): pause. It stays paused when the screen comes back.
    pub fn screen_off(self: &Rc<Self>, off: bool, from: Blank) {
        if off && self.playing.get() {
            tracing::info!("video: screen off ({from:?}): paused");
            self.paused_by_blank.set(true);
            self.set_playing(false);
            self.show_controls(true);
        } else if !off && self.paused_by_blank.get() {
            self.show_controls(true);
        }
    }

    // ------------------------------------------------------------------ leaving

    pub fn back(self: &Rc<Self>) {
        if self.sheet.is_open() {
            self.sheet.close();
            return;
        }
        if self.turn.get().fullscreen() {
            self.leave_fullscreen();
            return;
        }
        self.close_now();
        if let Some(app) = self.app.upgrade() {
            app.player_closed();
        }
    }

    /// Save, keep a small picture for the list, and free mpv.
    pub fn close_now(&self) {
        if self.closing.replace(true) {
            return;
        }
        self.save(true);
        if let Some(id) = self.tick.borrow_mut().take() {
            id.remove();
        }
        self.cancel_hide();
        self.hide_chip();
        if let Some(id) = self.hidden_timer.borrow_mut().take() {
            id.remove();
        }
        if self.turn.get().fullscreen() {
            if let Some(app) = self.app.upgrade() {
                app.window.unfullscreen();
            }
        }
        if let Some(e) = self.engine.borrow_mut().take() {
            e.release();
        }
        if let Some(app) = self.app.upgrade() {
            app.awake.set(false, "");
            app.tilt.release_now();
        }
    }

    fn entry(&self) -> Entry {
        Entry {
            key: self.src.key.clone(),
            path: self.src.host.clone(),
            open_path: (self.src.open != self.src.host).then(|| self.src.open.clone()),
            name: self.src.name.clone(),
            place: self.src.place.clone(),
            size: self.src.size,
            mtime: self.src.mtime,
            pos: self.pos.get(),
            dur: self.dur.get(),
            played: glib::real_time() / 1_000_000,
            thumb: None,
        }
    }

    /// Save where it is (every 10 s while playing, on pause, when hidden, on close).
    fn save(&self, with_thumb: bool) {
        let Some(app) = self.app.upgrade() else { return };
        if self.mode.get() == Mode::Loading && self.pos.get() <= 0.0 {
            return;
        }
        self.last_save.set(glib::monotonic_time());
        let mut e = self.entry();
        let old_thumb = app.store.borrow().get(&e.key).and_then(|x| x.thumb.clone());
        e.thumb = old_thumb;
        if with_thumb {
            if let Some(t) = self.thumbnail(&e.key) {
                e.thumb = Some(t);
            }
        }
        tracing::debug!("positions: {} at {:.1} of {:.1}", e.name, e.pos, e.dur);
        app.save_entry(e);
    }

    /// A 208x117 picture of the current frame (twice the list's 104x58), from the frame on
    /// screen (no extra decoding).
    fn thumbnail(&self, key: &str) -> Option<String> {
        let e = self.engine.borrow().clone()?;
        let p = e.paintable();
        if p.intrinsic_width() <= 0 {
            return None;
        }
        let (tw, th) = (208.0f32, 117.0f32);
        let snap = gtk::Snapshot::new();
        let (vw, vh) = (p.intrinsic_width() as f64, p.intrinsic_height() as f64);
        let s = (tw as f64 / vw).max(th as f64 / vh);
        let (dw, dh) = (vw * s, vh * s);
        snap.translate(&graphene::Point::new(((tw as f64 - dw) / 2.0) as f32, ((th as f64 - dh) / 2.0) as f32));
        p.snapshot(snap.upcast_ref::<gdk::Snapshot>(), dw, dh);
        let node = snap.to_node()?;
        let renderer = self.root.native()?.renderer()?;
        let tex = renderer.render_texture(&node, Some(&graphene::Rect::new(0.0, 0.0, tw, th)));
        let dir = crate::app::thumbs_dir();
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join(format!("{key}.png"));
        tex.save_to_png(&path).ok()?;
        Some(path.to_string_lossy().into_owned())
    }

    // ------------------------------------------------------------------ checks

    fn stats_line(&self, e: &Engine, now: i64) {
        if !demo::stats_on() {
            return;
        }
        let (n0, t0) = self.stats.get();
        if now - t0 < 1_000_000 {
            return;
        }
        let (drawn, skipped) = e.frame_counts();
        if t0 > 0 {
            let app = self.app.upgrade();
            eprintln!(
                "video stats: {} fps {:.1} dropped {} pos {:.1} dur {:.1} speed {} muted {} loop {} full {} turn {} tilt {} hidden {} drawing {} vid {} skipped {} awake {} chip {} mode {:?} buffering {} sheet {} shown {}",
                if self.playing.get() { "playing" } else { "paused" },
                drawn.saturating_sub(n0) as f64 * 1e6 / (now - t0) as f64,
                e.dropped(),
                self.pos.get(),
                self.dur.get(),
                self.speed.get(),
                self.muted.get(),
                self.looping.get(),
                self.turn.get().fullscreen(),
                self.rotation(),
                self.tilt_held(),
                self.hidden.get(),
                e.drawing(),
                e.video_decoding(),
                skipped,
                app.as_ref().is_some_and(|a| a.awake.held()),
                self.chip.is_visible(),
                self.mode.get(),
                self.buffering_since.get().is_some(),
                self.sheet.is_open(),
                self.shown.get(),
            );
        }
        self.stats.set((drawn, now));
    }

    /// For the checks: (name, x, y, w, h) of each piece in root coordinates.
    pub fn geometry(&self) -> Geom {
        let mut out = vec![];
        let items: Vec<(&'static str, gtk::Widget)> = vec![
            ("top", self.top.clone().upcast()),
            ("back10", self.back10.clone().upcast()),
            ("pause", self.play.clone().upcast()),
            ("fwd10", self.fwd10.clone().upcast()),
            ("pill", self.pill.clone().upcast()),
            ("line", self.line.clone().upcast()),
            ("time", self.t_left.clone().upcast()),
            ("left", self.t_right.clone().upcast()),
            ("fs", self.fs.clone().upcast()),
            ("chip", self.chip.clone().upcast()),
            ("bubble", self.bubble.clone().upcast()),
            ("spinner", self.spinner.clone().upcast()),
            ("bufcard", self.bufcard.clone().upcast()),
            ("card", self.card.clone().upcast()),
            ("f_back", self.f_back.clone().upcast()),
            ("f_exit", self.f_exit.clone().upcast()),
            ("f_name", self.f_name.clone().upcast()),
        ];
        for (n, w) in items {
            if !w.is_visible() {
                continue;
            }
            if let Some(b) = w.compute_bounds(&self.root) {
                out.push((n, (b.x(), b.y(), b.width(), b.height())));
            }
        }
        let (x, y, w, h) = self.pic.get();
        out.push(("picture", (x as f32, y as f32, w as f32, h as f32)));
        out.extend(self.sheet.geometry(&self.root));
        out
    }

    /// For demo steps: scrub to a share of the line (live), as a finger would.
    pub fn demo_scrub(self: &Rc<Self>, frac: Option<f64>) {
        match frac {
            Some(f) => {
                let x = self.line.width() as f64 * f;
                self.scrub_to(x, true);
            }
            None => {
                if let Some(f) = self.scrub.get() {
                    self.scrub_to(self.line.width() as f64 * f, false);
                }
                self.end_scrub();
            }
        }
    }

    pub fn playing(&self) -> bool {
        self.playing.get()
    }

    pub fn muted(&self) -> bool {
        self.muted.get()
    }

    pub fn hidden(&self) -> bool {
        self.hidden.get()
    }

    pub fn mode_name(&self) -> String {
        format!("{:?}", self.mode.get())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(id) = self.tick.get_mut().take() {
            id.remove();
        }
        if let Some(e) = self.engine.get_mut().take() {
            e.release();
        }
    }
}

/// The audio track in words: "AAC stereo", "Opus 5.1".
pub fn audio_words(t: &engine::Track) -> String {
    let codec = match t.codec.as_str() {
        "aac" => "AAC".to_string(),
        "mp3" => "MP3".to_string(),
        "opus" => "Opus".to_string(),
        "ac3" => "Dolby Digital".to_string(),
        "eac3" => "Dolby Digital Plus".to_string(),
        "flac" => "FLAC".to_string(),
        "vorbis" => "Vorbis".to_string(),
        c if c.starts_with("pcm") => "PCM".to_string(),
        "" => "Unknown".to_string(),
        c => c.to_uppercase(),
    };
    let ch = match t.channels {
        Some(1) => " mono",
        Some(2) => " stereo",
        Some(6) => " 5.1",
        Some(8) => " 7.1",
        _ => "",
    };
    format!("{codec}{ch}")
}

/// A language code in words ("eng" -> "English").
pub fn lang_words(code: &str) -> String {
    match code.to_ascii_lowercase().as_str() {
        "en" | "eng" => "English",
        "es" | "spa" => "Spanish",
        "fr" | "fre" | "fra" => "French",
        "de" | "ger" | "deu" => "German",
        "it" | "ita" => "Italian",
        "pt" | "por" => "Portuguese",
        "ja" | "jpn" => "Japanese",
        "zh" | "chi" | "zho" => "Chinese",
        "ko" | "kor" => "Korean",
        "ru" | "rus" => "Russian",
        "nl" | "dut" | "nld" => "Dutch",
        "und" | "" => "Unknown language",
        other => return other.to_string(),
    }
    .to_string()
}
