# A test tone as a rack unit: the first device Patchcord makes itself (PipeWire's own
# `audiotestsrc` in an `adapter`, one node, in memory: no config file). Its settings, from the
# plugin's source: the wave (sine or square only), the frequency, the level; all of them change
# while it plays. Mono, one OUT jack: a jack is a mult, so one output goes to as many channels of
# as many devices as cords go from it; channels to choose would be one more setting for nothing.
# It is quiet when made (10%) and linked nowhere.
#   A  the wave on two lit keys, SINE and SQUARE, under the FREQ knob as MUTE is under VOLUME
#   B  the wave on a two-position switch, as the panel's CABLES
#   C  as A, and three keys for the frequencies wanted most (100 Hz, 440 Hz, 1 kHz) beside FREQ
#   python3 testtone.py   (writes testtone.png next to it; needs rsvg-convert)
import math
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
OLIVE, PRINT = "#45512f", "#ebedd9"      # PipeWire's own nodes' paint, its print
SOURCE = "#206ea6"                       # a source's band and its OUT jack's ring
LCD_INK = "#3a2408"
FW, H = 1180.0, 104.0                    # a face 1U high


def t(x, y, s, size=10, fill=PRINT, anchor="start", weight="bold", family="Noto Sans", ls=1.0):
    return f'<text x="{x:.1f}" y="{y:.1f}" font-family="{family}" font-weight="{weight}" font-size="{size}" fill="{fill}" text-anchor="{anchor}" letter-spacing="{ls}">{s}</text>'


def knob(cx, cy, r, v, scale=None):
    """A knob, its pointer at `v` (0…1 of its way, 270° from bottom left); `scale`: labels round it
    at (fraction, text)."""
    s = ""
    for k in range(11):
        a = math.radians(135 + 270 * k / 10)
        s += f'<path d="M{cx + (r + 3) * math.cos(a):.1f},{cy + (r + 3) * math.sin(a):.1f} L{cx + (r + 6) * math.cos(a):.1f},{cy + (r + 6) * math.sin(a):.1f}" stroke="{PRINT}" stroke-opacity=".6"/>'
    for f, lab in scale or []:
        a = math.radians(135 + 270 * f)
        s += t(cx + (r + 13) * math.cos(a), cy + (r + 13) * math.sin(a) + 3, lab, 7, PRINT, "middle", ls=0.3)
    a = math.radians(135 + 270 * v)
    s += (f'<circle cx="{cx}" cy="{cy + 2}" r="{r}" fill="#000" opacity=".35"/>'
          f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#222326" stroke="#000"/>'
          f'<circle cx="{cx}" cy="{cy}" r="{r * .8:.1f}" fill="#2c2e32"/>'
          f'<path d="M{cx + r * .25 * math.cos(a):.1f},{cy + r * .25 * math.sin(a):.1f} L{cx + r * .82 * math.cos(a):.1f},{cy + r * .82 * math.sin(a):.1f}" stroke="#ffb02e" stroke-width="2.4" stroke-linecap="round"/>')
    return s


def jack(cx, cy, c):
    return (f'<circle cx="{cx}" cy="{cy}" r="17" fill="{c}"/><circle cx="{cx}" cy="{cy}" r="12.5" fill="#cfd2d6"/>'
            f'<circle cx="{cx}" cy="{cy}" r="9" fill="#0b0c0d"/>')


def tag(cx, y, s):
    w = len(s) * 5.8 + 12
    return f'<rect x="{cx - w / 2:.1f}" y="{y}" width="{w:.1f}" height="16" rx="3" fill="none" stroke="{PRINT}" stroke-width="1.2"/>' + t(cx, y + 11.5, s, 8, anchor="middle", ls=.6)


def key(x, y, w, s, lit=False, colour="#ffb02e"):
    """A clear key lit from inside (the rack's SPLIT, MUTE): milky when off, its colour when on."""
    fill = colour if lit else "#e2e0d8"
    return (f'<rect x="{x - .5}" y="{y + 1.5}" width="{w + 1}" height="19" rx="3" fill="#000" opacity=".5"/>'
            f'<rect x="{x}" y="{y}" width="{w}" height="18" rx="2.5" fill="{fill}" stroke="#000" stroke-opacity=".35"/>'
            + t(x + w / 2, y + 12.5, s, 8.5, "#111", "middle", ls=.8))


def switch(cx, cy, labels, at):
    """A two-position switch, as the panel's CABLES: a knob, its positions printed round it."""
    s = ""
    for i, lab in enumerate(labels):
        a = math.radians(-135 + 90 * i * 2 / (len(labels) - 1) * 0.75 + 0)
        ang = [-50, 50][i]
        a = math.radians(ang - 90)
        s += t(cx + 34 * math.cos(a) + (-6 if i == 0 else 6), cy + 26 * math.sin(a) + 4, lab, 7.5, PRINT, "end" if i == 0 else "start", ls=.6)
    v = [0.32, 0.68][at]
    return s + knob(cx, cy, 13, v)


def leds(x, y, h, v, n=12, w=6):
    s = f'<rect x="{x - 3}" y="{y - 3}" width="{w + 6}" height="{h + 6}" rx="3" fill="#0b0b0c"/>'
    step = h / n
    for i in range(n):
        f = (n - 1 - i) / n
        on = f < v
        c = ("#ff4a32" if f >= .9 else "#ffb02e" if f >= .7 else "#5cff7a") if on else ("#351612" if f >= .9 else "#2f2810" if f >= .7 else "#1c2a1f")
        s += f'<rect x="{x}" y="{y + i * step + 1:.1f}" width="{w}" height="{step - 2:.1f}" rx="1" fill="{c}"/>'
    return s


def face(wave_ctl, freq_ctl):
    """The unit: screws, its name, its screen, HIDE and REMOVE under it, its TONE frame."""
    s = f'<rect width="{FW}" height="{H}" rx="3" fill="{OLIVE}"/>'
    s += f'<rect width="{FW}" height="{H}" rx="3" fill="url(#sheen)"/>'
    for sy in (14, H - 14):
        for sx in (20, FW - 20):
            s += f'<circle cx="{sx}" cy="{sy}" r="7" fill="#cfd2d6" stroke="#444" stroke-width=".8"/><path d="M{sx - 4},{sy} H{sx + 4} M{sx},{sy - 4} V{sy + 4}" stroke="#555" stroke-width="1.4"/>'
    for sx in (20, FW - 20):
        s += f'<path d="M{sx},26 V{H - 26}" stroke="{PRINT}" stroke-opacity=".35"/>'
    s += t(40, 28, "TEST TONE", 14, weight="900", ls=.6)
    s += '<rect x="40" y="36" width="188" height="46" rx="3" fill="#f3a53c" stroke="#111" stroke-width="2"/>'
    mono = dict(family="Noto Sans Mono", ls=0)
    s += t(47, 50, "TEST TONE", 9.5, LCD_INK, **mono) + t(221, 50, "RUNNING", 9.5, LCD_INK, "end", **mono)
    s += t(47, 63, "SINE · 440 Hz · 10%", 9.5, LCD_INK, weight="400", **mono)
    s += t(47, 76, "1 NODE  1 PORT  NO LINKS", 9.5, LCD_INK, weight="400", **mono)
    # under the screen: HIDE (the eye struck through), and REMOVE where a card has PROFILE
    s += '<rect x="42" y="86" width="26" height="13" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
    s += '<path d="M48,92.5 q7,-6 14,0 q-7,6 -14,0z" fill="none" stroke="#e6e7e8" stroke-width="1.1"/><path d="M48,98 L62,87" stroke="#e6e7e8" stroke-width="1.1"/>'
    s += '<rect x="74" y="86" width="154" height="13" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>' + t(151, 95.5, "REMOVE", 7.5, "#e6e7e8", "middle", ls=1)
    # the TONE frame: its band, the OUT jack, a rule, the controls, the meter (as wide as they need)
    fx, fy, fh = 248.0, 8.0, H - 16
    probe = 96.0 + wave_ctl(0, 0)[1] + freq_ctl(0, 0)[1] + 60 + 40
    frame_w = max(probe, 330.0)
    s += f'<rect x="{fx}" y="{fy}" width="{frame_w}" height="{fh}" rx="6" fill="none" stroke="{SOURCE}" stroke-width="1.4"/>'
    s += f'<path d="M{fx},{fy + 18} V{fy + 6} a6,6 0 0 1 6,-6 H{fx + frame_w - 6} a6,6 0 0 1 6,6 V{fy + 18} Z" fill="{SOURCE}"/>'
    s += t(fx + 12, fy + 13, "TONE", 9.5, "#f3efe6", ls=1.4)
    s += t(fx + frame_w - 36, fy + 13, "WAVE · FREQ · VOLUME", 9, "#f3efe6", "end", ls=1.2) + t(fx + frame_w - 10, fy + 13, "SIG", 8, "#f3efe6", "end")
    s += jack(fx + 40, fy + 44, SOURCE) + tag(fx + 40, fy + 68, "OUT")
    s += f'<path d="M{fx + 80},{fy + 24} V{fy + fh - 6}" stroke="{SOURCE}" stroke-opacity=".8"/>'
    x = fx + 96
    w_svg, x = wave_ctl(x, fy)
    s += w_svg
    f_svg, x = freq_ctl(x, fy)
    s += f_svg
    # VOLUME, as every frame's: 0…150%, red past 100%; made at 10%
    s += f'<path d="M{x + 30 + 22 * math.cos(math.radians(135 + 270 / 1.5)):.1f},{fy + 46 + 22 * math.sin(math.radians(135 + 270 / 1.5)):.1f} A22,22 0 0 1 {x + 30 + 22 * math.cos(math.radians(405)):.1f},{fy + 46 + 22 * math.sin(math.radians(405)):.1f}" fill="none" stroke="#d2402f" stroke-width="2.2"/>'
    s += knob(x + 30, fy + 46, 17, 0.1 / 1.5)
    s += key(x + 4, fy + 70, 52, "MUTE")
    s += leds(fx + frame_w - 22, fy + 26, fh - 34, 0.42)
    # vents in the room left (a honeycomb on the real face)
    s += f'<rect x="{fx + frame_w + 16}" y="14" width="{FW - 36 - (fx + frame_w + 16)}" height="{H - 28}" rx="2" fill="url(#comb)"/>' 
    return s


def wave_keys(x, fy):
    return key(x, fy + 30, 58, "SINE", True) + key(x, fy + 54, 58, "SQUARE"), x + 74


def wave_switch(x, fy):
    return switch(x + 48, fy + 50, ["SINE", "SQUARE"], 0) + t(x + 48, fy + 80, "WAVE", 7.5, PRINT, "middle", ls=1), x + 122


# FREQ: 20 Hz to 20 kHz on a log scale; 440 Hz at its place
LOG = lambda hz: math.log10(hz / 20) / 3


def freq_knob(x, fy):
    sc = [(LOG(20), "20"), (LOG(100), "100"), (LOG(1000), "1k"), (LOG(10000), "10k"), (LOG(20000), "20k")]
    return knob(x + 42, fy + 54, 17, LOG(440), sc), x + 104


def no_wave(x, fy):
    return "", x


def freq_knob_wave(x, fy):
    """FREQ, the wave's two keys under it side by side, as MUTE under VOLUME."""
    # (its ends, 20 Hz and 20 kHz, unprinted: the keys are under them; the screen says it exactly)
    k = knob(x + 50, fy + 46, 17, LOG(440), [(LOG(100), "100"), (LOG(1000), "1k"), (LOG(10000), "10k")])
    k += key(x + 4, fy + 70, 44, "SINE", True) + key(x + 52, fy + 70, 52, "SQUARE")
    return k, x + 116


def freq_knob_presets(x, fy):
    k, nx = freq_knob(x, fy)
    for i, (lab, on) in enumerate((("100", False), ("440", True), ("1k", False))):
        k += key(nx + 2, fy + 26 + i * 22, 40, lab, on, "#5fd4ff")
    return k, nx + 58


VARIANTS = [
    ("A  the wave on two lit keys under FREQ", "SINE and SQUARE side by side under the FREQ knob, as MUTE under VOLUME, the one in use lit amber (a click on the other takes it); FREQ from 20 Hz to 20 kHz on a log scale (the screen says it exactly, the wheel steps it).", face(no_wave, freq_knob_wave)),
    ("B  the wave on a two-position switch", "As the panel's CABLES switch: SINE or SQUARE printed at its two positions; the rest as A.", face(wave_switch, freq_knob)),
    ("C  as A, and three frequencies at a click", "100 Hz (a subwoofer, a hum), 440 Hz (the tuning A) and 1 kHz (the usual test tone) as keys beside FREQ, the one in use lit; the knob for anything else.", face(wave_keys, freq_knob_presets)),
]

body, y = [], 20.0
for title, note, svg in VARIANTS:
    body.append(t(20, y + 16, title, 15, "#e6e7e8", ls=0) + t(20, y + 36, note, 11, "#9a9da2", weight="400", ls=0))
    body.append(f'<g transform="translate(20,{y + 50})">{svg}</g>')
    y += H + 84
notes = [
    "In all three: mono, one OUT jack (a jack is a mult: one output to any channels of any devices); made at 10% and linked nowhere;",
    "WAVE, FREQ and VOLUME change while it plays; MUTE as every frame's; REMOVE takes the unit away (it is Patchcord's: nothing else is removed so);",
    "the screen: what it plays (SINE · 440 Hz · 10%). Not here: how a unit is added (an ADD UNIT key and its list) - a mockup of its own.",
]
for i, n in enumerate(notes):
    body.append(t(20, y + i * 17, n, 11, "#9a9da2", weight="400", ls=0))
y += len(notes) * 17 + 10
W = FW + 40
defs = '<defs><linearGradient id="sheen" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".12"/><stop offset=".4" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".22"/></linearGradient><pattern id="comb" width="11.4" height="19.7" patternUnits="userSpaceOnUse"><path d="M5.7,1 l4.5,2.6 v5.2 l-4.5,2.6 l-4.5,-2.6 v-5.2z M0,10.85 l4.5,2.6 v5.2 l-4.5,2.6z M11.4,10.85 l-4.5,2.6 v5.2 l4.5,2.6z" fill="#0b0c0d"/></pattern></defs>'
svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W:.0f}" height="{y:.0f}">{defs}'
       '<rect width="100%" height="100%" fill="#16171a"/>' + "".join(body) + "</svg>")
p = os.path.join(HERE, "testtone.svg")
with open(p, "w") as f:
    f.write(svg)
subprocess.run(["rsvg-convert", "-z", "1.5", "-o", os.path.join(HERE, "testtone.png"), p], check=True)
os.remove(p)
