//! Small widget helpers.

use gtk::prelude::*;

use crate::icon::Icon;

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    for c in classes {
        l.add_css_class(c);
    }
    l
}

pub fn hbox(spacing: i32, classes: &[&str]) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, spacing);
    for c in classes {
        b.add_css_class(c);
    }
    b
}

pub fn vbox(spacing: i32, classes: &[&str]) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, spacing);
    for c in classes {
        b.add_css_class(c);
    }
    b
}

/// A round button of `px` with an icon of `ic` px.
pub fn circ(icon: &str, px: i32, ic: i32, stroke: f32, classes: &[&str], tip: &str) -> (gtk::Button, Icon) {
    let b = gtk::Button::new();
    for c in classes {
        b.add_css_class(c);
    }
    b.set_size_request(px, px);
    let i = Icon::new(icon, ic, stroke);
    b.set_child(Some(&i));
    b.set_tooltip_text(Some(tip));
    b.update_property(&[gtk::accessible::Property::Label(tip)]);
    (b, i)
}

/// A button with an icon and a text (the start screen's Open file / Open address).
pub fn icon_text_button(icon: &str, ic: i32, stroke: f32, text: &str, classes: &[&str]) -> gtk::Button {
    let b = gtk::Button::new();
    for c in classes {
        b.add_css_class(c);
    }
    let row = hbox(8, &[]);
    row.set_halign(gtk::Align::Center);
    row.append(&Icon::new(icon, ic, stroke));
    row.append(&label(text, &[]));
    b.set_child(Some(&row));
    b
}

/// Day text for the recent list: "today", "yesterday", "Dec 3".
pub fn day_text(unix: i64) -> String {
    let Ok(t) = gtk::glib::DateTime::from_unix_local(unix) else { return String::new() };
    let Ok(now) = gtk::glib::DateTime::now_local() else { return String::new() };
    let days = |d: &gtk::glib::DateTime| d.year() as i64 * 400 + d.day_of_year() as i64;
    match days(&now) - days(&t) {
        0 => "today".into(),
        1 => "yesterday".into(),
        _ => t.format("%b %-d").map(|s| s.to_string()).unwrap_or_default(),
    }
}
