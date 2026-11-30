# Adding a unit from the rack (2026-11-30): an empty slot at the rack's bottom, under its last
# device, as a blank panel in a real rack: ADD UNIT printed on it, and what can go there. A unit
# made comes where the slot was (the slot moves down under it). A, B and C are what is on the
# blank; each drawn under a device, in the rack's width.
#   A  a row of keys, one a unit, each with its name (WAVEMAKER, DENOISE), as PROFILE's keys
#   B  one key, ADD UNIT ▾, its list open over it: each unit's name and a line of what it does
#   C  a card for each unit: a little picture of its face (a wave, a scope), its name, a line of
#      what it does; the whole card a key
#
#   D  B chosen (2026-11-30), but not as a device: the rack's first free unit as it is (its
#      rails, the dark between them), its outline in a few dashed lines, and one key in it, ADD
#      DEVICE ▾, its list over it (d.png closed, d-open.png open)
#
#   python3 add_unit.py   (writes a.png … d-open.png next to it; needs rsvg-convert)
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

U = 110.0
W = 1000.0
PLATE = "#2a2b2e"          # the blank: a dark grey plate, not a device's paint
PRINT = "#c9cbcf"
UNITS = [("WAVEMAKER", "a sine, square or saw, or noise: to test where sound goes"),
         ("DENOISE", "takes the noise out of a microphone (rnnoise)")]


def screws(x0, x1, y0, y1):
    return "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (x0 + 16, x1 - 16) for sy in (y0 + 12, y1 - 12))


def dark_key(x, y, w, label, h=14.0):
    """a dark key as PROFILE ▾ and REMOVE"""
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
            + d.text(x + w / 2, y + h / 2 + 2.8, "#e6e7e8", "middle", label))


def device_above():
    """the rack's last device, its lower edge: a plain black unit (only its bottom shows)"""
    return (f'<rect x="0" y="0" width="{W}" height="{d.H}" rx="3" fill="{d.BLACK}"/><rect x="0" y="0" width="{W}" height="{d.H}" rx="3" fill="url(#noise)" opacity="{d.NOISE}"/>'
            + screws(0, W, 0, d.H) + d.text(38, 23, "#f3f4f5", "start", "MUSIC PLAYER", 14, 0.3))


def blank(y, inner):
    """the empty slot: a blank plate, its ears' screws, ADD UNIT printed at its left"""
    return (f'<g transform="translate(0,{y})"><rect x="0" y="0" width="{W}" height="{d.H}" rx="3" fill="{PLATE}"/><rect x="0" y="0" width="{W}" height="{d.H}" rx="3" fill="url(#noise)" opacity=".5"/>'
            + screws(0, W, 0, d.H)
            + d.text(38, 23, PRINT, "start", "ADD UNIT", 14, 0.3)
            + d.text(38, 40, "#8d9095", "start", "an empty slot: what goes in it comes here", 7, 0.4)
            + inner + "</g>")


def a():
    s = ""
    x = 38.0
    for name, _ in UNITS:
        w = len(name) * 6.2 + 26
        s += dark_key(x, 60, w, name, 18)
        x += w + 8
    return s


def b():
    s = dark_key(38, 60, 120, "ADD UNIT ▾", 18)
    # its list, open over the key (as PROFILE's list: a dark card, a row a unit)
    lx, ly, lw, rh = 38.0, -64.0, 330.0, 30.0
    s += f'<rect x="{lx}" y="{ly}" width="{lw}" height="{rh * len(UNITS) + 8}" rx="5" fill="#232427" stroke="#0b0b0c"/>'
    for i, (name, what) in enumerate(UNITS):
        ry = ly + 4 + i * rh
        if i == 0:
            s += f'<rect x="{lx + 3}" y="{ry}" width="{lw - 6}" height="{rh}" rx="3" fill="#33353a"/>'
        s += d.text(lx + 12, ry + 13, "#e6e7e8", "start", name, 9, 0.6)
        s += d.text(lx + 12, ry + 24, "#8d9095", "start", what, 6.5, 0.3)
    return s


def c():
    s = ""
    x = 240.0
    for i, (name, what) in enumerate(UNITS):
        w = 300.0
        s += f'<rect x="{x}" y="14" width="{w}" height="80" rx="5" fill="#1b1c1e" stroke="rgba(255,255,255,.14)"/>'
        # a little picture of its face: a wave, or a scope with its trace
        px, py = x + 12, 26.0
        s += f'<rect x="{px}" y="{py}" width="70" height="44" rx="3" fill="#07110a" stroke="#0b0c0d"/>'
        if i == 0:
            import math
            pts = " ".join(f"{px + 4 + 62 * k / 40:.1f},{py + 22 - 14 * math.sin(k / 40 * 4 * math.pi):.1f}" for k in range(41))
            s += f'<polyline points="{pts}" fill="none" stroke="#ffb02e" stroke-width="1.4"/>'
        else:
            import random
            rnd = random.Random(3)
            pts = " ".join(f"{px + 4 + 62 * k / 40:.1f},{py + 34 - (26 if 12 < k < 28 else 3) * rnd.uniform(.6, 1):.1f}" for k in range(41))
            s += f'<polyline points="{pts}" fill="none" stroke="#9dffb3" stroke-width="1.1"/><path d="M{px + 2},{py + 18} h66" stroke="#ffb02e" stroke-dasharray="3 2"/>'
        s += d.text(px + 84, py + 14, "#e6e7e8", "start", name, 11, 0.6)
        s += d.text(px + 84, py + 30, "#8d9095", "start", what.split(":")[0], 6.5, 0.3)
        if ":" in what:
            s += d.text(px + 84, py + 40, "#8d9095", "start", what.split(":")[1].strip(), 6.5, 0.3)
        s += d.text(x + w - 12, py + 62, PRINT, "end", "ADD ›", 8, 0.6)
        x += w + 14
    return s


def write(name, inner, extra_top=0.0):
    geo = __import__("json").load(open(os.path.join(d.CODE, "geo.json")))
    top = -extra_top
    HH = 2 * U - (U - d.H)
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * d.SCALE}" height="{(HH - top + 4) * d.SCALE}" viewBox="-2 {top - 2} {W + 4} {HH - top + 4}" font-family="Noto Sans">
<defs>{geo["glass"]}<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(d.ASSETS, "noise.png")}" width="128" height="128"/></pattern></defs>
<rect x="-2" y="{top - 2}" width="{W + 4}" height="{HH - top + 4}" fill="#17181a"/>
{device_above()}{blank(U, inner)}
</svg>'''
    p = os.path.join(HERE, f"{name}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{name}.png"), p], check=True)
    os.remove(p)


def rails(y0, units):
    """the rack's rails at its sides, their square holes, three a unit (as the code draws them)"""
    s = ""
    for x in (0.0, W - 26.0):
        s += f'<rect x="{x}" y="{y0}" width="26" height="{units * U}" fill="#202124"/>'
        for u in range(units):
            for k in range(3):
                hy = y0 + u * U + 18 + k * 34
                s += f'<rect x="{x + 7}" y="{hy}" width="12" height="12" rx="1.5" fill="#0d0e0f"/>'
            s += f'<path d="M{x},{y0 + u * U} h26" stroke="#4a4c50" stroke-width="1"/>'
    return s


def free_unit(y, open_):
    """D: the free unit: the dark of the rack between its rails, the unit's outline dashed, a few
    lines, ADD DEVICE ▾ in the middle"""
    x0, x1 = 30.0, W - 30.0
    s = (f'<rect x="{x0}" y="{y + 4}" width="{x1 - x0}" height="{d.H - 8}" rx="4" fill="none" stroke="#4a4c50" stroke-width="1.2" stroke-dasharray="6 5"/>')
    # (a few lines across it, as a slot's guide: where a device's ears and middle would be)
    for gx in (x0 + 40, x1 - 40):
        s += f'<path d="M{gx},{y + 14} v{d.H - 28}" stroke="#3a3c40" stroke-width="1" stroke-dasharray="2 4"/>'
    kw = 150.0
    kx, ky = (W - kw) / 2, y + d.H / 2 - 10
    s += dark_key(kx, ky, kw, "ADD DEVICE ▾", 20)
    if open_:
        lw, rh = 330.0, 30.0
        lx, ly = (W - lw) / 2, ky - 8 - (rh * len(UNITS) + 8)
        s += f'<rect x="{lx}" y="{ly}" width="{lw}" height="{rh * len(UNITS) + 8}" rx="5" fill="#232427" stroke="#0b0b0c"/>'
        for i, (name, what) in enumerate(UNITS):
            ry = ly + 4 + i * rh
            if i == 0:
                s += f'<rect x="{lx + 3}" y="{ry}" width="{lw - 6}" height="{rh}" rx="3" fill="#33353a"/>'
            s += d.text(lx + 12, ry + 13, "#e6e7e8", "start", name, 9, 0.6)
            s += d.text(lx + 12, ry + 24, "#8d9095", "start", what, 6.5, 0.3)
    return s


def write_free(name, open_):
    geo = __import__("json").load(open(os.path.join(d.CODE, "geo.json")))
    HH = 3 * U
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * d.SCALE}" height="{(HH + 4) * d.SCALE}" viewBox="-2 -2 {W + 4} {HH + 4}" font-family="Noto Sans">
<defs>{geo["glass"]}<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(d.ASSETS, "noise.png")}" width="128" height="128"/></pattern></defs>
<rect x="-2" y="-2" width="{W + 4}" height="{HH + 4}" fill="#17181a"/>
{rails(0, 3)}{device_above()}{free_unit(U, open_)}
</svg>'''
    p = os.path.join(HERE, f"{name}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{name}.png"), p], check=True)
    os.remove(p)


if __name__ == "__main__":
    write_free("d", False)
    write_free("d-open", True)
    write("a", a())
    write("b", b())
    write("c", c())
