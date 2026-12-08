# Encore #16: swipe a Recent row left to remove it

Bo approved 2026-12-08 ("go ahead with your recommendation"). Source of every number: the motion
prototype `mockups/2026-12-08-swipe-remove/motion/index.html` (360x800 phone, 30 px status bar,
so window y = phone y - 30). Code: `src/swipe.rs`. Made-up rows for checks: `scripts/seed-recent.py`.

## Numbers

| Piece | Prototype | Encore |
|---|---|---|
| Row width | 336 (list inset 12 each side) | the row's own width (336 on the phone) |
| Arms at | `TH = 0.6 * W` = 201.6 px | `ARM = 0.6` of the width |
| Follow | 1:1 from the press point, left only | same, clamped to the row width |
| Red area | `#B5352C`, width = drag distance, from the right | same |
| Armed red | `#FF453A`, `background .12s` (ease) | same, mixed over 0.12 s with CSS ease |
| Moving row background | `rgb(30,16,9)` while moved more than 0.5 px | `.rr.mv` |
| Icon slot | 80 px wide; not armed: at the right edge; armed: `max(0, w - 80)` from the right (next to the row) | same |
| Slot jump | `.2s cubic-bezier(.2,.9,.3,1.2)` on arm and disarm | same curve |
| Icon | trash path, 22 px, stroke 2.2, white | same path (`icon.rs` "trash") |
| Label | "Remove" 12.5 px, weight 650, 3 px under the icon | same |
| Slot opacity | `min(1, w / 60)` | same |
| Icon pop (arming only) | 1 -> 1.35 (45 %) -> 1, 0.28 s, `cubic-bezier(.3,1.6,.5,1)` per segment | same |
| Ring tick (arm and disarm) | 44 px, 2 px white 80 %, scale 0.5 -> 1.6, opacity 0.9 -> 0, 0.38 s ease-out, centre (40, h/2 - 6) of the slot | same |
| Spring back | `d0 * exp(-t/0.12) * cos(2 pi t / 0.62)`, ends after 0.6 s; red follows `min(0, v)` | same formula |
| Slide off | to -400 px (of 336) in 0.26 s, `cubic-bezier(.4,0,1,1)`; red grows to the full row | -400/336 of the width, same curve |
| Gap closes | from 0.28 s: height to 0 in 0.34 s `cubic-bezier(.3,0,.2,1)`; red opacity to 0 in 0.2 s | same |
| Divider | removed at 0.42 s | `row.gone` at 0.42 s |
| Undo bar | at 0.42 s; left/right 24, top 700 (window 670), 48 high, radius 24, padding 0 8 0 20, gap 10 | bottom 28 px above the window's, same sizes |
| Bar look | `rgba(42,25,16,.97)`, shadows `0 0 0 .5px` tint 10 %, `inset 0 1px 0` tint 24 %, `0 14px 36px` black 50 % | `.flsolid` (the same values) |
| Bar motion | `translateY(130px)` to 0, `.34s cubic-bezier(.2,.9,.3,1.1)`; opacity 0.25 s; same back down | same |
| Text | "Removed from Recent", 15 px | same |
| Countdown | 26 px ring, r 11, stroke 2.5; track `rgba(254,248,244,.18)`, arc `#C8692E` round cap, from 12 o'clock; number `ceil(left/1000)` (min 1), 11.5 px bold tabular, 85 % | same |
| Undo | `#C8692E` on `#1A0A03`, radius 16, padding 7 16, Figtree 700 15 px | same |
| Time | 5 s | 5 s |
| Undo motion | gap opens at once (0.34 s, same curve); after 0.3 s the row slides in from -400 in 0.42 s `cubic-bezier(.2,.9,.3,1.08)` (a little overshoot) | same |

## Controls

| Control | Must do |
|---|---|
| Swipe left, let go before 60 % | Springs back with a small overshoot to the right, nothing removed |
| Swipe left past 60 % | Brighter red, icon jumps next to the row and pops, ring ticks; back under 60 % undoes that |
| Let go past 60 % | Row slides off, gap closes, bar comes up; entry gone from Recent and its resume point forgotten (`positions.json`) |
| Undo | Entry back in its old place with its resume point; row slides back in |
| Wait 5 s | Bar goes down, removal final, Encore's cached picture of it deleted; the video file untouched |
| Swipe right | Nothing (not a gesture here) |
| Drag up or down | Scrolls the list, never moves a row (direction decided within GTK's drag threshold, 8 px, sideways only when abs(dx) > 1.5 abs(dy)) |
| Drag starting in the left 24 px | Never moves a row (the edge back gesture's strip) |
| Tap a row | Opens it as before |
| Any drag that is not a row swipe (up, down, right, from the edge) | Never opens the row when let go (with a mouse it did before: GTK's tap fired after a drag) |
| A second removal while the bar is up | The first becomes final, the bar starts its 5 s again (the prototype) |

## Differences, on purpose

- The release ignores speed, as in the prototype (a fast short flick springs back).
- A lost touch (cancelled gesture) always springs back, never removes.
- Closing Encore while the bar is up keeps the removal (it is saved at once; Undo writes it back).
