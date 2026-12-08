//! Demo and check switches (work in every build; see dev.rs):
//!
//! * `ENCORE_DEMO_SIZE=360x746`: the window size (the phone's app area).
//! * `ENCORE_DEMO_SHOT=/x.png` (+ `ENCORE_DEMO_SHOT_DELAY=ms`, `ENCORE_DEMO_SHOT_SCALE=2`): save
//!   the window as PNG, then quit. A failed or missing shot exits non-zero.
//! * `ENCORE_DEMO_STEPS="1500 pause; 500 shot /tmp/a.png; 300 quit"`: run steps, each after its
//!   delay in ms, calling the same functions the buttons call. Every step prints a `state` line.
//! * `ENCORE_DEMO_STATS=1`: one `video stats:` line a second (Backroom's format plus Encore's
//!   battery fields), for the speed and battery checks.
//! * `ENCORE_DEMO_SENSOR_BUS`, `ENCORE_DEMO_SESSION_BUS`, `ENCORE_DEMO_SYSTEM_BUS`: read the
//!   accelerometer and the screen-off signals on other D-Bus addresses (fake signals).
//! * `ENCORE_DEMO_PLAY_ANY=1`: skip the play rule (speed checks of heavy clips).
//! * `ENCORE_DEMO_MPV_OPTS="k=v,k=v"`: extra mpv options (tests).
//! * `NURA_FRAME_LOG=1`: frame timing once a second, and one `perf swipe ...` line per Recent
//!   swipe, spring back and Undo (encore #16).

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use gtk::prelude::*;
use gtk::{gdk, glib, graphene};

use crate::app::App;
use crate::dev::demo_var;

static SHOT_FAILED: AtomicBool = AtomicBool::new(false);
static PENDING: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);

pub fn size() -> Option<(i32, i32)> {
    let s = demo_var("ENCORE_DEMO_SIZE")?;
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

pub fn stats_on() -> bool {
    demo_var("ENCORE_DEMO_STATS").as_deref() == Some("1")
}

/// Screenshots and scripted checks keep the window size (the layout still changes).
pub fn keep_window_size() -> bool {
    demo_var("ENCORE_DEMO_SHOT").is_some()
        || demo_var("ENCORE_DEMO_STEPS").is_some()
        || demo_var("ENCORE_DEMO_KEEP_SIZE").is_some()
}

/// A screenshot is coming: animations jump to their end.
pub fn shot_pending() -> bool {
    demo_var("ENCORE_DEMO_SHOT").is_some() || demo_var("ENCORE_DEMO_STEPS").is_some()
}

pub fn start(app: &Rc<App>) {
    if STARTED.swap(true, Relaxed) {
        return;
    }
    if let Some(steps) = demo_var("ENCORE_DEMO_STEPS") {
        run_steps(app, parse_steps(&steps), 0);
        return;
    }
    if let Some(path) = demo_var("ENCORE_DEMO_SHOT") {
        let delay = demo_var("ENCORE_DEMO_SHOT_DELAY").and_then(|d| d.parse().ok()).unwrap_or(2500);
        PENDING.store(true, Relaxed);
        let a = app.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(delay), move || {
            shot(&a, &path);
            PENDING.store(false, Relaxed);
            a.gapp.quit();
        });
    }
}

fn parse_steps(s: &str) -> Vec<(u64, String)> {
    s.split(';')
        .filter_map(|x| {
            let x = x.trim();
            if x.is_empty() {
                return None;
            }
            let (ms, rest) = x.split_once(' ').unwrap_or((x, ""));
            Some((ms.parse().unwrap_or(0), rest.trim().to_string()))
        })
        .collect()
}

fn run_steps(app: &Rc<App>, steps: Vec<(u64, String)>, i: usize) {
    let Some((ms, step)) = steps.get(i).cloned() else { return };
    PENDING.store(true, Relaxed);
    let a = app.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(ms), move || {
        let quit = do_step(&a, &step);
        println!("step {i} {step}: {}", state(&a));
        if quit {
            PENDING.store(false, Relaxed);
            a.gapp.quit();
        } else {
            run_steps(&a, steps, i + 1);
        }
    });
}

/// One step. Returns true to quit.
fn do_step(app: &Rc<App>, step: &str) -> bool {
    let (verb, arg) = step.split_once(' ').unwrap_or((step, ""));
    let p = app.player.borrow().clone();
    match (verb, p) {
        ("quit", _) => return true,
        ("shot", _) => shot(app, arg),
        ("open", _) => app.open_path(arg.to_string()),
        ("openurl", _) => app.open_url(arg),
        ("recent", _) => {
            let e = app.store.borrow().recent(arg.parse::<usize>().unwrap_or(0) + 1).last().cloned();
            if let Some(e) = e {
                app.open_entry(&e);
            }
        }
        // Recent row swipes (encore #16): `rdrag <row> <px>` (finger still down, px < 0 left),
        // `rrelease <row>`, `rswipe <row> <px> <ms>`, `undo`, `rows` (one line per row).
        ("rdrag", _) => {
            let mut it = arg.split_whitespace();
            let i = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let px = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
            app.start.swipe.demo_drag(i, px);
        }
        ("rrelease", _) => app.start.swipe.demo_release(arg.parse().unwrap_or(0)),
        // `rswipe <row> <px> <ms>`: a scripted finger to px in ms, then let go.
        ("rswipe", _) => {
            let v: Vec<f64> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if let [i, px, ms] = v[..] {
                app.start.swipe.demo_swipe(i as usize, px, ms);
            }
        }
        ("undo", _) => app.start.swipe.undo(),
        ("rows", _) => {
            for l in app.start.swipe.describe() {
                println!("{l}");
            }
            println!("bar up {} pending {}", app.start.swipe.bar.is_up(), app.start.swipe.pending());
        }
        ("hide", _) => force_hidden(app, Some(true)),
        ("show", _) => force_hidden(app, Some(false)),
        ("realvis", _) => force_hidden(app, None),
        ("blank", _) => fake_blank(app, true),
        ("unblank", _) => fake_blank(app, false),
        ("toggle", Some(p)) => p.toggle(),
        ("pause", Some(p)) => {
            if p.playing() {
                p.toggle()
            }
        }
        ("play", Some(p)) => {
            if !p.playing() {
                p.toggle()
            }
        }
        ("skip", Some(p)) => p.skip(arg.parse().unwrap_or(10.0)),
        ("mute", Some(p)) => p.toggle_mute(),
        ("fs", Some(p)) => p.fullscreen_button(),
        ("exitfs", Some(p)) => p.leave_fullscreen(),
        ("tilt", Some(p)) => {
            if let Some(o) = nura_player::Orient::parse(arg) {
                p.tilted(o)
            }
        }
        // A finger on the screen, as the window's touch watcher reports it (encore #17).
        ("finger", _) => app.tilt.finger(match arg {
            "down" => nura_player::Finger::Down,
            "up" => nura_player::Finger::Up,
            _ => nura_player::Finger::Move,
        }),
        ("sheet", Some(p)) => p.open_sheet(),
        ("page", Some(p)) => p.sheet.show_page(arg),
        ("sheetclose", Some(p)) => p.sheet.close(),
        ("speed", Some(p)) => {
            p.set_speed(arg.parse().unwrap_or(1.0));
            p.sheet.refresh();
        }
        ("loop", Some(p)) => {
            p.set_loop(!p.looping.get());
            p.sheet.refresh();
        }
        ("aid", Some(p)) => {
            if let Some(e) = p.engine.borrow().as_ref() {
                e.set_string("aid", arg);
            }
            p.sheet.refresh();
        }
        ("sid", Some(p)) => {
            if let Some(e) = p.engine.borrow().as_ref() {
                e.set_string("sid", arg);
            }
            p.sheet.refresh();
        }
        ("scrub", Some(p)) => p.demo_scrub(arg.parse().ok()),
        ("scrubend", Some(p)) => p.demo_scrub(None),
        ("controls", Some(p)) => p.show_controls(arg != "off"),
        ("poke", Some(p)) => p.poke(),
        ("back", Some(p)) => p.back(),
        ("startover", Some(p)) => p.start_over(),
        ("geom", Some(p)) => {
            for (n, (x, y, w, h)) in p.geometry() {
                println!("geom {n} {x:.1} {y:.1} {w:.1} {h:.1}");
            }
        }
        ("tracks", Some(p)) => {
            if let Some(e) = p.engine.borrow().as_ref() {
                for t in e.tracks() {
                    println!(
                        "track {} {} codec {} lang {:?} title {:?} external {} selected {} decodable {}",
                        t.id, t.kind, t.codec, t.lang, t.title, t.external, t.selected, t.decodable
                    );
                }
            }
        }
        ("prop", Some(p)) => {
            if let Some(e) = p.engine.borrow().as_ref() {
                println!("prop {arg} = {:?}", e.get_string(arg));
            }
        }
        ("info", Some(p)) => {
            p.sheet.show_page("info");
        }
        _ => {}
    }
    false
}

fn force_hidden(app: &Rc<App>, h: Option<bool>) {
    if let Some(v) = app.vis.borrow().as_ref() {
        v.force(h);
    }
}

fn fake_blank(app: &Rc<App>, off: bool) {
    if let Some(s) = app.screen.borrow().as_ref() {
        s.fake(off);
    }
}

/// One line for the checks: the player's state now.
pub fn state(app: &Rc<App>) -> String {
    let p = app.player.borrow().clone();
    let Some(p) = p else {
        return format!("start-screen recent {} awake {}", app.store.borrow().len(), app.awake.held());
    };
    let e = p.engine.borrow().clone();
    let (drawn, skipped) = e.as_ref().map(|e| e.frame_counts()).unwrap_or((0, 0));
    format!(
        "mode {} playing {} pos {:.1} dur {:.1} muted {} speed {} loop {} full {} turn {} tilt {} hidden {} drawing {} vid {} drawn {} skipped {} awake {} inhibits {:?} chip {} sheet {}:{} aid {:?} sid {:?} sub-scale {:?} pause {:?}",
        p.mode_name(),
        p.playing(),
        p.pos(),
        p.dur(),
        p.muted(),
        p.speed.get(),
        p.looping.get(),
        p.fullscreen(),
        p.rotation(),
        p.tilt_held(),
        p.hidden(),
        e.as_ref().is_some_and(|e| e.drawing()),
        e.as_ref().is_some_and(|e| e.video_decoding()),
        drawn,
        skipped,
        app.awake.held(),
        app.awake.calls(),
        p.chip_visible(),
        p.sheet.is_open(),
        p.sheet.page(),
        e.as_ref().and_then(|e| e.get_string("aid")),
        e.as_ref().and_then(|e| e.get_string("sid")),
        e.as_ref().and_then(|e| e.get_double("sub-scale")),
        e.as_ref().and_then(|e| e.get_flag("pause")),
    )
}

/// Save the window as PNG (`ENCORE_DEMO_SHOT_SCALE`, default 1).
pub fn shot(app: &Rc<App>, path: &str) {
    let w: gtk::Window = app.window.clone().upcast();
    let scale: f32 = demo_var("ENCORE_DEMO_SHOT_SCALE").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let r = (|| -> Result<(), String> {
        let (wd, ht) = (w.width() as f32, w.height() as f32);
        let p = gtk::WidgetPaintable::new(Some(&w));
        let snap = gtk::Snapshot::new();
        snap.scale(scale, scale);
        p.snapshot(snap.upcast_ref::<gdk::Snapshot>(), wd as f64, ht as f64);
        let node = snap.to_node().ok_or("nothing drawn")?;
        let renderer = w.native().and_then(|n| n.renderer()).ok_or("no renderer")?;
        let tex = renderer.render_texture(&node, Some(&graphene::Rect::new(0.0, 0.0, wd * scale, ht * scale)));
        tex.save_to_png(path).map_err(|e| e.to_string())
    })();
    match r {
        Ok(()) => println!("saved {path}"),
        Err(e) => {
            eprintln!("screenshot failed: {e}");
            SHOT_FAILED.store(true, Relaxed);
        }
    }
}

/// Exit status for `main`: non-zero when a requested screenshot failed or never happened.
pub fn exit_code(code: glib::ExitCode) -> glib::ExitCode {
    if SHOT_FAILED.load(Relaxed) {
        return glib::ExitCode::from(2);
    }
    if PENDING.load(Relaxed) {
        eprintln!("screenshot failed: the app quit before the picture was taken");
        return glib::ExitCode::from(2);
    }
    code
}
