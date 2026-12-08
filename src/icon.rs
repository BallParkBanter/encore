//! Line icons from the mockup (mockups/2026-12-06-first-version/src/index.html `<defs>`, 24x24),
//! drawn with GSK paths in the widget's CSS colour (as Backroom's `ui/icon.rs`), so they stay
//! sharp at every size and follow the colour of the button they sit in.

use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

/// (name, stroked path, filled path)
const ICONS: &[(&str, &str, &str)] = &[
    ("back", "M15 5l-7 7 7 7", ""),
    ("spk", "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11", ""),
    ("mute", "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9.5l5 5M21 9.5l-5 5", ""),
    ("fs", "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5", ""),
    ("fsx", "M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5", ""),
    ("rew", "M12 3.8a8.2 8.2 0 1 1-8.2 8.2M12 3.8l2.6-2.3M12 3.8l2.6 2.3", ""),
    ("fwd", "M12 3.8a8.2 8.2 0 1 0 8.2 8.2M12 3.8l-2.6-2.3M12 3.8l-2.6 2.3", ""),
    ("info", "M12 11v5.5M12 7.8v.1M3.4 12a8.6 8.6 0 1 0 17.2 0 8.6 8.6 0 1 0-17.2 0", ""),
    (
        "open",
        "M13.5 4.5h6v6M19.5 4.5l-8 8M17.5 13.5v4.2a1.8 1.8 0 0 1-1.8 1.8H6.3a1.8 1.8 0 0 1-1.8-1.8V8.3a1.8 1.8 0 0 1 1.8-1.8h4.2",
        "",
    ),
    ("cc", "M3.5 6.5h17v11h-17zM10 10.5a2 2 0 1 0 0 3M16 10.5a2 2 0 1 0 0 3", ""),
    ("note", "M9 18V5.5l10-2V16M9 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z", ""),
    ("loop", "M4 12V9.5A3.5 3.5 0 0 1 7.5 6H19M16 3l3 3-3 3M20 12v2.5a3.5 3.5 0 0 1-3.5 3.5H5M8 21l-3-3 3-3", ""),
    ("file", "M6 3.5h8l4 4v13H6zM14 3.5v4h4", ""),
    (
        "link",
        "M10 14a4 4 0 0 0 5.7 0l3.3-3.3a4 4 0 0 0-5.7-5.7l-1.2 1.2M14 10a4 4 0 0 0-5.7 0L5 13.3A4 4 0 0 0 10.7 19l1.2-1.2",
        "",
    ),
    ("warn", "M12 4 2.8 19.5h18.4zM12 10v4.5M12 17.2v.1", ""),
    ("dots", "M5 12h.01M12 12h.01M19 12h.01", ""),
    ("play", "", "M7 4.5v15l12-7.5z"),
    (
        "pause",
        "",
        "M7.2 4.5h1.6a1.2 1.2 0 0 1 1.2 1.2v12.6a1.2 1.2 0 0 1-1.2 1.2H7.2A1.2 1.2 0 0 1 6 18.3V5.7a1.2 1.2 0 0 1 1.2-1.2zM15.2 4.5h1.6a1.2 1.2 0 0 1 1.2 1.2v12.6a1.2 1.2 0 0 1-1.2 1.2h-1.6a1.2 1.2 0 0 1-1.2-1.2V5.7a1.2 1.2 0 0 1 1.2-1.2z",
    ),
    ("speed", "M5 17a8 8 0 1 1 14 0M12 13l3.5-4", ""),
    ("trash", "M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13M10 11v5.5M14 11v5.5", ""),
];

pub fn exists(name: &str) -> bool {
    ICONS.iter().any(|i| i.0 == name)
}

type Paths = (Option<gsk::Path>, Option<gsk::Path>);

thread_local! {
    static PATHS: RefCell<std::collections::HashMap<&'static str, Paths>> = RefCell::default();
}

fn paths(name: &str) -> Option<(Option<gsk::Path>, Option<gsk::Path>)> {
    let (key, s, f) = ICONS.iter().find(|i| i.0 == name)?;
    PATHS.with(|m| {
        if let Some(p) = m.borrow().get(key) {
            return Some(p.clone());
        }
        let parse = |d: &str| (!d.is_empty()).then(|| gsk::Path::parse(d).ok()).flatten();
        let p = (parse(s), parse(f));
        m.borrow_mut().insert(key, p.clone());
        Some(p)
    })
}

mod imp {
    use super::*;

    pub struct Icon {
        pub name: RefCell<String>,
        pub size: Cell<i32>,
        pub stroke: Cell<f32>,
    }

    impl Default for Icon {
        fn default() -> Self {
            Self { name: RefCell::default(), size: Cell::new(20), stroke: Cell::new(2.0) }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Icon {
        const NAME: &'static str = "EncoreIcon";
        type Type = super::Icon;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("nicon");
            klass.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    impl ObjectImpl for Icon {}

    impl WidgetImpl for Icon {
        fn measure(&self, _o: gtk::Orientation, _for: i32) -> (i32, i32, i32, i32) {
            let s = self.size.get();
            (s, s, -1, -1)
        }

        fn snapshot(&self, s: &gtk::Snapshot) {
            let obj = self.obj();
            let Some((stroke, fill)) = paths(&self.name.borrow()) else { return };
            let (w, h) = (obj.width() as f32, obj.height() as f32);
            let px = self.size.get() as f32;
            let k = px / 24.0;
            let color = obj.color();
            s.save();
            s.translate(&graphene::Point::new((w - px) / 2.0, (h - px) / 2.0));
            s.scale(k, k);
            if let Some(p) = &fill {
                s.append_fill(p, gsk::FillRule::Winding, &color);
            }
            if let Some(p) = &stroke {
                let st = gsk::Stroke::new(self.stroke.get());
                st.set_line_cap(gsk::LineCap::Round);
                st.set_line_join(gsk::LineJoin::Round);
                s.append_stroke(p, &st, &color);
            }
            s.restore();
        }
    }
}

glib::wrapper! {
    pub struct Icon(ObjectSubclass<imp::Icon>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Icon {
    /// `size` px, stroke width in the icon's own 24 px units (the mockup's `stroke-width`).
    pub fn new(name: &str, size: i32, stroke: f32) -> Icon {
        let i: Icon = glib::Object::new();
        i.imp().size.set(size);
        i.imp().stroke.set(stroke);
        i.set_name(name);
        i.set_can_target(false);
        i
    }

    pub fn set_name(&self, name: &str) {
        debug_assert!(exists(name), "unknown icon {name}");
        if *self.imp().name.borrow() != name {
            *self.imp().name.borrow_mut() = name.to_string();
            self.queue_draw();
        }
    }

    pub fn name(&self) -> String {
        self.imp().name.borrow().clone()
    }
}
