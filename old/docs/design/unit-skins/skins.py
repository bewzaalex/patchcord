# A look of its own for each unit Patchcord makes that still wears the common one (2026-12-02):
# MIMIC (a light panel, ADR 0038) and DENOISE (gunmetal sunk in a rim, ADR 0030) have theirs, known
# at once in the rack yet at home in it. The three others drawn after gear of an era each:
#
#   WAVEMAKER  a 1960s lab signal generator: instrument grey, engraved black, its frames' bands
#              black tabs, a green phosphor screen, white pointers
#   AMBIENCE   a 1970s hi-fi receiver: brushed aluminium sunk in a walnut rim, black bands, a tuner
#              dial's blue-lit glass, silver pointers
#   ON AIR     a 1950s broadcast studio: hammertone green-grey, cream engraving, its frames' bands
#              black plates, a nixie-orange screen, cream pointers
#
# Each drawn from its own mockup (docs/design/testtone, ambience, on-air, by way of
# docs/design/unit-paint), only its colours changed and the era's touches added; now over new.
#
# Then, too flat (2026-12-02): depth as MIMIC's and DENOISE's have it: the face's edges lit and in
# shadow; WAVEMAKER's frames sunk fields, its name on a raised black badge, its screen deep;
# AMBIENCE's frames black glass windows set in the metal, its cheeks standing out; ON AIR's frames
# raised bakelite plates, its screen in a chrome ring, its name on a cream enamel badge. The
# shadows soft, as they can be without a blur: a shape laid a few times, bigger and fainter each
# time (`soft`); and blurred, to compare. (The name's plate and the screen's frame one piece, a tab
# the name is on, for a while: back to two.)
#
# Then at its best, nothing spared for speed (BEST): every shadow blurred (knobs, jacks, levers'
# caps, screws, badges, raised frames, the screen's ring; sunk fields shaded in), glints (a knob's
# top left, the lit keys' gloss, a sheen across each screen, domed screws), and the light falling
# off from the top left over the whole face. The keys under the screen as the code has them now
# (ADR 0039, docs/design/keys), in every row. Then the screen and each frame in a cast ridge
# (ridge-ref.png), the panel inside them as outside, at one level: ON AIR's only (its frames
# raised plates, its screen in a chrome ring first). Then those frames a band of metal the same
# width all round, crisp (ridge-ref-2.png): their slopes shaded across them first, uneven and soft,
# and small screws in the frames' corners.
#
#   python3 skins.py   (writes skins.png: now; its colours with the shadows as the code draws them
#   now, hard; and at its best; `render` draws it with the optimisations too, its shadows in
#   layers, "…-layers", or only blurred, "…-blur")

import math
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "unit-paint"))
import paint  # noqa: E402
sys.path.insert(0, os.path.join(HERE, "..", "keys"))
import keys  # noqa: E402
from PIL import ImageFont  # noqa: E402

BOLD = ImageFont.truetype("/usr/share/fonts/noto/NotoSans-Bold.ttf", 140)

d = paint.d

# the common look's colours (as the mockups draw them)
PRINT, NAME, BAND_INK, LCD_INK, AMBER = "#d5d7d9", "#f3f4f5", "#f3efe6", "#3a2408", "#ffb02e"
BANDS = ("#bb5a2a", "#2f6fa8")          # a playback stream's brown, a source's blue

SKINS = {
    "wavemaker": {
        "title": "WAVEMAKER · a 1960s lab signal generator",
        "paint": "#b7b4aa", "noise": .35, "print": "#1d1e20", "name": "#1d1e20",
        "band": "#1f2022", "band_ink": "#ecebe6", "lit": "#a85400",
        "screen": "#0a1a10", "screen_ink": "#7dff9a", "pointer": "#f4f4f2",
        # (its frames engraved fields sunk in the panel, its name on a black badge, its screen deep)
        "frames": ("sunk", "#9b988e"), "badge": ("#1f2022", "#ecebe6"), "bezel": "sunk",
    },
    "ambience": {
        "title": "AMBIENCE · a 1970s hi-fi receiver",
        "paint": "#c3c6c9", "noise": .25, "print": "#dfe3e7", "name": "#1b1c1e",
        "band": "#24262a", "band_ink": "#e9ecef", "lit": AMBER,
        "screen": "#0b1d2e", "screen_ink": "#9fdcff", "pointer": "#e9ecef",
        "brushed": True, "rim": "walnut",
        "frames": ("sunk", "#2a2d31"), "bezel": "sunk",
        # (its frames black glass windows set in the metal, its screen sunk)

    },
    "on-air": {
        "title": "ON AIR · a 1950s broadcast studio",
        "paint": "#4a5a50", "noise": 1.0, "print": "#efe6cf", "name": "#efe6cf",
        "band": "#141516", "band_ink": "#efe6cf", "lit": AMBER,
        "screen": "#0d0907", "screen_ink": "#ff8a3a", "pointer": "#efe6cf",
        "hammertone": True,
        # (its frames raised bakelite plates, its screen in a chrome ring, its name on a cream
        # enamel badge)
        # (its screen and frames in cast ridges, ridge-ref.png: ON AIR's only)
        "badge": ("#e9dfc4", "#2a2420"), "ridge": True,
    },
}


def screws(W, H):
    """as `denoise.write` draws them: again, over what the era adds (BEST: domed metal, each its
    shadow)"""
    if BEST:
        return "".join(f'<circle cx="{sx + 1.2}" cy="{sy + 2.2}" r="6" fill="#000" opacity=".8" filter="url(#bS)"/><circle cx="{sx}" cy="{sy}" r="5.5" fill="url(#gScrewB)" stroke="#2c2d30" stroke-width=".6"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, H - 12))
    return "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, H - 12))


def brushed(W, H):
    """brushed aluminium: fine light and dark lines across, uneven"""
    s = ""
    for k in range(int(H * 2.2)):
        y = k / 2.2
        a = .05 + .05 * math.sin(k * 12.9898) ** 2
        s += f'<path d="M0,{y:.2f} H{W}" stroke="{"#fff" if k % 3 else "#000"}" stroke-opacity="{a:.3f}" stroke-width=".35"/>'
    return s


RIM = 7.0


def walnut(W, H):
    """walnut cheeks at the face's ends (a hi-fi's wooden sides), their grain running down, the
    metal between them"""
    def cheek(x0):
        s = f'<rect x="{x0}" y="0" width="{RIM}" height="{H}" fill="#7a4a2c"/>'
        for k in range(11):
            x = x0 + .4 + k * (RIM - .8) / 10
            s += f'<path d="M{x:.2f},0 C{x + .5:.2f},{H * .3:.0f} {x - .6:.2f},{H * .65:.0f} {x + .2:.2f},{H}" stroke="{"#3d200f" if k % 2 else "#a06a43"}" stroke-opacity=".45" stroke-width=".45" fill="none"/>'
        return s
    edge = ''.join(f'<path d="M{x},0 V{H}" stroke="{c}" stroke-opacity="{o}"/>' for x, c, o in ((RIM + .5, "#000", .55), (W - RIM - .5, "#000", .55), (RIM - .4, "#fff", .12), (W - RIM + .4, "#fff", .12)))
    # (standing out of the metal: their shadow on it)
    shade = (f'<rect x="{RIM}" y="0" width="3" height="{H}" fill="#000" opacity=".25"/>'
             f'<rect x="{W - RIM - 3}" y="0" width="3" height="{H}" fill="#000" opacity=".12"/>')
    return shade + cheek(0) + cheek(W - RIM) + edge


def hammertone(W, H):
    """hammertone enamel: soft dimples, lighter and darker"""
    s = ""
    for k in range(int(W * H / 160)):
        # (scattered evenly, no rows: the plastic numbers' sequence)
        x = (.5 + k * .7548776662) % 1 * W
        y = (.5 + k * .5698402910) % 1 * H
        r = 2.2 + (k * 7 % 5) * .45
        s += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}" fill="{"#fff" if k % 2 else "#000"}" fill-opacity=".05"/>'
    return s


def edge(W, H):
    """the face's edges: lit along the top, in shadow along the bottom, a shadow under it"""
    return (f'<path d="M3,.8 H{W - 3}" stroke="#fff" stroke-opacity=".28"/>'
            f'<path d="M3,{H - .8} H{W - 3}" stroke="#000" stroke-opacity=".45"/>')


def shade(c, k):
    """`c` lighter (k > 0) or darker (k < 0)"""
    rgb = [int(c[i:i + 2], 16) for i in (1, 3, 5)]
    rgb = [round(v + (255 - v) * k) if k > 0 else round(v * (1 + k)) for v in rgb]
    return "#" + "".join(f"{v:02x}" for v in rgb)


RIDGE = 4.0       # a cast frame's width


def ridge(x, y, w, h, r, paint, key):
    """a cast frame round an opening (x, y, w, h, its corners r round), the panel inside it as
    outside it, at one level (docs/design/unit-skins, ridge-ref-2.png): a band of metal the same
    width all round, lighter than the paint, its edges crisp (a dark line along each, a light one
    just inside its outer edge), its shadow on the panel under it (2026-12-02: the slopes shaded
    across it first, uneven and soft, and small screws in its corners)"""
    box = lambda g, rr: f'x="{x - g}" y="{y - g}" width="{w + 2 * g}" height="{h + 2 * g}" rx="{rr + g}"'
    # (its shadow straight down: hard as the code draws it, blurred at its best)
    blur = ' filter="url(#bS)"' if BEST and BLUR else ""
    return (f'<g transform="translate(0,1.3)" opacity=".45"><rect {box(RIDGE / 2, r)} fill="none" stroke="#000" stroke-width="{RIDGE}"{blur}/></g>'
            + f'<rect {box(RIDGE / 2, r)} fill="none" stroke="{shade(paint, .3)}" stroke-width="{RIDGE}"/>'
            + f'<rect {box(RIDGE - .4, r)} fill="none" stroke="#000" stroke-opacity=".6" stroke-width=".8"/>'
            + f'<rect {box(RIDGE - 1.3, r)} fill="none" stroke="#fff" stroke-opacity=".35" stroke-width=".7"/>'
            + f'<rect {box(.4, r)} fill="none" stroke="#000" stroke-opacity=".6" stroke-width=".8"/>')


def frames_ridge(s, sk):
    """each frame and the screen in a cast ridge, the panel inside them as outside (2026-12-02;
    the frames sunk fields or raised plates first, the screen in its own frame)"""
    out = ""
    for k, m in enumerate(re.finditer(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="92(?:\.0)?" rx="6"', s)):
        x, y, w = float(m.group(1)), float(m.group(2)), float(m.group(3))
        out += ridge(x, y, w, 92.0, 6, sk["paint"], f"f{k}")
    m = re.search(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="([\d.]+)" rx="2" fill="url\(#gLcd\)"', s)
    if m:
        x, y, w, h = (float(g) for g in m.groups())
        # (hugging the glass: under it, REMOVE's row)
        out += ridge(x - 1.5, y - 1.5, w + 3, h + 3, 2.5, sk["paint"], "s")
    return out


def frames_depth(s, sk):
    """each frame sunk in the panel (a field, darker, its top and left edge in shadow, its bottom
    lit) or raised from it (a plate, its shadow under it, its top edge lit)"""
    kind, fill = sk["frames"]
    out = ""
    for m in re.finditer(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="92(?:\.0)?" rx="6"', s):
        x, y, w = float(m.group(1)), float(m.group(2)), float(m.group(3))
        h = 92.0
        if kind == "sunk":
            # (the panel's edge throws a soft shadow in at its top and left)
            clip = f'fs{int(x)}'
            inner = "".join(f'<path d="M{x - 2},{y + k * 1.1} H{x + w + 2} M{x + k * 1.1},{y - 2} V{y + h + 2}" stroke="#000" stroke-opacity="{.16 - k * .025:.3f}" stroke-width="1.2"/>' for k in range(6))
            if BEST:
                inner = f'<rect x="{x - 3}" y="{y - 3}" width="{w + 6}" height="{h + 6}" rx="8" fill="none" stroke="#000" stroke-opacity=".55" stroke-width="6" transform="translate(1.5,2)" filter="url(#bM)"/>'
            out += (f'<clipPath id="{clip}"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6"/></clipPath>'
                    f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{fill}"/>'
                    f'<g clip-path="url(#{clip})">{inner}</g>'
                    f'<path d="M{x + 6},{y + h + .8} H{x + w - 6} M{x + w + .8},{y + 6} V{y + h - 6}" stroke="#fff" stroke-opacity=".45" stroke-width="1.1"/>')
        else:
            out += soft(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="#000" stroke="#000" stroke-width="{{g}}"/>', 1.0, 3.0, 5.0, .7)
            out += (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{fill}"/>'
                    f'<path d="M{x + 6},{y + .8} H{x + w - 6}" stroke="#fff" stroke-opacity=".3"/>')
    return out


BLUR = False      # the shadows blurred (as the code can't, docs/principles.md), to compare
BEST = False      # the best it can look, nothing spared: blurred shadows everywhere, glints, light
HARD = False      # the new colours with the depth the code draws now: hard shadows, no glints


# (BEST: the light from the top left; what is drawn with these)
BEST_DEFS = """<defs>
<filter id="bS" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="1.2"/></filter>
<filter id="bM" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="2.2"/></filter>
<filter id="bL" x="-10%" y="-30%" width="120%" height="160%"><feGaussianBlur stdDeviation="3.5"/></filter>
<radialGradient id="gSpec" cx=".33" cy=".26" r=".6"><stop offset="0" stop-color="#fff" stop-opacity=".75"/><stop offset=".4" stop-color="#fff" stop-opacity=".18"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
<linearGradient id="gSheen" x1="0" y1="0" x2=".35" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".24"/><stop offset=".48" stop-color="#fff" stop-opacity=".07"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="gGloss" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset=".5" stop-color="#fff" stop-opacity=".08"/><stop offset=".52" stop-color="#fff" stop-opacity="0"/></linearGradient>
<radialGradient id="gLight" cx=".12" cy="-.2" r="1.25"><stop offset="0" stop-color="#fff" stop-opacity=".28"/><stop offset=".4" stop-color="#fff" stop-opacity=".04"/><stop offset=".7" stop-color="#000" stop-opacity=".1"/><stop offset="1" stop-color="#000" stop-opacity=".32"/></radialGradient>
<radialGradient id="gScrewB" cx=".38" cy=".32" r=".75"><stop offset="0" stop-color="#f4f5f6"/><stop offset=".45" stop-color="#b7babe"/><stop offset=".85" stop-color="#6d7075"/><stop offset="1" stop-color="#55585d"/></radialGradient>
</defs>"""


GROW = {"bS": 2.4, "bM": 4.4, "bL": 7.0}


def unblur(s):
    """the blurred shadows as the code can draw them (`soft`, no blur): each laid five times, a
    little bigger and fainter each time"""
    def one(m):
        tag, fid = m.group(0), m.group(2)
        op = float(re.search(r'opacity="([\d.]+)"', tag).group(1)) if 'opacity="' in tag else 1.0
        base = re.sub(r' filter="url\(#\w+\)"', "", tag)
        base = re.sub(r' (stroke-)?opacity="[\d.]+"', "", base)
        out = ""
        for k in range(1, 6):
            g = GROW[fid] * k / 5
            if 'fill="#000"' in base:
                t = base.replace('fill="#000"', f'fill="#000" stroke="#000" stroke-width="{g:.2f}"', 1)
            else:
                w = float(re.search(r'stroke-width="([\d.]+)"', base).group(1))
                t = re.sub(r'stroke-width="[\d.]+"', f'stroke-width="{w + g:.2f}"', base, count=1)
            out += f'<g opacity="{op / 5:.3f}">{t}</g>'
        return out
    return re.sub(r'<(circle|rect|path)[^>]*filter="url\(#(b[SML])\)"[^>]*/>', one, s)


def best(s, W, H):
    """BEST over the drawing: every knob, jack, lever, key and screen its blurred shadow and its
    glint (the light falling off from the top left over the panel and the frames: `skin`)"""
    # knobs: a blurred shadow, a glint at their top left
    def knob(m):
        cx, cy, r = float(m.group(1)), float(m.group(2)), float(m.group(3))
        return (f'<circle cx="{cx + 2}" cy="{cy + 4}" r="{r + 1}" fill="#000" opacity=".85" filter="url(#bM)"/>'
                + m.group(0) + f'<circle cx="{cx}" cy="{cy}" r="{r - .6}" fill="url(#gSpec)"/>'
                f'<path d="M{cx - r * .7:.2f},{cy - r * .7:.2f} A{r},{r} 0 0 1 {cx + r * .7:.2f},{cy - r * .7:.2f}" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width=".8"/>')
    s = re.sub(r'<circle cx="([\d.]+)" cy="([\d.]+)" r="([\d.]+)" fill="url\(#gVol\)" stroke="#0c0c0d"/>', knob, s)
    # jacks: their nut's shadow on the panel
    s = s.replace('<circle cx="22" cy="22" r="14.6" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="1.2"/>',
                  '<circle cx="23.6" cy="25.4" r="15.2" fill="#000" opacity=".85" filter="url(#bM)"/><circle cx="22" cy="22" r="14.6" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="1.2"/>')
    # levers' caps: their hard shadow blurred
    s = re.sub(r'(<rect x="[\d.]+" y="[\d.]+" width="18" height="10" rx="2" fill="#000") opacity="\.5"/>', r'\1 opacity=".75" filter="url(#bS)"/>', s)
    # the lit keys: glossy at the top
    def key(m):
        x, y, w, h = (float(g) for g in m.groups()[:4])
        return m.group(0) + f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1" fill="url(#gGloss)"/>'
    s = re.sub(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="([\d.]+)" rx="1" fill="url\(#g\w+\)"/>', key, s)
    # the screens: a sheen across the glass, a shadow at its top
    def glass(m):
        x, y, w, h = (float(g) for g in m.groups()[:4])
        return (m.group(0) + f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2" fill="url(#gSheen)"/>'
                f'<path d="M{x + 2},{y + 1.2} H{x + w - 2}" stroke="#000" stroke-opacity=".55" stroke-width="2.4" filter="url(#bS)"/>')
    s = re.sub(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="([\d.]+)" rx="2" fill="(#[0-9a-f]{6})"/>', glass, s)
    return s


def soft(shape, dx, dy, spread, op, steps=5):
    """a soft shadow: without a blur (a blur can't be in what is drawn often, docs/principles.md),
    the shape (a format string taking a growth `g`) laid `steps` times, each a little bigger and
    fainter, moved by (dx, dy); with `BLUR`, the shape once, blurred as much"""
    if HARD:
        return f'<g transform="translate({dx},{dy})" opacity="{op * .7:.3f}">{shape.format(g=0)}</g>'
    if BLUR or BEST:
        fid = f"b{int(spread * 10)}"
        return (f'<defs><filter id="{fid}" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="{spread / 2:.2f}"/></filter></defs>'
                f'<g transform="translate({dx},{dy})" opacity="{op * .8:.3f}" filter="url(#{fid})">{shape.format(g=spread * .3)}</g>')
    return "".join(f'<g transform="translate({dx},{dy})" opacity="{op / steps:.3f}">{shape.format(g=spread * k / steps)}</g>' for k in range(1, steps + 1))


def screen_depth(s, sk):
    """the screen sunk deep in the panel, or set in a chrome ring standing out of it"""
    m = re.search(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="([\d.]+)" rx="2" fill="url\(#gLcd\)"', s)
    if not m:
        return ""
    x, y, w, h = (float(g) for g in m.groups())
    if sk["bezel"] == "chrome":
        ring = f'<rect x="{x - 6}" y="{y - 6}" width="{w + 12}" height="{h + 12}" rx="5" fill="#000" stroke="#000" stroke-width="{{g}}"/>'
        return (soft(ring, .6, 1.8, 3.0, .6)
                + f'<rect x="{x - 6}" y="{y - 6}" width="{w + 12}" height="{h + 12}" rx="5" fill="url(#gChrome)"/>'
                '<defs><linearGradient id="gChrome" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f2f3f4"/>'
                '<stop offset=".45" stop-color="#9ea2a6"/><stop offset=".55" stop-color="#6b6f73"/><stop offset="1" stop-color="#d7dadd"/></linearGradient></defs>')
    return (f'<rect x="{x - 5}" y="{y - 5}" width="{w + 10}" height="{h + 10}" rx="4" fill="#000" opacity=".22"/>'
            f'<path d="M{x - 1},{y + h + 4.6} H{x + w + 1}" stroke="#fff" stroke-opacity=".3"/>')


def badge(s, sk):
    """the name on a badge standing out of the panel: its soft shadow, its bevel"""
    m = re.search(r'<text x="([\d.]+)" y="([\d.]+)" font-size="14"[^>]*>([^<]*)</text>', s)
    if not m or "badge" not in sk:
        return ""
    fill, _ = sk["badge"]
    x, y, name = float(m.group(1)), float(m.group(2)), m.group(3)
    w = BOLD.getlength(name) / 10 + .3 * (len(name) - 1)
    # (a little lower than first drawn, apart from the screen's frame under it: its shadow, straight
    # down as the frames', falls between them, so it stands above the frame, not level with it)
    bx, by, bw, bh = x - 6, y - 13.2, w + 12, 16.0
    blur = ' filter="url(#bS)"' if BEST and BLUR else ""
    return (f'<rect x="{bx}" y="{by + 2.2}" width="{bw}" height="{bh}" rx="2.5" fill="#000" opacity=".65"{blur}/>'
            + f'<rect x="{bx}" y="{by}" width="{bw}" height="{bh}" rx="2.5" fill="{fill}"/>'
            f'<path d="M{bx + 2.5},{by + .6} H{bx + bw - 2.5}" stroke="#fff" stroke-opacity=".35" stroke-width=".8"/>'
            f'<path d="M{bx + 2.5},{by + bh - .5} H{bx + bw - 2.5}" stroke="#000" stroke-opacity=".4" stroke-width=".8"/>')


def knobs_soft(s):
    """the knobs' shadows soft (a hard disc under each first)"""
    def one(m):
        cx, cy, r = float(m.group(1)), float(m.group(2)), float(m.group(3))
        return soft(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#000" stroke="#000" stroke-width="{{g}}"/>', 0, .6, 3.0, .75)
    return re.sub(r'<circle cx="([\d.]+)" cy="([\d.]+)" r="([\d.]+)" fill="#000" opacity="\.5"/>', one, s)


def skin(svg, W, H, k):
    """the common look's mockup made the era's: its colours, then what the era adds under the rest"""
    sk = SKINS[k]
    s = svg
    depth = (frames_ridge(s, sk) if sk.get("ridge") else frames_depth(s, sk) + screen_depth(s, sk)) + badge(s, sk)
    # a knob's pointer, a switch's lit position and its name (amber in the common look)
    s = s.replace(f'stroke="{AMBER}" stroke-width="2.4"', f'stroke="{sk["pointer"]}" stroke-width="2.4"')
    s = s.replace(f'stroke="{AMBER}" stroke-width="2.0"', f'stroke="{sk["pointer"]}" stroke-width="2.0"')
    s = re.sub(rf'(<text[^>]*fill="){AMBER}"', rf'\g<1>{sk["lit"]}"', s)
    # (the frames' bands, outlines and rules, not the jacks' rings: those keep their kind's colour)
    def band(m):
        tag = m.group(0)
        if "a6,6" in tag or 'rx="5.6"' in tag or re.search(r'd="M[\d.]+,[\d.]+ V[\d.]+"', tag):
            for b in BANDS:
                tag = tag.replace(b, sk["band"])
        return tag
    s = re.sub(r"<[^>]+>", band, s)
    # (the frames' outlines and the screen's black bezel: the ridges are those, where it has them)
    if sk.get("ridge"):
        s = re.sub(r'<rect x="[\d.]+" y="[\d.]+" width="[\d.]+" height="92(?:\.0)?" rx="6" fill="none" stroke="rgba\(0,0,0,\.3\)"/>', "", s)
        s = re.sub(r'<rect x="[\d.]+" y="[\d.]+" width="[\d.]+" height="[\d.]+" rx="5\.6" fill="none" stroke="[^"]+" stroke-width="1\.2" opacity="\.9"/>', "", s)
        s = re.sub(r'(<rect x="[\d.]+" y="[\d.]+" width="[\d.]+" height="[\d.]+" rx="3") fill="#0b0c0d"/>', r'\1 fill="none"/>', s, count=1)
    s = (s.replace(BAND_INK, sk["band_ink"]).replace(PRINT, sk["print"]).replace(NAME, sk["name"])
         .replace('fill="url(#gLcd)"', f'fill="{sk["screen"]}"').replace(LCD_INK, sk["screen_ink"]))
    if "badge" in sk:
        s = s.replace(f'fill="{sk["name"]}" text-anchor="start">', f'fill="{sk["badge"][1]}" text-anchor="start">', 1)
    if not HARD:
        s = knobs_soft(s)
    under = ""
    if sk.get("brushed"):
        under += brushed(W, H)
    if sk.get("hammertone"):
        under += hammertone(W, H)
    if sk.get("rim"):
        under += walnut(W, H)
    if BEST:
        # (the light on the panel and the frames, under the controls: they keep their colours)
        light = f'<rect width="{W}" height="{H}" rx="3" fill="url(#gLight)"/>'
        out = BEST_DEFS + under + edge(W, H) + depth + light + screws(W, H) + best(s, W, H)
        # (with the optimisations: the same, its shadows in layers, no blur)
        return out if BLUR else unblur(out)
    return under + edge(W, H) + depth + screws(W, H) + s


KEY_DEFS = ('<defs><linearGradient id="gKey" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2d3034"/>'
            '<stop offset="1" stop-color="#1a1d20"/></linearGradient></defs>')


def new_keys(s):
    """the keys under the screen as the code has them now (ADR 0039, docs/design/keys): each in its
    hole, the row shared evenly (an ON AIR's REMOVE and KEY as wide as each other)"""
    old = re.findall(r'<rect x="([\d.]+)" y="([\d.]+)" width="([\d.]+)" height="14(?:\.0)?" rx="2.5" fill="#1b1c1e" stroke="rgba\(255,255,255,\.18\)"/>', s)
    if not old:
        return s
    y = float(old[0][1])
    x0 = min(float(o[0]) for o in old)
    x1 = max(float(o[0]) + float(o[2]) for o in old)
    s = re.sub(r'<rect x="[\d.]+" y="[\d.]+" width="[\d.]+" height="14(?:\.0)?" rx="2.5" fill="#1b1c1e" stroke="rgba\(255,255,255,\.18\)"/>', "", s)
    # their words, left to right, taken off with them
    labels = []
    def take(m):
        tx = float(m.group(1))
        if x0 <= tx <= x1:
            labels.append((tx, m.group(3)))
            return ""
        return m.group(0)
    s = re.sub(r'<text x="([\d.]+)" y="(9[0-9][\d.]*)"[^>]*>([^<]*)</text>', take, s)
    labels = [t for _, t in sorted(labels)]
    n = max(len(labels), 1)
    kw = (x1 - x0 - 6 * (n - 1)) / n
    row = ""
    for k, label in enumerate(labels):
        kx = x0 + k * (kw + 6)
        row += keys.cap_new(kx, y, kw) + keys.text(kx + kw / 2, y + 9.8, label)
    return KEY_DEFS + s + row


def render(kind, out):
    """`kind`'s mockup as now (`skinned`: its era's), as a PNG; its path"""
    write, black, noise = d.write, d.BLACK, d.NOISE
    global BLUR, BEST
    # (BEST and BLUR: at its best; BEST alone: the same with the optimisations, no blur; HARD:
    # the new colours with the hard shadows the code draws now)
    BLUR, BEST, HARD = out.endswith("blur") or out.endswith("best"), out.endswith("best") or out.endswith("layers"), out.endswith("hard")
    if not out.endswith("now"):
        sk = SKINS[kind]
        d.BLACK, d.NOISE = sk["paint"], sk["noise"]
        d.write = lambda name, W, H, svg: write(name, W, H, skin(new_keys(svg), W, H, kind))
    else:
        d.BLACK = {"wavemaker": "#3a3f46", "ambience": "#2c2540", "on-air": "#3d1a1c"}[kind]
        d.write = lambda name, W, H, svg: write(name, W, H, new_keys(svg))
    try:
        return paint.render(kind, out)
    finally:
        d.write, d.BLACK, d.NOISE = write, black, noise


def main():
    width, y, parts, tmp = 1600.0, 0.0, [], []
    for kind, sk in SKINS.items():
        parts.append(f'<text x="8" y="{y + 26}" font-family="Noto Sans" font-weight="bold" font-size="20" fill="#e6e7e8">{sk["title"]}</text>')
        y += 36
        for when in ("now", "hard", "best"):
            src = render(kind, f"skin-{when}")
            dst = os.path.join(HERE, f".{kind}-{when}.png")
            os.replace(src, dst)
            tmp.append(dst)
            w, h = paint.png_size(dst)
            hh = h * width / w
            label = {"now": "NOW", "layers": "NEW · WITH THE OPTIMISATIONS (SHADOWS IN LAYERS, NO BLUR)", "blur": "NEW · SHADOWS BLURRED", "best": "NEW · AT ITS BEST (NOTHING SPARED)", "hard": "NEW · ITS COLOURS, THE SHADOWS AS THE CODE DRAWS THEM NOW"}[when]
            parts.append(f'<text x="8" y="{y + 16}" font-family="Noto Sans" font-weight="bold" font-size="13" fill="#9a9ca0">{label}</text>')
            parts.append(f'<image href="{dst}" x="0" y="{y + 22}" width="{width}" height="{hh:.1f}"/>')
            y += 22 + hh + 8
        y += 14
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y:.0f}" viewBox="0 0 {width} {y:.0f}"><rect width="{width}" height="{y:.0f}" fill="#17181a"/>{"".join(parts)}</svg>'
    p = os.path.join(HERE, "skins.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, "skins.png"), p], check=True)
    os.remove(p)
    for t in tmp:
        os.remove(t)


if __name__ == "__main__":
    main()
