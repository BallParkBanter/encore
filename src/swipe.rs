//! Swipe a Recent row left to remove it (encore #16, Bo approved 2026-12-08).
//!
//! Every number is from the motion prototype
//! (mockups/2026-12-08-swipe-remove/motion/index.html); the checklist is
//! docs/mockup-specs/encore-16-swipe-remove.md.
//!
//! * The row follows the finger 1:1 to the left; a red Remove area (#B5352C) with a trash icon
//!   grows from the right. Past 60 % of the row's width it arms: brighter red (#FF453A, 0.12 s),
//!   the icon jumps next to the row (0.2 s, a little overshoot), pops (x1.35) and a ring ticks.
//! * Let go before that: a damped spring brings it back (a small overshoot to the right).
//! * Let go armed: the row slides off to the left (0.26 s), the gap closes (0.34 s from 0.28 s)
//!   and at 0.42 s the "Removed from Recent" bar comes up with Undo and a 5 s ring.
//! * Undo puts the entry back where it was (row and resume point are one saved entry) and the
//!   row slides back in. The time running out makes it final. The video file is never touched.
//!
//! Gestures: one drag gesture on the list's frame (an ancestor of the scroller) in the capture
//! phase, as Huddle's rows (row_swipe.rs). It decides the direction from the first few pixels
//! (GTK's drag threshold, where the scroller takes the finger for itself): sideways only when
//! |dx| > 1.5 |dy| and to the left; anything else is left to the scroller. A drag that starts
//! in the left 24 px (the edge back gesture) never moves a row. A drag of any kind never ends as
//! a tap that opens the row (claimed on release; with a finger the scroller takes it first).
//!
//! Cheap: the row's content keeps its size, only its position changes (GTK reuses its render
//! node); the red area is one colour rect, the icon a path.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use nura_player::positions::Entry;
use nura_ui::free::{lerp, place, place_scaled, rect, rgba, rrect};
use nura_ui::Free;

use crate::icon::Icon;
use crate::ui::label;

/// Arms at this share of the row's width (the prototype's `TH = 0.6 * W`).
pub const ARM: f64 = 0.6;
/// The trash icon's slot (`.ab`, 80 px).
const SLOT: f64 = 80.0;
/// Sideways only when the first movement is this much more sideways than up or down.
const SIDEWAYS: f64 = 1.5;
/// The edge back gesture's strip: a drag that starts here never moves a row.
const EDGE: f64 = 24.0;
/// The Undo bar's time.
pub const UNDO_MS: f64 = 5000.0;

/// CSS `cubic-bezier(x1, y1, x2, y2)`.
#[derive(Clone, Copy, Debug)]
pub struct Bez(pub f64, pub f64, pub f64, pub f64);

impl Bez {
    /// CSS `ease`.
    pub const EASE: Bez = Bez(0.25, 0.1, 0.25, 1.0);
    pub const EASE_OUT: Bez = Bez(0.0, 0.0, 0.58, 1.0);

    fn coord(a: f64, b: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    }

    /// The eased value at time share `x` (0..1, clamped).
    pub fn at(self, x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        if x <= 0.0 || x >= 1.0 {
            return x;
        }
        // Bisection on the curve's x (monotonic for 0 <= x1, x2 <= 1): 30 steps is exact enough.
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..30 {
            let mid = (lo + hi) / 2.0;
            if Self::coord(self.0, self.2, mid) < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Self::coord(self.1, self.3, (lo + hi) / 2.0)
    }
}

/// The row slides off (`.26s cubic-bezier(.4,0,1,1)`).
const LEAVE: Bez = Bez(0.4, 0.0, 1.0, 1.0);
const LEAVE_S: f64 = 0.26;
/// The gap closes after 0.28 s (`height .34s cubic-bezier(.3,0,.2,1)`, `opacity .2s`).
const GAP: Bez = Bez(0.3, 0.0, 0.2, 1.0);
const GAP_AT: f64 = 0.28;
const GAP_S: f64 = 0.34;
const FADE_S: f64 = 0.2;
/// The Undo bar comes up this long after letting go.
const BAR_AT: f64 = 0.42;
/// Undo: the gap opens at once, the row comes back after 0.3 s (`.42s cubic-bezier(.2,.9,.3,1.08)`).
const BACK: Bez = Bez(0.2, 0.9, 0.3, 1.08);
const BACK_AT: f64 = 0.3;
const BACK_S: f64 = 0.42;
/// The moving look ends 0.46 s after the row started back.
const BACK_END: f64 = 0.76;
/// Where the row slides to (`translateX(-400px)` on a 336 px row).
const OFF_SHARE: f64 = 400.0 / 336.0;
/// The icon jumping next to the row when it arms or disarms (`.2s cubic-bezier(.2,.9,.3,1.2)`).
const JUMP: Bez = Bez(0.2, 0.9, 0.3, 1.2);
const JUMP_S: f64 = 0.2;
/// The icon pop: 1 -> 1.35 at 45 %, back to 1, 0.28 s, `cubic-bezier(.3,1.6,.5,1)` per segment.
const POP: Bez = Bez(0.3, 1.6, 0.5, 1.0);
const POP_S: f64 = 0.28;
/// The ring: 44 px, scale 0.5 -> 1.6, opacity 0.9 -> 0, 0.38 s ease-out.
const RING_S: f64 = 0.38;
/// Red to bright red, 0.12 s ease.
const RED_S: f64 = 0.12;
/// The spring back: `d0 * exp(-t / 0.12) * cos(2 pi t / 0.62)`, done after 0.6 s.
const SPRING_TAU: f64 = 0.12;
const SPRING_PERIOD: f64 = 0.62;
const SPRING_END: f64 = 0.6;
/// The bar: `transform .34s cubic-bezier(.2,.9,.3,1.1)` from 130 px down, `opacity .25s`.
const BAR: Bez = Bez(0.2, 0.9, 0.3, 1.1);
const BAR_S: f64 = 0.34;
const BAR_FADE_S: f64 = 0.25;
const BAR_DROP: f64 = 130.0;

const RED: (u8, u8, u8) = (0xB5, 0x35, 0x2C);
const RED_ARMED: (u8, u8, u8) = (0xFF, 0x45, 0x3A);

/// Which way the first movement goes: `None` until it is `threshold` px long, then whether it is
/// a sideways swipe.
pub fn sideways(dx: f64, dy: f64, threshold: f64) -> Option<bool> {
    if dx.hypot(dy) < threshold {
        return None;
    }
    Some(dx.abs() > dy.abs() * SIDEWAYS)
}

/// The spring back from `d0` px, `t` s after letting go (None when it is done).
pub fn spring_back(d0: f64, t: f64) -> Option<f64> {
    if t > SPRING_END {
        return None;
    }
    Some(d0 * (-t / SPRING_TAU).exp() * (t * 2.0 * std::f64::consts::PI / SPRING_PERIOD).cos())
}

/// The icon's distance from the row's right edge: in its slot at the edge, or (armed) riding
/// next to the row.
pub fn slot_pos(red_w: f64, armed: bool) -> f64 {
    if armed {
        (red_w - SLOT).max(0.0)
    } else {
        0.0
    }
}

/// Icon scale `t` s into the pop.
pub fn pop_scale(t: f64) -> f64 {
    let k = t / POP_S;
    if !(0.0..1.0).contains(&k) {
        return 1.0;
    }
    if k < 0.45 {
        lerp(1.0, 1.35, POP.at(k / 0.45))
    } else {
        lerp(1.35, 1.0, POP.at((k - 0.45) / 0.55))
    }
}

fn mix(a: (u8, u8, u8), b: (u8, u8, u8), t: f64) -> gdk::RGBA {
    let m = |x: u8, y: u8| lerp(f64::from(x), f64::from(y), t) / 255.0;
    gdk::RGBA::new(m(a.0, b.0) as f32, m(a.1, b.1) as f32, m(a.2, b.2) as f32, 1.0)
}

fn snap_px(v: f64, scale: i32) -> f64 {
    let s = f64::from(scale.max(1));
    (v * s).round() / s
}

fn secs(from_us: i64, now_us: i64) -> f64 {
    (now_us - from_us) as f64 / 1e6
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Drag,
    Spring { t0: i64, d0: f64 },
    Leave { t0: i64, off0: f64, red0: f64, bar: bool },
    Gone,
    Back { t0: i64 },
}

struct St {
    phase: Phase,
    /// Where the content is drawn (px, - = moved left).
    offset: f64,
    /// Width of the red area at the right.
    red_w: f64,
    armed: bool,
    /// Last arm or disarm (µs), the colour mix and the icon place at that moment.
    toggle_at: i64,
    color_from: f64,
    pos_from: f64,
    pop_at: i64,
    ring_at: i64,
    /// The icon's distance from the right edge (frozen while the row leaves).
    pos: f64,
    /// `min(1, w / 60)` of the last drag position.
    ab_alpha: f64,
    /// Height share (the gap closing) and the red area's opacity.
    k: f64,
    red_alpha: f64,
}

impl Default for St {
    fn default() -> Self {
        St {
            phase: Phase::Idle,
            offset: 0.0,
            red_w: 0.0,
            armed: false,
            toggle_at: 0,
            color_from: 0.0,
            pos_from: 0.0,
            pop_at: 0,
            ring_at: 0,
            pos: 0.0,
            ab_alpha: 0.0,
            k: 1.0,
            red_alpha: 1.0,
        }
    }
}

/// One Recent row with the Remove area behind it.
pub struct Row {
    pub list_row: gtk::ListBoxRow,
    pub key: String,
    wrapper: Free,
    content: gtk::Widget,
    tray: Free,
    ab: Free,
    icon: Icon,
    st: RefCell<St>,
    ticking: Cell<bool>,
    last_k: Cell<f64>,
    list: Weak<Swipe>,
}

impl Row {
    fn width(&self) -> f64 {
        f64::from(self.wrapper.width().max(1))
    }

    fn now() -> i64 {
        glib::monotonic_time()
    }

    /// Red mix now (0 red, 1 bright red).
    fn color(&self, now: i64) -> f64 {
        let s = self.st.borrow();
        let to = if s.armed { 1.0 } else { 0.0 };
        if s.toggle_at == 0 {
            return to;
        }
        lerp(s.color_from, to, Bez::EASE.at(secs(s.toggle_at, now) / RED_S))
    }

    /// The icon's place now (the jump after arming eases in for 0.2 s).
    fn shown_pos(&self, now: i64) -> f64 {
        let s = self.st.borrow();
        if matches!(s.phase, Phase::Leave { .. } | Phase::Gone) {
            return s.pos;
        }
        let target = slot_pos(s.red_w, s.armed);
        let t = secs(s.toggle_at, now);
        if s.toggle_at != 0 && t < JUMP_S {
            lerp(s.pos_from, target, JUMP.at(t / JUMP_S))
        } else {
            target
        }
    }

    fn busy(&self) -> bool {
        !matches!(self.st.borrow().phase, Phase::Idle)
    }

    /// Follow the finger to `raw` px (only to the left).
    fn drag_to(self: &Rc<Self>, raw: f64) {
        let w = self.width();
        let x = raw.clamp(-w, 0.0);
        let now = Self::now();
        let toggled = {
            let color = self.color(now);
            let pos = self.shown_pos(now);
            let mut s = self.st.borrow_mut();
            s.phase = Phase::Drag;
            s.offset = x;
            s.red_w = -x;
            s.ab_alpha = (s.red_w / 60.0).min(1.0);
            let armed = s.red_w > ARM * w;
            if armed != s.armed {
                s.armed = armed;
                s.toggle_at = now;
                s.color_from = color;
                s.pos_from = pos;
                s.ring_at = now;
                if armed {
                    s.pop_at = now;
                }
                true
            } else {
                false
            }
        };
        if toggled {
            tracing::debug!("swipe: {}", if self.st.borrow().armed { "armed" } else { "disarmed" });
        }
        self.refresh_look();
        self.kick();
    }

    /// The finger let go.
    fn release(self: &Rc<Self>) {
        let (armed, off) = {
            let s = self.st.borrow();
            (s.armed, s.offset)
        };
        if armed {
            if let Some(l) = self.list.upgrade() {
                l.remove(self);
            }
            let mut s = self.st.borrow_mut();
            s.phase = Phase::Leave { t0: Self::now(), off0: off, red0: s.red_w, bar: false };
            s.pos = slot_pos(s.red_w, true);
        } else {
            self.st.borrow_mut().phase = Phase::Spring { t0: Self::now(), d0: off };
        }
        self.kick();
    }

    /// Undo: the gap opens and the row slides back in.
    fn come_back(self: &Rc<Self>) {
        {
            let w = self.width();
            let mut s = self.st.borrow_mut();
            s.phase = Phase::Back { t0: Self::now() };
            s.red_w = 0.0;
            s.red_alpha = 1.0;
            s.armed = false;
            s.toggle_at = 0;
            s.offset = -w * OFF_SHARE;
            s.k = 0.0;
        }
        self.list_row.remove_css_class("gone");
        self.list_row.set_visible(true);
        self.refresh_look();
        self.kick();
    }

    /// Gone at once (a newer removal or a list rebuild makes the older one final).
    fn finish_gone(&self) {
        let mut s = self.st.borrow_mut();
        s.phase = Phase::Gone;
        s.k = 0.0;
        drop(s);
        self.list_row.set_visible(false);
    }

    /// The moving look (an opaque row background) while the row is anywhere but at rest.
    fn refresh_look(&self) {
        let s = self.st.borrow();
        let moving = !matches!(s.phase, Phase::Idle) || s.offset.abs() > 0.5;
        if moving != self.content.has_css_class("mv") {
            if moving {
                self.content.add_css_class("mv");
            } else {
                self.content.remove_css_class("mv");
            }
        }
        self.tray.set_visible(s.red_w > 0.0);
    }

    /// Run the frame tick while something moves.
    fn kick(self: &Rc<Self>) {
        self.apply();
        if self.ticking.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        self.wrapper.add_tick_callback(move |_, clock| {
            let Some(r) = weak.upgrade() else { return glib::ControlFlow::Break };
            let more = r.step(clock.frame_time());
            r.apply();
            if more {
                glib::ControlFlow::Continue
            } else {
                r.ticking.set(false);
                glib::ControlFlow::Break
            }
        });
    }

    /// Advance the animations to `now` (µs). Returns whether anything still moves.
    fn step(self: &Rc<Self>, now: i64) -> bool {
        let w = self.width();
        let phase = self.st.borrow().phase;
        let mut more = false;
        match phase {
            Phase::Idle | Phase::Gone => {}
            Phase::Drag => {}
            Phase::Spring { t0, d0 } => {
                let mut s = self.st.borrow_mut();
                match spring_back(d0, secs(t0, now).max(0.0)) {
                    Some(v) => {
                        // The red area follows min(0, v): no red shows during the overshoot.
                        s.offset = v;
                        s.red_w = (-v).max(0.0);
                        s.ab_alpha = (s.red_w / 60.0).min(1.0);
                        more = true;
                    }
                    None => {
                        s.offset = 0.0;
                        s.red_w = 0.0;
                        s.phase = Phase::Idle;
                    }
                }
            }
            Phase::Leave { t0, off0, red0, bar } => {
                let t = secs(t0, now).max(0.0);
                let mut s = self.st.borrow_mut();
                let e = LEAVE.at(t / LEAVE_S);
                s.offset = lerp(off0, -w * OFF_SHARE, e);
                s.red_w = lerp(red0, w, e);
                if t >= GAP_AT {
                    s.k = 1.0 - GAP.at((t - GAP_AT) / GAP_S);
                    s.red_alpha = 1.0 - Bez::EASE.at((t - GAP_AT) / FADE_S);
                }
                let mut show_bar = false;
                if t >= BAR_AT && !bar {
                    s.phase = Phase::Leave { t0, off0, red0, bar: true };
                    show_bar = true;
                }
                if t >= GAP_AT + GAP_S {
                    s.phase = Phase::Gone;
                    s.k = 0.0;
                } else {
                    more = true;
                }
                let gone = s.phase == Phase::Gone;
                drop(s);
                if show_bar {
                    self.list_row.add_css_class("gone");
                    if let Some(l) = self.list.upgrade() {
                        l.bar.show();
                    }
                }
                if gone {
                    self.list_row.set_visible(false);
                    if let Some(l) = self.list.upgrade() {
                        l.probe_end("swipe remove");
                    }
                }
            }
            Phase::Back { t0 } => {
                let t = secs(t0, now).max(0.0);
                let mut s = self.st.borrow_mut();
                s.k = GAP.at(t / GAP_S);
                let from = -w * OFF_SHARE;
                s.offset = if t >= BACK_AT { lerp(from, 0.0, BACK.at((t - BACK_AT) / BACK_S)) } else { from };
                if t >= BACK_END {
                    s.offset = 0.0;
                    s.k = 1.0;
                    s.phase = Phase::Idle;
                    drop(s);
                    if let Some(l) = self.list.upgrade() {
                        l.probe_end("undo");
                    }
                } else {
                    more = true;
                }
            }
        }
        if matches!(self.st.borrow().phase, Phase::Idle) && phase != Phase::Idle {
            if let (Phase::Spring { .. }, Some(l)) = (phase, self.list.upgrade()) {
                l.probe_end("swipe back");
            }
        }
        // Arm and disarm details: colour, icon jump, pop, ring.
        let s = self.st.borrow();
        let t = secs(s.toggle_at, now);
        if s.toggle_at != 0 && t < RING_S.max(POP_S).max(JUMP_S).max(RED_S) {
            more = true;
        }
        more
    }

    /// Put the current state on screen.
    fn apply(&self) {
        self.refresh_look();
        // Only the gap closing or opening changes the row's height (the list lays out again);
        // a swipe only moves things.
        let k = self.st.borrow().k;
        if self.last_k.replace(k) != k {
            self.wrapper.queue_resize();
        } else {
            self.wrapper.queue_allocate();
        }
        self.tray.queue_allocate();
        self.tray.queue_draw();
        self.ab.queue_allocate();
        self.ab.queue_draw();
        let s = self.st.borrow();
        self.ab.set_opacity(s.ab_alpha);
        self.tray.set_opacity(s.red_alpha);
    }
}

/// The "Removed from Recent" bar with its countdown ring and Undo.
pub struct Bar {
    pub root: gtk::Box,
    ring: Free,
    num: gtk::Label,
    pub undo: gtk::Button,
    /// Shown at (µs), 0 when hidden; hide started at (µs).
    shown_at: Cell<i64>,
    hide_at: Cell<i64>,
    /// Where the slide and the fade were when the last change started.
    y_from: Cell<f64>,
    a_from: Cell<f64>,
    /// Remaining share of the countdown (1..0).
    left: Cell<f64>,
    ticking: Cell<bool>,
    list: RefCell<Weak<Swipe>>,
}

impl Bar {
    fn new() -> Rc<Bar> {
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        root.add_css_class("undo-bar");
        root.add_css_class("flsolid");
        let msg = label("Removed from Recent", &["undo-msg"]);
        msg.set_hexpand(true);
        msg.set_xalign(0.0);
        let ring = Free::fixed(26, 26);
        ring.set_valign(gtk::Align::Center);
        let num = label("5", &["undo-n"]);
        ring.add(&num);
        {
            let n = num.clone();
            ring.on_layout(move |_, w, h| place(&n, 0.0, 0.0, f64::from(w), f64::from(h)));
        }
        let undo = gtk::Button::with_label("Undo");
        undo.add_css_class("undo");
        undo.set_valign(gtk::Align::Center);
        root.append(&msg);
        root.append(&ring);
        root.append(&undo);
        root.set_visible(false);
        let bar = Rc::new(Bar {
            root,
            ring,
            num,
            undo,
            shown_at: Cell::new(0),
            hide_at: Cell::new(0),
            y_from: Cell::new(BAR_DROP),
            a_from: Cell::new(0.0),
            left: Cell::new(1.0),
            ticking: Cell::new(false),
            list: RefCell::default(),
        });
        let weak = Rc::downgrade(&bar);
        bar.ring.on_draw_under(move |_, s| {
            if let Some(b) = weak.upgrade() {
                draw_ring(s, b.left.get());
            }
        });
        bar
    }

    /// Slide offset and opacity now.
    fn look(&self, now: i64) -> (f64, f64) {
        let (y0, a0) = (self.y_from.get(), self.a_from.get());
        if self.hide_at.get() != 0 {
            let t = secs(self.hide_at.get(), now);
            (lerp(y0, BAR_DROP, BAR.at(t / BAR_S)), lerp(a0, 0.0, Bez::EASE.at(t / BAR_FADE_S)))
        } else if self.shown_at.get() != 0 {
            let t = secs(self.shown_at.get(), now);
            (lerp(y0, 0.0, BAR.at(t / BAR_S)), lerp(a0, 1.0, Bez::EASE.at(t / BAR_FADE_S)))
        } else {
            (BAR_DROP, 0.0)
        }
    }

    pub fn offset(&self) -> f64 {
        self.look(glib::monotonic_time()).0
    }

    pub fn is_up(&self) -> bool {
        self.shown_at.get() != 0 && self.hide_at.get() == 0
    }

    /// Come up (or, already up, start the 5 s again).
    fn show(self: &Rc<Self>) {
        let now = glib::monotonic_time();
        let (y, a) = self.look(now);
        if !self.is_up() {
            self.y_from.set(y);
            self.a_from.set(a);
        }
        self.shown_at.set(now);
        self.hide_at.set(0);
        self.left.set(1.0);
        self.num.set_text("5");
        self.root.set_visible(true);
        self.root.set_can_target(true);
        self.kick();
    }

    fn hide(self: &Rc<Self>) {
        if self.shown_at.get() == 0 || self.hide_at.get() != 0 {
            return;
        }
        let now = glib::monotonic_time();
        let (y, a) = self.look(now);
        self.y_from.set(y);
        self.a_from.set(a);
        self.hide_at.set(now);
        self.root.set_can_target(false);
        self.kick();
    }

    fn hide_now(&self) {
        self.shown_at.set(0);
        self.hide_at.set(0);
        self.root.set_visible(false);
    }

    fn kick(self: &Rc<Self>) {
        if self.ticking.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        self.root.add_tick_callback(move |w, clock| {
            let Some(b) = weak.upgrade() else { return glib::ControlFlow::Break };
            let now = clock.frame_time();
            let more = b.step(now);
            let (_, a) = b.look(now);
            w.set_opacity(a);
            if let Some(p) = w.parent() {
                p.queue_allocate();
            }
            if more {
                glib::ControlFlow::Continue
            } else {
                b.ticking.set(false);
                glib::ControlFlow::Break
            }
        });
    }

    fn step(self: &Rc<Self>, now: i64) -> bool {
        if self.hide_at.get() != 0 {
            if secs(self.hide_at.get(), now) >= BAR_S.max(BAR_FADE_S) {
                self.hide_now();
                return false;
            }
            return true;
        }
        if self.shown_at.get() == 0 {
            return false;
        }
        let ms = secs(self.shown_at.get(), now) * 1000.0;
        let left = (UNDO_MS - ms).max(0.0);
        self.left.set(left / UNDO_MS);
        let n = ((left / 1000.0).ceil() as i32).max(1).to_string();
        if self.num.text() != n {
            self.num.set_text(&n);
        }
        self.ring.queue_draw();
        if left <= 0.0 {
            if let Some(l) = self.list.borrow().upgrade() {
                l.timed_out();
            }
            self.hide();
        }
        true
    }
}

/// The countdown ring: 26 px, r 11, stroke 2.5, the remaining arc from 12 o'clock clockwise.
fn draw_ring(s: &gtk::Snapshot, left: f64) {
    let (c, r) = (13.0f32, 11.0f32);
    let st = gsk::Stroke::new(2.5);
    let b = gsk::PathBuilder::new();
    b.add_circle(&graphene::Point::new(c, c), r);
    s.append_stroke(&b.to_path(), &st, &rgba(254, 248, 244, 0.18));
    let left = left.clamp(0.0, 1.0) as f32;
    if left <= 0.0 {
        return;
    }
    let st = gsk::Stroke::new(2.5);
    st.set_line_cap(gsk::LineCap::Round);
    let b = gsk::PathBuilder::new();
    if left >= 0.9999 {
        b.add_circle(&graphene::Point::new(c, c), r);
    } else {
        let a = left * std::f32::consts::TAU;
        let (x, y) = (c + r * a.sin(), c - r * a.cos());
        b.move_to(c, c - r);
        b.svg_arc_to(r, r, 0.0, a > std::f32::consts::PI, true, x, y);
    }
    s.append_stroke(&b.to_path(), &st, &rgba(0xC8, 0x69, 0x2E, 1.0));
}

/// A removal waiting for its 5 s: the row and the entry with its old place.
struct Pending {
    row: Rc<Row>,
    entry: Option<(usize, Entry)>,
}

type TakeFn = Box<dyn Fn(&str) -> Option<(usize, Entry)>>;
type PutFn = Box<dyn Fn(usize, Entry)>;
type FinalFn = Box<dyn Fn(&Entry)>;

/// The swipe state of the Recent list.
pub struct Swipe {
    rows: RefCell<Vec<Rc<Row>>>,
    pub bar: Rc<Bar>,
    pending: RefCell<Option<Pending>>,
    take: RefCell<Option<TakeFn>>,
    put: RefCell<Option<PutFn>>,
    on_final: RefCell<Option<FinalFn>>,
    probe: RefCell<Option<nura_ui::perf::Probe>>,
    probe_tick: RefCell<Option<gtk::TickCallbackId>>,
    host: RefCell<Option<gtk::Widget>>,
}

#[derive(Default)]
struct Touch {
    row: RefCell<Option<Rc<Row>>>,
    /// 0 undecided, 1 the row follows, 2 some other drag (never a tap), 3 not on a row.
    decided: Cell<u8>,
    /// The touch may move the row (outside the edge strip, row at rest).
    can_swipe: Cell<bool>,
}

impl Swipe {
    pub fn new() -> Rc<Swipe> {
        let s = Rc::new(Swipe {
            rows: RefCell::default(),
            bar: Bar::new(),
            pending: RefCell::default(),
            take: RefCell::default(),
            put: RefCell::default(),
            on_final: RefCell::default(),
            probe: RefCell::default(),
            probe_tick: RefCell::default(),
            host: RefCell::default(),
        });
        s.bar.list.replace(Rc::downgrade(&s));
        let weak = Rc::downgrade(&s);
        s.bar.undo.connect_clicked(move |_| {
            if let Some(s) = weak.upgrade() {
                s.undo();
            }
        });
        s
    }

    /// What removing does with the store: take the entry out (with its place), put it back,
    /// and what to do once it is final (the thumbnail cache).
    pub fn set_store(
        &self,
        take: impl Fn(&str) -> Option<(usize, Entry)> + 'static,
        put: impl Fn(usize, Entry) + 'static,
        on_final: impl Fn(&Entry) + 'static,
    ) {
        self.take.replace(Some(Box::new(take)));
        self.put.replace(Some(Box::new(put)));
        self.on_final.replace(Some(Box::new(on_final)));
    }

    /// The list is about to be rebuilt: a waiting removal becomes final now.
    pub fn clear(&self) {
        self.finalize();
        self.bar.hide_now();
        self.rows.borrow_mut().clear();
    }

    /// Wrap a row's `content` (the hbox) into a swipeable list row for `key`.
    pub fn wrap(self: &Rc<Self>, content: &impl IsA<gtk::Widget>, key: &str) -> Rc<Row> {
        let content: gtk::Widget = content.as_ref().clone();
        content.add_css_class("rr");
        let wrapper = Free::new();
        let tray = Free::new();
        tray.set_visible(false);
        tray.set_can_target(false);
        let ab = Free::new();
        let icon = Icon::new("trash", 22, 2.2);
        let lbl = label("Remove", &["swipe-lbl"]);
        ab.add(&icon);
        ab.add(&lbl);
        tray.add(&ab);
        wrapper.add(&tray);
        wrapper.add(&content);
        let list_row = gtk::ListBoxRow::new();
        list_row.set_activatable(true);
        list_row.set_child(Some(&wrapper));
        let row = Rc::new(Row {
            list_row,
            key: key.to_string(),
            wrapper: wrapper.clone(),
            content: content.clone(),
            tray: tray.clone(),
            ab: ab.clone(),
            icon: icon.clone(),
            st: RefCell::default(),
            ticking: Cell::new(false),
            last_k: Cell::new(1.0),
            list: Rc::downgrade(self),
        });
        {
            let c = content.clone();
            let weak = Rc::downgrade(&row);
            wrapper.on_measure(move |_, o, for_size| {
                let (min, nat, _, _) = c.measure(o, for_size);
                if o == gtk::Orientation::Vertical {
                    let k = weak.upgrade().map(|r| r.st.borrow().k).unwrap_or(1.0);
                    if k < 1.0 {
                        let h = (f64::from(nat) * k).round() as i32;
                        return (h, h);
                    }
                }
                (min, nat)
            });
        }
        {
            let weak = Rc::downgrade(&row);
            wrapper.on_layout(move |me, w, h| {
                let Some(r) = weak.upgrade() else { return };
                let (wf, hf) = (f64::from(w), f64::from(h));
                let full = f64::from(r.content.measure(gtk::Orientation::Vertical, w).1);
                if r.tray.is_visible() {
                    place(&r.tray, 0.0, 0.0, wf, hf);
                }
                let off = r.st.borrow().offset;
                place(&r.content, snap_px(off, me.scale_factor()), 0.0, wf, full.max(hf));
            });
            let weak = Rc::downgrade(&row);
            wrapper.on_clip(move |me| {
                let r = weak.upgrade()?;
                let s = r.st.borrow();
                (s.offset != 0.0 || s.k < 1.0)
                    .then(|| rrect(0.0, 0.0, f64::from(me.width()), f64::from(me.height()), 0.0))
            });
        }
        {
            let weak = Rc::downgrade(&row);
            tray.on_layout(move |_, w, h| {
                let Some(r) = weak.upgrade() else { return };
                let pos = r.shown_pos(glib::monotonic_time());
                place(&r.ab, f64::from(w) - pos - SLOT, 0.0, SLOT, f64::from(h));
            });
            let weak = Rc::downgrade(&row);
            tray.on_clip(move |me| {
                let r = weak.upgrade()?;
                let (w, h) = (f64::from(me.width()), f64::from(me.height()));
                let red = r.st.borrow().red_w.min(w);
                Some(rrect(w - red, 0.0, red, h, 0.0))
            });
            let weak = Rc::downgrade(&row);
            tray.on_draw_under(move |me, sn| {
                let Some(r) = weak.upgrade() else { return };
                let (w, h) = (f64::from(me.width()), f64::from(me.height()));
                let red = r.st.borrow().red_w.min(w);
                let c = r.color(glib::monotonic_time());
                sn.append_color(&mix(RED, RED_ARMED, c), &rect(w - red, 0.0, red, h));
            });
        }
        {
            // The slot: the icon over the label, centred; the icon pops, the ring ticks.
            let weak = Rc::downgrade(&row);
            ab.on_layout(move |_, w, h| {
                let Some(r) = weak.upgrade() else { return };
                let (w, h) = (f64::from(w), f64::from(h));
                let lh = f64::from(r.lbl_height());
                let top = ((h - (22.0 + 3.0 + lh)) / 2.0).round();
                let pop = {
                    let s = r.st.borrow();
                    if s.pop_at == 0 {
                        1.0
                    } else {
                        pop_scale(secs(s.pop_at, glib::monotonic_time()))
                    }
                };
                place_scaled(&r.icon, (w - 22.0) / 2.0, top, 22.0, 22.0, pop, 11.0, 11.0);
                if let Some(l) = r.icon.next_sibling() {
                    place(&l, 0.0, top + 25.0, w, lh);
                }
            });
            let weak = Rc::downgrade(&row);
            ab.on_draw_over(move |me, sn| {
                let Some(r) = weak.upgrade() else { return };
                let at = r.st.borrow().ring_at;
                if at == 0 {
                    return;
                }
                let t = secs(at, glib::monotonic_time()) / RING_S;
                if !(0.0..1.0).contains(&t) {
                    return;
                }
                let e = Bez::EASE_OUT.at(t);
                let scale = lerp(0.5, 1.6, e) as f32;
                let alpha = lerp(0.9, 0.0, e) as f32;
                let (cx, cy) = (SLOT as f32 / 2.0, f64::from(me.height()) as f32 / 2.0 - 6.0);
                let st = gsk::Stroke::new(2.0 * scale);
                let b = gsk::PathBuilder::new();
                b.add_circle(&graphene::Point::new(cx, cy), 21.0 * scale);
                sn.append_stroke(&b.to_path(), &st, &rgba(255, 255, 255, 0.8 * alpha));
            });
        }
        self.rows.borrow_mut().push(row.clone());
        row
    }

    /// Take finger (and mouse) swipes on rows inside `host`, an ancestor of the list's scroller.
    pub fn attach(self: &Rc<Self>, host: &impl IsA<gtk::Widget>) {
        let host: gtk::Widget = host.as_ref().clone();
        self.host.replace(Some(host.clone()));
        // GTK's drag threshold is where the scroller claims the finger: decide by then.
        let threshold = f64::from(host.settings().gtk_dnd_drag_threshold()).clamp(4.0, 10.0);
        let drag = gtk::GestureDrag::new();
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        let touch: Rc<Touch> = Rc::default();
        {
            let (weak, t, h) = (Rc::downgrade(self), touch.clone(), host.clone());
            drag.connect_drag_begin(move |g, x, y| {
                let Some(s) = weak.upgrade() else { return };
                t.decided.set(0);
                let in_window = h
                    .root()
                    .and_then(|root| h.compute_point(&root, &graphene::Point::new(x as f32, y as f32)))
                    .map(|p| f64::from(p.x()))
                    .unwrap_or(x);
                match s.row_at(&h, x, y) {
                    Some(r) => {
                        // On a row: a swipe only from outside the edge strip and when the row
                        // is at rest; any other drag is still watched, so it never ends as a tap.
                        t.can_swipe.set(in_window >= EDGE && !r.busy());
                        t.row.replace(Some(r));
                    }
                    None => {
                        t.row.replace(None);
                        t.decided.set(3);
                        g.set_state(gtk::EventSequenceState::Denied);
                    }
                }
            });
        }
        {
            let (t, weak) = (touch.clone(), Rc::downgrade(self));
            drag.connect_drag_update(move |g, dx, dy| {
                let Some(row) = t.row.borrow().clone() else { return };
                match t.decided.get() {
                    0 => match sideways(dx, dy, threshold) {
                        None => return,
                        Some(true) if dx < 0.0 && t.can_swipe.get() => {
                            t.decided.set(1);
                            g.set_state(gtk::EventSequenceState::Claimed);
                            // The row moves with the finger: no hover or pressed look left on it.
                            let mut w: Option<gtk::Widget> = Some(row.wrapper.clone().upcast());
                            for _ in 0..3 {
                                let Some(c) = w else { break };
                                c.unset_state_flags(gtk::StateFlags::PRELIGHT | gtk::StateFlags::ACTIVE);
                                w = c.parent();
                            }
                            if let Some(s) = weak.upgrade() {
                                s.probe_start();
                            }
                        }
                        Some(_) => {
                            // A scroll, a swipe to the right, a drag from the edge: not a row
                            // swipe. The scroller (or the edge gesture) takes a finger from here;
                            // with a mouse, the release is claimed so the row does not open.
                            t.decided.set(2);
                            return;
                        }
                    },
                    1 => {}
                    _ => return,
                }
                // 1:1 from where the finger went down (the prototype).
                row.drag_to(dx);
            });
        }
        {
            let t = touch.clone();
            drag.connect_drag_end(move |g, _, _| {
                let row = t.row.take();
                match (row, t.decided.get()) {
                    (Some(row), 1) => row.release(),
                    // A drag is never a tap: claimed on release, the row's tap is cancelled.
                    (Some(_), 2) => {
                        g.set_state(gtk::EventSequenceState::Claimed);
                    }
                    _ => {}
                };
                t.decided.set(0);
            });
        }
        {
            let t = touch.clone();
            drag.connect_cancel(move |_, _| {
                let row = t.row.take();
                if let (Some(row), 1) = (row, t.decided.get()) {
                    // Never removes on a lost touch: back it goes.
                    let off = row.st.borrow().offset;
                    let mut st = row.st.borrow_mut();
                    st.armed = false;
                    st.phase = Phase::Spring { t0: glib::monotonic_time(), d0: off };
                    drop(st);
                    row.kick();
                }
                t.decided.set(0);
            });
        }
        host.add_controller(drag);
    }

    fn row_at(&self, host: &gtk::Widget, x: f64, y: f64) -> Option<Rc<Row>> {
        let rows = self.rows.borrow();
        let mut w = host.pick(x, y, gtk::PickFlags::DEFAULT);
        while let Some(c) = w {
            if &c == host {
                break;
            }
            if let Some(r) = rows.iter().find(|r| r.wrapper.upcast_ref::<gtk::Widget>() == &c) {
                return Some(r.clone());
            }
            w = c.parent();
        }
        None
    }

    /// A row was let go armed: the entry leaves the store now (Undo puts it back).
    fn remove(self: &Rc<Self>, row: &Rc<Row>) {
        self.finalize();
        let entry = self.take.borrow().as_ref().and_then(|f| f(&row.key));
        tracing::info!("recent: removed {} (undo for 5 s)", if entry.is_some() { "an entry" } else { "a row" });
        self.pending.replace(Some(Pending { row: row.clone(), entry }));
    }

    /// Undo tapped: the entry goes back to its place, the row comes back.
    pub fn undo(self: &Rc<Self>) {
        let Some(p) = self.pending.take() else { return };
        if let Some((i, e)) = p.entry {
            if let Some(f) = self.put.borrow().as_ref() {
                f(i, e);
            }
        }
        tracing::info!("recent: undo");
        self.bar.hide();
        self.probe_start();
        p.row.come_back();
    }

    /// The 5 s are up.
    fn timed_out(&self) {
        self.finalize();
    }

    /// Make the waiting removal final.
    fn finalize(&self) {
        let Some(p) = self.pending.take() else { return };
        p.row.finish_gone();
        p.row.list_row.unparent_from_list();
        self.rows.borrow_mut().retain(|r| !Rc::ptr_eq(r, &p.row));
        if let (Some((_, e)), Some(f)) = (p.entry.as_ref(), self.on_final.borrow().as_ref()) {
            f(e);
        }
    }

    /// Frame measurements of one swipe (only with `NURA_FRAME_LOG` set).
    fn probe_start(self: &Rc<Self>) {
        if std::env::var_os("NURA_FRAME_LOG").is_none() || self.probe.borrow().is_some() {
            return;
        }
        let Some(host) = self.host.borrow().clone() else { return };
        let Some(p) = nura_ui::perf::Probe::start(&host) else { return };
        self.probe.replace(Some(p));
        let weak = Rc::downgrade(self);
        let id = host.add_tick_callback(move |_, clock| {
            if let Some(s) = weak.upgrade() {
                if let Some(p) = s.probe.borrow().as_ref() {
                    p.tick(clock);
                }
            }
            glib::ControlFlow::Continue
        });
        self.probe_tick.replace(Some(id));
    }

    fn probe_end(&self, label: &str) {
        if let Some(id) = self.probe_tick.take() {
            id.remove();
        }
        if let Some(p) = self.probe.take() {
            p.finish(label);
        }
    }

    // ------------------------------------------------------------ demo and checks

    /// Row `i` dragged to `px` (negative = left), finger still down.
    pub fn demo_drag(&self, i: usize, px: f64) {
        if let Some(r) = self.visible_row(i) {
            r.drag_to(px);
        }
    }

    /// Row `i` swiped by a scripted finger: to `px` in `ms` (eased like the prototype's
    /// recorder, one step per frame), then let go. Frame numbers as for a real swipe.
    pub fn demo_swipe(self: &Rc<Self>, i: usize, px: f64, ms: f64) {
        let Some(r) = self.visible_row(i) else { return };
        self.probe_start();
        let t0 = Cell::new(0i64);
        let row = r.clone();
        r.wrapper.add_tick_callback(move |_, clock| {
            let now = clock.frame_time();
            if t0.get() == 0 {
                t0.set(now);
            }
            let k = (secs(t0.get(), now) * 1000.0 / ms.max(1.0)).min(1.0);
            let e = if k < 0.5 { 2.0 * k * k } else { 1.0 - (-2.0 * k + 2.0).powi(2) / 2.0 };
            row.drag_to(px * e);
            if k >= 1.0 {
                row.release();
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    pub fn demo_release(&self, i: usize) {
        if let Some(r) = self.visible_row(i) {
            r.release();
        }
    }

    fn visible_row(&self, i: usize) -> Option<Rc<Row>> {
        self.rows.borrow().iter().filter(|r| r.list_row.is_visible()).nth(i).cloned()
    }

    /// One line per row for the checks: geometry and swipe state.
    pub fn describe(&self) -> Vec<String> {
        let rows = self.rows.borrow();
        rows.iter()
            .map(|r| {
                let s = r.st.borrow();
                format!(
                    "row {} visible {} h {} offset {:.1} red {:.1} armed {} phase {:?}",
                    &r.key[..8.min(r.key.len())],
                    r.list_row.is_visible(),
                    r.wrapper.height(),
                    s.offset,
                    s.red_w,
                    s.armed,
                    s.phase
                )
            })
            .collect()
    }

    pub fn pending(&self) -> bool {
        self.pending.borrow().is_some()
    }
}

impl Row {
    fn lbl_height(&self) -> i32 {
        self.icon.next_sibling().map(|l| l.measure(gtk::Orientation::Vertical, SLOT as i32).1).unwrap_or(15)
    }
}

trait Unparent {
    fn unparent_from_list(&self);
}

impl Unparent for gtk::ListBoxRow {
    fn unparent_from_list(&self) {
        if let Some(list) = self.parent().and_then(|p| p.downcast::<gtk::ListBox>().ok()) {
            list.remove(self);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_matches_css() {
        let e = Bez::EASE;
        assert_eq!(e.at(0.0), 0.0);
        assert_eq!(e.at(1.0), 1.0);
        // CSS `ease` at half time is about 0.8024.
        assert!((e.at(0.5) - 0.8024).abs() < 0.002, "{}", e.at(0.5));
        // The Undo slide overshoots a little (y2 = 1.08).
        let peak = (1..100).map(|i| BACK.at(f64::from(i) / 100.0)).fold(0.0, f64::max);
        assert!(peak > 1.0 && peak < 1.05, "{peak}");
        // Ease-in for the slide off: slow start.
        assert!(LEAVE.at(0.25) < 0.1);
    }

    #[test]
    fn direction_needs_a_clear_sideways_start() {
        assert_eq!(sideways(3.0, 2.0, 8.0), None, "too short to tell");
        assert_eq!(sideways(-9.0, 2.0, 8.0), Some(true));
        assert_eq!(sideways(-9.0, 5.0, 8.0), Some(true), "9 > 5 x 1.5");
        assert_eq!(sideways(-9.0, 7.0, 8.0), Some(false), "diagonal: the list scrolls");
        assert_eq!(sideways(1.0, 12.0, 8.0), Some(false), "a scroll");
    }

    #[test]
    fn spring_back_overshoots_a_little_and_ends() {
        let d0 = -115.0;
        assert_eq!(spring_back(d0, 0.0), Some(d0));
        let over = (0..60).filter_map(|i| spring_back(d0, f64::from(i) / 100.0)).fold(0.0, f64::max);
        assert!(over > 4.0 && over < 12.0, "small overshoot to the right: {over}");
        assert!(spring_back(d0, 0.61).is_none());
    }

    #[test]
    fn icon_rides_next_to_the_row_when_armed() {
        assert_eq!(slot_pos(150.0, false), 0.0);
        assert_eq!(slot_pos(230.0, true), 150.0);
        assert_eq!(slot_pos(50.0, true), 0.0);
    }

    #[test]
    fn pop_goes_up_and_back() {
        assert_eq!(pop_scale(0.0), 1.0);
        assert!((pop_scale(0.126) - 1.35).abs() < 0.01);
        assert_eq!(pop_scale(0.3), 1.0);
    }
}
