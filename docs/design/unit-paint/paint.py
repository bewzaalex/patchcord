# A paint of its own for each kind of device Patchcord makes (2026-11-30): WAVEMAKER, AMBIENCE,
# DENOISE and ON AIR wore a program's black, so they were hard to find in the rack. Five paints
# for each, chosen with its frames' colours (the jacks and the bands must stand out, and all of
# it go together) and apart from the paints there are (hardware navy #2b3950, a program's black
# #232427, PipeWire's own olive #45512f), the light print kept (#d5d7d9). Each drawn as its own
# mockup, only the paint changed.
#
#   WAVEMAKER  its frame TONE a playback stream's brown (#bb5a2a): cool paints against it
#   AMBIENCE   its frame NATURE brown too: paints of nature, not brown
#   DENOISE    its frame RNNOISE a recording stream's green (#427935): reds and violets
#   MIMIC      its frame VOICE the same green: warm paints, and away from the units' five
#   ON AIR     its frames TX blue (#2f6fa8) and NOTICE brown: paints between the two
#
#   python3 paint.py   (writes wavemaker.png, ambience.png, denoise.png, on-air.png next to it:
#   five rows each, its paint named)
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DESIGN = os.path.join(HERE, "..")
for sub in ("denoise", "testtone", "ambience", "on-air", "mimic"):
    sys.path.insert(0, os.path.join(DESIGN, sub))
import denoise as d  # noqa: E402
import waves  # noqa: E402
import ambience  # noqa: E402
import on_air  # noqa: E402
import mimic  # noqa: E402

PAINTS = {
    "wavemaker": [("TEAL", "#1d3a3c"), ("SLATE", "#3a3f46"), ("AUBERGINE", "#2f2438"), ("FOREST", "#1f3527"), ("WARM GREY", "#3d3935")],
    "ambience": [("FOREST", "#1d3424"), ("SEA", "#17383d"), ("DUSK", "#2c2540"), ("STONE", "#3b3e43"), ("DEEP WATER", "#142b3a")],
    "denoise": [("BURGUNDY", "#3f1d25"), ("AUBERGINE", "#2d2140"), ("GRAPHITE", "#37302b"), ("PETROL", "#1a3340"), ("RUST", "#4a2a1e")],
    "on-air": [("MAROON", "#3d1a1c"), ("PLUM", "#331f34"), ("CHARCOAL", "#35302b"), ("BOTTLE", "#1d3127"), ("DEEP TEAL", "#193536")],
    # (2026-12-01) its frame green as DENOISE's: apart from the five there are now (slate, dusk,
    # petrol, maroon too)
    "mimic": [("RUST", "#4a2a1e"), ("ESPRESSO", "#33261f"), ("WINE", "#3a1a2e"), ("OCHRE", "#463818"), ("INDIGO", "#262446")],
}


def png_size(path):
    with open(path, "rb") as f:
        head = f.read(24)
    return struct.unpack(">II", head[16:24])


def denoise_face(out):
    """DENOISE as it is now (G, its frame RNNOISE a recording stream's green)"""
    jack = open(os.path.join(d.CODE, "jack.svg")).read()
    green, ink = "#427935", "#f3efe6"
    x = d.X0
    body, _ = d.mult(jack, d.IN_C, x, "IN")
    x += 110
    mt, mw = d.meter(x, 1, 8)
    body += mt
    x += mw + 6
    body += f'<path d="M{x},32 V94" stroke="{green}" stroke-width="1.2"/>'
    sx, sw = x + 10, 266.0
    body += d.scope(sx, 32, sw, 38, 0.5)
    body += d.key_hole(sx, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx, d.KEY_Y + 1, 44, d.KEY_H, "BYPASS", "gM", False)
    body += d.key_hole(sx + 50, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(sx + 50, d.KEY_Y + 1, 44, d.KEY_H, "LEARN", "gS", False)
    body += d.lamps(sx + 104, d.KEY_Y + 8, "OK")
    x = sx + sw + 10
    body += d.plain_knob(x + 30, 50, 14, .2, "0", "1 s", "", "200 ms")
    body += d.plain_knob(x + 94, 50, 14, 1.0, "DRY", "WET", "", "100%")
    heads = [(sx + sw / 2, "THRESHOLD"), (x + 30, "HOLD"), (x + 94, "MIX")]
    x += 134
    body += f'<path d="M{x},32 V94" stroke="{green}" stroke-width="1.2"/>'
    x += 2
    m, _ = d.mult(jack, d.OUT_C, x, "OUT")
    body += m
    x += 110
    mt, mw = d.meter(x, 1, 5)
    body += mt
    x += mw + 6
    frame = d.frame_svg(d.X0 - 4, x - d.X0 + 4, 0, "RNNOISE", split=False, band=green, ink=ink)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, ink, "middle", word, 9, 1.2)
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"]
    d.write(out, x + 60, d.H, d.ident_svg(lines) + frame + body)
    return os.path.join(d.HERE, f"{out}.png")


def render(kind, k):
    """the device `kind` in its current paint (`d.BLACK`), as a PNG; its path"""
    out = f"paint-{kind}-{k}"
    if kind == "wavemaker":
        lines = [f"GENERATOR{' ' * 10}RUNNING", "MONO · SINE", "1 NODE  1 PORT  1 LINK"]
        waves.unit("d", waves.p3, lines, out)
        return os.path.join(waves.HERE, f"{out}.png")
    if kind == "ambience":
        ambience.device("AMBIENCE", out, [f"GENERATOR{' ' * 10}RUNNING", "STEREO · SEA", "1 NODE  2 PORTS  1 LINK"], ambience.scene_switch)
        return os.path.join(ambience.HERE, f"{out}.png")
    if kind == "denoise":
        return denoise_face(out)
    if kind == "mimic":
        mimic.device(out, mimic.chooser_a)
        return os.path.join(mimic.HERE, f"{out}.png")
    on_air.device(out, on_air.block_a, [f"VIRTUAL INPUT{' ' * 7}ON AIR", "STEREO · PTT", "2 NODES  6 PORTS  3 LINKS"], True, 1)
    return os.path.join(on_air.HERE, f"{out}.png")


def sheet(kind):
    """the five paints one under another, each named, as `kind`.png"""
    black = d.BLACK
    rows = []
    for k, (name, colour) in enumerate(PAINTS[kind], 1):
        d.BLACK = colour
        src = render(kind, k)
        dst = os.path.join(HERE, f".{kind}-{k}.png")
        os.replace(src, dst)
        rows.append((name, colour, dst, png_size(dst)))
    d.BLACK = black
    width = 1600.0
    y, parts = 0.0, []
    for k, (name, colour, path, (w, h)) in enumerate(rows, 1):
        hh = h * width / w
        parts.append(f'<text x="8" y="{y + 26}" font-family="Noto Sans" font-weight="bold" font-size="20" fill="#e6e7e8">{k} · {name} · {colour}</text>')
        parts.append(f'<image href="{path}" x="0" y="{y + 36}" width="{width}" height="{hh:.1f}"/>')
        y += 36 + hh + 14
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y:.0f}" viewBox="0 0 {width} {y:.0f}"><rect width="{width}" height="{y:.0f}" fill="#17181a"/>{"".join(parts)}</svg>'
    p = os.path.join(HERE, f"{kind}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{kind}.png"), p], check=True)
    os.remove(p)
    for _, _, path, _ in rows:
        os.remove(path)


if __name__ == "__main__":
    for kind in (sys.argv[1:] or PAINTS):
        sheet(kind)
