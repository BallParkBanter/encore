//! The ... sheet (mockup phones 7, 8, 9): speed, audio track, subtitles (from the file, a
//! matching .srt next to it, or a file you pick), loop, Info (with whether the video chip is
//! used, encore #5 lite) and Open With. The video keeps playing behind it.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use gtk::{gio, glib};
use nura_player::clock;
use nura_ui::free::place;
use nura_ui::Free;

use crate::icon::Icon;
use crate::player::{audio_words, lang_words, Player, SPEEDS};
use crate::ui::{hbox, label, vbox};

const SUB_SCALES: [(f64, &str); 3] = [(0.8, "Small"), (1.0, "Medium"), (1.3, "Large")];

pub struct Sheet {
    player: RefCell<Weak<Player>>,
    scrim: gtk::Box,
    panel: gtk::Box,
    scroller: gtk::ScrolledWindow,
    stack: gtk::Stack,
    open: Cell<bool>,
    m_title: gtk::Label,
    m_sub: gtk::Label,
    speed_btns: Vec<gtk::Button>,
    audio_val: gtk::Label,
    subs_val: gtk::Label,
    loop_tg: gtk::Box,
    info_val: gtk::Label,
    audio_list: gtk::Box,
    subs_list: gtk::Box,
    size_btns: Vec<gtk::Button>,
    timing_val: gtk::Button,
    sub_scale: Cell<f64>,
    sub_delay: Cell<f64>,
    info_rows: RefCell<Vec<(String, gtk::Label)>>,
    chip_dot: gtk::Box,
    info_grp1: gtk::Box,
    info_grp2: gtk::Box,
    note: gtk::Label,
}

fn grp() -> gtk::Box {
    let g = vbox(0, &["grp"]);
    g.set_overflow(gtk::Overflow::Hidden);
    g.set_margin_bottom(10);
    g
}

/// A menu row: icon, text, value, chevron (any may be missing).
fn row(icon: Option<&str>, text: &str, val: Option<&gtk::Label>, chev: bool) -> gtk::Button {
    let b = gtk::Button::new();
    b.add_css_class("mi");
    let r = hbox(12, &[]);
    if let Some(i) = icon {
        let ic = Icon::new(i, 18, 2.0);
        ic.add_css_class("ic");
        ic.set_size_request(22, -1);
        r.append(&ic);
    }
    let t = label(text, &[]);
    t.set_xalign(0.0);
    t.set_hexpand(true);
    t.set_ellipsize(gtk::pango::EllipsizeMode::End);
    r.append(&t);
    if let Some(v) = val {
        r.append(v);
    }
    if chev {
        let c = label("\u{203a}", &["chev"]);
        c.set_margin_start(2);
        r.append(&c);
    }
    b.set_child(Some(&r));
    b
}

fn seg(items: &[&str]) -> (gtk::Box, Vec<gtk::Button>) {
    let s = hbox(4, &["seg"]);
    s.set_homogeneous(true);
    s.set_margin_bottom(12);
    let btns: Vec<gtk::Button> = items
        .iter()
        .map(|t| {
            let b = gtk::Button::with_label(t);
            s.append(&b);
            b
        })
        .collect();
    (s, btns)
}

fn lbl(text: &str) -> gtk::Label {
    let l = label(&text.to_uppercase(), &["lbl"]);
    l.set_xalign(0.0);
    l.set_margin_start(6);
    l.set_margin_top(4);
    l.set_margin_bottom(6);
    l
}

fn sub_header(title: &str) -> (gtk::Box, gtk::Button) {
    let h = hbox(8, &[]);
    h.set_margin_start(2);
    h.set_margin_bottom(12);
    let b = gtk::Button::new();
    b.add_css_class("sub-back");
    b.set_child(Some(&Icon::new("back", 22, 2.4)));
    b.set_tooltip_text(Some("Back"));
    h.append(&b);
    h.append(&label(title, &["sub-t"]));
    (h, b)
}

/// "22,620"
fn thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

impl Sheet {
    pub fn new() -> Rc<Sheet> {
        let scrim = gtk::Box::new(gtk::Orientation::Vertical, 0);
        scrim.add_css_class("scrim");
        scrim.set_visible(false);
        let panel = vbox(0, &["sheet"]);
        panel.set_visible(false);
        let grab = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        grab.add_css_class("grab");
        grab.set_halign(gtk::Align::Center);
        grab.set_margin_bottom(12);
        panel.append(&grab);
        let stack = gtk::Stack::new();
        stack.set_vhomogeneous(false);
        stack.set_hhomogeneous(true);
        stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        stack.set_transition_duration(160);
        stack.set_interpolate_size(false);
        let scroller = gtk::ScrolledWindow::new();
        scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
        scroller.set_propagate_natural_height(true);
        scroller.set_child(Some(&stack));
        panel.append(&scroller);

        // Main page.
        let main = vbox(0, &[]);
        let m_title = label("", &["sh-t"]);
        m_title.set_xalign(0.0);
        m_title.set_margin_start(4);
        m_title.set_margin_end(4);
        m_title.set_margin_bottom(2);
        m_title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let m_sub = label("", &["sh-s"]);
        m_sub.set_xalign(0.0);
        m_sub.set_margin_start(4);
        m_sub.set_margin_bottom(12);
        main.append(&m_title);
        main.append(&m_sub);
        main.append(&lbl("Speed"));
        let (speed_seg, speed_btns) = seg(&["0.5x", "0.75x", "1x", "1.25x", "1.5x", "2x"]);
        main.append(&speed_seg);
        let g1 = grp();
        let audio_val = label("", &["val"]);
        let subs_val = label("Off", &["val"]);
        let r_audio = row(Some("note"), "Audio track", Some(&audio_val), true);
        let r_subs = row(Some("cc"), "Subtitles", Some(&subs_val), true);
        let loop_tg = hbox(0, &["tg"]);
        let knob = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        knob.add_css_class("tg-k");
        knob.set_margin_start(3);
        knob.set_margin_end(3);
        knob.set_valign(gtk::Align::Center);
        knob.set_hexpand(false);
        loop_tg.append(&knob);
        loop_tg.set_valign(gtk::Align::Center);
        let r_loop = row(Some("loop"), "Loop", None, false);
        if let Some(r) = r_loop.child().and_downcast::<gtk::Box>() {
            r.append(&loop_tg);
        }
        g1.append(&r_audio);
        g1.append(&r_subs);
        g1.append(&r_loop);
        main.append(&g1);
        let g2 = grp();
        let info_val = label("Software decoding", &["val"]);
        let r_info = row(Some("info"), "Info", Some(&info_val), true);
        let r_open = row(Some("open"), "Open With\u{2026}", None, false);
        g2.append(&r_info);
        g2.append(&r_open);
        main.append(&g2);
        stack.add_named(&main, Some("main"));

        // Audio track page.
        let audio = vbox(0, &[]);
        let (ah, a_back) = sub_header("Audio track");
        audio.append(&ah);
        let audio_list = grp();
        audio.append(&audio_list);
        stack.add_named(&audio, Some("audio"));

        // Subtitles page.
        let subs = vbox(0, &[]);
        let (sh, s_back) = sub_header("Subtitles");
        subs.append(&sh);
        let subs_list = grp();
        subs.append(&subs_list);
        let g_load = grp();
        let r_load = row(Some("file"), "Load a subtitle file\u{2026}", None, false);
        g_load.append(&r_load);
        subs.append(&g_load);
        subs.append(&lbl("Size"));
        let (size_seg, size_btns) = seg(&["Small", "Medium", "Large"]);
        subs.append(&size_seg);
        subs.append(&lbl("Timing"));
        let (tseg, tb) = seg(&["\u{2212} 0.5 s", "on time", "+ 0.5 s"]);
        tb[1].add_css_class("dim");
        let timing_val = tb[1].clone();
        subs.append(&tseg);
        stack.add_named(&subs, Some("subs"));

        // Info page.
        let info = vbox(0, &[]);
        let (ih, i_back) = sub_header("Info");
        info.append(&ih);
        let info_grp1 = vbox(0, &["grp", "kv"]);
        info_grp1.set_margin_bottom(10);
        let info_grp2 = vbox(0, &["grp", "kv"]);
        info_grp2.set_margin_bottom(10);
        let note = label(
            "This phone has no working video chip driver yet (homefront #104). When it gets one, this line turns green and says Used.",
            &["note"],
        );
        note.set_wrap(true);
        note.set_xalign(0.0);
        note.set_margin_start(6);
        note.set_margin_end(6);
        note.set_margin_bottom(12);
        info.append(&info_grp1);
        info.append(&note);
        info.append(&info_grp2);
        stack.add_named(&info, Some("info"));
        let chip_dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        chip_dot.add_css_class("dot");
        chip_dot.set_valign(gtk::Align::Center);
        chip_dot.set_margin_end(6);

        let s = Rc::new(Sheet {
            player: RefCell::default(),
            scrim,
            panel,
            scroller,
            stack,
            open: Cell::new(false),
            m_title,
            m_sub,
            speed_btns,
            audio_val,
            subs_val,
            loop_tg,
            info_val,
            audio_list,
            subs_list,
            size_btns,
            timing_val,
            sub_scale: Cell::new(1.0),
            sub_delay: Cell::new(0.0),
            info_rows: RefCell::default(),
            chip_dot,
            info_grp1,
            info_grp2,
            note,
        });
        s.build_info_rows();

        let w = Rc::downgrade(&s);
        let page = move |name: &'static str| {
            let w = w.clone();
            move |_: &gtk::Button| {
                if let Some(s) = w.upgrade() {
                    s.show_page(name);
                }
            }
        };
        r_audio.connect_clicked(page("audio"));
        r_subs.connect_clicked(page("subs"));
        r_info.connect_clicked(page("info"));
        a_back.connect_clicked(page("main"));
        s_back.connect_clicked(page("main"));
        i_back.connect_clicked(page("main"));
        for (i, b) in s.speed_btns.iter().enumerate() {
            let w = Rc::downgrade(&s);
            b.connect_clicked(move |_| {
                if let Some(s) = w.upgrade() {
                    if let Some(p) = s.player() {
                        p.set_speed(SPEEDS[i]);
                    }
                    s.refresh();
                }
            });
        }
        let w = Rc::downgrade(&s);
        r_loop.connect_clicked(move |_| {
            if let Some(s) = w.upgrade() {
                if let Some(p) = s.player() {
                    p.set_loop(!p.looping.get());
                }
                s.refresh();
            }
        });
        let w = Rc::downgrade(&s);
        r_open.connect_clicked(move |_| {
            if let Some(s) = w.upgrade() {
                s.close();
                if let Some(p) = s.player() {
                    p.open_with();
                }
            }
        });
        let w = Rc::downgrade(&s);
        r_load.connect_clicked(move |_| {
            if let Some(s) = w.upgrade() {
                s.pick_subtitle_file();
            }
        });
        for (i, b) in s.size_btns.iter().enumerate() {
            let w = Rc::downgrade(&s);
            b.connect_clicked(move |_| {
                if let Some(s) = w.upgrade() {
                    s.sub_scale.set(SUB_SCALES[i].0);
                    if let Some(e) = s.player().and_then(|p| p.engine.borrow().clone()) {
                        e.set_double("sub-scale", SUB_SCALES[i].0);
                    }
                    s.refresh();
                }
            });
        }
        for (b, d) in [(&tb[0], -0.5), (&tb[2], 0.5), (&tb[1], 0.0)] {
            let w = Rc::downgrade(&s);
            b.connect_clicked(move |_| {
                if let Some(s) = w.upgrade() {
                    let v = if d == 0.0 { 0.0 } else { s.sub_delay.get() + d };
                    s.sub_delay.set(v);
                    if let Some(e) = s.player().and_then(|p| p.engine.borrow().clone()) {
                        e.set_double("sub-delay", v);
                    }
                    s.refresh();
                }
            });
        }
        let click = gtk::GestureClick::new();
        // Claimed, so the tap does not also reach the picture (which would hide the controls).
        click.connect_pressed(|g, _, _, _| {
            g.set_state(gtk::EventSequenceState::Claimed);
        });
        let w = Rc::downgrade(&s);
        click.connect_released(move |_, _, _, _| {
            if let Some(s) = w.upgrade() {
                s.close();
            }
        });
        s.scrim.add_controller(click);
        // Swipe the sheet down to close it.
        let drag = gtk::GestureDrag::new();
        let w = Rc::downgrade(&s);
        drag.connect_drag_end(move |_, dx, dy| {
            if let Some(s) = w.upgrade() {
                if dy > 80.0 && dy > dx.abs() * 1.5 {
                    s.close();
                }
            }
        });
        s.panel.add_controller(drag);
        s
    }

    pub fn attach(&self, p: &Rc<Player>) {
        self.player.replace(Rc::downgrade(p));
        p.root.add(&self.scrim);
        p.root.add(&self.panel);
    }

    fn player(&self) -> Option<Rc<Player>> {
        self.player.borrow().upgrade()
    }

    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    pub fn page(&self) -> String {
        self.stack.visible_child_name().map(|s| s.to_string()).unwrap_or_default()
    }

    pub fn open(&self) {
        self.stack.set_transition_type(gtk::StackTransitionType::None);
        self.stack.set_visible_child_name("main");
        self.stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        self.open.set(true);
        self.refresh();
        self.scrim.set_visible(true);
        self.panel.set_visible(true);
        if let Some(p) = self.player() {
            p.root.queue_allocate();
        }
    }

    pub fn close(&self) {
        if !self.open.replace(false) {
            return;
        }
        self.scrim.set_visible(false);
        self.panel.set_visible(false);
        if let Some(p) = self.player() {
            p.root.queue_allocate();
            p.sheet_closed();
        }
    }

    pub fn show_page(&self, name: &str) {
        if !self.open.get() {
            self.open();
        }
        self.refresh();
        self.stack.set_visible_child_name(name);
        if let Some(p) = self.player() {
            p.root.queue_allocate();
        }
    }

    pub fn layout(&self, _root: &Free, w: f64, h: f64) {
        if !self.open.get() {
            return;
        }
        place(&self.scrim, 0.0, 0.0, w, h);
        let land = w > h;
        let pw = if land { (w - 24.0).min(440.0) } else { w };
        self.panel.remove_css_class("land");
        if land {
            self.panel.add_css_class("land");
        }
        let nat = self.panel.measure(gtk::Orientation::Vertical, pw as i32).1 as f64;
        let max = if land { h - 24.0 } else { h - 40.0 };
        let ph = nat.min(max);
        self.scroller.set_max_content_height((max - 60.0).max(80.0) as i32);
        let y = if land { (h - ph) / 2.0 } else { h - ph };
        place(&self.panel, (w - pw) / 2.0, y, pw, ph);
    }

    pub fn geometry(&self, root: &Free) -> crate::player::Geom {
        if !self.open.get() {
            return vec![];
        }
        self.panel
            .compute_bounds(root)
            .map(|b| vec![("sheet", (b.x(), b.y(), b.width(), b.height()))])
            .unwrap_or_default()
    }

    /// Values on the main page and the lists, from the player now.
    pub fn refresh(&self) {
        let Some(p) = self.player() else { return };
        self.m_title.set_label(&p.src.name);
        self.m_sub.set_label(&format!("{} of {} \u{b7} keeps playing behind this", clock(p.pos()), clock(p.dur())));
        for (i, b) in self.speed_btns.iter().enumerate() {
            if (SPEEDS[i] - p.speed.get()).abs() < 1e-6 {
                b.add_css_class("on");
            } else {
                b.remove_css_class("on");
            }
        }
        if p.looping.get() {
            self.loop_tg.add_css_class("on");
            if let Some(k) = self.loop_tg.first_child() {
                k.set_halign(gtk::Align::End);
                k.set_hexpand(true);
            }
        } else {
            self.loop_tg.remove_css_class("on");
            if let Some(k) = self.loop_tg.first_child() {
                k.set_halign(gtk::Align::Start);
                k.set_hexpand(false);
            }
        }
        for (i, b) in self.size_btns.iter().enumerate() {
            if (SUB_SCALES[i].0 - self.sub_scale.get()).abs() < 1e-6 {
                b.add_css_class("on");
            } else {
                b.remove_css_class("on");
            }
        }
        let d = self.sub_delay.get();
        self.timing_val.set_label(&if d.abs() < 1e-6 { "on time".to_string() } else { format!("{d:+.1} s") });
        let e = p.engine.borrow().clone();
        let tracks = e.as_ref().map(|e| e.tracks()).unwrap_or_default();
        // Audio.
        let audio: Vec<_> = tracks.iter().filter(|t| t.kind == "audio").cloned().collect();
        let sel = audio.iter().find(|t| t.selected);
        self.audio_val.set_label(&match sel {
            Some(t) => {
                let lang = t.lang.as_deref().map(lang_words).filter(|l| l != "Unknown language");
                match lang {
                    Some(l) => format!("{l} \u{b7} {}", capital(audio_words(t).split(' ').next_back().unwrap_or(""))),
                    None => audio_words(t),
                }
            }
            None if audio.is_empty() => "None".into(),
            None => "Off".into(),
        });
        clear(&self.audio_list);
        if audio.is_empty() {
            self.audio_list.append(&row(None, "This video has no sound", None, false));
        }
        for t in &audio {
            let name = t
                .title
                .clone()
                .or_else(|| t.lang.as_deref().map(lang_words))
                .unwrap_or_else(|| format!("Track {}", t.id));
            let words = if t.decodable { audio_words(t) } else { "can't play here".to_string() };
            let v = label(&words, &["val"]);
            let r = row(None, &name, Some(&v), false);
            if t.selected {
                add_check(&r);
            }
            r.set_sensitive(t.decodable);
            let id = t.id;
            let w = self.player.borrow().clone();
            r.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    if let Some(e) = p.engine.borrow().as_ref() {
                        e.set_string("aid", &id.to_string());
                    }
                    p.sheet.refresh();
                }
            });
            self.audio_list.append(&r);
        }
        // Subtitles.
        let subs: Vec<_> = tracks.iter().filter(|t| t.kind == "sub").cloned().collect();
        let ssel = subs.iter().find(|t| t.selected);
        self.subs_val.set_label(&match ssel {
            Some(t) => sub_name(t),
            None => "Off".into(),
        });
        clear(&self.subs_list);
        let off = row(None, "Off", None, false);
        if ssel.is_none() {
            add_check(&off);
        }
        let w = self.player.borrow().clone();
        off.connect_clicked(move |_| {
            if let Some(p) = w.upgrade() {
                if let Some(e) = p.engine.borrow().as_ref() {
                    e.set_string("sid", "no");
                }
                p.sheet.refresh();
            }
        });
        self.subs_list.append(&off);
        for t in &subs {
            let where_ = if t.external { "next to the video" } else { "in the file" };
            let v = label(where_, &["val"]);
            let r = row(None, &sub_name(t), Some(&v), false);
            if t.selected {
                add_check(&r);
            }
            let id = t.id;
            let w = self.player.borrow().clone();
            r.connect_clicked(move |_| {
                if let Some(p) = w.upgrade() {
                    if let Some(e) = p.engine.borrow().as_ref() {
                        e.set_string("sid", &id.to_string());
                    }
                    p.sheet.refresh();
                }
            });
            self.subs_list.append(&r);
        }
        let used = e.as_ref().and_then(|e| e.get_string("hwdec-current")).is_some_and(|h| !h.is_empty() && h != "no");
        self.info_val.set_label(if used { "Video chip" } else { "Software decoding" });
        self.refresh_info();
    }

    fn build_info_rows(&self) {
        let mut rows = vec![];
        for (k, g) in [
            ("Video chip", &self.info_grp1),
            ("Decoding", &self.info_grp1),
            ("Drawing", &self.info_grp1),
            ("Video", &self.info_grp2),
            ("Audio", &self.info_grp2),
            ("Dropped frames", &self.info_grp2),
            ("Loaded ahead", &self.info_grp2),
            ("Connection", &self.info_grp2),
            ("Screen off", &self.info_grp2),
        ] {
            let r = hbox(12, &["mi"]);
            let kl = label(k, &["kv-k"]);
            kl.set_xalign(0.0);
            kl.set_size_request(118, -1);
            r.append(&kl);
            let vb = hbox(0, &[]);
            vb.set_hexpand(true);
            vb.set_halign(gtk::Align::End);
            if k == "Video chip" {
                vb.append(&self.chip_dot);
            }
            let v = label("", &["kv-v"]);
            v.set_xalign(1.0);
            v.set_ellipsize(gtk::pango::EllipsizeMode::End);
            vb.append(&v);
            r.append(&vb);
            g.append(&r);
            rows.push((k.to_string(), v));
        }
        self.info_rows.replace(rows);
    }

    /// The Info page's numbers (every tick while it shows).
    pub fn refresh_info(&self) {
        if !self.open.get() {
            return;
        }
        let Some(p) = self.player() else { return };
        let e = p.engine.borrow().clone();
        let set = |k: &str, v: String| {
            if let Some((_, l)) = self.info_rows.borrow().iter().find(|(n, _)| n == k) {
                l.set_label(&v);
            }
        };
        let hw = e.as_ref().and_then(|e| e.get_string("hwdec-current")).unwrap_or_default();
        let used = !hw.is_empty() && hw != "no";
        set("Video chip", if used { "Used".into() } else { "Not used".into() });
        if used {
            self.chip_dot.add_css_class("ok");
            self.note.set_visible(false);
        } else {
            self.chip_dot.remove_css_class("ok");
            self.note.set_visible(true);
        }
        set("Decoding", if used { format!("Video chip ({hw})") } else { "Processor (software)".into() });
        set("Drawing", "Graphics chip (GPU)".into());
        let d = p.decoded.borrow().clone();
        set(
            "Video",
            d.as_ref()
                .map(|d| nura_player::rule::describe(&d.codec, d.width, d.height, d.fps, &d.pixel_format))
                .unwrap_or_else(|| "-".into()),
        );
        let tracks = e.as_ref().map(|e| e.tracks()).unwrap_or_default();
        set(
            "Audio",
            tracks.iter().find(|t| t.kind == "audio" && t.selected).map(audio_words).unwrap_or_else(|| "None".into()),
        );
        if let Some(e) = e.as_ref() {
            let frames = e.get_int("estimated-frame-number").unwrap_or(0);
            set("Dropped frames", format!("{} of {}", thousands(e.dropped()), thousands(frames)));
            let secs = e.get_double("demuxer-cache-duration").unwrap_or(0.0);
            let bytes = e.get_int("demuxer-cache-state/fw-bytes");
            set(
                "Loaded ahead",
                match bytes {
                    Some(b) if b > 0 => format!("{secs:.0} s \u{b7} {:.0} MB", b as f64 / 1e6),
                    _ => format!("{secs:.0} s"),
                },
            );
            let speed = e.get_double("cache-speed").unwrap_or(0.0);
            set(
                "Connection",
                if !p.src.remote {
                    "Local file".into()
                } else if speed > 0.0 {
                    nura_player::stream::mbit(speed)
                } else {
                    "Waiting".into()
                },
            );
        }
        if let Some(app) = p.app() {
            set("Screen off", app.screen_off_text());
        }
    }

    fn pick_subtitle_file(self: &Rc<Self>) {
        let Some(p) = self.player() else { return };
        let Some(app) = p.app() else { return };
        let f = gtk::FileFilter::new();
        f.set_name(Some("Subtitles"));
        for pat in ["*.srt", "*.ass", "*.ssa", "*.vtt", "*.sub"] {
            f.add_pattern(pat);
        }
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&f);
        let d = gtk::FileDialog::builder().title("Load a subtitle file").modal(true).filters(&filters).build();
        let w = Rc::downgrade(self);
        d.open(Some(&app.window), gio::Cancellable::NONE, move |r| {
            let Some(s) = w.upgrade() else { return };
            let Ok(file) = r else { return };
            let Some(path) = file.path() else { return };
            if let Some(e) = s.player().and_then(|p| p.engine.borrow().clone()) {
                if let Err(err) = e.command(&["sub-add", &path.to_string_lossy(), "select"]) {
                    tracing::warn!("subtitles: {err}");
                }
            }
            // The track list updates on mpv's next turn.
            let w2 = Rc::downgrade(&s);
            glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
                if let Some(s) = w2.upgrade() {
                    s.refresh();
                }
            });
        });
    }
}

fn sub_name(t: &nura_player::Track) -> String {
    if t.external {
        if let Some(f) = t.external_file.as_deref() {
            return std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        }
    }
    t.title.clone().or_else(|| t.lang.as_deref().map(lang_words)).unwrap_or_else(|| format!("Track {}", t.id))
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn add_check(r: &gtk::Button) {
    if let Some(b) = r.child().and_downcast::<gtk::Box>() {
        let c = label("\u{2713}", &["ck"]);
        b.append(&c);
    }
}

fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}
