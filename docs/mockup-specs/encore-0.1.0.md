# Encore 0.1.0: the mockup in numbers (encore #1)

Source: `mockups/2026-12-06-first-version/src/index.html` (sizes, Backroom 0.5.0's player in the
Homefront look) recoloured in Bo's color 7, Burnt copper (`mockups/2026-12-07-colors`, option 7).
The copper version of every phone, for side-by-sides: `mockups/2026-12-07-copper/render.sh`.

Window coordinates: the phone is 360x800 with a 30 px status bar and a 24 px home bar, so the
app window is 360x746 and a mockup y becomes y - 30. Turned full screen: 800x360.

## Colours

| What | Value | From |
|---|---|---|
| Background (start screen under the silk) | `#180C06` | colors.json `bg` |
| Sheets, solid floats | `#2A1910` (97 % for chips, cards, bubble) | `base` |
| Floating controls | `#22130A` at 74 % | `fl` |
| Accent (buttons, checks, times, Start over) | `#C8692E`, pressed `#A9531F`, text on it `#1A0A03` | Bo, encore #1 |
| Tint (back arrows, menu icons, hairlines) | `#F3C7A6` | Bo |
| Text | `#FEF8F4` (tint 12 % into white, as colors.html) | colors.html |
| **Played part of the line** | **`#F18E55`**, a lighter copper: 3.25:1 over a float on a bright (white) video; the accent is 2.05:1. On dark video 7.9:1 | encore #1 note 2026-12-07 (needs >= 3:1) |
| Unplayed / loaded line | text at 18 % / 40 % | mockup |
| Waiting dot and bar, warning icon | `#FFB340` | mockup |

## Player, upright (mockup phone 2)

| Piece | Mockup (window x, y, w, h) | Notes |
|---|---|---|
| Top bar | 0, 0, 360, 56; bg at 90 %, 0.5 px tint hairline | back 44 (icon 24, stroke 2.4, tint), title 16/650, sub 13 at 58 %, ... 36 round |
| Picture | 0, 272, 360, 202 | fit, centered in 746 |
| Back 10 / pause / ahead 10 | 80,349 48 · 144,337 72 · 232,349 48 | float; icons 26 / 30; "10" 9.5/750 |
| Line pill | 12, 678, 336, 52, radius 20 | padding 0 6 0 14, gap 10 |
| Times | 26 (w 40) and 206 (w 44) | 13/650 tabular; left white, right 62 % |
| Line | x 76, w 120; 4 px (8 scrubbing) | thumb 14 (22 scrubbing), white, shadow 0 1 4 |
| Sound, full screen | 36 round, icons 21 / 20 | |
| Resume chip | centered, y 624, about 31 tall | "Picked up at 12:34 · Start over", 6 s (Bo, decision 1) |

## Other screens

| Phone | Piece | Mockup |
|---|---|---|
| 3 hidden | only the picture | tap toggles; hides 3 s after play |
| 4 scrubbing | bubble y 606, radius 14, time 20/750, "of 24:16" 12 at 62 % | middle buttons hidden |
| 5 turned | back 44 at 12,12 (tint); name chip 64,16; exit 44 at 744,12; skips 56 at 300/444,144; pause 72 at 364,136; pill 96 from the sides, y 294; the pill's last button is ... | 800x360 |
| 6 weak connection | spinner 64 at 148,341 (ring 34, r 13, stroke 3.5, accent arc); card 20,502,320 radius 22, padding 14 16; picture at 50 % | "Slow connection, loading ahead", "Starts again at N s loaded. N s so far.", "Connection X Mbit/s, video needs Y." |
| 7 ... sheet | bottom, radius 28 top, padding 10 16 34, grab 40x5 | title 19 Figtree, sub 13, SPEED label 12.5/700, segments 36 tall radius 10, groups radius 16, rows 46, 15.5 text, icons 22 tint, toggle 46x28 |
| 8 subtitles | Off / tracks in the file / matching .srt "next to the video" / Load a subtitle file... / Size Small Medium Large / Timing -0.5 s, on time, +0.5 s | |
| 9 info | Video chip (amber dot, Not used) / Decoding / Drawing, the note, then Video / Audio / Dropped frames / Loaded ahead / Connection; rows 40 tall, keys 118 wide | |
| 10 start | ... 36 at 310,8; "Encore" 32 Figtree at 18,54; meta 14 at 70 % at 18,96; buttons y 136, 50 tall radius 25, gap 10; RECENT at 20,210; list 12,236, radius 20, rows padding 10 12, picture 104x58 radius 10, resume bar 4 px | |
| 11 can't play | card 20, 366, 320; radius 22, padding 18 16 16; warning 34 amber; title 18 Figtree; text 14 at 70 %; pills 46: Open With... (accent), Play anyway | |

## Controls and what they must do

| Control | Must do | Checked |
|---|---|---|
| Tap the picture | show or hide the controls; hide 3 s after play or a seek | VM taps, step script |
| Pause / play | toggle; icon swaps; idle inhibit follows (#4) | VM taps + dbus-monitor |
| Back 10 / ahead 10 | -10 s / +10 s, clamped | VM taps |
| Line | tap jumps; drag shows the bubble, live key-frame seeks every 120 ms, exact seek on release | VM drag |
| Sound | mute toggle, icon swaps | VM taps |
| Full screen | full screen; a wide video in the upright window turns toward the side the phone leans to | VM tap, lock on and off |
| Turning the phone | turns with the rotation lock on (sensor claimed only while a video shows); lock off: Phosh turns the window, Encore does not turn again | VM, fake accelerometer |
| Exit full screen, Back | leave full screen; Back closes the player to the start screen | VM taps |
| Swipe down | closes the player | VM swipe |
| Resume chip | 6 s, Start over seeks to 0 (whole chip is the target) | VM tap |
| ... | the sheet; the video keeps playing behind it; tap the dim part or swipe the sheet down to close | VM taps |
| Speed | 0.5, 0.75, 1, 1.25, 1.5, 2 (pitch kept) | VM tap |
| Audio track | list with checks; undecodable tracks (Apple's APAC) are greyed and skipped at start | HEVC test clip |
| Subtitles | Off, file tracks, matching .srt, Load a subtitle file..., size, timing | step script |
| Loop | mpv loop-file | step script |
| Info | live numbers (video chip, decoding, frames, cache, connection, screen-off pause) | step script |
| Open With... | the system's app chooser (OpenURI portal, always ask) | not run here (needs the phone's portal UI) |
| Open file / Open address | file chooser portal / an address box (encore #12, simple) | step script with URLs |
| Recent row | opens again where you stopped | VM tap |

## Differences on purpose (whole-screen inventory, also in the encore #1 comment)

- Phone 1 (Files' long-press menu) is Files, not Encore: it is how homefront's default-app setting shows up.
- The bubble sits centered over the thumb (Backroom's rule); the mockup drew it a little right of the thumb.
- Info has one more row, "Screen off" (whether the pause on screen-off can work on this device, #3).
- Info's "Loaded ahead" shows seconds only: libmpv here does not give the megabytes.
- Hiding the controls is instant (showing fades): the fade cost 3 dropped frames in the VM each time.
- Subtitle text size follows mpv's own scale (relative to the picture).

## To fold into the package

None: no quick fixes were made outside the package.
