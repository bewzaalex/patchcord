# A noise remover Patchcord makes itself: one node (`pw_filter`, in Patchcord's process) running
# rnnoise (the `nnnoiseless` crate) on a microphone, stereo in and out as Easy Effects' own
# effects (a mono mic plugs into both: a mono cord feeds both channels). A program's node, so on
# black (ADR 0014); its frame NO CLASS's sand, as Easy Effects' effects; REMOVE under the screen as
# the test tone's (ADR 0029). Drawn with the code's pieces, as testtone/from_code.py: the jacks'
# picture and the keys' glass come from testtone/code (which PATCHCORD_PIC_TONE makes).
#
# rnnoise gives, every 10 ms, the sound with the noise taken out and how sure it is that it was a
# voice (VAD, 0…1). What a face can set: THRESHOLD (below it the output is shut: silence between
# words, not what is left of the noise), RELEASE (how long it stays open after a word, so ends of
# words aren't cut), MIX (how much of the cleaned sound against the raw one: less noise, not none).
#
#   A  two knobs, THRESHOLD and MIX, between IN and OUT, a VOICE lamp between them
#   B  three knobs, THRESHOLD, RELEASE, MIX, their names under them; BYPASS and the VOICE lamp
#      in the row of keys; a meter of how much is taken out (REDUCTION) beside OUT's
#   C  the voice as a meter: rnnoise's VAD on a row of LEDs, THRESHOLD a mark on it (drag it,
#      or a click sets it); MIX a knob; BYPASS under it
#
# How to set it without turning knobs blind (2026-11-30: a beginner can't tell what THRESHOLD is;
# with gear one has a scope). Three helps together: a SCOPE of the last 8 s (the input's level dim,
# rnnoise's voice certainty bright, THRESHOLD a line across it to drag, what the output shuts
# shaded, under it a strip of when OUT is open); three lamps saying which way to go (CUTS WORDS:
# the threshold is too high, words are shut out; OK; NOISE LEAKS: too low, noise gets through);
# LEARN (stay quiet 3 s, then speak 5 s: the threshold set between the two, the LCD says what to
# do).
#   D  one unit, mono: the scope between IN and OUT, LEARN and the lamps in the row of keys under it,
#      RELEASE and MIX beside it; the threshold set too high, so CUTS WORDS is lit
#   E  two units: the first IN, RELEASE, MIX, LEARN, the lamps, OUT; the second the scope across
#      the whole width, with its seconds; the threshold where it should be, OK lit
#   F  D while LEARN runs: the LCD says what to do and how long, the scope marks what it took as
#      quiet and where it is now; the lamps out
#
# After a first try with D in code (2026-11-30): with the threshold at 0 it still "shuts", for it is
# rnnoise taking the noise out at MIX 100%, not the gate; MIX reads as a blend, not as how much to
# clean; nothing says what a knob is at; and there is no way to hear the sound as it was. So:
#   G  D made plain: BYPASS (lit red: the sound goes through untouched) beside LEARN; MIX says what
#      its ends are, as on studio gear: DRY … WET (2026-11-30: CLEAN as its name didn't fit, RAW …
#      CLEAN tried), its % under it; RELEASE is HOLD (its ms under it); the threshold's % at its handle, GATE OFF at 0
#   H  the two things it does as two stages, in the order the sound goes, numbered on the band:
#      1 CLEAN (rnnoise: how much, RAW … CLEAN) and 2 GATE (silence between words: the scope, its
#      threshold, HOLD, the lamps); the scope in two lanes: SOUND (what comes in dim, what goes out
#      bright: what is taken away is the gap) and VOICE (how sure rnnoise is, the threshold on it);
#      BYPASS and LEARN in a column of their own before OUT
#
#   I  G in two frames: the node's jacks in one (IN, OUT, their meters), its settings in another
#      beside it (the scope, BYPASS, LEARN, the lamps, HOLD, RANGE, MIX); RANGE added: how far the
#      gate turns the sound down between words (−∞ … 0 dB; at −∞ silence, as before); the frames
#      green, a recording stream's (2026-11-30: the node becomes Stream/Input/Audio, so WirePlumber
#      switches a Bluetooth headset to its microphone profile when DENOISE takes its MIC)
#
# The screens by ADR 0005's rules (2026-11-30): EFFECT and its state; MONO · 48 kHz (or LEARN's
# state, its time left under it); its links.
#
#   python3 denoise.py   (writes a.png … i.png next to it; needs rsvg-convert)
import json
import math
import os
import re
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
CODE = os.path.join(HERE, "..", "testtone", "code")
ASSETS = os.path.join(HERE, "..", "..", "..", "assets")
SCALE = 2.5

BLACK, NOISE, PRINT = "#232427", 0.9, "#d5d7d9"     # face::fin(Black)
SAND, SAND_INK = "#cba553", "#1d1e20"               # NO CLASS's band and its lettering
IN_C, OUT_C = "#427935", "#bb5a2a"                  # ACCENTS: INPUT, OUTPUT
AMBER, GREEN, LED_OFF = "#ffb02e", "#5cff7a", "#1c2a1f"
H = 108.0
KEY_Y, KEY_H = 79.0, 14.0                           # the row of keys and tags (89 − LIFT)
JACK_Y = 52.0                                       # a row of jacks (62 − LIFT)
FRAME_Y, FRAME_H = 8.0, 92.0
LCD = (38.0, 33.0, 187.0, 45.0)
X0 = 38.0 + 190.0 + 14.0                            # the first frame: after the name and screen


def polar(x, y, a, r):
    a = math.radians(a)
    return x + r * math.sin(a), y - r * math.cos(a)


def pt(p):
    return f"{p[0]:.2f},{p[1]:.2f}"


def text(x, y, fill, anchor, t, size=7.5, spacing=0.8, weight="bold"):
    """print::Style::text (SECTION 9 / 1.2, SMALL 7.5 / 0.8)"""
    shift = spacing / 2 if anchor == "middle" else spacing if anchor == "end" else 0
    return f'<text x="{x + shift:.2f}" y="{y:.2f}" font-size="{size}" letter-spacing="{spacing}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{t}</text>'


def knob(x, y, r, frac):
    """face::knob and its shadow; `frac` 0…1 of its way (−135° … 135°). Two sizes only (2026-11-30,
    docs/principles.md): 14 as VOLUME, 9.6 as BAL"""
    a = -135.0 + 270.0 * frac
    return (f'<circle cx="{x + 1.25}" cy="{y + 2.5}" r="{r + .75}" fill="#000" opacity=".5"/>'
            f'<circle cx="{x}" cy="{y}" r="{r}" fill="url(#gVol)" stroke="#0c0c0d"/><circle cx="{x}" cy="{y}" r="{r * .75}" fill="none" stroke="rgba(255,255,255,.08)"/>'
            f'<path d="M{pt(polar(x, y, a, r * .29))} L{pt(polar(x, y, a, r * .86))}" stroke="{AMBER}" stroke-width="{2.4 if r > 12 else 2.0}" stroke-linecap="round"/>')


def ticks(x, y, r):
    """VOLUME's scale: 13 even ticks, the ends long"""
    out = ""
    for i in range(13):
        a = -135.0 + 22.5 * i
        end = i in (0, 12)
        out += f'<path d="M{pt(polar(x, y, a, r + 3.5))} L{pt(polar(x, y, a, r + (7 if end else 5.5)))}" stroke="{PRINT}" stroke-width="{1.4 if end else .9}" opacity="{1 if end else .6}"/>'
    return out


def key_hole(x, y, w, h):
    """mixer::key_hole"""
    return (f'<rect x="{x - 1.5}" y="{y - 1.5}" width="{w + 3}" height="{h + 3}" rx="1.8" fill="#0b0c0d"/>'
            f'<path d="M{x - .5},{y - 1} h{w + 1}" stroke="#000" stroke-opacity=".5" stroke-width="1"/>'
            f'<path d="M{x - .5},{y + h + 1.9} h{w + 1}" stroke="#fff" stroke-opacity=".28" stroke-width=".8"/>'
            f'<path d="M{x + w + 1.9},{y - .5} v{h + 1}" stroke="#fff" stroke-opacity=".12" stroke-width=".8"/>')


def lit_key(x, y, w, h, label, glass, on):
    """mixer::lit_key, not held"""
    fill = f"url(#{glass}On)" if on else "url(#gFrost)"
    top, bottom = (0.5 if on else 0.6), 0.3
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1" fill="{fill}"/>'
            f'<path d="M{x + 1},{y + .4} h{w - 2}" stroke="#fff" stroke-opacity="{top}" stroke-width=".7"/>'
            f'<path d="M{x + 1},{y + h - .4} h{w - 2}" stroke="#000" stroke-opacity="{bottom}" stroke-width=".7"/>'
            + text(x + w / 2, y + h / 2 + 2.9, "#1d1408" if on else "#2a2720", "middle", label))


def tag(cx, t):
    """face::port_tag: outlined in the paint's print, in the row of keys"""
    w = len(t) * 5.6 + 10
    return (f'<rect x="{cx - w / 2:.2f}" y="{KEY_Y}" width="{w:.2f}" height="{KEY_H}" rx="2.5" fill="none" stroke="{PRINT}" stroke-width=".9"/>'
            + text(cx, KEY_Y + KEY_H / 2 + 2.8, PRINT, "middle", t))


def lamp(x, y, label, on):
    """a lamp: a small round LED, its name under it"""
    return (f'<circle cx="{x}" cy="{y}" r="4.6" fill="#0b0c0d"/>'
            f'<circle cx="{x}" cy="{y}" r="3.4" fill="{GREEN if on else LED_OFF}"/>'
            + (f'<circle cx="{x - 1}" cy="{y - 1.1}" r="1.2" fill="#fff" opacity=".55"/>' if on else "")
            + text(x, y + 13, PRINT, "middle", label))


def meter(x, cols, lit, colour=None, down=False):
    """a frame's meter: 10 LEDs a column, `lit` of them on (from the bottom; `down`: from the top,
    as a reduction meter)"""
    w = 4 + 6 * (cols - 1) + 6
    out = f'<rect x="{x}" y="32" width="{w}" height="64" rx="2" fill="#0d0e0f"/>'
    for c in range(cols):
        for i in range(10):
            y = 35 + i * 6.0
            n = 10 - i  # 10 at the top
            on = (i < lit) if down else (n <= lit)
            col = colour or ("#ff4a32" if n == 10 else AMBER if n >= 8 else GREEN)
            out += f'<rect x="{x + 3 + 6 * c}" y="{y}" width="4" height="4.6" rx="1" fill="{col if on else LED_OFF}"/>'
    return out, w


def jack_pic(jack_svg, colour, cx, cy, free=False):
    """the code's jack picture, its ring in the group's colour; a mult's free one faded, its +"""
    body = re.sub(r"^.*?<svg[^>]*>", "", jack_svg, count=1, flags=re.S).rsplit("</svg>", 1)[0].replace("#206ea6", colour)
    out = f'<g transform="translate({cx - 22},{cy - 22})" opacity="{.45 if free else 1}">{body}</g>'
    if free:
        out += f'<circle cx="{cx + 12}" cy="{cy - 12}" r="5" fill="#0c0c0d"/>' + text(cx + 12, cy - 9.2, "#e6e7e8", "middle", "+", 9, 0)
    return out


def mult(jack_svg, colour, x, label):
    """a port's jacks (one plugged, a free one) in their outline, and its tag; returns its width"""
    w = 2 * 48.0 + 14.0
    cx = x + 7 + 24
    out = f'<rect x="{cx - 21}" y="{JACK_Y - 21}" width="{48 + 42}" height="42" rx="21" fill="rgba(0,0,0,.08)" stroke="{PRINT}" stroke-width=".9" opacity=".5"/>'
    out += jack_pic(jack_svg, colour, cx, JACK_Y) + jack_pic(jack_svg, colour, cx + 48, JACK_Y, free=True)
    # a cord's plug in the first: its sleeve, as the cords draw it
    out += f'<circle cx="{cx}" cy="{JACK_Y}" r="6.4" fill="#16171a" stroke="#000" stroke-width=".8"/><circle cx="{cx}" cy="{JACK_Y}" r="3" fill="{colour}"/>'
    out += tag(cx + 24, label)
    return out, w


def rule(x):
    return f'<path d="M{x},32 V94" stroke="{SAND}" stroke-width="1.2" stroke-opacity=".9"/>'


def controls(variant):
    """the block between IN and OUT: (its svg at x = 0, its width, the band's heading over it)"""
    s = ""
    if variant == "a":
        w = 150.0
        k1, k2, ky = 36.0, 114.0, 52.0
        s += ticks(k1, ky, 14) + knob(k1, ky, 14, .5) + ticks(k2, ky, 14) + knob(k2, ky, 14, 1.0)
        # their names in the row of keys, as the tags under the jacks
        s += text(k1, KEY_Y + 10.8, PRINT, "middle", "THRESHOLD") + text(k2, KEY_Y + 10.8, PRINT, "middle", "MIX")
        s += lamp(75, 46, "VOICE", True)
        return s, w, None
    if variant == "b":
        w = 150.0
        ky = 50.0
        for i, (name, f) in enumerate((("THRESHOLD", .5), ("RELEASE", .3), ("MIX", 1.0))):
            kx = 27 + 48 * i
            s += ticks(kx, ky, 14) + knob(kx, ky, 14, f) + text(kx, 75, PRINT, "middle", name)
        # BYPASS and the VOICE lamp in the row of keys
        s += key_hole(10, KEY_Y + 1, 60, KEY_H) + lit_key(10, KEY_Y + 1, 60, KEY_H, "BYPASS", "gS", False)
        s += f'<circle cx="104" cy="{KEY_Y + 8}" r="4.6" fill="#0b0c0d"/><circle cx="104" cy="{KEY_Y + 8}" r="3.4" fill="{GREEN}"/><circle cx="103" cy="{KEY_Y + 6.9}" r="1.2" fill="#fff" opacity=".55"/>'
        s += text(112, KEY_Y + 10.8, PRINT, "start", "VOICE")
        return s, w, None
    # c: the VAD as a row of LEDs, THRESHOLD a mark on it; MIX a knob; BYPASS under it
    w = 200.0
    bx, by, n = 10.0, 44.0, 20
    seg = 6.4
    s += text(bx, 38, PRINT, "start", "VOICE")
    s += f'<rect x="{bx}" y="{by}" width="{n * seg + 4}" height="14" rx="2" fill="#0d0e0f"/>'
    vad, thr = 0.86, 0.5
    for i in range(n):
        on = (i + 0.5) / n <= vad
        above = (i + 0.5) / n >= thr
        col = GREEN if above else "#3f8f55"
        s += f'<rect x="{bx + 3 + i * seg}" y="{by + 3}" width="{seg - 1.8}" height="8" rx="1" fill="{col if on else LED_OFF}"/>'
    tx = bx + 2 + thr * n * seg
    s += f'<path d="M{tx - 4},{by - 4.5} L{tx + 4},{by - 4.5} L{tx},{by + .5} Z" fill="{AMBER}"/>'
    s += f'<path d="M{tx},{by} V{by + 14}" stroke="{AMBER}" stroke-width="1.2"/>'
    s += text(tx, by + 25, AMBER, "middle", "THRESHOLD")
    s += text(bx, by + 25, PRINT, "start", "0") + text(bx + n * seg + 4, by + 25, PRINT, "end", "100")
    kx = bx + n * seg + 4 + 34
    s += ticks(kx, 52, 14) + knob(kx, 52, 14, 1.0) + text(kx, KEY_Y + 10.8, PRINT, "middle", "MIX")
    s += key_hole(bx, KEY_Y + 1, 60, KEY_H) + lit_key(bx, KEY_Y + 1, 60, KEY_H, "BYPASS", "gS", False)
    return s, w, None


def main(variant):
    geo = json.load(open(os.path.join(CODE, "geo.json")))
    jack = open(os.path.join(CODE, "jack.svg")).read()
    x = X0
    body = ""
    band_extra = []
    # IN: its jacks, its meter (stereo)
    m_in, _ = mult(jack, IN_C, x, "IN")
    body += m_in
    x += 110
    mt, mw = meter(x, 2, 8)
    body += mt
    x += mw + 6
    body += rule(x)
    c, cw, _ = controls(variant)
    body += f'<g transform="translate({x},0)">{c}</g>'
    x += cw
    if variant == "b":
        # what is taken out, from the top down: REDUCTION
        mt, mw = meter(x, 1, 4, colour=AMBER, down=True)
        # (its name on the band over it, as SIG over a meter)
        band_extra.append(text(x + mw / 2, FRAME_Y + 13, SAND_INK, "middle", "GR", 7.5, 0.8))
        body += mt
        x += mw + 8
    body += rule(x)
    x += 2
    m_out, _ = mult(jack, OUT_C, x, "OUT")
    body += m_out
    x += 110
    mt, mw = meter(x, 2, 6)
    body += mt
    x += mw + 6
    fx, fw = X0 - 4, x - X0 + 4
    # the frame, its band: SPLIT, the name
    frame = (f'<rect x="{fx}" y="{FRAME_Y}" width="{fw}" height="{FRAME_H}" rx="6" fill="none" stroke="rgba(0,0,0,.3)"/>'
             f'<path d="M{fx},{FRAME_Y + 18} V{FRAME_Y + 6} a6,6 0 0 1 6,-6 H{fx + fw - 6} a6,6 0 0 1 6,6 V{FRAME_Y + 18} Z" fill="{SAND}"/>'
             f'<path d="M{fx},{FRAME_Y + 18.5} H{fx + fw}" stroke="rgba(0,0,0,.35)"/>'
             f'<rect x="{fx + .6}" y="{FRAME_Y + .6}" width="{fw - 1.2}" height="{FRAME_H - 1.2}" rx="5.6" fill="none" stroke="{SAND}" stroke-width="1.2" opacity=".9"/>')
    sw = 34.0
    frame += key_hole(fx + 7, FRAME_Y + 2.5, sw, 13) + lit_key(fx + 7, FRAME_Y + 2.5, sw, 13, "SPLIT", "gS", False)
    frame += text(fx + 7 + sw + 6, FRAME_Y + 13, SAND_INK, "start", "DENOISE", 9, 1.2)
    frame += "".join(band_extra)
    W = x + 60
    # the name and screen, REMOVE under it
    lx, ly, lw, lh = LCD
    ident = text(lx, 23, "#f3f4f5", "start", "DENOISE", 14, 0.3)
    ident += (f'<rect x="{lx - 2}" y="{ly - 2}" width="{lw + 4}" height="{lh + 4}" rx="3" fill="#0b0c0d"/>'
              f'<rect x="{lx}" y="{ly}" width="{lw}" height="{lh}" rx="2" fill="url(#gLcd)"/>'
              f'<g font-family="Noto Sans Mono" fill="#3a2408" xml:space="preserve">'
              f'<text x="{lx + 7.5}" y="{ly + 13}" font-size="10.5" font-weight="bold">EFFECT{" " * 13}RUNNING</text>'
              f'<text x="{lx + 7.5}" y="{ly + 26.5}" font-size="10.5">MONO · 48 kHz</text>'
              f'<text x="{lx + 7.5}" y="{ly + 40}" font-size="10.5">1 NODE  4 PORTS  2 LINKS</text></g>')
    ident += (f'<rect x="{lx + 30.5}" y="86" width="154" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
              + text(lx + 30.5 + 77, 95.6, "#e6e7e8", "middle", "REMOVE"))
    # the ears and their screws
    screws = "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, 96))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * SCALE}" height="{(H + 4) * SCALE}" viewBox="-2 -2 {W + 4} {H + 4}" font-family="Noto Sans">
<defs>{geo["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient>
<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(ASSETS, "noise.png")}" width="128" height="128"/></pattern>
</defs>
<rect x="-2" y="-2" width="{W + 4}" height="{H + 4}" fill="#17181a"/>
<rect width="{W}" height="{H}" rx="3" fill="{BLACK}"/><rect width="{W}" height="{H}" rx="3" fill="url(#noise)" opacity="{NOISE}"/>
{screws}{ident}{frame}{body}
</svg>'''
    out = os.path.join(HERE, f"{variant}.svg")
    with open(out, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{variant}.png"), out], check=True)
    os.remove(out)


# --- D, E, F: the scope, the lamps, LEARN ---

N = 200                                             # the scope's samples: 8 s, 40 ms each


def signal(learning=False):
    """A made-up 8 s of a mic: noise, words, a key click in a pause, words, noise (LEARN: quiet,
    then words from 4.5 s on). (level 0…1 as the meter's dB scale, rnnoise's voice certainty 0…1)"""
    import random
    rnd = random.Random(7)
    lvl, vad = [], []
    for i in range(N):
        t = i * 8.0 / N
        speech = t >= 4.5 if learning else 1.1 <= t < 3.1 or 3.9 <= t < 5.9
        click = not learning and 3.45 <= t < 3.55
        if speech:
            syl = abs(math.sin(t * 9.3)) ** .6
            lvl.append(.45 + .4 * syl + rnd.uniform(-.04, .04))
            # between syllables rnnoise is less sure
            vad.append(min(1, .62 + .36 * syl + rnd.uniform(-.05, .03)))
        elif click:
            lvl.append(.62 + rnd.uniform(-.03, .03))
            vad.append(.34 + rnd.uniform(-.03, .03))
        else:
            lvl.append(.14 + rnd.uniform(-.035, .035))
            vad.append(.06 + rnd.uniform(-.04, .05))
    return lvl, vad


def gate(vad, thr, hold=5):
    """open while the voice certainty is at the threshold or over it, and RELEASE (hold) after"""
    out, left = [], 0
    for v in vad:
        left = hold if v >= thr else max(0, left - 1)
        out.append(left > 0)
    return out


def scope(x, y, w, h, thr, learn=None, seconds=False):
    """the scope: a dark green glass, its grid, the level dim, what is shut shaded, the voice
    certainty bright, THRESHOLD a dashed amber line with its handle; under it OUT's strip"""
    lvl, vad = signal(learn is not None)
    opened = gate(vad, thr)
    dx = w / N
    s = f'<rect x="{x - 2}" y="{y - 2}" width="{w + 4}" height="{h + 4}" rx="3" fill="#0b0c0d"/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2" fill="#07110a"/>'
    for k in range(1, 4):
        s += f'<path d="M{x},{y + h * k / 4:.2f} h{w}" stroke="#1d3a25" stroke-width=".5"/>'
    for k in range(1, 8):
        s += f'<path d="M{x + w * k / 8:.2f},{y} v{h}" stroke="#1d3a25" stroke-width=".5"/>'
    mid = y + h / 2
    # the input's level: an envelope round the middle, dim
    for i, l in enumerate(lvl):
        hh = l * h * .46
        s += f'<path d="M{x + (i + .5) * dx:.2f},{mid - hh:.2f} V{mid + hh:.2f}" stroke="#2f6a40" stroke-width="{dx * .8:.2f}"/>'
    # what the output shuts: shaded
    if learn is None:
        i = 0
        while i < N:
            if not opened[i]:
                j = i
                while j < N and not opened[j]:
                    j += 1
                s += f'<rect x="{x + i * dx:.2f}" y="{y}" width="{(j - i) * dx:.2f}" height="{h}" fill="#000" opacity=".5"/>'
                i = j
            else:
                i += 1
    # the voice certainty: the bright trace
    vy = lambda v: y + h - 2 - v * (h - 4)
    pts = " ".join(f"{x + (i + .5) * dx:.2f},{vy(v):.2f}" for i, v in enumerate(vad))
    s += f'<polyline points="{pts}" fill="none" stroke="#9dffb3" stroke-width="1.1" stroke-linejoin="round"/>'
    s += text(x + 3, y + 7, "#5fbf7a", "start", "VOICE", 5.5, 0.5)
    if learn is None:
        ty = vy(thr)
        s += f'<path d="M{x},{ty:.2f} h{w}" stroke="{AMBER}" stroke-width="1" stroke-dasharray="3 2"/>'
        # its handle, at the right edge: drag it up or down
        s += f'<path d="M{x + w + 1},{ty:.2f} l5,-4 v8 Z" fill="{AMBER}"/>'
        # (its name over it, or under it near the top)
        # (only its value, inside the scope by the handle: 2026-11-30, THRESHOLD said twice, and once
        # outside the scope, was too much)
        s += text(x + w - 3, ty - 2.5 if ty > y + 12 else ty + 7.5, AMBER, "end", f"{round(thr * 100)}%", 6.5, 0.4)
    else:
        # LEARN: what it took as quiet, and the part it is taking now as speech
        # (now is always at the right edge: what it took moves left as time goes)
        q0, q1 = learn
        for a, b, label in ((q0, q1, "QUIET ✓"), (q1, 1.0, "SPEAK…")):
            ax, bx = x + a * w, x + b * w
            s += f'<rect x="{ax:.2f}" y="{y}" width="{bx - ax:.2f}" height="{h}" fill="{AMBER}" opacity=".12"/>'
            s += f'<path d="M{ax + 1:.2f},{y + 2.5} h{bx - ax - 2:.2f}" stroke="{AMBER}" stroke-width=".9"/>'
            s += f'<path d="M{ax:.2f},{y} v{h}" stroke="{AMBER}" stroke-width=".7" opacity=".7"/>'
            s += text((ax + bx) / 2, y + 10, AMBER, "middle", label, 5.5, 0.5)
    if seconds:
        for k in range(0, 9, 2):
            s += text(x + w * k / 8, y + h + 13, PRINT, "middle" if 0 < k < 8 else "start" if k == 0 else "end", "NOW" if k == 8 else f"−{8 - k} s", 6, 0.5)
    # OUT's strip: lit where the output is open
    sy = y + h + 3
    s += f'<rect x="{x}" y="{sy}" width="{w}" height="3.5" rx="1" fill="#0d0e0f"/>'
    i = 0
    while i < N and learn is None:
        if opened[i]:
            j = i
            while j < N and opened[j]:
                j += 1
            s += f'<rect x="{x + i * dx:.2f}" y="{sy + .6}" width="{(j - i) * dx:.2f}" height="2.3" fill="{GREEN}"/>'
            i = j
        else:
            i += 1
    return s


def lamps(x, y, lit):
    """CUTS WORDS, OK, NOISE LEAKS side by side, the one lit as `lit` says; their names at
    their right"""
    s = ""
    lx = x
    for name, col in (("CUTS WORDS", "#ff4a32"), ("OK", GREEN), ("NOISE LEAKS", AMBER)):
        on = lit == name
        s += f'<circle cx="{lx}" cy="{y}" r="4.4" fill="#0b0c0d"/><circle cx="{lx}" cy="{y}" r="3.2" fill="{col if on else LED_OFF}"/>'
        if on:
            s += f'<circle cx="{lx - .9}" cy="{y - 1}" r="1.1" fill="#fff" opacity=".55"/>'
        s += text(lx + 7, y + 2.6, PRINT, "start", name, 6.5, 0.6)
        lx += 7 + len(name) * 4.9 + 14
    return s


def lamps_column(x, y, lit):
    s = ""
    for k, (name, col) in enumerate((("CUTS WORDS", "#ff4a32"), ("OK", GREEN), ("NOISE LEAKS", AMBER))):
        ly = y + k * 13
        on = lit == name
        s += f'<circle cx="{x}" cy="{ly}" r="4.4" fill="#0b0c0d"/><circle cx="{x}" cy="{ly}" r="3.2" fill="{col if on else LED_OFF}"/>'
        if on:
            s += f'<circle cx="{x - .9}" cy="{ly - 1}" r="1.1" fill="#fff" opacity=".55"/>'
        s += text(x + 7, ly + 2.6, PRINT, "start", name, 6.5, 0.6)
    return s


def frame_svg(fx, fw, oy, name, split=True, band=SAND, ink=SAND_INK):
    """a frame and its band (NO CLASS's sand unless said), its name after SPLIT"""
    y = FRAME_Y + oy
    f = (f'<rect x="{fx}" y="{y}" width="{fw}" height="{FRAME_H}" rx="6" fill="none" stroke="rgba(0,0,0,.3)"/>'
         f'<path d="M{fx},{y + 18} V{y + 6} a6,6 0 0 1 6,-6 H{fx + fw - 6} a6,6 0 0 1 6,6 V{y + 18} Z" fill="{band}"/>'
         f'<path d="M{fx},{y + 18.5} H{fx + fw}" stroke="rgba(0,0,0,.35)"/>'
         f'<rect x="{fx + .6}" y="{y + .6}" width="{fw - 1.2}" height="{FRAME_H - 1.2}" rx="5.6" fill="none" stroke="{band}" stroke-width="1.2" opacity=".9"/>')
    nx = fx + 9
    if split:
        f += key_hole(fx + 7, y + 2.5, 34, 13) + lit_key(fx + 7, y + 2.5, 34, 13, "SPLIT", "gS", False)
        nx = fx + 7 + 34 + 6
    return f + text(nx, y + 13, ink, "start", name, 9, 1.2)


def ident_svg(lines):
    lx, ly, lw, lh = LCD
    s = text(lx, 23, "#f3f4f5", "start", "DENOISE", 14, 0.3)
    s += (f'<rect x="{lx - 2}" y="{ly - 2}" width="{lw + 4}" height="{lh + 4}" rx="3" fill="#0b0c0d"/>'
          f'<rect x="{lx}" y="{ly}" width="{lw}" height="{lh}" rx="2" fill="url(#gLcd)"/>'
          f'<g font-family="Noto Sans Mono" fill="#3a2408" xml:space="preserve">')
    for k, l in enumerate(lines):
        s += f'<text x="{lx + 7.5}" y="{ly + 13 + 13.5 * k}" font-size="10.5"{" font-weight=\"bold\"" if k == 0 else ""}>{l}</text>'
    s += "</g>"
    s += (f'<rect x="{lx + 30.5}" y="86" width="154" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
          + text(lx + 30.5 + 77, 95.6, "#e6e7e8", "middle", "REMOVE"))
    return s


def write(variant, W, HH, inner_svg):
    geo = json.load(open(os.path.join(CODE, "geo.json")))
    screws = "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, HH - 12))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 4) * SCALE}" height="{(HH + 4) * SCALE}" viewBox="-2 -2 {W + 4} {HH + 4}" font-family="Noto Sans">
<defs>{geo["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient>
<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(ASSETS, "noise.png")}" width="128" height="128"/></pattern>
</defs>
<rect x="-2" y="-2" width="{W + 4}" height="{HH + 4}" fill="#17181a"/>
<rect width="{W}" height="{HH}" rx="3" fill="{BLACK}"/><rect width="{W}" height="{HH}" rx="3" fill="url(#noise)" opacity="{NOISE}"/>
{screws}{inner_svg}
</svg>'''
    out = os.path.join(HERE, f"{variant}.svg")
    with open(out, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{variant}.png"), out], check=True)
    os.remove(out)


def one_unit(variant):
    """D, F: one unit, the scope between IN and OUT; mono (2026-11-30: rnnoise is mono, a cord sums a
    stereo mic into it and its OUT plays in both sides of a stereo input; a channel apart is a
    DENOISE of its own), so no SPLIT and a meter of one column"""
    jack = open(os.path.join(CODE, "jack.svg")).read()
    learning = variant == "f"
    thr = 0.9
    x = X0
    body, _ = mult(jack, IN_C, x, "IN")
    x += 110
    mt, mw = meter(x, 1, 8)
    body += mt
    x += mw + 6
    body += rule(x)
    sx, sw = x + 10, 232.0
    body += scope(sx, 32, sw, 38, thr, learn=(0.1875, 0.5625) if learning else None)
    # LEARN and the lamps in the row of keys under it
    body += key_hole(sx, KEY_Y + 1, 44, KEY_H) + lit_key(sx, KEY_Y + 1, 44, KEY_H, "LEARN", "gS", learning)
    body += lamps(sx + 56, KEY_Y + 8, None if learning else "CUTS WORDS")
    x = sx + sw + 12
    # RELEASE and MIX: their names in the row of keys
    for k, (name, f) in enumerate((("RELEASE", .3), ("MIX", 1.0))):
        kx = x + 22 + 46 * k
        body += ticks(kx, 52, 14) + knob(kx, 52, 14, f) + text(kx, KEY_Y + 10.8, PRINT, "middle", name)
    x += 2 * 46 + 4
    body += rule(x)
    x += 2
    m_out, _ = mult(jack, OUT_C, x, "OUT")
    body += m_out
    x += 110
    mt, mw = meter(x, 1, 0 if learning else 4)
    body += mt
    x += mw + 6
    frame = frame_svg(X0 - 4, x - X0 + 4, 0, "DENOISE", split=False)
    W = x + 60
    lines = ([f"EFFECT{' ' * 13}RUNNING", "LEARN · NOW SPEAK", "3 s LEFT"] if learning
             else [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"])
    write(variant, W, H, ident_svg(lines) + frame + body)


def two_units():
    """E: the first unit as a module, the second the scope across it"""
    jack = open(os.path.join(CODE, "jack.svg")).read()
    thr = 0.5
    x = X0
    body, _ = mult(jack, IN_C, x, "IN")
    x += 110
    mt, mw = meter(x, 2, 8)
    body += mt
    x += mw + 6
    body += rule(x)
    x += 4
    for k, (name, f) in enumerate((("RELEASE", .3), ("MIX", 1.0))):
        kx = x + 22 + 46 * k
        body += ticks(kx, 50, 14) + knob(kx, 50, 14, f) + text(kx, KEY_Y + 10.8, PRINT, "middle", name)
    x += 2 * 46 + 6
    body += lamps_column(x + 6, 40, "OK")
    body += key_hole(x, KEY_Y + 1, 44, KEY_H) + lit_key(x, KEY_Y + 1, 44, KEY_H, "LEARN", "gS", False)
    x += 84
    body += rule(x)
    x += 2
    m_out, _ = mult(jack, OUT_C, x, "OUT")
    body += m_out
    x += 110
    mt, mw = meter(x, 2, 6)
    body += mt
    x += mw + 6
    right = x
    frame = frame_svg(X0 - 4, right - X0 + 4, 0, "DENOISE")
    # the second unit: the scope's frame from the rack's left to the first's right edge
    oy = H
    fx2 = 38.0 - 4
    frame += frame_svg(fx2, right - fx2, oy, "SCOPE · LAST 8 s", split=False)
    sc = scope(fx2 + 12, oy + 32, right - fx2 - 34, 46, thr, seconds=True)
    W = right + 60
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  4 PORTS  2 LINKS"]
    write("e", W, 2 * H, ident_svg(lines) + frame + body + sc)


# --- G, H: made plain ---


def out_levels(lvl, vad, opened, clean=1.0):
    """what goes out: the voice kept, the noise taken away by rnnoise (as much as CLEAN says),
    nothing where the gate is shut"""
    out = []
    for l, v, o in zip(lvl, vad, opened):
        if not o:
            out.append(0.0)
            continue
        noise_left = (1 - clean) * l
        out.append(max(noise_left, l * (0.92 if v > .5 else 0.35)))
    return out


def scope_lanes(x, y, w, h, thr):
    """H's scope: SOUND above (in dim, out bright), VOICE below (certainty, threshold); what is
    shut shaded across both"""
    lvl, vad = signal()
    opened = gate(vad, thr)
    outs = out_levels(lvl, vad, opened)
    dx = w / N
    lane = h / 2
    s = f'<rect x="{x - 2}" y="{y - 2}" width="{w + 4}" height="{h + 4}" rx="3" fill="#0b0c0d"/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2" fill="#07110a"/>'
    s += f'<path d="M{x},{y + lane:.2f} h{w}" stroke="#2c4a33" stroke-width=".7"/>'
    for k in range(1, 8):
        s += f'<path d="M{x + w * k / 8:.2f},{y} v{h}" stroke="#1d3a25" stroke-width=".5"/>'
    base = y + lane - 1
    for i, (l, o) in enumerate(zip(lvl, outs)):
        cx = x + (i + .5) * dx
        s += f'<path d="M{cx:.2f},{base:.2f} V{base - l * (lane - 4):.2f}" stroke="#2a4a33" stroke-width="{dx * .8:.2f}"/>'
        if o > 0:
            s += f'<path d="M{cx:.2f},{base:.2f} V{base - o * (lane - 4):.2f}" stroke="#5cff7a" stroke-width="{dx * .8:.2f}"/>'
    i = 0
    while i < N:
        if not opened[i]:
            j = i
            while j < N and not opened[j]:
                j += 1
            s += f'<rect x="{x + i * dx:.2f}" y="{y + lane:.2f}" width="{(j - i) * dx:.2f}" height="{lane:.2f}" fill="#000" opacity=".5"/>'
            i = j
        else:
            i += 1
    vy = lambda v: y + h - 2 - v * (lane - 4)
    pts = " ".join(f"{x + (i + .5) * dx:.2f},{vy(v):.2f}" for i, v in enumerate(vad))
    s += f'<polyline points="{pts}" fill="none" stroke="#9dffb3" stroke-width="1" stroke-linejoin="round"/>'
    ty = vy(thr)
    s += f'<path d="M{x},{ty:.2f} h{w}" stroke="{AMBER}" stroke-width="1" stroke-dasharray="3 2"/>'
    s += f'<path d="M{x + w + 1},{ty:.2f} l5,-4 v8 Z" fill="{AMBER}"/>'
    s += text(x + w + 8, ty + 2.6, AMBER, "start", f"{round(thr * 100)}%", 6.5, 0.4)
    s += text(x + 3, y + 7, "#5fbf7a", "start", "SOUND: IN · OUT", 5.5, 0.5)
    s += text(x + 3, y + lane + 7, "#5fbf7a", "start", "VOICE", 5.5, 0.5)
    return s


def plain_knob(cx, cy, r, frac, left, right, name, value):
    """a knob with what its ends mean round it and what it is at under it"""
    s = ticks(cx, cy, r) + knob(cx, cy, r, frac)
    lx, ly = polar(cx, cy, -135, r + 9)
    rx, ry = polar(cx, cy, 135, r + 9)
    s += text(lx + 1, ly + 7, PRINT, "end", left, 5.5, 0.4) + text(rx - 1, ry + 7, PRINT, "start", right, 5.5, 0.4)
    s += text(cx, KEY_Y + 10.8, PRINT, "middle", f"{name} {value}" if name else value)
    return s


def plain(variant):
    jack = open(os.path.join(CODE, "jack.svg")).read()
    thr = 0.5
    x = X0
    body, _ = mult(jack, IN_C, x, "IN")
    x += 110
    mt, mw = meter(x, 1, 8)
    body += mt
    x += mw + 6
    body += rule(x)
    band = []
    if variant == "g":
        # (as wide as the row of keys and lamps under it: 2026-11-30)
        sx, sw = x + 10, 266.0
        body += scope(sx, 32, sw, 38, thr)
        body += key_hole(sx, KEY_Y + 1, 44, KEY_H) + lit_key(sx, KEY_Y + 1, 44, KEY_H, "BYPASS", "gM", False)
        body += key_hole(sx + 50, KEY_Y + 1, 44, KEY_H) + lit_key(sx + 50, KEY_Y + 1, 44, KEY_H, "LEARN", "gS", False)
        body += lamps(sx + 104, KEY_Y + 8, "OK")
        # (as tight as their names under them allow: 2026-11-30, there was room to spare)
        x = sx + sw + 10
        body += plain_knob(x + 30, 50, 14, .2, "", "", "HOLD", "200 ms")
        body += plain_knob(x + 94, 50, 14, 1.0, "DRY", "WET", "MIX", "100%")
        x += 134
    else:
        # 1 CLEAN
        cx0 = x
        body += plain_knob(x + 46, 50, 14, 1.0, "RAW", "ALL", "AMOUNT", "100%")
        band.append(text(x + 10, FRAME_Y + 13, SAND_INK, "start", "1 · CLEAN", 9, 1.2))
        x += 96
        body += rule(x)
        # 2 GATE
        band.append(text(x + 10, FRAME_Y + 13, SAND_INK, "start", "2 · GATE", 9, 1.2))
        sx, sw = x + 10, 210.0
        body += scope_lanes(sx, 30, sw, 46, thr)
        body += lamps(sx + 4, KEY_Y + 8, "OK")
        x = sx + sw + 30
        body += plain_knob(x + 26, 50, 14, .2, "", "", "HOLD", "200 ms")
        x += 62
        body += rule(x)
        # BYPASS, LEARN
        body += key_hole(x + 10, 40, 50, KEY_H) + lit_key(x + 10, 40, 50, KEY_H, "LEARN", "gS", False)
        body += key_hole(x + 10, KEY_Y + 1, 50, KEY_H) + lit_key(x + 10, KEY_Y + 1, 50, KEY_H, "BYPASS", "gM", False)
        x += 70
    body += rule(x)
    x += 2
    m_out, _ = mult(jack, OUT_C, x, "OUT")
    body += m_out
    x += 110
    mt, mw = meter(x, 1, 5)
    body += mt
    x += mw + 6
    frame = frame_svg(X0 - 4, x - X0 + 4, 0, "DENOISE", split=False) + "".join(band)
    W = x + 60
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"]
    write(variant, W, H, ident_svg(lines) + frame + body)


def two_frames():
    """I: the jacks in one frame, the settings in another beside it, RANGE added"""
    jack = open(os.path.join(CODE, "jack.svg")).read()
    green, ink = "#427935", "#f3efe6"
    thr = 0.5
    # the jacks' frame: IN and its meter, a rule, OUT and its meter
    x = X0
    body, _ = mult(jack, IN_C, x, "IN")
    x += 110
    mt, mw = meter(x, 1, 8)
    body += mt
    x += mw + 6
    body += f'<path d="M{x},32 V94" stroke="{green}" stroke-width="1.2" stroke-opacity=".9"/>'
    x += 2
    m_out, _ = mult(jack, OUT_C, x, "OUT")
    body += m_out
    x += 110
    mt, mw = meter(x, 1, 5)
    body += mt
    x += mw + 6
    frames = frame_svg(X0 - 4, x - X0 + 4, 0, "DENOISE", split=False, band=green, ink=ink)
    # the settings' frame, 10 after it
    f0 = x + 10
    sx, sw = f0 + 10, 266.0
    body += scope(sx, 32, sw, 38, thr)
    body += key_hole(sx, KEY_Y + 1, 44, KEY_H) + lit_key(sx, KEY_Y + 1, 44, KEY_H, "BYPASS", "gM", False)
    body += key_hole(sx + 50, KEY_Y + 1, 44, KEY_H) + lit_key(sx + 50, KEY_Y + 1, 44, KEY_H, "LEARN", "gS", False)
    body += lamps(sx + 104, KEY_Y + 8, "OK")
    x = sx + sw + 10
    # the knobs' names on the band over them, as VOLUME's; what they are at under them; their
    # ends round them (2026-11-30)
    knobs = [(x + 30, .2, "0", "1 s", "HOLD", "200 ms"), (x + 94, 0.0, "−∞", "0", "RANGE", "−∞ dB"), (x + 158, 1.0, "DRY", "WET", "MIX", "100%")]
    heads = ""
    for kx, f, lo, hi, name, value in knobs:
        body += plain_knob(kx, 50, 14, f, lo, hi, "", value)
        heads += text(kx, FRAME_Y + 13, ink, "middle", name, 9, 1.2)
    x += 198
    frames += frame_svg(f0, x - f0, 0, "DENOISE · SETTINGS", split=False, band=green, ink=ink) + heads
    W = x + 60
    lines = [f"EFFECT{' ' * 13}RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"]
    write("i", W, H, ident_svg(lines) + frames + body)


if __name__ == "__main__":
    for v in "abc":
        main(v)
    one_unit("d")
    two_units()
    one_unit("f")
    plain("g")
    plain("h")
    two_frames()
