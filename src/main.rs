//! Encore: a phone-native video player for the Nura phone (encore #1). Rust, GTK4 and
//! libadwaita, with libmpv as the engine (the shared `nura-player` crate in nura-design).

mod app;
mod demo;
mod dev;
mod icon;
mod player;
mod sheet;
mod source;
mod start;
mod swipe;
mod ui;

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, gio, glib};

pub const APP_ID: &str = "io.github.ballparkbanter.Encore";

fn main() -> glib::ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ENCORE_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,encore=info,nura_player=info")),
        )
        .with_writer(std::io::stderr)
        .init();
    if let Some(p) = dev::dev_var("ENCORE_DEV_LIBMPV") {
        nura_player::engine::set_library_path(&p);
    }
    gio::resources_register_include!("encore.gresource").expect("resources");
    let gapp = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN | gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let app: Rc<RefCell<Option<Rc<app::App>>>> = Rc::default();
    gapp.connect_startup(|_| {
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
        let css = gtk::CssProvider::new();
        css.load_from_resource("/io/github/ballparkbanter/Encore/style.css");
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().expect("display"),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        gtk::IconTheme::for_display(&gdk::Display::default().expect("display"))
            .add_resource_path("/io/github/ballparkbanter/Encore/icons");
        gtk::Window::set_default_icon_name(APP_ID);
        nura_player::engine::warm();
    });
    let get = {
        let app = app.clone();
        move |g: &adw::Application| -> Rc<app::App> {
            if let Some(a) = app.borrow().clone() {
                return a;
            }
            let a = app::App::new(g);
            // NURA_FRAME_LOG: frame timing (off unless set; encore #16 checks).
            nura_ui::perf::install(&a.window);
            app.replace(Some(a.clone()));
            a
        }
    };
    {
        let get = get.clone();
        gapp.connect_activate(move |g| {
            let a = get(g);
            a.window.present();
            a.start.refresh(&a);
            demo::start(&a);
        });
    }
    gapp.connect_open(move |g, files, _hint| {
        let a = get(g);
        a.window.present();
        a.start.refresh(&a);
        a.open_files(files);
        demo::start(&a);
    });
    let code = gapp.run();
    demo::exit_code(code)
}
