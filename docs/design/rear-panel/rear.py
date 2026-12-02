# The rack's front and rear apart (2026-12-02): with a few devices patched (a headset, ON AIR, a
# call app with six outputs) the rack is a tangle, cords over the knobs and keys. As on real gear,
# and in Reason's rack, the controls are on the front and the jacks on the back: Tab turns the rack
# round (no animation: docs/principles.md), a FRONT ⇄ REAR key in the top panel's VIEW too.
#
#   FRONT   the controls only: knobs, keys, switches, meters, the screens; no jacks, no cords, the
#           frames narrower for it. A lamp on each frame's band for each of its ports, lit while
#           it is patched, so the front still says what is connected
#   REAR A  the jacks where their frames are on the front, in the same place, and every cord: the
#           rear a plain metal plate, each frame's place printed with its name, the device's name
#           stencilled small; turning round, one finds a port where its controls were (moved on
#           where a frame before needs more room for its jacks than its controls: a headset's
#           seven cords)
#   REAR B  the same, each device's jacks packed at its left (a patch bay's): shorter cords, but
#           a port no longer where its frame is
#
# Settled (2026-12-02): the rack only, DESK as it is; no cords on the front, a cord is patched on
# the rear only; REAR B; no lamps on the front (they were drawn: front-lamps.png).
#
# Sound still flows left to right on the rear (it isn't mirrored as a real rack's back would be:
# docs/principles.md, "Sound flows left to right").
#
#   python3 rear.py   (writes front.png, front-lamps.png, rear-a.png, rear-b.png, key.png)
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

JACK = open(os.path.join(d.CODE, "jack.svg")).read()
GEO = json.load(open(os.path.join(d.CODE, "geo.json")))
W, U, GAP = 1400.0, 108.0, 4.0
X0 = 242.0                         # the first frame, after the name and the screen
REAR = "#34373b"                   # a rear's plain metal
REAR_PRINT = "#aeb2b7"

# (each device: its name, paint, print, screen; its frames: name, band, ink, what is on its front
# (a function drawing it at x, giving its width), its ports (label, way, cords, cords' colour))
BLUE, PURPLE, RED = "#2f6fd0", "#8a4fc9", "#d0393b"


def knob(cx, frac, name="", r=14.0, value=""):
    s = d.ticks(cx, 50, r) + d.knob(cx, 50, r, frac)
    if value:
        s += d.text(cx, d.KEY_Y + 10.8, d.PRINT, "middle", value)
    return s


def key(x, label, on=False, glass="gS", w=34.0):
    return d.key_hole(x, d.KEY_Y + 1, w, d.KEY_H) + d.lit_key(x, d.KEY_Y + 1, w, d.KEY_H, label, glass, on)


def volume(x, bal=False, gain=False, mute_on=False, split=False):
    """VOLUME (or GAIN), BAL, SPLIT and MUTE, a meter: its width"""
    s = knob(x + 24, .62)
    w = 48
    if bal:
        s += d.ticks(x + 66, 50, 9.6) + d.knob(x + 66, 50, 9.6, .5)
        w = 84
    keys_x = x + 6
    if split:
        s += key(keys_x, "SPLIT")
        keys_x += 38
    s += key(keys_x, "MUTE", mute_on, "gM")
    mt, mw = d.meter(x + w + 6, 1, 6)
    return s + mt, w + 6 + mw


def lamps(x, y, ports):
    """a lamp a port on the band, at its right: lit (its cords' colour) while patched"""
    s = ""
    for k, (_, _, cords, colour) in enumerate(ports):
        cx = x - 8 - 11 * (len(ports) - 1 - k)
        s += f'<circle cx="{cx}" cy="{y}" r="3.4" fill="#0b0c0d"/>'
        s += f'<circle cx="{cx}" cy="{y}" r="2.4" fill="{colour if cords else "#2a2c2e"}"/>'
    return s


LAMPS = False      # front-lamps.png: a lamp a port on each frame's band (not taken)


def frame_front(fx, fw, f):
    s = d.frame_svg(fx, fw, 0, f["name"], split=False, band=f["band"], ink=f["ink"])
    return s + (lamps(fx + fw, d.FRAME_Y + 9, f["ports"]) if LAMPS else "")


# what each frame has on its front
def hp_front(x):
    s, w = volume(x + 10, mute_on=False)
    return s, w + 20


def mic_front(x):
    s, w = volume(x + 10)
    return s, w + 20


def tx_front(x):
    s = f'<rect x="{x + 12}" y="32" width="78" height="26" rx="4" fill="#0b0c0d"/><rect x="{x + 14}" y="34" width="74" height="22" rx="3" fill="#160707"/>'
    s += d.text(x + 51, 50, "#3a1513", "middle", "ON AIR", 13, 2)
    s += key(x + 20, "TALK", glass="gS", w=62)
    s += knob(x + 120, .4, r=9.6, value="250 ms")
    s += d.text(x + 165, 31, d.PRINT, "start", "", 7)
    s += f'<rect x="{x + 158}" y="40" width="8" height="50" rx="4" fill="#0b0c0d"/><rect x="{x + 153}" y="58" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
    for k, m in enumerate(("OPEN", "PTT", "PTM")):
        s += d.text(x + 178, 45 + 18 * k, d.AMBER if k == 1 else d.PRINT, "start", m, 6.5, .5)
    v, vw = volume(x + 220, bal=True, split=True)
    return s + v, 220 + vw + 10


def notice_front(x):
    s = f'<rect x="{x + 14}" y="38" width="8" height="54" rx="4" fill="#0b0c0d"/><rect x="{x + 9}" y="40" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
    for k, m in enumerate(("CLICK", "SQUELCH", "ROGER", "QUINDAR", "BLIP")):
        s += d.text(x + 32, 45 + 11 * k, d.AMBER if k == 0 else d.PRINT, "start", m, 6, .4)
    v, vw = volume(x + 92)
    return s + v, 92 + vw + 10


def in_front(x):
    s, w = volume(x + 10, bal=True, split=True)
    return s, w + 20


def out_front(x):
    s, w = volume(x + 10)
    return s, w + 20


DEVICES = [
    {"name": "JLAB GO WORK 2", "paint": "#2b3950", "print": "#dde5f0", "lcd": ["HEADSET            RUNNING", "HSP/HFP · MSBC", "2 NODES  3 PORTS  8 LINKS"], "key": "PROFILE ▾",
     "frames": [
         {"name": "HEADPHONES", "band": "#007c7d", "ink": "#f3efe6", "front": hp_front, "ports": [("IN", "in", 7, BLUE), ("MON", "out", 0, PURPLE)]},
         {"name": "MIC", "band": "#206ea6", "ink": "#f3efe6", "front": mic_front, "ports": [("OUT", "out", 1, RED)]},
     ]},
    {"name": "ON AIR", "paint": "#4a5a50", "print": "#efe6cf", "lcd": ["VIRTUAL INPUT        MUTED", "STEREO · PTT", "3 NODES  9 PORTS  3 LINKS"], "key": "REMOVE",
     "frames": [
         {"name": "TX", "band": "#141516", "ink": "#efe6cf", "front": tx_front, "ports": [("IN", "in", 1, RED), ("OUT", "out", 1, BLUE)]},
         {"name": "NOTICE", "band": "#141516", "ink": "#efe6cf", "front": notice_front, "ports": [("OUT", "out", 1, BLUE)]},
     ]},
    {"name": "TEAMS FOR LINUX", "paint": "#232427", "print": "#d5d7d9", "lcd": ["APP                RUNNING", "STEREO", "7 NODES  10 PORTS  7 LINKS"], "key": "",
     "frames": [{"name": "INPUT", "band": "#427935", "ink": "#f3efe6", "front": in_front, "ports": [("IN", "in", 1, BLUE), ("MON", "out", 0, PURPLE)]}]
     + [{"name": f"OUTPUT {k}", "band": "#bb5a2a", "ink": "#f3efe6", "front": out_front, "ports": [("OUT", "out", 1, PURPLE)]} for k in range(1, 7)]},
]
# the cords: (device, frame, port) → (device, frame, port), as in the maintainer's rack
CORDS = [((2, k, "OUT"), (0, 0, "IN"), PURPLE) for k in range(1, 7)] + [
    ((0, 1, "OUT"), (1, 0, "IN"), RED),
    ((1, 0, "OUT"), (2, 0, "IN"), BLUE),
    ((1, 1, "OUT"), (0, 0, "IN"), BLUE),
]


def ident(dev, rear=False):
    """the name, the screen and its key (the front's), or the name stencilled small on the plain
    rear and a plate of what it is"""
    lx, ly, lw, lh = d.LCD
    if rear:
        return (d.text(lx, 23, REAR_PRINT, "start", dev["name"], 10, 1.5)
                + f'<rect x="{lx}" y="{ly + 4}" width="150" height="34" rx="2" fill="#26282b" stroke="#55595f" stroke-width=".6"/>'
                + d.text(lx + 8, ly + 18, REAR_PRINT, "start", "PATCHCORD", 7, 1.4)
                + d.text(lx + 8, ly + 30, "#7d8186", "start", "SEE THE FRONT FOR ITS CONTROLS", 5.5, .4))
    s = d.text(lx, 23, dev["print"], "start", dev["name"], 14, .3)
    s += (f'<rect x="{lx - 2}" y="{ly - 2}" width="{lw + 4}" height="{lh + 4}" rx="3" fill="#0b0c0d"/>'
          f'<rect x="{lx}" y="{ly}" width="{lw}" height="{lh}" rx="2" fill="url(#gLcd)"/><g font-family="Noto Sans Mono" fill="#3a2408" xml:space="preserve">')
    for k, l in enumerate(dev["lcd"]):
        s += f'<text x="{lx + 7.5}" y="{ly + 13 + 13.5 * k}" font-size="10.5"{" font-weight=\"bold\"" if k == 0 else ""}>{l}</text>'
    s += "</g>"
    if dev["key"]:
        s += (f'<rect x="{lx + 30.5}" y="86" width="154" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
              + d.text(lx + 30.5 + 77, 95.6, "#e6e7e8", "middle", dev["key"]))
    return s


def jacks_w(ports):
    return sum(48.0 * (cords + 1) + 20 for _, _, cords, _ in ports)


def rear_ports(x, ports, colour_ring, where, di, fi):
    """a frame's ports on the rear from x: each its mult (a jack a cord, a free one), its tag;
    each jack's middle noted in `where`"""
    s = ""
    for label, way, cords, _ in ports:
        n = cords + 1
        cx = x + 10 + 24
        s += f'<rect x="{cx - 21}" y="{d.JACK_Y - 21}" width="{(n - 1) * 48 + 42}" height="42" rx="21" fill="rgba(0,0,0,.12)" stroke="{REAR_PRINT}" stroke-width=".9" opacity=".5"/>'
        for k in range(n):
            s += d.jack_pic(JACK, colour_ring[way], cx + 48 * k, d.JACK_Y, free=k == cords)
            if k < cords:
                where.setdefault((di, fi, label), []).append((cx + 48 * k, d.JACK_Y))
        s += d.tag(cx + (n - 1) * 24, label).replace(d.PRINT, REAR_PRINT)
        x += 48.0 * n + 20
    return s


def cord(a, b, colour):
    (x1, y1), (x2, y2) = a, b
    sag = 60 + abs(x2 - x1) * .12 + abs(y2 - y1) * .2
    c = f"M{x1:.1f},{y1:.1f} C{x1:.1f},{max(y1, y2) + sag:.1f} {x2:.1f},{max(y1, y2) + sag:.1f} {x2:.1f},{y2:.1f}"
    return (f'<path d="{c}" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="7" transform="translate(2,4)"/>'
            f'<path d="{c}" fill="none" stroke="{colour}" stroke-width="5.5" stroke-linecap="round"/>'
            f'<path d="{c}" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width="1.5" transform="translate(-1,-1.2)"/>'
            f'<circle cx="{x1}" cy="{y1}" r="6.4" fill="#16171a"/><circle cx="{x2}" cy="{y2}" r="6.4" fill="#16171a"/>')


def front_layout():
    """each frame's x and width on the front (its controls only)"""
    out = []
    for dev in DEVICES:
        x, row = X0, []
        for f in dev["frames"]:
            _, w = f["front"](0)
            # (room on the band for its name and its lamps)
            w = max(w, len(f["name"]) * 7.6 + 24 + (11 * len(f["ports"]) if LAMPS else 0))
            row.append((x, w))
            x += w + 10
        out.append(row)
    return out


def sheet(kind):
    places = front_layout()
    where = {}
    body = ""
    for di, dev in enumerate(DEVICES):
        y = di * (U + GAP)
        rear = kind != "front"
        paint = REAR if rear else dev["paint"]
        g = f'<rect x="0" y="0" width="{W}" height="{U}" rx="3" fill="{paint}"/>'
        g += "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, U - 12))
        g += ident(dev, rear)
        old = d.PRINT
        d.PRINT = dev["print"]
        x = X0
        for fi, f in enumerate(dev["frames"]):
            ring = {"in": "#427935" if f["band"] in ("#427935", "#141516") else f["band"], "out": "#bb5a2a" if f["band"] in ("#bb5a2a", "#141516") else f["band"]}
            if kind == "front":
                fx, fw = places[di][fi]
                g += frame_front(fx, fw, f) + f["front"](fx)[0]
            elif kind == "rear-a":
                # (where its frame is on the front, its place printed, its jacks in it; moved on
                # where the frame before it needs more room on the rear than on the front)
                fx, fw = places[di][fi]
                fx = max(fx, x)
                jw = jacks_w(f["ports"])
                fw = max(fw, jw)
                x = fx + fw + 8
                g += f'<rect x="{fx}" y="{d.FRAME_Y}" width="{fw}" height="{d.FRAME_H}" rx="6" fill="none" stroke="{REAR_PRINT}" stroke-opacity=".5" stroke-dasharray="4 3"/>'
                g += d.text(fx + 9, d.FRAME_Y + 13, REAR_PRINT, "start", f["name"], 9, 1.2)
                g += rear_ports(fx + (fw - jw) / 2, f["ports"], ring, where, di, fi)
            else:
                jw = jacks_w(f["ports"])
                g += f'<rect x="{x}" y="{d.FRAME_Y}" width="{jw}" height="{d.FRAME_H}" rx="6" fill="none" stroke="{REAR_PRINT}" stroke-opacity=".5" stroke-dasharray="4 3"/>'
                g += d.text(x + 9, d.FRAME_Y + 13, REAR_PRINT, "start", f["name"], 9, 1.2)
                g += rear_ports(x, f["ports"], ring, where, di, fi)
                x += jw + 8
        d.PRINT = old
        body += f'<g transform="translate(0,{y})">{g}</g>'
    if kind != "front":
        used = {}
        for (a, b, colour) in CORDS:
            ka, kb = a, b
            pa = where.get(ka, [])
            pb = where.get(kb, [])
            ia, ib = used.get(ka, 0), used.get(kb, 0)
            if ia < len(pa) and ib < len(pb):
                (xa, ya), (xb, yb) = pa[ia], pb[ib]
                used[ka], used[kb] = ia + 1, ib + 1
                body += cord((xa, ya + a[0] * (U + GAP)), (xb, yb + b[0] * (U + GAP)), colour)
    hh = len(DEVICES) * (U + GAP) + 70
    write(kind, W, hh, body)


def write(out, w, h, inner):
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{w * 1.6:.0f}" height="{h * 1.6:.0f}" viewBox="0 0 {w} {h}" font-family="Noto Sans">
<defs>{GEO["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient></defs>
<rect width="{w}" height="{h}" fill="#17181a"/>{inner}</svg>'''
    p = os.path.join(HERE, f"{out}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{out}.png"), p], check=True)
    os.remove(p)


def key_png():
    """the top panel's VIEW: FRONT ⇄ REAR beside the view's keys, lit amber on REAR; Tab turns"""
    s = ""
    for k, (label, on) in enumerate((("FRONT", False), ("REAR", True))):
        x = 20 + k * 74
        s += d.key_hole(x, 20, 68, 22) + d.lit_key(x, 20, 68, 22, label, "gS", on)
    s += d.text(94, 60, "#9a9da2", "middle", "VIEW · TAB TURNS THE RACK ROUND", 7, .8)
    write("key", 190, 76, s)


if __name__ == "__main__":
    for k in ("front", "rear-a", "rear-b"):
        sheet(k)
    LAMPS = True
    sheet("front")
    os.replace(os.path.join(HERE, "front.png"), os.path.join(HERE, "front-lamps.png"))
    LAMPS = False
    sheet("front")
    key_png()
