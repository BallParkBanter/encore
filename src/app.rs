//! The window: the start screen and the player over it, the resume store, and the battery
//! watchers (hidden window, screen off, idle inhibit) that the player follows.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};
use nura_player::positions::{Entry, Store};
use nura_player::power::{Awake, Blank, ScreenWatch, Visibility};
use nura_player::tilt::Tilt;
use nura_ui::free::place;
use nura_ui::Free;

use crate::player::Player;
use crate::source::{self, Source};
use crate::start::Start;
use crate::{demo, dev};

pub struct App {
    pub gapp: adw::Application,
    pub window: adw::ApplicationWindow,
    /// The window's content: the start screen, the player over it (turned when needed).
    pub host: Free,
    pub start: Rc<Start>,
    pub player: RefCell<Option<Rc<Player>>>,
    pub store: RefCell<Store>,
    pub vis: RefCell<Option<Rc<Visibility>>>,
    pub screen: RefCell<Option<Rc<ScreenWatch>>>,
    pub awake: Awake,
    pub tilt: Rc<Tilt>,
    /// The toast overlay for short messages ("Can't reach this file").
    pub toasts: adw::ToastOverlay,
    pub hidden: Cell<bool>,
}

pub fn data_dir() -> std::path::PathBuf {
    glib::user_data_dir().join("encore")
}

pub fn thumbs_dir() -> std::path::PathBuf {
    glib::user_cache_dir().join("encore").join("thumbs")
}

impl App {
    pub fn new(gapp: &adw::Application) -> Rc<App> {
        let window = adw::ApplicationWindow::builder().application(gapp).title("Encore").build();
        window.add_css_class("encore");
        let (w, h) = demo::size().unwrap_or((360, 746));
        window.set_default_size(w, h);
        let host = Free::new();
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&host));
        window.set_content(Some(&toasts));
        let store = Store::load(&data_dir().join("positions.json"));
        let app = Rc::new(App {
            gapp: gapp.clone(),
            awake: Awake::new(gapp, &window),
            window,
            host,
            start: Start::new(),
            player: RefCell::default(),
            store: RefCell::new(store),
            vis: RefCell::default(),
            screen: RefCell::default(),
            tilt: Tilt::with_bus(dev::demo_var("ENCORE_DEMO_SENSOR_BUS")),
            toasts,
            hidden: Cell::new(false),
        });
        app.host.add(&app.start.root);
        {
            let w = Rc::downgrade(&app);
            app.host.on_layout(move |_, w0, h0| {
                let Some(a) = w.upgrade() else { return };
                place(&a.start.root, 0.0, 0.0, w0 as f64, h0 as f64);
                let p = a.player.borrow().clone();
                if let Some(p) = p {
                    p.place_in_host(w0 as f64, h0 as f64);
                }
            });
        }
        Start::wire(&app);
        // No turning under a finger (encore #17).
        app.tilt.watch_touches(&app.window);
        app.watch_power();
        app.keys();
        app
    }

    // ------------------------------------------------------------ battery (#2, #3, #4)

    fn watch_power(self: &Rc<Self>) {
        let w = Rc::downgrade(self);
        let vis = Visibility::watch(&self.window, move |hidden| {
            if let Some(a) = w.upgrade() {
                a.hidden.set(hidden);
                let p = a.player.borrow().clone();
                if let Some(p) = p {
                    p.set_hidden(hidden);
                }
            }
        });
        self.vis.replace(Some(vis));
        let w = Rc::downgrade(self);
        let screen = ScreenWatch::start(
            dev::demo_var("ENCORE_DEMO_SESSION_BUS"),
            dev::demo_var("ENCORE_DEMO_SYSTEM_BUS"),
            move |b: Blank, off| {
                let Some(a) = w.upgrade() else { return };
                let p = a.player.borrow().clone();
                if let Some(p) = p {
                    p.screen_off(off, b);
                }
            },
        );
        self.screen.replace(Some(screen));
    }

    /// Whether the screen-off pause can work here, in words (Info).
    pub fn screen_off_text(&self) -> String {
        let Some(s) = self.screen.borrow().clone() else { return "Not known".into() };
        let live: Vec<_> = s.sources().into_iter().filter(|x| x.live).collect();
        if live.iter().any(|x| x.name == "org.gnome.ScreenSaver") {
            "Pauses".into()
        } else if !live.is_empty() {
            "Before sleep only".into()
        } else {
            "Not known here".into()
        }
    }

    // ------------------------------------------------------------ keys (desktop, keyboards)

    fn keys(self: &Rc<Self>) {
        let k = gtk::EventControllerKey::new();
        let w = Rc::downgrade(self);
        k.connect_key_pressed(move |_, key, _, _| {
            let Some(a) = w.upgrade() else { return glib::Propagation::Proceed };
            let p = a.player.borrow().clone();
            let Some(p) = p else { return glib::Propagation::Proceed };
            use gtk::gdk::Key;
            match key {
                Key::space | Key::k => p.toggle(),
                Key::Left | Key::j => p.skip(-10.0),
                Key::Right | Key::l => p.skip(10.0),
                Key::f => p.fullscreen_button(),
                Key::m => p.toggle_mute(),
                Key::Escape => p.back(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.window.add_controller(k);
    }

    // ------------------------------------------------------------ opening

    /// Open what Files (or the command line) handed over.
    pub fn open_files(self: &Rc<Self>, files: &[gio::File]) {
        let Some(f) = files.first().cloned() else { return };
        let w = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let src = source::from_file(&f).await;
            let Some(a) = w.upgrade() else { return };
            match src {
                Some(s) => a.play(s),
                None => a.toast("Can't open this file"),
            }
        });
    }

    pub fn open_path(self: &Rc<Self>, path: String) {
        let w = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let src = source::from_path(&path).await;
            let Some(a) = w.upgrade() else { return };
            match src {
                Some(s) => a.play(s),
                None => a.toast("Can't open this file"),
            }
        });
    }

    pub fn open_url(self: &Rc<Self>, url: &str) {
        self.play(source::from_url(url));
    }

    /// A recent entry: its real path, then the path it was opened from.
    pub fn open_entry(self: &Rc<Self>, e: &Entry) {
        if source::is_url(&e.path) {
            self.open_url(&e.path);
            return;
        }
        let cand = [Some(e.path.clone()), e.open_path.clone()];
        let found = cand.into_iter().flatten().find(|p| std::path::Path::new(p).is_file());
        match found {
            Some(p) => self.open_path(p),
            None => self.toast("Can't reach this file now. Open it again from Files."),
        }
    }

    pub fn toast(&self, msg: &str) {
        self.toasts.add_toast(adw::Toast::new(msg));
    }

    /// Start playing `src` (any player already open closes first).
    pub fn play(self: &Rc<Self>, src: Source) {
        if let Some(old) = self.player.borrow_mut().take() {
            old.close_now();
        }
        // A file that moved or was renamed keeps its place (same size, modified time, name).
        let resume = {
            let st = self.store.borrow();
            st.get(&src.key).or_else(|| st.find_moved(&src.name, src.size, src.mtime)).and_then(|e| e.resume_at())
        };
        let p = Player::new(self, src, resume);
        self.host.add(&p.root);
        self.player.replace(Some(p.clone()));
        self.start.root.set_visible(false);
        self.host.queue_allocate();
        p.start();
        if self.hidden.get() {
            p.set_hidden(true);
        }
    }

    /// The player closed: back to the start screen, list refreshed.
    pub fn player_closed(self: &Rc<Self>) {
        if let Some(p) = self.player.borrow_mut().take() {
            p.root.unparent();
        }
        self.awake.set(false, "");
        self.tilt.release_now();
        self.start.root.set_visible(true);
        self.start.refresh(self);
        self.host.queue_allocate();
    }

    pub fn save_entry(&self, e: Entry) {
        let mut st = self.store.borrow_mut();
        st.put(e);
        if let Err(err) = st.save() {
            tracing::warn!("positions: save failed: {err}");
        }
    }
}
