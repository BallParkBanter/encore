//! The start screen (mockup phone 10): Encore opened without a file. Open file, Open address
//! (encore #12, a simple address box for now), and Recent with resume bars. Swipe a Recent row
//! left to remove it, with Undo for 5 s (encore #16, `swipe.rs`).

use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib, graphene};
use nura_player::clock;
use nura_player::positions::Entry;
use nura_ui::free::{place, rgba};
use nura_ui::Free;

use crate::app::App;
use crate::swipe::Swipe;
use crate::ui::{circ, day_text, hbox, icon_text_button, label, vbox};

/// Shown in the list (newest first).
const RECENT: usize = 30;

pub struct Start {
    pub root: Free,
    more: gtk::Button,
    big: gtk::Label,
    meta: gtk::Label,
    btns: gtk::Box,
    pub open_file: gtk::Button,
    pub open_addr: gtk::Button,
    recent_lbl: gtk::Label,
    frame: gtk::Box,
    scroller: gtk::ScrolledWindow,
    list: gtk::ListBox,
    empty: gtk::Label,
    pub swipe: Rc<Swipe>,
}

impl Start {
    pub fn new() -> Rc<Start> {
        let root = Free::new();
        root.add_css_class("start");
        let (more, _) = circ("dots", 36, 18, 3.2, &["rb"], "Menu");
        let big = label("Encore", &["big"]);
        big.set_xalign(0.0);
        let meta = label("Videos you played on this phone", &["meta"]);
        meta.set_xalign(0.0);
        let btns = hbox(10, &[]);
        btns.set_homogeneous(true);
        let open_file = icon_text_button("file", 19, 2.3, "Open file", &["btn-big", "btn-acc"]);
        let open_addr = icon_text_button("link", 19, 2.2, "Open address", &["btn-big", "btn-gr"]);
        btns.append(&open_file);
        btns.append(&open_addr);
        let recent_lbl = label("RECENT", &["lbl"]);
        recent_lbl.set_xalign(0.0);
        let frame = vbox(0, &["recent"]);
        frame.set_overflow(gtk::Overflow::Hidden);
        let list = gtk::ListBox::new();
        list.add_css_class("recent");
        list.set_selection_mode(gtk::SelectionMode::None);
        let scroller = gtk::ScrolledWindow::new();
        scroller.set_hscrollbar_policy(gtk::PolicyType::Never);
        scroller.set_propagate_natural_height(true);
        scroller.set_child(Some(&list));
        frame.append(&scroller);
        let empty = label("Nothing played yet. Open a video from Files, or tap Open file.", &["empty"]);
        empty.set_wrap(true);
        empty.set_xalign(0.0);
        let swipe = Swipe::new();
        swipe.attach(&frame);
        for w in [
            more.upcast_ref::<gtk::Widget>(),
            big.upcast_ref(),
            meta.upcast_ref(),
            btns.upcast_ref(),
            recent_lbl.upcast_ref(),
            frame.upcast_ref(),
            empty.upcast_ref(),
            swipe.bar.root.upcast_ref(),
        ] {
            root.add(w);
        }
        let s = Rc::new(Start {
            root,
            more,
            big,
            meta,
            btns,
            open_file,
            open_addr,
            recent_lbl,
            frame,
            scroller,
            list,
            empty,
            swipe,
        });
        let w = Rc::downgrade(&s);
        s.root.on_layout(move |_, wd, ht| {
            if let Some(s) = w.upgrade() {
                s.layout(wd as f64, ht as f64);
            }
        });
        s
    }

    /// Mockup phone 10, in window coordinates (the phone's 30 px status bar is above).
    fn layout(&self, w: f64, h: f64) {
        place(&self.more, w - 14.0 - 36.0, 8.0, 36.0, 36.0);
        let bw = w - 36.0;
        let bh = self.big.measure(gtk::Orientation::Vertical, bw as i32).1 as f64;
        place(&self.big, 18.0, 54.0 + (40.0 - bh) / 2.0, bw, bh);
        let mh = self.meta.measure(gtk::Orientation::Vertical, bw as i32).1 as f64;
        place(&self.meta, 18.0, 96.0, bw, mh);
        place(&self.btns, 16.0, 136.0, w - 32.0, 50.0);
        let lh = self.recent_lbl.measure(gtk::Orientation::Vertical, -1).1 as f64;
        place(&self.recent_lbl, 20.0, 210.0, w - 40.0, lh);
        let lw = w - 24.0;
        let avail = (h - 236.0 - 12.0).max(60.0);
        self.scroller.set_max_content_height(avail as i32);
        let nat = self.frame.measure(gtk::Orientation::Vertical, lw as i32).1 as f64;
        place(&self.frame, 12.0, 236.0, lw, nat.min(avail));
        let eh = self.empty.measure(gtk::Orientation::Vertical, lw as i32).1 as f64;
        place(&self.empty, 12.0, 236.0, lw, eh);
        // The Undo bar: 24 px from the sides, 48 high, its bottom 28 px above the window's
        // (the prototype's top 700 on the 800 px phone), slid down while it comes and goes.
        if self.swipe.bar.root.is_visible() {
            let y = h - 28.0 - 48.0 + self.swipe.bar.offset();
            place(&self.swipe.bar.root, 24.0, y, w - 48.0, 48.0);
        }
    }

    pub fn wire(app: &Rc<App>) {
        let s = app.start.clone();
        let w = Rc::downgrade(app);
        s.open_file.connect_clicked(move |_| {
            if let Some(a) = w.upgrade() {
                pick_file(&a);
            }
        });
        let w = Rc::downgrade(app);
        s.open_addr.connect_clicked(move |_| {
            if let Some(a) = w.upgrade() {
                ask_address(&a);
            }
        });
        // Removing from Recent forgets the resume point too (one saved entry); the video
        // file is never touched. Final after 5 s: its cached picture goes as well.
        let (w1, w2, w3) = (Rc::downgrade(app), Rc::downgrade(app), Rc::downgrade(app));
        s.swipe.set_store(
            move |key| {
                let a = w1.upgrade()?;
                let mut st = a.store.borrow_mut();
                let taken = st.take(key);
                if let Err(err) = st.save() {
                    tracing::warn!("positions: save failed: {err}");
                }
                taken
            },
            move |i, e| {
                let Some(a) = w2.upgrade() else { return };
                let mut st = a.store.borrow_mut();
                st.insert_at(i, e);
                if let Err(err) = st.save() {
                    tracing::warn!("positions: save failed: {err}");
                }
            },
            move |e| {
                // Only Encore's own picture cache; nothing else is ever deleted.
                if let Some(t) = e.thumb.as_deref().map(std::path::Path::new) {
                    if t.starts_with(crate::app::thumbs_dir()) && t.is_file() {
                        let _ = std::fs::remove_file(t);
                    }
                }
                // The last one gone: the "Nothing played yet" text.
                if let Some(a) = w3.upgrade() {
                    if a.store.borrow().is_empty() {
                        a.start.refresh(&a);
                    }
                }
            },
        );
        let w = Rc::downgrade(app);
        s.more.connect_clicked(move |_| {
            if let Some(a) = w.upgrade() {
                about(&a);
            }
        });
    }

    /// Rebuild the recent list from the store.
    pub fn refresh(&self, app: &Rc<App>) {
        self.swipe.clear();
        while let Some(c) = self.list.first_child() {
            self.list.remove(&c);
        }
        let entries: Vec<Entry> = app.store.borrow().recent(RECENT).to_vec();
        self.empty.set_visible(entries.is_empty());
        self.frame.set_visible(!entries.is_empty());
        for e in entries {
            let r = self.swipe.wrap(&recent_row(&e), &e.key).list_row.clone();
            let w = Rc::downgrade(app);
            let gesture = gtk::GestureClick::new();
            gesture.connect_released(move |_, _, _, _| {
                if let Some(a) = w.upgrade() {
                    a.open_entry(&e);
                }
            });
            r.add_controller(gesture);
            self.list.append(&r);
        }
        self.root.queue_allocate();
    }
}

/// A row's content: picture and text (`swipe.rs` puts it into a swipeable list row).
fn recent_row(e: &Entry) -> gtk::Box {
    let b = hbox(12, &[]);
    // The picture, 104x58, with the resume bar or the length.
    let th = gtk::Overlay::new();
    th.add_css_class("th2");
    th.set_overflow(gtk::Overflow::Hidden);
    th.set_size_request(104, 58);
    th.set_valign(gtk::Align::Center);
    // Drawn at a fixed 104x58 (a gtk::Picture would ask for the file's own size).
    let pic = Free::fixed(104, 58);
    let tex = e
        .thumb
        .as_deref()
        .filter(|t| std::path::Path::new(t).is_file())
        .and_then(|t| gtk::gdk::Texture::from_filename(t).ok());
    if let Some(tex) = tex {
        pic.on_draw_under(move |f, s| {
            let (w, h) = (f.width() as f32, f.height() as f32);
            let (tw, tht) = (tex.width() as f32, tex.height() as f32);
            let k = (w / tw).max(h / tht);
            let (dw, dh) = (tw * k, tht * k);
            s.append_texture(&tex, &graphene::Rect::new((w - dw) / 2.0, (h - dh) / 2.0, dw, dh));
        });
    }
    th.set_child(Some(&pic));
    let progress = e.progress();
    if progress > 0.0 {
        let bar = Free::new();
        bar.set_size_request(104, 4);
        bar.set_valign(gtk::Align::End);
        bar.set_can_target(false);
        bar.on_draw_under(move |f, s| {
            let w = f.width() as f32;
            s.append_color(&rgba(255, 255, 255, 0.28), &graphene::Rect::new(0.0, 0.0, w, 4.0));
            s.append_color(&rgba(0xC8, 0x69, 0x2E, 1.0), &graphene::Rect::new(0.0, 0.0, w * progress as f32, 4.0));
        });
        th.add_overlay(&bar);
    } else if e.dur > 0.0 {
        let badge = label(&clock(e.dur), &["badge"]);
        badge.set_halign(gtk::Align::End);
        badge.set_valign(gtk::Align::Start);
        badge.set_margin_top(5);
        badge.set_margin_end(5);
        th.add_overlay(&badge);
    }
    b.append(&th);
    let t = vbox(2, &[]);
    t.set_valign(gtk::Align::Center);
    t.set_hexpand(true);
    let name = label(&e.name, &["rt-title"]);
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    t.append(&name);
    let line2 = if e.finished() {
        label("Watched to the end", &["rt-dim"])
    } else if let Some(p) = e.resume_at() {
        label(&format!("{} of {}", clock(p), clock(e.dur)), &["rt-acc"])
    } else if e.dur > 0.0 {
        label(&format!("Not started \u{b7} {}", clock(e.dur)), &["rt-dim"])
    } else {
        label("Not started", &["rt-dim"])
    };
    line2.set_xalign(0.0);
    t.append(&line2);
    let day = day_text(e.played);
    let line3 = label(
        &[e.place.as_str(), day.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" \u{b7} "),
        &["rt-dim"],
    );
    line3.set_xalign(0.0);
    line3.set_ellipsize(gtk::pango::EllipsizeMode::End);
    t.append(&line3);
    b.append(&t);
    b
}

/// Video files, through the file chooser portal in the Flatpak.
fn pick_file(app: &Rc<App>) {
    let f = gtk::FileFilter::new();
    f.set_name(Some("Videos"));
    f.add_mime_type("video/*");
    f.add_mime_type("application/vnd.apple.mpegurl");
    f.add_mime_type("application/x-mpegurl");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&f);
    let d = gtk::FileDialog::builder().title("Open a video").modal(true).filters(&filters).build();
    if let Some(v) = glib::user_special_dir(glib::UserDirectory::Videos) {
        d.set_initial_folder(Some(&gio::File::for_path(v)));
    }
    let w = Rc::downgrade(app);
    d.open(Some(&app.window), gio::Cancellable::NONE, move |r| {
        let Some(a) = w.upgrade() else { return };
        if let Ok(file) = r {
            a.open_files(&[file]);
        }
    });
}

/// Open address (encore #12, simple for now): a box for an http(s) address; mpv streams it
/// with the same cache settings as everything else.
fn ask_address(app: &Rc<App>) {
    let d = adw::AlertDialog::new(Some("Open address"), Some("A web address of a video or a stream (http or https)."));
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("https://"));
    entry.set_input_purpose(gtk::InputPurpose::Url);
    entry.set_activates_default(true);
    let wrap = vbox(0, &["addr"]);
    wrap.append(&entry);
    d.set_extra_child(Some(&wrap));
    d.add_response("cancel", "Cancel");
    d.add_response("open", "Open");
    d.set_response_appearance("open", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("open"));
    d.set_close_response("cancel");
    d.set_response_enabled("open", false);
    let dw = d.downgrade();
    entry.connect_changed(move |e| {
        if let Some(d) = dw.upgrade() {
            d.set_response_enabled("open", crate::source::is_url(e.text().trim()));
        }
    });
    let w = Rc::downgrade(app);
    let e2 = entry.clone();
    d.connect_response(None, move |_, r| {
        if r == "open" {
            if let Some(a) = w.upgrade() {
                a.open_url(e2.text().trim());
            }
        }
    });
    d.present(Some(&app.window));
    nura_ui::keyboard::focus_for_typing(&entry);
}

fn about(app: &Rc<App>) {
    let info = nura_ui::build_info!();
    let d = adw::AboutDialog::builder()
        .application_name("Encore")
        .application_icon(crate::APP_ID)
        .developer_name("BallParkBanter")
        .license_type(gtk::License::Gpl30)
        .website("https://github.com/BallParkBanter/encore")
        .comments("A video player for Linux phones: picks up where you stopped, careful with the battery. Engine: mpv.")
        .build();
    info.apply_to_about(&d);
    d.present(Some(&app.window));
}
