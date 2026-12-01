"""Render the wide and wrapped MIMIC skin in reference screenshot coordinates."""

from pathlib import Path
from math import cos, radians, sin

HERE = Path(__file__).resolve().parent
INK = "#24282b"
PAPER = "url(#plate)"
BAND = "#233e54"
BORDER = "#b8c7d0"
RED = "#b7383d"
CREAM = "#eee9dd"
GREEN = "#427935"
DEFS = """
<defs>
  <linearGradient id="shell" x1="0%" y1="0%" x2="0%" y2="100%" gradientUnits="objectBoundingBox">
    <stop stop-color="#405768"/><stop offset=".38" stop-color="#31495e"/><stop offset="1" stop-color="#243b50"/>
  </linearGradient>
  <linearGradient id="lcd" x1="0%" y1="0%" x2="0%" y2="100%" gradientUnits="objectBoundingBox">
    <stop stop-color="#f7bb62"/><stop offset="1" stop-color="#e38c2a"/>
  </linearGradient>
  <radialGradient id="knob" cx=".35" cy=".25" r=".8">
    <stop stop-color="#535557"/><stop offset=".8" stop-color="#242628"/>
    <stop offset="1" stop-color="#151719"/>
  </radialGradient>
  <linearGradient id="plate" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop stop-color="#d3cec4"/><stop offset=".42" stop-color="#c7c1b6"/>
    <stop offset="1" stop-color="#b7b3aa"/>
  </linearGradient>
  <linearGradient id="bezel" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop stop-color="#424546"/><stop offset=".16" stop-color="#282c2f"/>
    <stop offset=".86" stop-color="#171a1c"/><stop offset="1" stop-color="#474a4a"/>
  </linearGradient>
  <linearGradient id="blackKey" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop stop-color="#656666"/><stop offset=".14" stop-color="#46494b"/>
    <stop offset=".82" stop-color="#303234"/><stop offset="1" stop-color="#222526"/>
  </linearGradient>
  <linearGradient id="creamKey" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop stop-color="#fbf6e7"/><stop offset=".2" stop-color="#ede6d3"/>
    <stop offset=".83" stop-color="#d8cfb9"/><stop offset="1" stop-color="#b3a991"/>
  </linearGradient>
  <radialGradient id="inRing" cx=".37" cy=".31" r=".68">
    <stop offset=".51" stop-color="#20321a"/><stop offset=".71" stop-color="#619b41"/>
    <stop offset=".88" stop-color="#3d682b"/><stop offset="1" stop-color="#203719"/>
  </radialGradient>
  <radialGradient id="outRing" cx=".37" cy=".31" r=".68">
    <stop offset=".51" stop-color="#442719"/><stop offset=".71" stop-color="#e2773c"/>
    <stop offset=".88" stop-color="#a64e28"/><stop offset="1" stop-color="#5a2f20"/>
  </radialGradient>
  <linearGradient id="socket" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop stop-color="#151a1b"/><stop offset=".57" stop-color="#07080a"/>
    <stop offset="1" stop-color="#262929"/>
  </linearGradient>
  <filter id="contact" x="-.18" y="-.25" width="1.4" height="1.6">
    <feGaussianBlur stdDeviation="2.3"/>
  </filter>
  <pattern id="vents" width="21" height="17" patternUnits="userSpaceOnUse">
    <rect x="2" y="2" width="16" height="10" rx="2" fill="#12191e" stroke="#617888"/>
    <path d="M4 10h12" stroke="#1b2b35" stroke-width="1"/>
  </pattern>
</defs>
"""


def rect(x, y, w, h, fill, r=0, stroke="none", sw=1):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" '
            f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>')


def line(x, y, x2, y2, color, width=1):
    return (f'<path d="M{x} {y}L{x2} {y2}" fill="none" stroke="{color}" '
            f'stroke-width="{width}" stroke-linecap="round"/>')


def text(x, y, label, color=INK, size=14, anchor="start", mono=False, spacing=0):
    face = "Noto Sans Mono, monospace" if mono else "Noto Sans, sans-serif"
    return (f'<text x="{x}" y="{y}" fill="{color}" text-anchor="{anchor}" '
            f'font-family="{face}" font-size="{size}" font-weight="700" '
            f'letter-spacing="{spacing}">{label}</text>')


def circle(x, y, r, fill, stroke="none", sw=1):
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" '
            f'stroke="{stroke}" stroke-width="{sw}"/>')


def key(x, y, w, h, label, dark=False):
    shade = "url(#blackKey)" if dark else "url(#creamKey)"
    shadow = f'<g opacity=".48" filter="url(#contact)">{rect(x + 1, y + 3, w, h, "#111418", 4)}</g>'
    return (shadow + rect(x, y, w, h, "#101316", 4, "#62696d")
            + rect(x + 3, y + 2, w - 6, h - 6, shade, 2, "#14181a")
            + text(x + w / 2, y + h / 2 + 4, label, CREAM if dark else INK, 12, "middle"))


def label(x, name):
    return text(x, 39, name, CREAM, 14, "middle", spacing=1.6)


def jacks(x, name, active):
    ring = "outRing" if active else "inRing"
    shadow = circle(x + 2, 95, 24, "#171917")
    s = f'<g opacity=".55" filter="url(#contact)">{shadow}</g>'
    s += circle(x, 91, 24, "#171a18")
    s += circle(x, 91, 22, f"url(#{ring})")
    s += circle(x, 91, 13.2, "url(#socket)", "#d1d2cb", 2.6)
    s += rect(x - 19, 137, 38, 24, "none", 3, "#1f2223", 1.6)
    s += text(x, 154, name, INK, 13, "middle", spacing=1.4)
    meter = x + (61 if active else 62)
    s += rect(meter - 14, 52, 28, 110, "#797c77", 5)
    s += rect(meter - 12, 54, 24, 106, "#121616", 4)
    for row in range(10):
        for col in range(2):
            color = "#53e777" if active and row >= 5 else ("#34271c" if row <= 2 else "#26322b")
            s += rect(meter - 9 + col * 10, 60 + row * 10, 8, 7, color, 1)
    return s


def lever(x, y):
    return (rect(x - 6, 64, 12, 88, "#242629", 5)
            + rect(x - 15, y - 9, 30, 18, "#26282b", 3, "#17181a", 2)
            + line(x - 10, y, x + 10, y, "#e4a94c", 2))


def selectors():
    s = label(626, "GROUP") + label(809, "PRESET")
    s += lever(592, 90) + lever(725, 96)
    for i, name in enumerate(("STUDIO", "LINE", "SPACE", "CREATURE", "RETRO")):
        y = 77 + i * 18
        s += line(606, y - 4, 613, y - 4, INK)
        s += text(619, y, name, "#724009" if i == 1 else INK, 13)
    s += rect(748, 57, 137, 103, "#191a1c", 4) + rect(752, 61, 129, 95, "url(#lcd)", 2)
    for i, name in enumerate(("PHONE", "RADIO", "MEGAPHONE", "INTERCOM")):
        y = 77 + i * 24
        if i == 1:
            s += rect(757, y - 14, 119, 18, "#32200e", 2)
        s += text(763, y, name, "#ffb956" if i == 1 else "#281b11", 13, mono=True)
    return s


def dial(x, name, angle, left, right, value):
    s = label(x, name)
    for a in range(-135, 136, 27):
        theta = radians(a)
        s += line(x + 29 * sin(theta), 90 - 29 * cos(theta),
                  x + 33 * sin(theta), 90 - 33 * cos(theta), INK, 1.4)
    s += circle(x + 2, 94, 27, "#292928").replace("/>", ' opacity=".36"/>')
    for i in range(30):
        theta = radians(i * 12)
        s += line(x + 20 * sin(theta), 90 - 20 * cos(theta),
                  x + 24.4 * sin(theta), 90 - 24.4 * cos(theta), "#252628", 2.2)
    s += circle(x, 90, 23, "url(#knob)", "#222426", 1.5)
    s += f'<g transform="rotate({angle} {x} 90)">{line(x, 70, x, 83, "#f1cf92", 3)}</g>'
    s += text(x - 23, 127, left, INK, 13, "end", spacing=.5)
    s += text(x + 23, 127, right, INK, 13, spacing=.5)
    return s + text(x, 154, value, INK, 13, "middle", spacing=1)


def device_info():
    s = rect(8, 36, 53, 7, RED) + rect(177, 36, 222, 7, RED)
    s += ('<text x="70" y="43" fill="#121c24" font-family="DejaVu Sans, sans-serif" '
          'font-size="30" font-weight="900">MIMIC</text>'
          '<text x="69" y="42" fill="#e1dfd6" font-family="DejaVu Sans, sans-serif" '
          'font-size="30" font-weight="900">MIMIC</text>')
    s += rect(65, 53, 330, 90, "#10171d", 8, "#6a7c88", 1.1)
    s += rect(67, 55, 326, 86, "url(#bezel)", 6, "#121619", 1.8)
    s += rect(72, 59, 316, 78, "#231c15", 5)
    s += rect(75, 62, 310, 72, "url(#lcd)", 4)
    s += '<path d="M80 62H380Q385 62 385 68V70H75V68Q75 62 80 62Z" fill="#5b331b" opacity=".22"/>'
    s += text(85, 81, "EFFECT", "#291d14", 17, mono=True)
    s += text(371, 81, "RUNNING", "#291d14", 17, "end", True)
    s += text(85, 104, "STEREO · LINE · RADIO", "#291d14", 17, mono=True)
    s += text(85, 127, "1 NODE  4 PORTS  NO LINKS", "#291d14", 17, mono=True)
    s += key(74, 149, 37, 24, "", True) + key(120, 149, 267, 24, "REMOVE", True)
    s += '<path d="M82 161q11-12 21 0q-10 12-21 0zM82 168l21-14" fill="none" stroke="#eee9dd" stroke-width="2"/>'
    return s


def panel(x, right, side=None):
    # Both halves use the same irregular edge profile, translated to the opposite side.
    rip = [(0, 16), (-3, 24), (2, 33), (-5, 47), (0, 57), (-3, 72),
           (3, 89), (-3, 102), (2, 117), (-4, 130), (1, 144), (-4, 158), (0, 174)]
    if not side:
        shape = (f'M{x + 8} 16H{right - 8}Q{right} 16 {right} 24V166'
                 f'Q{right} 174 {right - 8} 174H{x + 8}Q{x} 174 {x} 166V24Q{x} 16 {x + 8} 16Z')
    elif side == "right":
        edge = ' '.join(f'L{right + dx} {y}' for dx, y in rip[1:])
        shape = f'M{x} 16H{right}{edge}H{x}Z'
    else:
        edge = ' '.join(f'L{x + dx} {y}' for dx, y in reversed(rip[:-1]))
        shape = f'M{x} 16H{right}V174H{x}{edge}Z'
    return (f'<path d="{shape}" fill="{PAPER}"/>'
            f'<clipPath id="band-{side}"><path d="{shape}"/></clipPath>'
            f'<g clip-path="url(#band-{side})">{rect(x - 7, 16, right - x + 14, 32, BAND)}</g>'
            f'<path d="{shape}" fill="none" stroke="{BORDER}" stroke-width="2"/>')



def inputs():
    return key(425, 19, 63, 26, "SPLIT") + label(527, "VOICE") + jacks(468, "IN", False)


def output():
    return key(1366, 19, 94, 26, "BYPASS") + jacks(1413, "OUT", True)


def knobs():
    return (dial(978, "AMOUNT", 27, "HINT", "MAX", "60%")
            + dial(1131, "NOISE", 0, "CLEAN", "HISS", "50%")
            + dial(1284, "MIX", 135, "DRY", "WET", "100%"))


def shift(x, y, s):
    return f'<g transform="translate({x} {y})">{s}</g>'


def hardware(left, right, height):
    s = ""
    for x in (left, right):
        s += line(x, 48, x, height - 48, "#8d8a9e", 2)
        for y in (28, height - 28):
            s += circle(x, y, 12, "#c3c3c0", "#464651", 2)
            s += line(x - 5, y - 5, x + 5, y + 5, INK, 2.5)
            s += line(x + 5, y - 5, x - 5, y + 5, INK, 2.5)
    return s


def render(wrapped):
    w, h = (1232, 381) if wrapped else (2507, 195)
    if wrapped:
        s = rect(0, 0, w, h, "#24252b") + rect(30, 3, 1177, 375, "url(#shell)", 10, "#62798b")
        for x, y, sw, sh in ((944, 53, 200, 141), (725, 194, 419, 166)):
            s += rect(x, y, sw, sh, "url(#vents)")
        s += shift(24, 0, device_info())
        s += rect(945, 36, 253, 7, RED) + panel(438, 927, "right") + shift(23, 0, inputs() + selectors())
        s += shift(0, 188, panel(89, 694, "left") + shift(-810, 0, knobs()) + shift(-809, 0, output()))
        s += hardware(59, 1177, 379)
        for y, name in ((100, "6"), (290, "7")):
            s += text(13, y, name, CREAM, 16, "middle") + text(1225, y, name, CREAM, 16, "middle")
    else:
        s = rect(0, 0, w, h, "#24252b") + rect(7, 3, 2492, 183, "url(#shell)", 10, "#62798b")
        s += device_info()
        s += rect(1518, 36, 981, 7, RED) + rect(1528, 54, 903, 119, "url(#vents)")
        s += panel(415, 1504) + inputs() + selectors() + knobs() + output()
        s += hardware(37, 2470, 189)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
            f'<title>MIMIC {"wrapped" if wrapped else "wide"} rack design</title>{DEFS}{s}</svg>\n')


if __name__ == "__main__":
    for wrapped, name in ((False, "wide"), (True, "wrapped")):
        (HERE / f"{name}.svg").write_text(render(wrapped), encoding="utf-8")
