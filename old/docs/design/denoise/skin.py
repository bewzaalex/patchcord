# DENOISE in a look of its own (2026-12-01), as MIMIC has one (ADR 0038, docs/design/mimic, f.png):
# the style drawn by the maintainer (skin-ref.png): dark gunmetal, cyan, a black glass screen.
#
#   the paint gunmetal; the name light, spaced, a cyan line under it ending in a slash
#   its frame a raised plate (C, 2026-12-01, skin-ref-2.png: no cyan outline): its band on the
#   plate, the rest a well sunk in it, darker; its headings and print light
#   the scope cyan on black: the voice's trace, THRESHOLD dashed, what passes under it
#   its knobs' pointers cyan; the meters, the jacks' rings and the lamps as they are
#   the grille a honeycomb, its holes bigger
#   (A and B: the frame outlined cyan, as first drawn, its edge a plain line: no glows,
#   docs/principles.md)
#
#   A  the screen black glass, its lines light (as drawn: away from ADR 0005's amber LCD)
#   B  the same with the amber screen every device has
#   C  B with the frame raised, no cyan outline
#   D  C sunk in a bezel round the face, its name on a plate of its own along the top, cut
#      slanting at its right, the name wide, three slanting bars after it (skin-ref-3.png); the
#      cut slanting more, its corners rounded, the screen black glass (skin-ref-4.png); the plate
#      one piece with the rim, the face sunk under both, no bars, the name's letters standing on
#      the plate (skin-ref-5.png); HIDE and REMOVE the new keys (docs/design/keys); the name
#      bigger, in the plate's middle up and down, from the screen's left edge, the plate's cut
#      ending before the frame (skin-ref-6.png)
#
#   E  D with its grille slanting slots (skin-ref-7.png): one unit (skin-4.png), two (vents-2u.png:
#      the slots going on from one unit's field into the next one's)
#
#   python3 skin.py   (writes skin.png: A over B; skin-2.png: C; skin-3.png: D; skin-4.png,
#   vents-2u.png: E)
import math
import os
import subprocess

import sys

import denoise as d
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "keys"))
import keys  # noqa: E402
from PIL import ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
PAINT = "#2d3438"
INSIDE = "#202428"          # the frame's inside, darker than the paint
BAND = "#1b1e21"            # its band: dark, no colour
CYAN = "#6cc8dc"
CYAN_DIM = "#2b5a66"
INK = "#e1e3e5"             # the print
RULE = "#3a4046"


def text(x, y, t, size=7.5, anchor="middle", fill=INK, spacing=0.8):
    return d.text(x, y, fill, anchor, t, size, spacing)


def knob(cx, cy, frac, lo, hi, value):
    """a big knob: its scale, the knob, its pointer cyan, its ends and what it is at"""
    r = 14.0
    s = d.ticks(cx, cy, r).replace(d.PRINT, INK)
    s += d.knob(cx, cy, r, frac).replace(d.AMBER, CYAN)
    lx, ly = d.polar(cx, cy, -135, r + 9)
    rx, ry = d.polar(cx, cy, 135, r + 9)
    s += text(lx + 1, ly + 7, lo, 6.5, "end", spacing=0.5) + text(rx - 1, ry + 7, hi, 6.5, "start", spacing=0.5)
    return s + text(cx, d.KEY_Y + 10.8, value, 8, spacing=0.5)


def tag(cx, t):
    return d.tag(cx, t).replace(d.PRINT, INK)


def jack(colour, cx):
    jack_svg = open(os.path.join(d.CODE, "jack.svg")).read()
    return d.jack_pic(jack_svg, colour, cx, d.JACK_Y) + tag(cx, "IN" if colour == d.IN_C else "OUT")


def scope(x, y, w, h):
    """the scope as DENOISE's, its greens and amber cyan"""
    s = d.scope(x, y, w, h, 0.5)
    for old, new in (("#07110a", "#0b0f12"), ("#1d3a25", "#18262c"), ("#2f6a40", CYAN_DIM), ("#9dffb3", "#a8ecf7"),
                     ("#5fbf7a", CYAN), (d.AMBER, CYAN), (d.GREEN, CYAN)):
        s = s.replace(old, new)
    return s


def lamps(x, y):
    return d.lamps(x, y, "OK").replace(d.PRINT, INK)


def honeycomb(x0, x1, y0, y1, r=6.0):
    dx, dy = r * math.sqrt(3) + 2.2, r * 1.5 + 1.9
    path, j, y = "", 0, y0 + r
    while y + r <= y1:
        off = dx / 2 if j % 2 else 0
        x = x0 + r + off
        while x + r <= x1:
            path += "M" + " L".join(f"{x + r * math.cos(math.radians(30 + 60 * k)):.1f},{y + r * math.sin(math.radians(30 + 60 * k)):.1f}" for k in range(6)) + "Z"
            x += dx
        y += dy
        j += 1
    return f'<path d="{path}" fill="none" stroke="rgba(255,255,255,.12)" transform="translate(.4,.9)"/><path d="{path}" fill="#0b0c0d"/>'


WIDE = 1.3                  # D: the name drawn this much wider (an extended face, from Noto Sans)
FONT = ImageFont.truetype("/usr/share/fonts/noto/NotoSans-Bold.ttf", 130)


NAME_SIZE, NAME_SPACING = 16.0, 1.4     # (12.5 first: bigger, 2026-12-02)
RIM = "#3a4046"


def name_w(name):
    return (FONT.getlength(name) / 10 * NAME_SIZE / 13 + NAME_SPACING * (len(name) - 1)) * WIDE


def name_plate(lx, name="DENOISE"):
    """D: the name as letters standing on the plate (skin-ref-5.png): their shadow, their sides
    going down to the plate; the light from the top left (the shadow falls to the bottom right):
    their top left edges catching it, their faces near flat"""
    t = (f'<text transform="translate({{}},{{}}) scale({WIDE},1)" font-size="{NAME_SIZE}" letter-spacing="{NAME_SPACING}" '
         f'font-weight="bold" fill="{{}}">{name}</text>')
    # (from the screen's left edge, as first drawn: centred over it for a while; up and down, the
    # letters with their sides (1.2 down) in the middle of the plate as seen, from the face's top
    # edge to the plate's bottom, 27.5)
    x, y = lx + 2, 27.5 / 2 + (NAME_SIZE * .714 - 1.2) / 2
    # (calmer, 2026-12-02: thinner, a lower shadow, the face near flat; a chrome glint and three
    # layers of sides first, too much)
    s = ('<defs><linearGradient id="gName" x1="0" y1="0" x2="0" y2="1">'
         '<stop offset="0" stop-color="#f3f4f5"/><stop offset="1" stop-color="#d3d7db"/></linearGradient></defs>')
    s += t.format(x + .8, y + 1.1, "#000").replace("<text ", '<text opacity=".3" ')
    s += t.format(x + .35, y + .45, "#62676d")
    # (the edges facing the light: the face drawn white a little up and left, under it)
    s += t.format(x - .25, y - .3, "#ffffff").replace("<text ", '<text opacity=".6" ')
    return s + t.format(x, y, "url(#gName)")


def bezel(W, H, lx, name="DENOISE"):
    """D: a rim round the face and the name's plate along its top, one piece, a little lighter;
    the face sunk inside it, the plate's cut slanting into it, its corners rounded"""
    # (the plate as wide as it may be, whatever the name: its cut ending before the frame)
    slant, r = 24.0, 5.0
    end = d.X0 - 4 - 6
    low = end - slant
    n = math.hypot(slant, 24)
    ux, uy = -slant / n, 24 / n
    # the sunk face's edge: round from below the plate, its cut, along the top, the rest
    well = (f"M3.5,27.5 V{H - 3.5} H{W - 3.5} V3.5 H{end + r:.2f} Q{end:.2f},3.5 {end + r * ux:.2f},{3.5 + r * uy:.2f} "
            f"L{low - r * ux:.2f},{27.5 - r * uy:.2f} Q{low:.2f},27.5 {low - r:.2f},27.5 Z")
    edge = (f"M{end + r * ux:.2f},{3.5 + r * uy:.2f} L{low - r * ux:.2f},{27.5 - r * uy:.2f} "
            f"Q{low:.2f},27.5 {low - r:.2f},27.5 H3.5")
    return (f'<path d="M0,0 H{W} V{H} H0 Z {well}" fill="{RIM}" fill-rule="evenodd"/>'
            f'<path d="{edge}" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="2.4" transform="translate(.4,1.4)"/>'
            f'<path d="{well}" fill="none" stroke="#0d0f11" stroke-width="1"/>'
            f'<path d="{edge}" fill="none" stroke="#fff" stroke-opacity=".14" stroke-width=".8" transform="translate(0,-.9)"/>'
            f'<path d="M1,{H - .6} H{W - 1}" stroke="#000" stroke-opacity=".5"/>')


def screws(W, H):
    """as `denoise.write` draws them: again, over the plate"""
    return "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, H - 12))


KEY_DEFS = ('<defs><linearGradient id="gKey" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2d3034"/>'
            '<stop offset="1" stop-color="#1a1d20"/></linearGradient></defs>')


def ident(lines, amber, plate=False):
    """the name (its cyan line and slash, or D's plate); the screen; HIDE and REMOVE"""
    lx, ly, lw, lh = d.LCD
    if plate:
        s = name_plate(lx)
    else:
        s = text(lx + 2, 23, "DENOISE", 14, "start", "#eceef0", 1.6).replace('font-weight="bold"', 'font-weight="600"')
        # (its line from the name's start under it, rising into a slash after it)
        s += f'<path d="M{lx},28.5 H{lx + 93} L{lx + 104},12" fill="none" stroke="{CYAN}" stroke-width="1.6" stroke-linejoin="round"/>'
    glass, ink = ("url(#gLcd)", "#3a2408") if amber else ("#111416", "#e8ebed")
    s += (f'<rect x="{lx - 2}" y="{ly - 2}" width="{lw + 4}" height="{lh + 4}" rx="3" fill="#0b0c0d"/>'
          f'<rect x="{lx}" y="{ly}" width="{lw}" height="{lh}" rx="2" fill="{glass}"/>'
          f'<g font-family="Noto Sans Mono" fill="{ink}" xml:space="preserve">')
    for k, l in enumerate(lines):
        s += f'<text x="{lx + 7.5}" y="{ly + 13 + 13.5 * k}" font-size="10.5"{" font-weight=\"bold\"" if k == 0 else ""}>{l}</text>'
    s += "</g>"
    # HIDE, then REMOVE: D's the new keys (docs/design/keys)
    if plate:
        return s + KEY_DEFS + keys.row(keys.cap_new, lx + 2, 86, ["REMOVE"])
    s += (f'<rect x="{lx + 2}" y="86" width="22" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
          f'<path d="M{lx + 7},93 q6,-6 12,0 q-6,6 -12,0z" fill="none" stroke="#e6e7e8" stroke-width="1.1"/><circle cx="{lx + 13}" cy="93" r="1.7" fill="#e6e7e8"/>'
          f'<path d="M{lx + 7.5},97.5 L{lx + 18.5},88.5" stroke="#1b1c1e" stroke-width="2.6"/><path d="M{lx + 7.5},97.5 L{lx + 18.5},88.5" stroke="#e6e7e8" stroke-width="1.1"/>'
          f'<rect x="{lx + 30}" y="86" width="{lw - 28}" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
          + text(lx + 30 + (lw - 28) / 2, 95.6, "REMOVE", fill="#e6e7e8"))
    return s


def frame(fx, fw):
    """the frame: its inside darker, the band dark under a line, outlined cyan"""
    y, h = d.FRAME_Y, d.FRAME_H
    return (f'<rect x="{fx}" y="{y}" width="{fw}" height="{h}" rx="6" fill="{INSIDE}"/>'
            f'<path d="M{fx},{y + 18} V{y + 6} a6,6 0 0 1 6,-6 H{fx + fw - 6} a6,6 0 0 1 6,6 V{y + 18} Z" fill="{BAND}"/>'
            f'<path d="M{fx},{y + 18.5} H{fx + fw}" stroke="{RULE}"/>'
            f'<rect x="{fx + .6}" y="{y + .6}" width="{fw - 1.2}" height="{h - 1.2}" rx="5.6" fill="none" stroke="{CYAN}" stroke-width="1.2"/>')


def plate(fx, fw):
    """the frame raised: a plate a little lighter than the paint, lit along its top, a shadow under
    it; its band on the plate, the rest a well sunk in it (dark at its top edge, lit at its bottom)"""
    y, h = d.FRAME_Y, d.FRAME_H
    wx, wy, ww, wh = fx + 4, y + 19, fw - 8, h - 23
    return (f'<rect x="{fx + .5}" y="{y + 1.8}" width="{fw}" height="{h}" rx="7" fill="#000" opacity=".45"/>'
            f'<rect x="{fx}" y="{y}" width="{fw}" height="{h}" rx="7" fill="#3c4248" stroke="#121416" stroke-width=".9"/>'
            f'<path d="M{fx + 7},{y + .9} H{fx + fw - 7}" stroke="#fff" stroke-opacity=".22" stroke-width=".9"/>'
            f'<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="5" fill="#23282c"/>'
            f'<path d="M{wx + 5},{wy + .6} H{wx + ww - 5}" stroke="#000" stroke-opacity=".6" stroke-width="1.2"/>'
            f'<path d="M{wx + 5},{wy + wh + .5} H{wx + ww - 5}" stroke="#fff" stroke-opacity=".14" stroke-width=".8"/>')


def rule(x):
    return f'<path d="M{x},32 V94" stroke="{RULE}" stroke-width="1.2"/>'


SLOT_W, SLOT_PITCH, SLOT_IN = 4.6, 14.0, 3.0   # E: a slot's width, the slots' step across, its ends from the field's edge


def diagonal(rects):
    """E: the grille as slots slanting up to the right at 45° (skin-ref-7.png) over a field made of
    `rects` (x0, y0, x1, y1), one beside or under the other: each slot a line x + y = c on the
    face's own grid, cut where it leaves the field, so a slot going out of a unit's field at its
    bottom goes on in the next one's; its ends round, `SLOT_IN` in from the edge; a piece too short
    for a slot a round hole"""
    lo = min(r[0] + r[1] for r in rects)
    hi = max(r[2] + r[3] for r in rects)
    path, dots = "", ""
    c = math.ceil(lo / SLOT_PITCH) * SLOT_PITCH
    end = SLOT_W / 2 + SLOT_IN
    while c <= hi:
        # where the line is in each rect (by x), then joined where they touch
        spans = sorted((max(x0, c - y1), min(x1, c - y0)) for x0, y0, x1, y1 in rects if max(x0, c - y1) < min(x1, c - y0))
        merged = []
        for a, b in spans:
            if merged and a <= merged[-1][1] + 0.01:
                merged[-1][1] = max(merged[-1][1], b)
            else:
                merged.append([a, b])
        for a, b in merged:
            a2, b2 = a + end, b - end
            if b2 > a2:
                path += f"M{a2:.2f},{c - a2:.2f} L{b2:.2f},{c - b2:.2f}"
            elif b - a > SLOT_W * .9:
                m = (a + b) / 2
                dots += f'<circle cx="{m:.2f}" cy="{c - m:.2f}" r="{SLOT_W * .4:.2f}"/>'
        c += SLOT_PITCH
    return (f'<path d="{path}" fill="none" stroke="#fff" stroke-opacity=".12" stroke-width="{SLOT_W}" stroke-linecap="round" transform="translate(.4,.9)"/>'
            f'<g fill="#fff" fill-opacity=".12" transform="translate(.4,.9)">{dots}</g>'
            f'<path d="{path}" fill="none" stroke="#08090a" stroke-width="{SLOT_W}" stroke-linecap="round"/>'
            f'<g fill="#08090a">{dots}</g>')


def face(amber, raised=False, sunk=False, slots=False):
    x = d.X0
    fx = x - 4
    body = jack(d.IN_C, x + 31)
    x += 62
    mt, mw = d.meter(x, 1, 8)
    body += mt
    x += mw + 6
    body += rule(x)
    sx, sw = x + 10, 266.0
    body += scope(sx, 32, sw, 38)
    body += d.key_hole(sx, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx, d.KEY_Y + 1, 44, d.KEY_H, "BYPASS", "gM", False)
    body += d.key_hole(sx + 50, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx + 50, d.KEY_Y + 1, 44, d.KEY_H, "LEARN", "gS", False)
    body += lamps(sx + 104, d.KEY_Y + 8)
    x = sx + sw + 10
    body += rule(x)
    heads = [(fx + 9, "RNNOISE", "start"), (sx + sw / 2, "THRESHOLD", "middle")]
    for k, (name, frac, lo, hi, value) in enumerate((("HOLD", .2, "0", "1 s", "200 ms"), ("RANGE", 0, "−∞", "0", "−60 dB"), ("MIX", 1, "DRY", "WET", "100%"))):
        cx = x + 45 + 90 * k
        body += knob(cx, 50, frac, lo, hi, value)
        heads.append((cx, name, "middle"))
    x += 270
    body += rule(x)
    body += jack(d.OUT_C, x + 31)
    x += 62
    mt, mw = d.meter(x, 1, 5)
    body += mt
    x += mw + 8
    fw = x - fx
    W = x + 220
    out = (plate(fx, fw) if raised else frame(fx, fw)) + body
    for hx, word, anchor in heads:
        out += text(hx, d.FRAME_Y + 13, word, 9, anchor, spacing=1.2)
    if slots:
        out += diagonal([(x + 12, d.FRAME_Y, W - 30, d.FRAME_Y + d.FRAME_H)])
    else:
        out += honeycomb(x + 12, W - 30, d.FRAME_Y + 1, d.FRAME_Y + d.FRAME_H - 1)
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  NO LINKS"]
    if sunk:
        return W, bezel(W, d.H, d.LCD[0]) + ident(lines, amber, True) + screws(W, d.H) + out
    return W, ident(lines, amber) + out


def main():
    black = d.BLACK
    d.BLACK = PAINT
    rows = []
    for k, amber in enumerate((False, True)):
        W, svg = face(amber)
        name = f"skin-{k}"
        d.write(name, W, d.H, svg)
        rows.append((os.path.join(d.HERE, f"{name}.png"), W))
    d.BLACK = black
    width = 1600.0
    parts, y = [], 0.0
    for (path, W), title in zip(rows, ("A · the screen black glass, its lines light", "B · the amber screen kept (ADR 0005)")):
        hh = (d.H + 4) * width / (W + 4)
        parts.append(f'<text x="8" y="{y + 26}" font-family="Noto Sans" font-weight="bold" font-size="20" fill="#e6e7e8">{title}</text>')
        parts.append(f'<image href="{path}" x="0" y="{y + 36}" width="{width}" height="{hh:.1f}"/>')
        y += 36 + hh + 14
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y:.0f}" viewBox="0 0 {width} {y:.0f}"><rect width="{width}" height="{y:.0f}" fill="#17181a"/>{"".join(parts)}</svg>'
    p = os.path.join(HERE, "skin.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, "skin.png"), p], check=True)
    os.remove(p)
    for path, _ in rows:
        os.remove(path)
    # C: the frame raised
    d.BLACK = PAINT
    W, svg = face(True, raised=True)
    d.write("skin-2", W, d.H, svg)
    d.BLACK = black
    os.replace(os.path.join(d.HERE, "skin-2.png"), os.path.join(HERE, "skin-2.png"))
    # D: sunk in its bezel, its name on a plate
    d.BLACK = "#272c30"
    W, svg = face(False, raised=True, sunk=True)
    d.write("skin-3", W, d.H, svg)
    d.BLACK = black
    os.replace(os.path.join(d.HERE, "skin-3.png"), os.path.join(HERE, "skin-3.png"))
    # E: D with its grille slanting slots, one unit, then two (the field an L, the slots on
    # through both)
    d.BLACK = "#272c30"
    W, svg = face(False, raised=True, sunk=True, slots=True)
    d.write("skin-4", W, d.H, svg)
    os.replace(os.path.join(d.HERE, "skin-4.png"), os.path.join(HERE, "skin-4.png"))
    two_units()
    d.BLACK = black


def two_units():
    """E on two units, its frame torn between them (its pieces short of the face's right): the
    grille right of the frame on the first unit, wider on the second, one field"""
    W, H, U = 760.0, 2 * d.H, d.H
    top, low = (380.0, W - 30), (520.0, W - 30)
    s = bezel(W, H, d.LCD[0]) + ident(["EFFECT             RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  NO LINKS"], False, True) + screws(W, H)
    s += plate(d.X0 - 4, top[0] - 12 - (d.X0 - 4)) + f'<g transform="translate(0,{U})">{plate(40, low[0] - 12 - 40)}</g>'
    y0, y1 = d.FRAME_Y, d.FRAME_Y + d.FRAME_H
    rects = [(top[0], y0, top[1], y1), (low[0], U + y0, low[1], U + y1), (max(top[0], low[0]), y1 - 1, W - 30, U + y0 + 1)]
    s += diagonal(rects)
    d.write("vents-2u", W, H, s)
    os.replace(os.path.join(d.HERE, "vents-2u.png"), os.path.join(HERE, "vents-2u.png"))


if __name__ == "__main__":
    main()
