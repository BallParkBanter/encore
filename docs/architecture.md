# Encore architecture (stage 1, encore #1)

*Written 2026-12-06 (stage 1). Built as Encore 0.1.0 on 2026-12-07: see "What 0.1.0 built" at the end.*

Encore is a phone-native video player for the Nura phone (Poco X3 NFC, Adreno 618, Phosh, 360x800).
It is Backroom's mpv player screen as its own app: open any video from Files, Downloads or an
attachment, remember where you stopped, turn sideways for full screen, use as little battery as
possible, and keep playing on a weak connection.

Why mpv: on this phone it was the only engine that played Bo's streamed 10-bit HEVC iPhone video
smoothly (homefront #113: 2 dropped frames at 6 Mbit against VLC's 47 late frames; Clapper and Livi
stall after a second). It converts colors in GPU shaders. Settings that won: `profile=fast`,
`hwdec=no` (the phone has no working video decoder driver, homefront #104).

* * *

## One player for two apps

**Recommendation: a shared crate `nura-player` in the nura-design workspace**
(`~/projects/nura-design/crates/nura-player`), next to `nura-ui`. Both apps already take `nura-ui`
as a path dependency (`nura-ui = { path = "../../../nura-design/crates/nura-ui" }`), so this adds no
new repo, no new build step and no new way of pinning versions. A separate repo would only pay off
if a third app outside the Nura suite wanted the player.

What goes in it (all of it exists in Backroom 0.5.0 today, it moves rather than gets rewritten):

| Module | Comes from (Backroom) | What it does |
|---|---|---|
| `engine` | `crates/cumulus/src/ui/mpv.rs` | libmpv FFI opened with `dlopen("libmpv.so.2")` at run time, render API into a GDK GL texture inside a `gdk::Paintable`, frames timed by `next frame info` on a GLib timer, the mpv 0.42 nanosecond `target_time` fix, `pick_audio` (skips Apple's APAC track) |
| `controls` | `crates/cumulus/src/ui/video.rs` (the overlay parts) | pause and back/ahead 10, the line pill, scrub bubble, spinner, the "can't play" card, auto-hide after 3 s, landscape layout. Takes the app's accent from CSS (`@accent_bg_color`): Backroom keeps its blue line, Encore gets Homefront green |
| `rule` | `crates/cumulus-core/src/media.rs` (`decode_load`, `verdict_for`) | the play rule: pixels a second against what the phone decodes (HEVC 1920x1080x40, H.264 twice that). Pure functions, already unit tested |
| `turn` | backroom #9, branch `fix/rotate-9` (`ui/tilt.rs`, in progress) | turn the picture to full screen from the accelerometer (iio-sensor-proxy), also with the rotation lock on |
| `power` | new | stop drawing when hidden, pause on screen blank, idle inhibit while playing (see Battery below) |
| `positions` | new | resume points, keyed by a string the app gives it (see below) |

What stays in each app: Backroom keeps its photo/video swipe, the zoom-out-of-the-grid flight, the
loopback relay (`cumulus-core/src/relay.rs`, holds the Nextcloud password), the Memories HD copy and
"Open in Celluloid". Encore keeps its start screen, file opening, MIME registration and recent list.

**How Backroom switches later without breaking:**

1. Encore is built on `nura-player` from day one, so the crate's first user is the new app.
2. Wait until backroom #9 (`fix/rotate-9`) is merged, so the move does not collide with that work.
3. Move `mpv.rs` into `nura-player::engine` unchanged; Backroom's `ui/mod.rs` gets
   `pub use nura_player::engine as mpv;`. No behavior change, one Backroom release, gated by its
   `scripts/review-gate.sh` and the four checks (looks, works, nothing broke, not slower). The
   control positions must measure the same as 0.5.0 (`CUMULUS_DEMO_VIDEO_GEOM=1`: pause 72 at
   144,339, pill 12,612 336x52).
4. Move the overlay controls in a second release, same checks. Backroom's `video.rs` shrinks to the
   Backroom-only parts.
5. libmpv itself: both Flatpaks bundle it with the same three modules (libass 0.17.5, libplacebo,
   mpv 0.42 with `-Dlibmpv=true -Dcplayer=false`, GL only). Move `scripts/build-mpv.sh` into
   nura-design (`nura-build`) so both apps build the same library from one recipe.

Versions: each app's build-info line should also carry the nura-design commit it was built with, so
a player bug can be traced to one commit (add to `nura-design/docs/RELEASES.md` when this lands).

* * *

## App id and packaging

- App id: **`io.github.ballparkbanter.Encore`** (same pattern as `io.github.ballparkbanter.Backroom`).
- Flatpak on `org.gnome.Platform` 51, Rust from `org.freedesktop.Sdk.Extension.rust-stable`, FFmpeg
  from the runtime plus `org.freedesktop.Platform.codecs-extra` (H.264 and HEVC; on the phone since
  2026-11-28). libmpv, libass and libplacebo as modules, copied from Backroom's manifest. The three libraries cost 3.6 MB installed in Backroom
  (libmpv 2.3, libplacebo 1.0, libass 0.3).
- finish-args: `--socket=wayland`, `--socket=fallback-x11`, `--socket=pulseaudio`, `--device=dri`,
  `--share=network`, `--share=ipc`, `--filesystem=xdg-videos:ro` and `--filesystem=xdg-download:ro`
  (so the recent list can reopen files and show their pictures), `--filesystem=xdg-run/gvfs:ro`
  (files Files opens from Nextcloud), `--system-talk-name=net.hadess.SensorProxy` (turning, as in
  backroom #9). Anything else arrives through the file chooser / Open With portal.
- License GPL-3.0-or-later, like Backroom and nura-ui. Cine (GPL-3.0) was studied for features only
  (track pick and sync for audio and subtitles, video adjustments); no code copied.

## Default video player (encore #6)

The desktop file lists `MimeType=` for every common video type, so Encore shows in Files' Open With
and in Settings, Default Apps, Video:

`video/mp4; video/x-m4v; video/quicktime; video/x-matroska; video/webm; video/x-msvideo;
video/vnd.avi; video/mpeg; video/mp2t; video/ogg; video/x-ogm+ogg; video/3gpp; video/3gpp2;
video/x-flv; video/x-ms-wmv; video/dv; application/vnd.apple.mpegurl; application/x-mpegurl`

Exec line `encore %U` (URIs, so Files can hand over remote files). A Flatpak cannot make itself the
default (it cannot write the host's `mimeapps.list`): Bo picks Encore once in Settings, or the
homefront convo writes the `[Default Applications]` lines when it installs Encore. Audio types are
left to Coda on purpose.

## Remembering where you stopped

- **Key:** for a local file, the host path plus size plus modified time (`sha256` of the three).
  Files opened through the document portal give a `/run/user/.../doc/` path; the real path comes from
  the portal's `GetHostPaths`, so the same file gets the same key however it was opened. For a web or
  stream address: the address without its query string plus `Content-Length` and `ETag` when the
  server sends them. A changed file (edited, re-exported) gets a new key and starts at 0, on purpose.
- **Moved or renamed file:** if no key matches, look for the same size, modified time and file
  name in the store, and use that entry.
- **Backroom** passes its own key (Nextcloud file id plus ETag), because its relay addresses change
  every time. Same store API, separate file per app.
- **Stored:** locally only, one small JSON file in the app's data folder
  (`~/.var/app/io.github.ballparkbanter.Encore/data/encore/positions.json`), newest 500 entries.
  Saved every 10 s while playing, on pause, when hidden and on close (a crash loses at most 10 s).
  Not mpv's `watch_later` (keyed by path only, and we need the list for the start screen).
- **Rule:** under 10 s in, or in the last 5 % (at most the last 60 s), counts as "not started" or
  "watched to the end" and the next open starts at 0.
- **Auto-resume, not a question** (mockup phone 2): it opens where you stopped and shows
  "Picked up at 12:34 · Start over" for 6 s above the line. A "Resume?" dialog costs a tap every
  single time and blocks the picture; the chip costs a tap only in the rare case you wanted the start.

## Battery first (encore #2, #3, #4)

| Issue | Plan | Sandbox |
|---|---|---|
| #2 Hidden window: stop drawing, keep sound | When the window is not visible (another app in front, overview open, GTK `Window::is_suspended` / unmapped), stop asking mpv for frames: `mpv_render_context_update` is no longer acted on and the GL timer stops. Set mpv `vid=no` after 2 s hidden so it also stops **decoding** video (the expensive part on this phone); on return set `vid=auto` and seek to the current time (one short pause, a few hundred ms). Sound keeps playing. | none |
| #3 Screen blank or power button: pause | Pause on the first of: Phosh's `org.gnome.ScreenSaver.ActiveChanged(true)` (lock), the window turning suspended (`xdg_toplevel` suspended state, if phoc sends it), logind `PrepareForSleep(true)`. Which of these fire on the phone when the power button blanks the screen is **to be checked on the phone** (homefront convo, `busctl --user monitor` while pressing the button). Note: on the phone nothing owns `org.gnome.Mutter.DisplayConfig` (gsd-power logs that), so `PowerSaveMode` is not a signal we can count on. | `--talk-name=org.gnome.ScreenSaver`, `--system-talk-name=org.freedesktop.login1` |
| #4 Keep the phone awake only while playing | `gtk::Application::inhibit(IDLE)` when playback starts or resumes, `uninhibit` on pause, end of file, hidden window, error card and close. In a Flatpak GTK goes through the Inhibit portal by itself. No suspend inhibit: if the phone suspends anyway, playback has already paused (#3). | portal, nothing extra |

Also for battery: draw textures at the size on screen, not the file's size (Backroom already does:
a 4K file on the 1080-wide screen draws 1080 wide); `profile=fast`; no frame drawn while paused;
the controls' auto-hide timer and spinner tick only while shown.

## Streaming on weak connections

mpv settings (all are plain mpv options, set once at start):

| Option | Value | Why |
|---|---|---|
| `cache` | `yes` | also for files on a network share (gvfs), not only http |
| `demuxer-max-bytes` / `demuxer-max-back-bytes` | `64MiB` / `16MiB` | about 50 s ahead of Bo's 10.3 Mbit iPhone video; Backroom uses 48/16 |
| `cache-pause-initial` | `yes` | wait for a little cache before the first frame, so it does not start and stall at once |
| `cache-pause-wait` | 3 s, growing to 10 s after a second stall in one minute | the mockup's "Starts again at 10 s loaded"; mpv's default of 1 s stutters on a link slower than the video |
| `network-timeout` | `20` | as Backroom; the error card ("Lost the connection", Try again, keeps your place) after that |
| `stream-lavf-o` | `reconnect=1,reconnect_streamed=1,reconnect_delay_max=5` | FFmpeg's http reconnects a dropped connection by itself instead of ending the file |
| `hls-bitrate` | `min` on a metered connection, `max` otherwise | for HLS streams (Memories, #12 addresses) |
| `ytdl` | `no` | #13 comes later |

What the screen shows comes from mpv properties, not guesses: `paused-for-cache` (waiting or not),
`cache-buffering-state` (the 0 to 100 % bar), `demuxer-cache-duration` (seconds loaded), `cache-speed`
(connection Mbit/s), `demuxer-cache-state.seekable-ranges` (the loaded parts on the line),
`video-bitrate` (what the video needs), `frame-drop-count` + `decoder-frame-drop-count`,
`hwdec-current` (Info: whether the video chip is used, encore #5).

## What can be measured where

| On the computer (ROG-STRIX, Nura VM copy) | Only on the phone |
|---|---|
| Looks: demo-mode screenshots against the mockup numbers | Real decode speed and dropped frames (ARM CPU, Adreno 618 shaders) |
| Every control works (taps through QMP in the VM) | Battery: `current_now` x `voltage_now` from the battery, sampled every second for 5 min each: playing, playing hidden, paused, screen off |
| Resume points: open, close, reopen, move, edit the file | Heat during 10-bit HEVC software decode |
| Streaming: a local HTTP server limited to 6 and 3 Mbit (as in homefront #113), count stalls, startup time and wait time from mpv properties | Which signal fires on the power button and screen blank (#3) |
| Hidden window stops drawing: count render calls and decoder CPU with the window covered | That Phosh honors the idle inhibit (the screen stays on while playing, dims when paused) |
| Inhibit calls go out and come back (`dbus-monitor` on the portal) | Turning with the rotation lock on (the real sensor) |
| MIME registration: desktop file validates, `gio mime video/mp4` lists Encore | GL texture to dmabuf under Turnip (proven only on NVIDIA so far) |
| CPU numbers in the VM (software GL: relative only, before against after) | Real Wi-Fi, hotspot and mobile data streaming from Nextcloud |

## Open points

- The Encore accent: the mockup uses the Homefront green (`#29D694`). Every other Nura app has its
  own accent; Encore could too (proposal if wanted: a stage-light magenta `#D46BFF`, the one hue
  still free between Notebook violet and Reel pink).
- Remote files from Files (Nextcloud through gvfs): mpv reads the gvfs FUSE path; seeking speed over
  FUSE is unmeasured. Fallback: a loopback relay as in Backroom.
- Which screen-blank signal Phosh sends (above).

* * *

## What 0.1.0 built (2026-12-07)

Bo's decisions: auto-resume with a 6 s "Picked up at 12:34 · Start over" chip; color 7, Burnt
copper `#C8692E` (the played part of the line is the lighter copper `#F18E55`, 3.25:1 over a bright
video); homefront makes Encore the default at install (the setting to pick any video app is
encore #14, not built); the icon is temporary (encore #15 picks it; every size comes from
`data/icons/io.github.ballparkbanter.Encore.svg` through `scripts/icons.sh`).

**`nura-player`** lives in `~/projects/nura-design/crates/nura-player` (a crate next to nura-ui;
nura-design has no workspace file, each crate stands alone):

| Module | Status |
|---|---|
| `engine` | Backroom 0.5.1's `mpv.rs`, plus: options from the app (`Opts::client_name`, `start`, `extra`), `set_library_path` instead of Backroom's env var, `set_drawing` (mpv `SKIP_RENDERING` while hidden), `set_video_decoding` (`vid=no` through `mpv_command_async`: the blocking call aborts mpv, because tearing the video output down waits for the render thread, which is the main thread), `tracks()` |
| `tilt` | Backroom 0.5.1's `tilt.rs`; the fake-sensor bus is passed in (`Tilt::with_bus`). Since 0.1.2 (encore #17) a turn counts only after a 0.7 s hold and never under a finger (`Steady`, `Tilt::watch_touches`) |
| `turn` | Backroom's full screen and turning rules as a tested state machine, plus `place_turned`. New: with the rotation lock off, when Phosh turns the window after Encore already turned the picture, Encore stops turning (it was turned twice in the VM) |
| `rule`, `behind` | Backroom's play rule and the less-eager falling-behind check (backroom #10), unchanged |
| `power` | new: `Visibility` (#2), `ScreenWatch` (#3), `Awake` (#4) |
| `positions` | new: resume store, keys, the 10 s / last 5 % rule |
| `stream` | new: the cache settings of this doc and the 3 s to 10 s stall wait (`ytdl` dropped: the bundled mpv has no such option) |

The controls stay in Encore (`src/player.rs`, `src/sheet.rs`) for now.

**libmpv recipe:** `nura-design/tools/build-mpv.sh <app repo> [arch]` (moved from Backroom; reads the
app's own manifest). Encore's `scripts/build-bundle.sh` calls it. Backroom keeps and uses its own
`scripts/build-mpv.sh` until it switches; its 0.5.1 bundle still builds from a clean clone
(`46af949`, 2026-12-07) against this nura-design.

### Battery: what the Nura VM copy showed

| Issue | Signal used | Result (VM, Phosh) |
|---|---|---|
| #2 hidden | GTK toplevel `suspended`/`minimized`, unmapped, or on a phone-sized screen not active for 2 s | Phosh's top panel over Encore: drawing stops at once, video decoding (`vid=no`) after 2 s, sound plays on. CPU 46.6 % of a core playing, 1.7 % hidden, 43.7 % back on screen |
| #3 screen off | Phosh's `org.gnome.ScreenSaver.ActiveChanged(true)` (session bus) and logind `PrepareForSleep(true)` | The power key (QMP `sendkey power`) blanks the screen and Encore pauses; it stays paused when the screen comes back. On the phone itself still to confirm (homefront convo), but it is the same Phosh. If neither name has an owner, Info says "Not known here" |
| #4 awake | `gtk::Application::inhibit(IDLE)` | Portal → `org.gnome.SessionManager.Inhibit` (flags 8, idle) on play, `Uninhibit` on pause, when hidden and on quit |

### How Backroom switches later (unchanged plan, now concrete)

1. Wait for backroom #9 work to settle (0.5.1 is merged: done).
2. Backroom adds `nura-player = { path = "../../../nura-design/crates/nura-player" }`, deletes
   `ui/mpv.rs`, `ui/tilt.rs`, `ui/behind.rs` and writes `use nura_player::{engine as mpv, tilt, behind};`.
   Code changes: `mpv::Opts` gains `client_name: "Backroom"`, `start: None`,
   `extra: nura_player::engine::backroom_cache()` (keeps its 48/16 MiB read-ahead); its
   `CUMULUS_DEV_LIBMPV` becomes a `set_library_path` call; its `CUMULUS_DEV_MPV_OPTS` go into
   `extra`; `Tilt::new()` becomes `Tilt::with_bus(demo_var("CUMULUS_DEMO_SENSOR_BUS"))`; the play
   rule in `cumulus-core/src/media.rs` calls `nura_player::rule` (or keeps its copy, it is pure).
3. Optionally the turn rules: Backroom's `tilted`/`full_from_button`/`turned` become calls to
   `nura_player::turn::Turn` (this also gets the lock-off fix above).
4. `scripts/build-bundle.sh` calls `../nura-design/tools/build-mpv.sh "$PWD" "$ARCH"` and the
   old script goes to the archive.
5. One Backroom release, gated by its review gate and the four checks; the control positions must
   still measure as 0.5.1.
