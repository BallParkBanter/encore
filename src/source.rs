//! What was opened: a file (from Files, the file chooser, a recent entry) or an address, and
//! the key its resume point is kept under.
//!
//! Files that Files hands over through the document portal arrive as
//! `/run/user/<uid>/doc/<id>/<name>` (or `/run/flatpak/doc/...` inside the sandbox). The real
//! path comes from the portal's `GetHostPaths`, so the same file gets the same key however it
//! was opened (Encore architecture, "Remembering where you stopped").

use gtk::prelude::*;
use gtk::{gio, glib};

use nura_player::positions;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    /// What mpv opens: a path inside the sandbox, or an address.
    pub open: String,
    /// The real path on the phone (or the address), for the key, the list and reopening.
    pub host: String,
    pub name: String,
    /// Where it lives, in words: "Videos", "Downloads", "Nextcloud", "Web", or the folder name.
    pub place: String,
    pub size: u64,
    pub mtime: i64,
    pub key: String,
    /// Streamed (an address, or a network share through gvfs).
    pub remote: bool,
}

impl Source {
    pub fn is_url(&self) -> bool {
        is_url(&self.open)
    }

    /// The file to hand to "Open With..." (a sandbox path the portal can share).
    pub fn file(&self) -> gio::File {
        if self.is_url() {
            gio::File::for_uri(&self.open)
        } else {
            gio::File::for_path(&self.open)
        }
    }

    /// The folder it is in, in words for the top bar ("Videos", "Downloads").
    pub fn sub_line(&self, extra: &[String]) -> String {
        let mut parts = vec![self.place.clone()];
        parts.extend(extra.iter().filter(|s| !s.is_empty()).cloned());
        if self.size > 0 {
            parts.push(size_text(self.size));
        }
        parts.join(" \u{b7} ")
    }
}

pub fn is_url(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    ["http://", "https://", "rtsp://", "rtmp://", "ftp://", "sftp://", "smb://", "dav://", "davs://"]
        .iter()
        .any(|p| l.starts_with(p))
}

/// "1.1 GB", "38 MB", "610 KB".
pub fn size_text(b: u64) -> String {
    let f = b as f64;
    if f >= 1e9 {
        format!("{:.1} GB", f / 1e9)
    } else if f >= 1e6 {
        format!("{:.0} MB", f / 1e6)
    } else {
        format!("{:.0} KB", (f / 1e3).max(1.0))
    }
}

/// "Videos", "Downloads", "Nextcloud", or the folder's own name.
pub fn place_of(host: &str) -> String {
    if is_url(host) {
        let l = host.to_ascii_lowercase();
        return if l.contains("nextcloud") || l.contains("/remote.php/") { "Nextcloud".into() } else { "Web".into() };
    }
    let l = host.to_ascii_lowercase();
    if l.contains("/gvfs/") {
        return if l.contains("nextcloud") || l.contains("dav") { "Nextcloud".into() } else { "Network".into() };
    }
    let special = |d: glib::UserDirectory, word: &str| {
        glib::user_special_dir(d).map(|p| host.starts_with(&format!("{}/", p.display()))).unwrap_or(false)
            || host.contains(&format!("/{word}/"))
    };
    if special(glib::UserDirectory::Videos, "Videos") {
        return "Videos".into();
    }
    if special(glib::UserDirectory::Downloads, "Downloads") {
        return "Downloads".into();
    }
    std::path::Path::new(host)
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Files".into())
}

/// The document portal id in a `/run/.../doc/<id>/<name>` path.
pub fn doc_id(path: &str) -> Option<&str> {
    let i = path.find("/doc/")?;
    let rest = &path[i + 5..];
    let id = rest.split('/').next()?;
    (!id.is_empty() && (path.starts_with("/run/user/") || path.starts_with("/run/flatpak/"))).then_some(id)
}

/// The real path of a document portal file, from the portal (`GetHostPaths`, portal v5).
async fn host_path(id: &str) -> Option<String> {
    let bus = gio::bus_get_future(gio::BusType::Session).await.ok()?;
    let r = bus
        .call_future(
            Some("org.freedesktop.portal.Documents"),
            "/org/freedesktop/portal/documents",
            "org.freedesktop.portal.Documents",
            "GetHostPaths",
            Some(&(vec![id],).to_variant()),
            Some(glib::VariantTy::new("(a{say})").expect("type")),
            gio::DBusCallFlags::NONE,
            3000,
        )
        .await;
    let v = match r {
        Ok(v) => v,
        Err(e) => {
            tracing::debug!("open: GetHostPaths: {e}");
            return None;
        }
    };
    let map = v.child_value(0);
    if map.n_children() == 0 {
        return None;
    }
    let bytes: Vec<u8> = map.child_value(0).child_value(1).get::<Vec<u8>>()?;
    let bytes = bytes.strip_suffix(&[0]).unwrap_or(&bytes).to_vec();
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// What a local path is (size, modified time, real path, key).
pub async fn from_path(path: &str) -> Option<Source> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    let host = match doc_id(path) {
        Some(id) => host_path(id).await.unwrap_or_else(|| path.to_string()),
        None => path.to_string(),
    };
    let name = std::path::Path::new(&host)
        .file_name()
        .or_else(|| std::path::Path::new(path).file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Video".into());
    Some(Source {
        open: path.to_string(),
        key: positions::key_for_file(&host, size, mtime),
        place: place_of(&host),
        remote: host.contains("/gvfs/"),
        host,
        name,
        size,
        mtime,
    })
}

/// An address (Open address, or a URI Files handed over that has no local path).
pub fn from_url(url: &str) -> Source {
    let trimmed = url.trim();
    let name = trimmed
        .split(['?', '#'])
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty() && !s.contains(':'))
        .map(|s| glib::Uri::unescape_string(s, None::<&str>).map(|g| g.to_string()).unwrap_or_else(|| s.to_string()))
        .unwrap_or_else(|| trimmed.to_string());
    Source {
        open: trimmed.to_string(),
        host: trimmed.to_string(),
        name,
        place: place_of(trimmed),
        size: 0,
        mtime: 0,
        // No HEAD request here (mpv does the fetching): the key is the address without its query.
        key: positions::key_for_url(trimmed, None, None),
        remote: true,
    }
}

/// A `gio::File` from Files or the file chooser.
pub async fn from_file(f: &gio::File) -> Option<Source> {
    match f.path() {
        Some(p) => from_path(&p.to_string_lossy()).await,
        None => Some(from_url(&f.uri())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_ids() {
        assert_eq!(doc_id("/run/user/1000/doc/3f2a1b/Lake.mp4"), Some("3f2a1b"));
        assert_eq!(doc_id("/run/flatpak/doc/ab12/x.mkv"), Some("ab12"));
        assert_eq!(doc_id("/home/bo/doc/x.mp4"), None);
    }

    #[test]
    fn places_and_names() {
        assert_eq!(place_of("/home/bo/Videos/a.mp4"), "Videos");
        assert_eq!(place_of("/home/bo/Downloads/a.mp4"), "Downloads");
        assert_eq!(place_of("/run/user/1000/gvfs/dav:host=cloud,ssl=true/a.mp4"), "Nextcloud");
        assert_eq!(place_of("/home/bo/Trips/a.mp4"), "Trips");
        assert_eq!(place_of("https://example.org/v/clip.mp4"), "Web");
        let s = from_url("https://example.org/v/Lake%20at%20dusk.mp4?token=1");
        assert_eq!(s.name, "Lake at dusk.mp4");
        assert!(s.remote && s.is_url());
        assert_eq!(size_text(1_100_000_000), "1.1 GB");
        assert_eq!(size_text(38_000_000), "38 MB");
    }
}
