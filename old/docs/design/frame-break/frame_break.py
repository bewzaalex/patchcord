# A frame split over two units (2026-11-30). A frame is a node, and stays one (ADR 0014): when a
# frame is wider than its unit has room for, the frame goes on into the next unit instead of
# becoming two frames.
#
# - A frame is made of blocks: its jacks (a port's jacks and its meter), a scope, a row of knobs. A
#   block is never cut: it goes on to the next unit whole.
# - A frame goes from left to right. What doesn't fit at the right goes down to the next unit, at
#   its left. Where it breaks, its edge is torn, as paper: a line in the frame's colour, the same
#   rip on both parts, so the eye joins them.
# - Rules: a frame whole is better than a frame torn, and no small tails on the next unit. A face
#   that takes two units anyway, whose frame fits only in part on the first but whole on the
#   second, has it whole on the second. A frame is torn only where keeping it whole would make the
#   face taller.
#
# Drawn with the denoise mockups' pieces (../denoise/denoise.py), on DENOISE as variant G with
# RANGE and the knobs' names on the band (docs/design/denoise):
#   A  DENOISE in a rack too narrow for it: the first unit its name and screen, IN and the scope;
#      the second its knobs and OUT; the rip a zigzag
#   B  the same, the rip as torn paper (uneven)
#   rules.png  the rules on plain frames: a frame torn with a small tail on the second unit
#      (wrong); whole on the second unit, the face two units either way (right); torn where whole
#      it would take a third unit (right)
#
#   python3 frame_break.py   (writes a.png, b.png, rules.png next to it; needs rsvg-convert)
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

U = 110.0                     # face::RACK_U: a unit's height in the rack
GREEN, GREEN_INK = "#427935", "#f3efe6"   # a recording stream's frame (the node is Stream/Input/Audio)
EDGE = 30.0                   # a face's ear and pad: where the second unit's frames start


def rip(style, seed=3):
    """The rip's offsets down the frame's height (y, dx), the same for both parts."""
    pts = []
    y, k = 0.0, 0
    rnd = random.Random(seed)
    while y <= d.FRAME_H:
        if style == "a":
            dx = 2.4 if k % 2 else -2.4
            y += 4.0
        else:
            dx = rnd.uniform(-3.2, 3.2)
            y += rnd.uniform(1.6, 4.2)
        pts.append((min(y, d.FRAME_H), dx))
        k += 1
    return [(0.0, 0.0)] + pts


def part(fx, fw, oy, cut_left, cut_right, style, band=GREEN):
    """A frame's part on a unit: its outline (rounded where whole, ripped where cut) and its band,
    clipped to it."""
    y0, h = d.FRAME_Y + oy, d.FRAME_H
    r = rip(style)
    right = [(fx + fw + dx, y0 + y) for y, dx in r] if cut_right else None
    left = [(fx + dx, y0 + y) for y, dx in reversed(r)] if cut_left else None
    p = f"M{fx + (0 if cut_left else 6)},{y0} H{fx + fw - (0 if cut_right else 6)} "
    p += " ".join(f"L{x:.2f},{y:.2f}" for x, y in right) + " " if right else f"a6,6 0 0 1 6,6 V{y0 + h - 6} a6,6 0 0 1 -6,6 "
    p += f"H{fx + (0 if cut_left else 6)} "
    p += " ".join(f"L{x:.2f},{y:.2f}" for x, y in left) + " Z" if left else f"a6,6 0 0 1 -6,-6 V{y0 + 6} a6,6 0 0 1 6,-6 Z"
    cid = f"c{int(fx)}_{int(oy)}"
    return (f'<clipPath id="{cid}"><path d="{p}"/></clipPath>'
            f'<rect x="{fx - 5}" y="{y0}" width="{fw + 10}" height="18" fill="{band}" clip-path="url(#{cid})"/>'
            f'<path d="M{fx - 5},{y0 + 18.5} H{fx + fw + 5}" stroke="rgba(0,0,0,.35)" clip-path="url(#{cid})"/>'
            f'<path d="{p}" fill="none" stroke="{band}" stroke-width="1.4" stroke-linejoin="round" opacity=".95"/>')


def at(x, oy, svg):
    return f'<g transform="translate({x},{oy})">{svg}</g>'


# --- DENOISE's blocks, each drawn from x = 0 on a unit: (svg, width, the band's words over it) ---

def b_in(jack):
    s, _ = d.mult(jack, d.IN_C, 0, "IN")
    m, mw = d.meter(110, 1, 8)
    return s + m, 110 + mw + 8, []


def b_scope():
    sx, sw = 10.0, 266.0
    s = d.scope(sx, 32, sw, 38, 0.5)
    s += d.key_hole(sx, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx, d.KEY_Y + 1, 44, d.KEY_H, "BYPASS", "gM", False)
    s += d.key_hole(sx + 50, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx + 50, d.KEY_Y + 1, 44, d.KEY_H, "LEARN", "gS", False)
    s += d.lamps(sx + 104, d.KEY_Y + 8, "OK")
    # (THRESHOLD on the band over the scope, as the knobs' names over them: 2026-11-30)
    return s, sx + sw + 12, [(sx + sw / 2, "THRESHOLD")]


def b_knobs():
    s, heads = "", []
    for kx, f, lo, hi, name, value in [(34, .2, "0", "1 s", "HOLD", "200 ms"), (98, 0.0, "−∞", "0", "RANGE", "−∞ dB"), (162, 1.0, "DRY", "WET", "MIX", "100%")]:
        s += d.plain_knob(kx, 50, 14, f, lo, hi, "", value)
        heads.append((kx, name))
    return s, 200, heads


def b_out(jack):
    s, _ = d.mult(jack, d.OUT_C, 0, "OUT")
    m, mw = d.meter(110, 1, 5)
    return s + m, 110 + mw + 8, []


def rule_at(x, oy):
    return f'<path d="M{x},{32 + oy} V{94 + oy}" stroke="{GREEN}" stroke-width="1.2" stroke-opacity=".9"/>'


def vents(x0, x1, oy):
    """the face's honeycomb where a unit has nothing to show"""
    if x1 - x0 < 20:
        return ""
    return f'<rect x="{x0}" y="{oy + 8}" width="{x1 - x0}" height="{d.FRAME_H}" rx="3" fill="url(#hex)"/>'


def face(blocks, W, units, cuts, style, name="RNNOISE"):
    """Lays `blocks` (each its svg, width, heads) out over `units`: `cuts[i]` is the unit block i
    goes on. Returns the face's svg."""
    jack = open(os.path.join(d.CODE, "jack.svg")).read()
    out, frames = "", ""
    by_unit = {}
    for i, u in enumerate(cuts):
        by_unit.setdefault(u, []).append(i)
    for u, idx in sorted(by_unit.items()):
        oy = u * U
        x = d.X0 if u == 0 else EDGE
        fx = x - 4
        for n, i in enumerate(idx):
            svg, w, heads = blocks[i]
            if n > 0:
                out += rule_at(x - 2, oy)
            out += at(x, oy, svg)
            for hx, word in heads:
                frames += d.text(x + hx, d.FRAME_Y + oy + 13, GREEN_INK, "middle", word, 9, 1.2)
            x += w
        first, last = idx[0] == 0, idx[-1] == len(blocks) - 1
        frames = part(fx, x - fx + 2, oy, not first, not last, style) + frames
        if first:
            frames += d.text(fx + 9, d.FRAME_Y + oy + 13, GREEN_INK, "start", name, 9, 1.2)
        out += vents(x + 12, W - EDGE, oy)
    del jack
    return frames + out


def write(name, W, units, body, lines):
    HH = units * U - (U - d.H)
    geo = __import__("json").load(open(os.path.join(d.CODE, "geo.json")))
    screws = "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, HH - 12))
    ident = d.ident_svg(lines)
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * d.SCALE}" height="{(HH + 4) * d.SCALE}" viewBox="-2 -2 {W + 4} {HH + 4}" font-family="Noto Sans">
<defs>{geo["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient>
<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(d.ASSETS, "noise.png")}" width="128" height="128"/></pattern>
<pattern id="hex" width="7" height="12.12" patternUnits="userSpaceOnUse"><rect width="7" height="12.12" fill="#1a1b1d"/><circle cx="3.5" cy="3.03" r="2.6" fill="#0a0a0b"/><circle cx="0" cy="9.09" r="2.6" fill="#0a0a0b"/><circle cx="7" cy="9.09" r="2.6" fill="#0a0a0b"/></pattern>
</defs>
<rect x="-2" y="-2" width="{W + 4}" height="{HH + 4}" fill="#17181a"/>
<rect width="{W}" height="{HH}" rx="3" fill="{d.BLACK}"/><rect width="{W}" height="{HH}" rx="3" fill="url(#noise)" opacity="{d.NOISE}"/>
{screws}{ident}{body}
</svg>'''
    out = os.path.join(HERE, f"{name}.svg")
    with open(out, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{name}.png"), out], check=True)
    os.remove(out)


def denoise(style):
    jack = open(os.path.join(d.CODE, "jack.svg")).read()
    blocks = [b_in(jack), b_scope(), b_knobs(), b_out(jack)]
    # a rack 760 wide: the first unit has room for IN and the scope after the name and screen,
    # the knobs and OUT go on into the second
    W = 760.0
    body = face(blocks, W, 2, [0, 0, 1, 1], style)
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"]
    write(style, W, 2, body, lines)


# --- the rules, on plain frames ---

def plain_frame(w, label, band="#bb5a2a"):
    """a plain frame's block: its jacks drawn as a row of dark holes, its width"""
    s = "".join(f'<circle cx="{24 + 48 * k}" cy="{d.JACK_Y}" r="13" fill="{band}"/><circle cx="{24 + 48 * k}" cy="{d.JACK_Y}" r="8" fill="#0c0c0d"/>' for k in range(int((w - 10) // 48)))
    s += d.tag(w / 2, label)
    return s, w, []


def rules():
    """Three faces, each two units: a frame whole on the second unit (right), not torn with a tail
    (wrong); and one torn where whole it would need a third unit."""
    W = 760.0
    body, y = "", 0.0
    rows = []
    # 1. the face is two units anyway (a frame on the second already); the next frame would fit
    #    on the first only in part: whole on the second
    rows.append(("WRONG: OUTPUT 2 torn, a small tail of it on the second unit", [(200, "OUT"), (230, "OUT"), (110, "OUT"), (110, "OUT")], [0, 0, 1, 1], [("OUTPUT 1", [0]), ("OUTPUT 2", [1, 2]), ("OUTPUT 3", [3])]))
    rows.append(("RIGHT: OUTPUT 2 whole on the second unit (two units either way)", [(200, "OUT"), (230, "OUT"), (110, "OUT"), (110, "OUT")], [0, 1, 1, 1], [("OUTPUT 1", [0]), ("OUTPUT 2", [1, 2]), ("OUTPUT 3", [3])]))
    rows.append(("RIGHT: OUTPUT 2 torn, for whole it would need a third unit", [(200, "OUT"), (230, "OUT"), (260, "OUT"), (220, "OUT")], [0, 0, 1, 1], [("OUTPUT 1", [0]), ("OUTPUT 2", [1, 2, 3])]))
    out = ""
    for k, (caption, sizes, units, frames) in enumerate(rows):
        oy0 = k * (2 * U + 40)
        g = ""
        blocks = [plain_frame(w, lab) for w, lab in sizes]
        for fname, idx in frames:
            # the frame's blocks, by unit
            per = {}
            for i in idx:
                per.setdefault(units[i], []).append(i)
            for u, ii in per.items():
                pass
        # lay out per unit, left to right
        xs = {}
        cur = {0: d.X0, 1: EDGE}
        for i, u in enumerate(units):
            xs[i] = (cur[u], u)
            cur[u] += blocks[i][1] + (10 if any(i == f[1][-1] for f in frames) else 0)
        for fname, idx in frames:
            per = {}
            for i in idx:
                per.setdefault(units[i], []).append(i)
            first_u = units[idx[0]]
            for u, ii in sorted(per.items()):
                fx = xs[ii[0]][0] - 4
                fw = xs[ii[-1]][0] + blocks[ii[-1]][1] - fx + 2
                g += part(fx, fw, u * U + oy0, u != first_u, u != units[idx[-1]], "b", band="#bb5a2a")
                if u == first_u:
                    g += d.text(fx + 9, d.FRAME_Y + u * U + oy0 + 13, GREEN_INK, "start", fname, 9, 1.2)
                for n, i in enumerate(ii):
                    if n:
                        g += f'<path d="M{xs[i][0] - 2},{32 + u * U + oy0} V{94 + u * U + oy0}" stroke="#bb5a2a" stroke-width="1.2"/>'
                    g += at(xs[i][0], u * U + oy0, blocks[i][0])
        panel = (f'<rect y="{oy0}" width="{W}" height="{2 * U - (U - d.H)}" rx="3" fill="{d.BLACK}"/><rect y="{oy0}" width="{W}" height="{2 * U - (U - d.H)}" rx="3" fill="url(#noise)" opacity="{d.NOISE}"/>'
                 + at(0, oy0, re.sub(r'<rect x="[\d.]+" y="86"[^>]*/><text[^>]*>REMOVE</text>', "", d.ident_svg([f"APP{' ' * 16}RUNNING", "STEREO", "1 NODE  8 PORTS  NO LINKS"]).replace("DENOISE", "PLAYER", 1))))
        cap = d.text(0, oy0 - 8, "#d5d7d9", "start", caption, 10, 0.6)
        out += cap + panel + g
        y = oy0 + 2 * U
    HH = y
    geo = __import__("json").load(open(os.path.join(d.CODE, "geo.json")))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * d.SCALE}" height="{(HH + 24) * d.SCALE}" viewBox="-2 -22 {W + 4} {HH + 24}" font-family="Noto Sans">
<defs>{geo["glass"]}<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(d.ASSETS, "noise.png")}" width="128" height="128"/></pattern>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient></defs>
<rect x="-2" y="-22" width="{W + 4}" height="{HH + 24}" fill="#17181a"/>{out}</svg>'''
    p = os.path.join(HERE, "rules.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, "rules.png"), p], check=True)
    os.remove(p)


if __name__ == "__main__":
    denoise("a")
    denoise("b")
    rules()
