# The dark keys under a device's screen (HIDE, REMOVE, PROFILE ▾, PORT ▾, an ON AIR's KEY, and
# ADD DEVICE on the rack's free unit), drawn anew for every device (2026-12-02), after the
# maintainer's drawing (keys-ref.png): each key a cap sitting in a dark hole in the panel, its top
# edge lit, its face a little lighter at the top than at the bottom, its corners rounder; the
# lettering ours (Noto Sans bold 6.8, #e6e7e8), as it is now.
#
#   NOW  `face::key_cap`: a flat dark rectangle, outlined light
#   NEW  the cap in its hole
#
#   python3 keys.py   (writes keys.png: the rows of keys there are, now and new, on the paints:
#   a program's black, hardware's navy, PipeWire's olive, DENOISE's gunmetal, MIMIC's steel blue)
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
INK = "#e6e7e8"
PAINTS = [("BLACK", "#232427"), ("NAVY", "#2b3950"), ("OLIVE", "#45512f"), ("GUNMETAL", "#2d3438"), ("STEEL BLUE", "#435465")]
H, GAP, HIDE_W = 14.0, 6.0, 22.0
ROW_W = 182.0                      # IDW − 2 × KEY_IN


def text(x, y, t):
    return (f'<text x="{x:.2f}" y="{y:.2f}" font-family="Noto Sans" font-size="6.8" letter-spacing=".5" '
            f'font-weight="bold" fill="{INK}" text-anchor="middle">{t}</text>')


def cap_now(x, y, w):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{H}" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'


def cap_new(x, y, w):
    """the hole, the cap in it (its face shaded top to bottom), its top edge lit, its bottom edge
    dark, the panel's lip under the hole catching the light"""
    return (f'<rect x="{x - 1.3}" y="{y - 1.3}" width="{w + 2.6}" height="{H + 2.6}" rx="3.6" fill="#08090a"/>'
            f'<path d="M{x + 2},{y + H + 2.2} H{x + w - 2}" stroke="#fff" stroke-opacity=".09" stroke-width=".8"/>'
            f'<rect x="{x}" y="{y}" width="{w}" height="{H}" rx="2.8" fill="url(#gKey)"/>'
            f'<path d="M{x + 2.6},{y + .55} H{x + w - 2.6}" stroke="#fff" stroke-opacity=".2" stroke-width=".8"/>'
            f'<path d="M{x + 2.6},{y + H - .5} H{x + w - 2.6}" stroke="#000" stroke-opacity=".45" stroke-width=".8"/>')


def eye(x, y):
    """HIDE's eye struck through, as `face::face` draws it"""
    ex, ey = x + HIDE_W / 2, y + H / 2
    return (f'<path d="M{ex - 6},{ey} q6,-6 12,0 q-6,6 -12,0z" fill="none" stroke="{INK}" stroke-width="1.1"/><circle cx="{ex}" cy="{ey}" r="1.7" fill="{INK}"/>'
            f'<path d="M{ex - 5.5},{ey + 4.5} L{ex + 5.5},{ey - 4.5}" stroke="#1d2023" stroke-width="2.6"/><path d="M{ex - 5.5},{ey + 4.5} L{ex + 5.5},{ey - 4.5}" stroke="{INK}" stroke-width="1.1"/>')


def row(cap, x, y, keys):
    """HIDE, then the keys sharing the rest as the code does (`face::face_geometry`)"""
    s = cap(x, y, HIDE_W) + eye(x, y)
    kx, room = x + HIDE_W + GAP, ROW_W - HIDE_W - GAP
    kw = (room - GAP * (len(keys) - 1)) / len(keys)
    for k, label in enumerate(keys):
        s += cap(kx, y, kw) + text(kx + kw / 2, y + 9.8, label)
        kx += kw + GAP
    return s


ROWS = [["REMOVE"], ["PROFILE ▾", "PORT ▾"], ["REMOVE", "KEY: CTRL+SPACE"]]


def panel(cap, x, y, paint):
    """a paint's patch: under a screen's foot, the three rows of keys, then ADD DEVICE"""
    s = f'<rect x="{x}" y="{y}" width="200" height="118" rx="3" fill="{paint}"/>'
    s += f'<rect x="{x + 4}" y="{y - 1}" width="192" height="9" fill="#0b0c0d"/>'
    for k, keys in enumerate(ROWS):
        s += row(cap, x + 9, y + 18 + 24 * k, keys)
    s += cap(x + 25, y + 18 + 72, 150) + text(x + 100, y + 18 + 72 + 9.8, "ADD DEVICE ▾")
    return s


def main():
    defs = ('<defs><linearGradient id="gKey" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2d3034"/>'
            '<stop offset="1" stop-color="#1a1d20"/></linearGradient></defs>')
    W = 20 + 212 * len(PAINTS)
    s = ""
    for r, (title, cap) in enumerate((("NOW", cap_now), ("NEW", cap_new))):
        y = 30 + r * 160
        s += f'<text x="10" y="{y - 10}" font-family="Noto Sans" font-weight="bold" font-size="12" fill="#e6e7e8">{title}</text>'
        for k, (name, paint) in enumerate(PAINTS):
            x = 10 + 212 * k
            s += panel(cap, x, y, paint)
            s += f'<text x="{x + 100}" y="{y + 134}" font-family="Noto Sans" font-weight="bold" font-size="8" fill="#9a9ca0" text-anchor="middle">{name}</text>'
    h = 30 + 2 * 160
    scale = 3
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W * scale}" height="{h * scale}" viewBox="0 0 {W} {h}">'
           f'{defs}<rect width="{W}" height="{h}" fill="#17181a"/>{s}</svg>')
    p = os.path.join(HERE, "keys.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, "keys.png"), p], check=True)
    os.remove(p)


if __name__ == "__main__":
    main()
