# A grille of its own for each of the three looks (2026-12-02, ADR 0040), as MIMIC (long slots) and
# DENOISE (slanting slots) have theirs, each after its era:
#
#   WAVEMAKER  a lab instrument's perforation: round holes in rows and columns
#   AMBIENCE   a hi-fi receiver's louvres: tall narrow slots side by side
#   ON AIR     an old radio's speaker grille: a dark opening behind chrome bars across it
#
# Each on one unit, and on two (the field an L: the grille right of a frame on the first unit,
# wider on the second), where it goes on from one unit's field into the next one's: the holes on
# one grid, the louvres one slot through both, the bars one opening.
#
#   python3 vents.py   (writes vents.png)
import os
import subprocess

import skins

HERE = os.path.dirname(os.path.abspath(__file__))
U = 108.0                     # a unit
W = 560.0                     # the piece of a face drawn
TOP, BOTTOM = 8.0, 100.0      # a field's top and bottom in its unit (the frames')


def fields(units):
    """the grille's field: one unit's, or two units' as an L (and the room between them)"""
    if units == 1:
        return [(150.0, TOP, W - 30, BOTTOM)]
    return [(300.0, TOP, W - 30, BOTTOM), (150.0, U + TOP, W - 30, U + BOTTOM), (300.0, BOTTOM - 1, W - 30, U + TOP + 1)]


def inside(rects, x, y, m=0.0):
    return any(x0 + m <= x <= x1 - m and y0 + m <= y <= y1 - m for x0, y0, x1, y1 in rects)


def holes(rects):
    """round holes on the face's own grid, whole ones only"""
    r, p = 2.6, 7.4
    d = ""
    x0 = min(r_[0] for r_ in rects)
    y0 = min(r_[1] for r_ in rects)
    x1 = max(r_[2] for r_ in rects)
    y1 = max(r_[3] for r_ in rects)
    y = y0 + r + 1
    while y <= y1:
        x = x0 + r + 1
        while x <= x1:
            if all(inside(rects, x + a, y + b) for a, b in ((-r, -r), (r, -r), (-r, r), (r, r))):
                d += f"M{x - r:.1f},{y:.1f} a{r},{r} 0 1 0 {2 * r},0 a{r},{r} 0 1 0 -{2 * r},0"
            x += p
        y += p
    return (f'<path d="{d}" fill="#fff" fill-opacity=".18" transform="translate(.3,.7)"/>'
            f'<path d="{d}" fill="#0b0c0d"/>')


def louvres(rects):
    """tall narrow slots side by side, each one slot through the field from its top to its bottom,
    through both units where the field goes on"""
    w, p, m = 3.2, 7.0, 3.0
    x0 = min(r_[0] for r_ in rects)
    x1 = max(r_[2] for r_ in rects)
    d = ""
    x = x0 + m + w / 2
    while x <= x1 - m - w / 2:
        spans = sorted((y0, y1) for rx0, y0, rx1, y1 in rects if rx0 + m + w / 2 <= x <= rx1 - m - w / 2)
        merged = []
        for a, b in spans:
            if merged and a <= merged[-1][1] + .01:
                merged[-1][1] = max(merged[-1][1], b)
            else:
                merged.append([a, b])
        for a, b in merged:
            d += f"M{x:.1f},{a + m + w / 2:.1f} V{b - m - w / 2:.1f}"
        x += p
    return (f'<path d="{d}" stroke="#fff" stroke-opacity=".16" stroke-width="{w}" stroke-linecap="round" transform="translate(.4,.8)"/>'
            f'<path d="{d}" stroke="#0b0c0d" stroke-width="{w}" stroke-linecap="round"/>')


def bars(rects, key="open"):
    """a dark opening (the field, its corners round) behind chrome bars across it, one opening
    through both units"""
    clip = "".join(f'<rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{y1 - y0}" rx="5"/>' for x0, y0, x1, y1 in rects)
    y0 = min(r_[1] for r_ in rects)
    y1 = max(r_[3] for r_ in rects)
    x0 = min(r_[0] for r_ in rects)
    x1 = max(r_[2] for r_ in rects)
    b = ""
    y = y0 + 5
    while y < y1 - 3:
        b += f'<rect x="{x0}" y="{y:.1f}" width="{x1 - x0}" height="3.4" fill="url(#gBar)"/><path d="M{x0},{y + 4.2:.1f} H{x1}" stroke="#000" stroke-opacity=".6" stroke-width=".9"/>'
        y += 7.0
    return ('<defs><linearGradient id="gBar" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f4f5f6"/>'
            '<stop offset=".45" stop-color="#a7abaf"/><stop offset=".6" stop-color="#6e7276"/><stop offset="1" stop-color="#cfd2d5"/></linearGradient>'
            f'<clipPath id="{key}">{clip}</clipPath></defs>'
            f'<g clip-path="url(#{key})"><rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{y1 - y0}" fill="#0a0b0c"/>{b}</g>')


KINDS = [
    ("wavemaker", "WAVEMAKER · a lab instrument's perforation", holes),
    ("ambience", "AMBIENCE · a hi-fi receiver's louvres", louvres),
    ("on-air", "ON AIR · an old radio's speaker grille", bars),
]


def piece(kind, units, grille):
    """a piece of the face: its paint and what the era adds, a frame's end on it (a stand-in),
    the grille over the field"""
    sk = skins.SKINS[kind]
    h = U * units
    s = f'<rect width="{W}" height="{h}" rx="3" fill="{sk["paint"]}"/>'
    if sk.get("brushed"):
        s += skins.brushed(W, h)
    if sk.get("hammertone"):
        s += skins.hammertone(W, h)
    if sk.get("rim"):
        s += skins.walnut(W, h)
    s += skins.edge(W, h)
    # (a frame's end, so the grille is seen where it is: right of a frame)
    frame = [(20.0, TOP, 135.0 if units == 1 else 285.0, BOTTOM)] + ([(20.0, U + TOP, 135.0, U + BOTTOM)] if units == 2 else [])
    for x0, y0, x1, y1 in frame:
        s += (f'<rect x="{x0 + .8}" y="{y0 + 2.4}" width="{x1 - x0}" height="{y1 - y0}" rx="6" fill="#000" opacity=".35"/>'
              f'<rect x="{x0}" y="{y0}" width="{x1 - x0}" height="{y1 - y0}" rx="6" fill="{sk["band"]}" opacity=".85"/>')
    s += grille(fields(units), f"open{units}") if grille is bars else grille(fields(units))
    s += skins.screws(W, h)
    return s, h


def main():
    parts, y = [], 0.0
    for kind, title, grille in KINDS:
        parts.append(f'<text x="8" y="{y + 22}" font-family="Noto Sans" font-weight="bold" font-size="16" fill="#e6e7e8">{title}</text>')
        y += 32
        one, h1 = piece(kind, 1, grille)
        two, h2 = piece(kind, 2, grille)
        parts.append(f'<text x="8" y="{y + 12}" font-family="Noto Sans" font-weight="bold" font-size="11" fill="#9a9ca0">ONE UNIT</text>')
        parts.append(f'<text x="{W + 28}" y="{y + 12}" font-family="Noto Sans" font-weight="bold" font-size="11" fill="#9a9ca0">TWO UNITS</text>')
        parts.append(f'<g transform="translate(8,{y + 20})">{one}</g><g transform="translate({W + 28},{y + 20})">{two}</g>')
        y += 20 + max(h1, h2) + 24
    width = 2 * W + 36
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width * 1.5:.0f}" height="{y * 1.5:.0f}" viewBox="0 0 {width} {y:.0f}">'
           f'<rect width="{width}" height="{y:.0f}" fill="#17181a"/>{"".join(parts)}</svg>')
    p = os.path.join(HERE, "vents.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, "vents.png"), p], check=True)
    os.remove(p)


if __name__ == "__main__":
    main()
