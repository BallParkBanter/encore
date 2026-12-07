# Encore

A phone-native video player for the Nura phone (Linux, Phosh): plays nearly any video file, picks
up where you stopped, turns sideways for full screen (also with the rotation lock on), and is
careful with the battery. Rust, GTK4, libadwaita; libmpv through the shared `nura-player` crate in
`../nura-design`. Part of the Nura app suite. GPL-3.0-or-later.

- Build and run in the GNOME 51 runtime with libmpv: `scripts/dev.sh build`, `scripts/dev.sh run -- FILE`
- Phone bundle: `scripts/build-bundle.sh` (aarch64) -> `dist/encore-<version>-<hash>-aarch64.flatpak`
- Test clips (made up, ffmpeg patterns): `scripts/make-test-clips.sh`; weak connection: `scripts/slow-server.py`
- Checks: `docs/mockup-specs/encore-0.1.0.md`, `scripts/measure-looks.py`, `scripts/side-by-side.py`
- Design: `docs/architecture.md`, mockups in `mockups/`
