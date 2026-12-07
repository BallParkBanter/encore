# Encore icon directions (encore #15). Each entry: letter, name, one-line idea, style, svg body (512 x 512).
# Every shape is drawn here by hand: no fonts, no clip art. Run build.py to write the .svg files and the page.

APP = dict(
    key="encore", name="Encore", issue=15, repo="encore", port=8771,
    accent="#C8692E", pressed="#A9531F", tint="#F3C7A6",
    words=("I think I like burnt copper. But the icon looks boring and predictable... I mean another square with "
           "an image? Like can we please be more creative than that? I mean, involve a front end design skill and "
           "give me icon mockups of varying styles, options, etc..."),
    meaning="A performance that comes back for more. Encore remembers where you stopped, so every video gets its curtain call.",
    pick="A",
    pick_why=("The ticket stub is the only one that says \"show\" and \"come back\" at the same time, it has a "
              "shape no other app on your phone has, and it still reads at thumb size."),
)

C, P, T = "#C8692E", "#A9531F", "#F3C7A6"
CREAM, DEEP, NIGHT = "#FFF4EA", "#6E3212", "#2A120A"

def svg(body, defs=""):
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">'
            f'<defs>{defs}</defs>{body}</svg>\n')

def play(cx, cy, s, fill=CREAM, extra=""):
    # rounded play triangle, s = height
    h = s / 2
    w = s * 0.9
    x0 = cx - w * 0.42
    return (f'<path d="M{x0:.1f} {cy-h:.1f} L{x0+w:.1f} {cy:.1f} L{x0:.1f} {cy+h:.1f} Z" fill="{fill}" '
            f'stroke="{fill}" stroke-width="{s*0.14:.1f}" stroke-linejoin="round" {extra}/>')

D = []

# A. Ticket stub ------------------------------------------------------------------------------------
perf = "".join(f'<circle cx="338" cy="{y}" r="7" fill="#000"/>' for y in range(168, 352, 26))
D.append(dict(letter="A", short="Ticket", name="Ticket stub", style="Shape: a ticket, not a square",
    idea="An admit-one ticket, torn and tilted. The bar under the play button is how far you got.",
    svg=svg(
        f'<g transform="translate(256 256) scale(1.14) rotate(-11) translate(-256 -256)">'
        f'<rect x="58" y="156" width="400" height="212" rx="20" fill="#000" opacity=".28" transform="translate(6 14)" mask="url(#m)"/>'
        f'<g mask="url(#m)"><rect x="58" y="144" width="400" height="224" rx="20" fill="url(#g)"/>'
        f'<rect x="338" y="144" width="120" height="224" fill="{P}"/>'
        f'<rect x="82" y="168" width="232" height="176" rx="10" fill="none" stroke="{T}" stroke-width="4" opacity=".55"/></g>'
        + play(178, 236, 92) +
        f'<rect x="110" y="304" width="176" height="10" rx="5" fill="{T}" opacity=".45"/>'
        f'<rect x="110" y="304" width="112" height="10" rx="5" fill="{CREAM}"/>'
        f'<circle cx="222" cy="309" r="13" fill="{CREAM}"/>'
        # stub: a curl-back arrow ("again")
        f'<path d="M420 230 A 26 26 0 1 0 412 282" fill="none" stroke="{CREAM}" stroke-width="13" stroke-linecap="round"/>'
        f'<path d="M408 210 L428 232 L400 242 Z" fill="{CREAM}" stroke="{CREAM}" stroke-width="6" stroke-linejoin="round"/>'
        f'</g>',
        f'<linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#D97A3C"/><stop offset="1" stop-color="{P}"/></linearGradient>'
        f'<mask id="m"><rect width="512" height="512" fill="#fff"/><circle cx="58" cy="256" r="32" fill="#000"/>'
        f'<circle cx="458" cy="256" r="32" fill="#000"/>{perf}</mask>')))

# B. Curtain call -----------------------------------------------------------------------------------
arch = "M60 488 V236 A196 196 0 0 1 452 236 V488 Z"
folds = "".join(f'<stop offset="{i/10:.2f}" stop-color="{C if i % 2 == 0 else P}"/>' for i in range(11))
D.append(dict(letter="B", short="Curtain", name="Curtain call", style="Shape: a stage arch, layered",
    idea="The curtains part and the show comes back on. A theater arch instead of a square.",
    svg=svg(
        f'<path d="{arch}" fill="{NIGHT}"/>'
        f'<g clip-path="url(#ac)">'
        f'<ellipse cx="256" cy="400" rx="190" ry="210" fill="url(#glow)"/>'
        f'<rect x="40" y="440" width="432" height="60" fill="{DEEP}"/>'
        f'<rect x="40" y="436" width="432" height="10" fill="{T}" opacity=".5"/>'
        + play(262, 330, 120) +
        f'<path d="M40 500 V40 H250 C228 150 196 262 178 338 C166 392 150 446 120 500 Z" fill="url(#fl)"/>'
        f'<path d="M472 500 V40 H262 C284 150 316 262 334 338 C346 392 362 446 392 500 Z" fill="url(#fr)"/>'
        f'<ellipse cx="176" cy="338" rx="18" ry="26" fill="{T}"/><ellipse cx="336" cy="338" rx="18" ry="26" fill="{T}"/>'
        f'<path d="M40 60 Q98 128 156 60 Q214 128 272 60 Q330 128 388 60 Q446 128 504 60 V30 H40 Z" fill="{P}"/>'
        f'</g>'
        f'<path d="{arch}" fill="none" stroke="{T}" stroke-width="14" stroke-linejoin="round"/>',
        f'<clipPath id="ac"><path d="{arch}"/></clipPath>'
        f'<radialGradient id="glow" cx=".5" cy=".55" r=".5"><stop offset="0" stop-color="{T}" stop-opacity=".75"/><stop offset="1" stop-color="{T}" stop-opacity="0"/></radialGradient>'
        f'<linearGradient id="fl" x1="0" x2="1">{folds}</linearGradient>'
        f'<linearGradient id="fr" x1="1" x2="0">{folds}</linearGradient>')))

# C. E monogram -------------------------------------------------------------------------------------
E = "M96 52 H412 V138 H212 V180 L448 256 L212 332 V374 H412 V460 H96 Z"
D.append(dict(letter="C", short="The E", name="The E", style="Letterform: the whole icon is the letter",
    idea="A heavy capital E whose middle arm is a play button. No tile, just the letter.",
    svg=svg(
        f'<path d="{E}" transform="translate(0 14)" fill="{DEEP}" stroke="{DEEP}" stroke-width="28" stroke-linejoin="round"/>'
        f'<path d="{E}" fill="url(#g)" stroke="url(#g)" stroke-width="28" stroke-linejoin="round"/>'
        f'<path d="M110 66 V446" stroke="{T}" stroke-width="10" stroke-linecap="round" opacity=".55"/>'
        f'<path d="M110 66 H398" stroke="{T}" stroke-width="10" stroke-linecap="round" opacity=".55"/>',
        f'<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#E0843F"/><stop offset="1" stop-color="{P}"/></linearGradient>')))

# D. Bookmark orb -----------------------------------------------------------------------------------
D.append(dict(letter="D", short="Orb", name="Bookmark orb", style="Gradient orb, round",
    idea="A polished copper ball with a ribbon bookmark hanging out: it keeps your place.",
    svg=svg(
        f'<path d="M318 330 H378 V500 L348 470 L318 500 Z" fill="{T}" stroke="{T}" stroke-width="8" stroke-linejoin="round"/>'
        f'<path d="M318 330 H378 V380 H318 Z" fill="{DEEP}" opacity=".35"/>'
        f'<circle cx="250" cy="236" r="206" fill="url(#o)"/>'
        f'<ellipse cx="196" cy="128" rx="112" ry="58" fill="url(#sp)" transform="rotate(-24 196 128)"/>'
        + play(262, 246, 150, fill=DEEP, extra='transform="translate(0 6)" opacity=".5"')
        + play(262, 246, 150),
        f'<radialGradient id="o" cx=".36" cy=".3" r=".8"><stop offset="0" stop-color="#F2A469"/><stop offset=".45" stop-color="{C}"/>'
        f'<stop offset=".85" stop-color="{P}"/><stop offset="1" stop-color="{DEEP}"/></radialGradient>'
        f'<linearGradient id="sp" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>')))

# E. Page turn -------------------------------------------------------------------------------------
def _refl(p, a, b):
    (x, y), (x1, y1), (x2, y2) = p, a, b
    dx, dy = x2 - x1, y2 - y1
    t = ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy)
    px, py = x1 + t * dx, y1 + t * dy
    return 2 * px - x, 2 * py - y
_A, _B, _K = (226, 382), (112, 318), (112, 446)
_F = _refl(_K, _A, _B)
D.append(dict(letter="E", short="Fold", name="Folded corner", style="Flat bold, no background",
    idea="A big copper play button with its corner folded back: the fold makes a small back arrow, like a page you marked.",
    svg=svg(
        f'<path d="M112 66 L452 256 L{_A[0]} {_A[1]} L{_B[0]} {_B[1]} Z" fill="{DEEP}" transform="translate(0 12)" opacity=".55" stroke="{DEEP}" stroke-width="44" stroke-linejoin="round"/>'
        f'<path d="M112 66 L452 256 L{_A[0]} {_A[1]} L{_B[0]} {_B[1]} Z" fill="url(#g)" stroke="url(#g)" stroke-width="44" stroke-linejoin="round"/>'
        f'<path d="M{_A[0]} {_A[1]} L{_B[0]} {_B[1]} L{_F[0]:.1f} {_F[1]:.1f} Z" fill="{DEEP}" opacity=".35" transform="translate(10 8)"/>'
        f'<path d="M{_A[0]} {_A[1]} L{_B[0]} {_B[1]} L{_F[0]:.1f} {_F[1]:.1f} Z" fill="url(#t)" stroke="url(#t)" stroke-width="20" stroke-linejoin="round"/>',
        f'<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#E58A45"/><stop offset="1" stop-color="{P}"/></linearGradient>'
        f'<linearGradient id="t" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{CREAM}"/><stop offset="1" stop-color="{T}"/></linearGradient>')))

# F. Take a bow -------------------------------------------------------------------------------------
D.append(dict(letter="F", short="Bow", name="Takes a bow", style="Playful character",
    idea="The play button is the performer: eyes shut, big grin, tipping its top hat for the encore.",
    svg=svg(
        f'<path d="M226 20 H286 L436 470 H76 Z" fill="url(#beam)"/>'
        f'<ellipse cx="256" cy="466" rx="176" ry="30" fill="{DEEP}" opacity=".5"/>'
        f'<g transform="rotate(14 250 300)">'
        f'<path d="M140 156 L400 300 L140 444 Z" fill="url(#g)" stroke="url(#g)" stroke-width="56" stroke-linejoin="round"/>'
        f'<path d="M170 270 q20 -20 40 0" fill="none" stroke="{NIGHT}" stroke-width="14" stroke-linecap="round"/>'
        f'<path d="M244 286 q20 -20 40 0" fill="none" stroke="{NIGHT}" stroke-width="14" stroke-linecap="round"/>'
        f'<path d="M190 330 q46 44 96 0 Z" fill="{NIGHT}" stroke="{NIGHT}" stroke-width="10" stroke-linejoin="round"/>'
        f'<circle cx="160" cy="318" r="14" fill="#E8875A" opacity=".8"/>'
        f'</g>'
        f'<g transform="rotate(-24 180 96)">'
        f'<rect x="130" y="30" width="100" height="96" rx="10" fill="{NIGHT}"/>'
        f'<rect x="130" y="96" width="100" height="18" fill="{C}"/>'
        f'<rect x="96" y="120" width="168" height="22" rx="11" fill="{NIGHT}"/>'
        f'</g>',
        f'<linearGradient id="beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{T}" stop-opacity=".85"/><stop offset="1" stop-color="{T}" stop-opacity=".12"/></linearGradient>'
        f'<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#E58A45"/><stop offset="1" stop-color="{P}"/></linearGradient>')))

# G. Spotlight glass --------------------------------------------------------------------------------
D.append(dict(letter="G", short="Spotlight", name="Spotlight glass", style="Layered glass, round",
    idea="A dark glass disc in the Homefront style. One copper spotlight finds the play button.",
    svg=svg(
        f'<circle cx="256" cy="256" r="226" fill="#1D0D06"/>'
        f'<g clip-path="url(#cc)">'
        f'<path d="M230 52 H282 L410 400 H102 Z" fill="url(#beam)"/>'
        f'<ellipse cx="256" cy="402" rx="156" ry="34" fill="{C}" opacity=".85"/>'
        f'<ellipse cx="256" cy="398" rx="110" ry="20" fill="{T}" opacity=".8"/>'
        + play(260, 318, 128) +
        f'<rect x="0" y="0" width="512" height="240" fill="url(#hl)"/>'
        f'</g>'
        f'<rect x="222" y="34" width="68" height="34" rx="12" fill="{C}"/>'
        f'<circle cx="256" cy="256" r="223" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="6"/>'
        f'<circle cx="256" cy="256" r="230" fill="none" stroke="{C}" stroke-width="8"/>',
        f'<clipPath id="cc"><circle cx="256" cy="256" r="224"/></clipPath>'
        f'<linearGradient id="beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{T}" stop-opacity=".9"/><stop offset="1" stop-color="{C}" stop-opacity=".25"/></linearGradient>'
        f'<linearGradient id="hl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".22"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>')))

# H. Rosette ----------------------------------------------------------------------------------------
import math
scal = "".join(f'<circle cx="{256+176*math.cos(2*math.pi*i/20):.1f}" cy="{214+176*math.sin(2*math.pi*i/20):.1f}" r="38" fill="{C}"/>' for i in range(20))
def star(cx, cy, r):
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        rr = r if i % 2 == 0 else r * 0.45
        pts.append(f"{cx+rr*math.cos(a):.1f},{cy+rr*math.sin(a):.1f}")
    return f'<polygon points="{" ".join(pts)}" fill="{CREAM}"/>'
D.append(dict(letter="H", short="Rosette", name="Standing ovation", style="Emblem: a prize rosette",
    idea="A ribbon rosette, the kind you pin on a winner. Three stars, one play button.",
    svg=svg(
        f'<path d="M196 300 L130 496 L176 470 L206 506 L262 330 Z" fill="{P}"/>'
        f'<path d="M316 300 L382 496 L336 470 L306 506 L250 330 Z" fill="{DEEP}"/>'
        + scal +
        f'<circle cx="256" cy="214" r="178" fill="{C}"/>'
        f'<circle cx="256" cy="214" r="146" fill="{P}"/>'
        f'<circle cx="256" cy="214" r="132" fill="none" stroke="{T}" stroke-width="5" stroke-dasharray="3 13" stroke-linecap="round"/>'
        + play(262, 236, 104) + star(196, 136, 20) + star(256, 118, 24) + star(316, 136, 20))))

# I. Bookmark line ----------------------------------------------------------------------------------
D.append(dict(letter="I", short="Bookmark", name="Bookmark", style="Line drawing, tall shape",
    idea="A bookmark ribbon drawn in one copper line. Your place, saved.",
    svg=svg(
        f'<path d="M126 44 H386 V474 L256 384 L126 474 Z" fill="{NIGHT}" stroke="{C}" stroke-width="30" stroke-linejoin="round"/>'
        f'<path d="M206 146 L330 214 L206 282 Z" fill="none" stroke="{T}" stroke-width="26" stroke-linejoin="round"/>'
        f'<path d="M186 330 H326" stroke="{C}" stroke-width="18" stroke-linecap="round" opacity=".55"/>'
        f'<path d="M186 330 H262" stroke="{T}" stroke-width="18" stroke-linecap="round"/>')))

# J. Paused wedge -----------------------------------------------------------------------------------
def pie(cx, cy, r, a0, a1):
    x0, y0 = cx + r * math.cos(math.radians(a0)), cy + r * math.sin(math.radians(a0))
    x1, y1 = cx + r * math.cos(math.radians(a1)), cy + r * math.sin(math.radians(a1))
    large = 1 if (a1 - a0) % 360 > 180 else 0
    return f"M{cx} {cy} L{x0:.1f} {y0:.1f} A{r} {r} 0 {large} 1 {x1:.1f} {y1:.1f} Z"
D.append(dict(letter="J", short="Slice", name="Slice to go", style="Abstract geometric",
    idea="A copper disc with the unwatched slice lifted out. The gap is where you stopped.",
    svg=svg(
        f'<path d="{pie(240, 270, 206, -30, 270)}" fill="url(#g)"/>'
        f'<path d="{pie(282, 230, 206, -90, -30)}" fill="{T}"/>'
        f'<circle cx="240" cy="270" r="74" fill="{P}"/>'
        + play(246, 270, 76),
        f'<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#E0843F"/><stop offset="1" stop-color="{P}"/></linearGradient>')))


# ===================================================================================================
# Round 2 (2026-12-07): Bo wants Coda's current icon as Encore's, with the coral parts in Encore's orange.
# Coda's icon is 128 x 128: tile x8 y8 112 rx26, ring r34 w7, arc from 12 o'clock to 3 o'clock, play triangle.
# Drawn here at 4x (512) with the same geometry so the shape is identical; only the colors change.
import os as _os

def coda_shape(tile_defs, tile_fill, ring, arc, tri, extra_under="", extra_over="", arc_glow=None):
    glow = (f'<path d="M256 120 A136 136 0 0 1 392 256" fill="none" stroke="{arc_glow}" stroke-width="44" '
            f'stroke-linecap="round" filter="url(#ag)" opacity=".8"/>') if arc_glow else ""
    return svg(
        f'<rect x="32" y="32" width="448" height="448" rx="104" fill="{tile_fill}"/>{extra_under}'
        f'<circle cx="256" cy="256" r="136" fill="none" stroke="{ring}" stroke-width="28"/>{glow}'
        f'<path d="M256 120 A136 136 0 0 1 392 256" fill="none" stroke="{arc}" stroke-width="28" stroke-linecap="round"/>'
        f'<path d="M224 200 L320 256 L224 312 Z" fill="{tri}"/>{extra_over}',
        tile_defs + '<filter id="ag" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="14"/></filter>')

_CODA_NOW = open(_os.path.expanduser("~/projects/coda/data/icons/io.github.ballparkbanter.Coda.svg")).read()

R2_ITEMS = [
    dict(letter="E1", short="Teal + orange", name="Teal and orange", style="Literal swap: the teal stays, coral becomes orange",
         idea="Exactly your words: Coda's icon with every coral part turned orange. Teal and orange is the classic movie-poster color grade.",
         svg=coda_shape('<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#146f80"/>'
                        '<stop offset=".45" stop-color="#5E5A6E"/><stop offset=".78" stop-color="#C8692E"/><stop offset="1" stop-color="#F08A3E"/></linearGradient>',
                        "url(#g)", "#f5f5f7", "#FF8A3D", "#f5f5f7", arc_glow="#FFB070")),
    dict(letter="E2", short="All copper", name="All copper", style="Full swap: the whole tile in copper",
         idea="Every color moved into Encore's family: deep copper into burnt copper, with an ember-orange arc so it stays bright.",
         svg=coda_shape('<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7A3414"/>'
                        '<stop offset=".55" stop-color="#C8692E"/><stop offset="1" stop-color="#E8873F"/></linearGradient>',
                        "url(#g)", "#FFF4EA", "#FFC58A", "#FFF4EA", arc_glow="#FFD9A8")),
    dict(letter="E3", short="Amber", name="Copper to amber", style="Brighter gradient, lit arc",
         idea="Burnt copper warming into amber. The ring is dimmed and the arc is the bright part: how far you have watched.",
         svg=coda_shape('<linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#A9531F"/>'
                        '<stop offset=".6" stop-color="#D9772F"/><stop offset="1" stop-color="#F2A33A"/></linearGradient>',
                        "url(#g)", "rgba(255,244,234,.45)", "#FFF4EA", "#FFF4EA")),
    dict(letter="E4", short="Glass", name="Copper glass", style="Glass tile, in the Homefront look",
         idea="A dark glass tile lit from the corner by a copper glow. The arc glows like a filament.",
         svg=coda_shape('<radialGradient id="cg" cx=".85" cy=".9" r=".9"><stop offset="0" stop-color="#E8873F" stop-opacity=".95"/>'
                        '<stop offset=".55" stop-color="#C8692E" stop-opacity=".35"/><stop offset="1" stop-color="#C8692E" stop-opacity="0"/></radialGradient>'
                        '<linearGradient id="hl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".26"/>'
                        '<stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient>',
                        "#2A120A", "rgba(243,199,166,.55)", "#FF8A3D", "#FFF4EA", arc_glow="#FF8A3D",
                        extra_under='<rect x="32" y="32" width="448" height="448" rx="104" fill="url(#cg)"/>',
                        extra_over='<rect x="32" y="32" width="448" height="448" rx="104" fill="url(#hl)"/>'
                                   '<rect x="35" y="35" width="442" height="442" rx="101" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width="6"/>')),
]

R2 = dict(
    words=("I feel like the Coda icon should be the Encore icon, but where it's got the coral variation colors it "
           "would be the orange ones instead... make these?"),
    intro=("I took Coda's icon as it is today (same tile, ring, arc and play button, drawn at the same proportions) "
           "and made four color versions in Encore's burnt copper family, with warmer orange highlights so none of "
           "them goes muddy. Coda gets its own new music icon on its own page (coda #11); on these home screens "
           "Coda already wears my pick from that page, so you can see the two side by side."),
    example='"E1" or "E2 but with the E1 arc"',
    pick="E1",
    pick_why=("It is your words taken literally: the teal stays, the coral turns orange. Teal against orange is the "
              "film-poster look, which fits a video player, and it stays clearly apart from Coda's new coral icon."),
    groups=[dict(title="Coda's design, four ways in copper",
                 note="Left: Coda's icon as it is today, for comparison. Then the four Encore versions.",
                 original=(_CODA_NOW, "Coda now"), items=R2_ITEMS)],
    r1_summary="Round 1 (you passed): ten shapes in burnt copper",
)

_CODA_PICK = _os.path.expanduser("~/projects/.icon-wt/coda/mockups/2026-12-07-icons/icons/C1-vinyl-record.svg")
NEIGHBORS = [("huddle", "Huddle", None), ("coda", "Coda", _CODA_PICK), ("backroom", "Backroom", None),
             ("homebase", "Homebase", None), ("family", "Family", None), ("reel", "Reel", None),
             ("notebook", "Notebook", None), ("shoebox", "Shoebox", None), ("waypoint", "Waypoint", None),
             ("vault", "Vault", None), ("reprise", "Reprise", None), ("homefront", "Settings", None)]
NEIGHBORS_NOTE = "Coda is shown with my pick from its new icon page (C1, the vinyl record, coda #11), since this icon is moving to Encore."
