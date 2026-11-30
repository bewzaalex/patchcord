# WAVEMAKER (2026-11-30: the test tone's new name, as it plays noise too, not a tone only): the
# test tone made by Patchcord itself (2026-11-30): its own generator in a `pw_stream` instead
# of PipeWire's `audiotestsrc` (no line in PipeWire's config any more, any wave, really mono). It
# is a playing stream now (Stream/Output/Audio): its frame a playback stream's brown, on black (a
# program's node: Patchcord's), PipeWire's own VOLUME and MUTE (mono: no BAL, no SPLIT), one OUT
# jack. It lives while Patchcord runs, as DENOISE (ADR 0030). The waves: SINE, SQUARE, SAW and
# two noises, WHITE and PINK (for a speaker or a room: no pitch, so FREQ is dimmed for them).
#
# Three ways to choose the wave, each in one unit: GENERATOR on its screen, MONO · its wave
# under it (ADR 0005's rules), REMOVE under the screen:
#   A  four lit keys in a block of their own before FREQ, two over two: SINE SQUARE / SAW NOISE;
#      NOISE goes WHITE → PINK → WHITE (its key says which), the lit one is what plays
#   B  a WAVE switch: a small knob (BAL's size) that clicks between five positions, their names
#      round it as FREQ's values are (SINE, SQUARE, SAW, WHITE, PINK), the one it is at lit
#   C  WAVE ▾: a key as PROFILE's, under the band before FREQ, its list the five waves
#   D  a vertical switch: a lever in a slot that slides between five positions, one a wave, their
#      names beside it and a little picture of each wave after its name, the one it is at lit (as
#      a synth's waveform selector)
#
# FREQ before WAVE in all four (2026-11-30: it was after).
#
# Setting the frequency exactly, six ways, on D (`freq-1.png` … `freq-6.png`):
#   1  a readout under the knob ("440.0 Hz"): the wheel steps the digit under the pointer
#      (underlined), a click types a number
#   2  COARSE and FINE: a small FINE knob beside FREQ (±5%), the exact value on the screen as it
#      turns
#   3  RANGE: a switch of three decades (20–200, 200–2k, 2k–20k) after FREQ, FREQ across the one
#      chosen, its scale even (chosen, 2026-11-30)
#   4  notes: 1's readout says the note too (A4 440.0 Hz); Ctrl+wheel a semitone
#   5  typed on the screen: a double click on it, the number typed there, Enter
#   6  more values round the knob: a third of an octave's standard ones, the wheel stepping
#
#   python3 waves.py   (writes waves-a.png … waves-d.png, freq-1.png … freq-6.png next to it)
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

BROWN, INK = "#bb5a2a", "#f3efe6"     # a playback stream's frame, and its band's lettering
STOPS = [(20, "20", -135.0), (100, "100", -90.0), (440, "440", -45.0), (1000, "1k", 45.0), (5000, "5k", 90.0), (20000, "20k", 135.0)]
WAVES = ["SINE", "SQUARE", "SAW", "WHITE", "PINK"]


def freq_radial(cx, cy, stops, lit=None, at=0.0):
    """FREQ with its values round the knob, each beside its own tick, no lines out to columns
    (2026-11-30: as the reference the user gave): a long tick at a value, a small one between"""
    s = ""
    for i in range(13):
        a = -135 + 22.5 * i
        long_ = any(abs(a - t[2]) < .1 for t in stops)
        on = long_ and any(abs(a - t[2]) < .1 and t[0] == lit for t in stops)
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{d.pt(d.polar(cx, cy, a, 21 if long_ else 19.5))}" stroke="{d.AMBER if on else d.PRINT}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .6}"/>'
    for hz, lab, a in stops:
        on = hz == lit
        ink = d.AMBER if on else d.PRINT
        lx, ly = d.polar(cx, cy, a, 26)
        anchor = "end" if a < -5 else "start" if a > 5 else "middle"
        s += d.text(lx, ly + 2.8, ink, anchor, lab)
    s += d.knob(cx, cy, 14, at)
    return s


def freq_block(x, cx, dim=False, cy=None, stops=None, row_gap=22.0, small=True):
    """FREQ as the code draws it (face::mix_pic): its knob in the middle of the frame, the values
    a click goes to in two columns either side, each on a level line from its tick; 440 lit"""
    cy = (36.5 + 110) / 2 - 10 if cy is None else cy
    STOPS = stops or globals()["STOPS"]
    s = ""
    for i in range(13 if small else 0):
        a = -135 + 22.5 * i
        if not any(abs(a - t[2]) < .1 for t in STOPS):
            s += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{d.pt(d.polar(cx, cy, a, 19.5))}" stroke="{d.PRINT}" stroke-width=".9" opacity=".6"/>'
    for hz, lab, a in STOPS:
        on = hz == 440 and not dim
        ink = d.AMBER if on else d.PRINT
        tx, ty = d.polar(cx, cy, a, 21)
        side = -1 if tx < cx else 1
        import math
        r = math.radians(a)
        # (the rows `row_gap` apart: a value's line goes out along its tick to its row's height)
        reach = row_gap / abs(math.cos(r)) if abs(math.cos(r)) > .1 else 21
        ex, ey = cx + reach * math.sin(r), cy - max(reach, 21) * math.cos(r)
        # (the columns 27 out, not 34 as in the code now: nearer the knob, 2026-11-30)
        col = cx + side * 27
        op = 1 if on else .6
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{tx:.2f},{ty:.2f} L{ex:.2f},{ey:.2f} L{col:.2f},{ey:.2f}" fill="none" stroke="{ink}" stroke-width="{1.2 if on else .8}" opacity="{op}"/>'
        s += d.text(col + side * 2, ey + 2.8, ink, "end" if side < 0 else "start", lab)
    s += d.knob(cx, cy, 14, (-45 + 135) / 270)
    if dim:
        s = f'<g opacity=".35">{s}</g>'
    return s, cy


def volume_block(cx):
    """VOLUME, mono (no BAL): its knob, its scale with the red past 100%, MUTE under it"""
    cy = 50.0
    s = f'<path d="M{d.pt(d.polar(cx, cy, 45, 19.5))} A19.5,19.5 0 0 1 {d.pt(d.polar(cx, cy, 135, 19.5))}" fill="none" stroke="#d2402f" stroke-width="2.2" opacity=".85"/>'
    for i in range(13):
        a = -135 + 22.5 * i
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{d.pt(d.polar(cx, cy, a, 21 if i % 4 == 0 else 19.5))}" stroke="{d.PRINT}" stroke-width=".9" opacity=".6"/>'
    s += d.knob(cx, cy, 14, .1)
    s += d.key_hole(cx - 22, d.KEY_Y + 1, 44, d.KEY_H) + d.lit_key(cx - 22, d.KEY_Y + 1, 44, d.KEY_H, "MUTE", "gM", False)
    return s


def wave_keys(x):
    """A: four lit keys, two over two"""
    s = ""
    keys = [("SINE", True), ("SQUARE", False), ("SAW", False), ("PINK", False)]
    for i, (name, on) in enumerate(keys):
        kx, ky = x + 22 + (i % 2) * 48, 44 + (i // 2) * 22
        s += d.key_hole(kx, ky, 44, d.KEY_H) + d.lit_key(kx, ky, 44, d.KEY_H, name, "gS", on)
    s += d.text(x + 70, d.KEY_Y + 10.8, d.PRINT, "middle", "NOISE: WHITE · PINK", 5.5, 0.4)
    return s, 140


def wave_switch(x):
    """B: a small knob that clicks between five positions, their names round it"""
    cx, cy = x + 70, 58.0
    s = ""
    angles = [-120, -60, 0, 60, 120]
    for name, a in zip(WAVES, angles):
        on = name == "SINE"
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 12.5))} L{d.pt(d.polar(cx, cy, a, 16))}" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        lx, ly = d.polar(cx, cy, a, 20)
        anchor = "middle" if abs(a) < 1 else "end" if a < 0 else "start"
        s += d.text(lx, ly + (2.5 if abs(a) > 90 else 1.5 if abs(a) > 1 else -1), ink, anchor, name, 6, 0.4)
    s += d.knob(cx, cy, 9.6, (-120 + 135) / 270)
    return s, 140


def wave_list(x):
    """C: WAVE ▾, a key as PROFILE's, what it plays on it"""
    s = (f'<rect x="{x + 31}" y="56" width="78" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
         + d.text(x + 70, 65.6, "#e6e7e8", "middle", "SINE ▾"))
    return s, 140


def glyph(name, x, y, ink, op):
    """a wave's little picture, 16 wide and 5 high, its middle at y: a period and a half of it"""
    import math
    import random
    # (5 high: 7 stood out beside the names, 2026-11-30)
    w, h = 16.0, 2.5
    pts = []
    if name == "SINE":
        pts = [(x + w * i / 32, y - h * math.sin(i / 32 * 3 * math.pi)) for i in range(33)]
    elif name == "SQUARE":
        pts = [(x, y + h), (x, y - h), (x + 5.3, y - h), (x + 5.3, y + h), (x + 10.6, y + h), (x + 10.6, y - h), (x + w, y - h)]
    elif name == "SAW":
        pts = [(x, y + h), (x + 5.3, y - h), (x + 5.3, y + h), (x + 10.6, y - h), (x + 10.6, y + h), (x + w, y - h)]
    else:
        # noise: white jumps every step, pink wanders (its steps summed, the low ones stronger)
        rnd = random.Random(5 if name == "WHITE" else 9)
        v = 0.0
        for i in range(17):
            if name == "WHITE":
                v = rnd.uniform(-1, 1)
            else:
                v = max(-1, min(1, v * .7 + rnd.uniform(-.6, .6)))
            pts.append((x + w * i / 16, y - h * v))
    d_ = "M" + " L".join(f"{px:.2f},{py:.2f}" for px, py in pts)
    return f'<path d="{d_}" fill="none" stroke="{ink}" stroke-width="1" stroke-linejoin="round" opacity="{op}"/>'


def wave_slide(x):
    """D: a vertical switch, its lever at SINE, the five waves beside it, top to bottom"""
    # (no longer first: it needn't keep clear of the frame's name, so as narrow as it can be)
    sx, top, step = x + 22, 38.0, 13.0
    s = (f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{4 * step + 10}" rx="4" fill="#0b0c0d"/>'
         f'<path d="M{sx - 2.5},{top - 3} v{4 * step + 6}" stroke="#000" stroke-opacity=".5"/>'
         f'<path d="M{sx + 3.5},{top - 3} v{4 * step + 6}" stroke="#fff" stroke-opacity=".12"/>')
    at = 0
    for i, name in enumerate(WAVES):
        y = top + i * step
        on = i == at
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{sx + 8},{y} h6" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        s += d.text(sx + 18, y + 2.8, ink, "start", name)
        # its picture beside its name, lit with it (2026-11-30)
        s += glyph(name, sx + 62, y, ink, 1 if on else .7)
    # the lever: a ribbed cap over its slot
    ly = top + at * step
    s += (f'<rect x="{sx - 9 + .8}" y="{ly - 5 + 1.6}" width="18" height="10" rx="2" fill="#000" opacity=".5"/>'
          f'<rect x="{sx - 9}" y="{ly - 5}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
          + "".join(f'<path d="M{sx - 6},{ly - 2 + k * 2}h12" stroke="#fff" stroke-opacity=".12" stroke-width=".7"/>' for k in range(3))
          + f'<path d="M{sx - 6},{ly} h12" stroke="#ffb02e" stroke-width="1.4"/>')
    return s, 112


def unit(variant, freq=None, lines=None, out=None):
    jack = open(os.path.join(d.CODE, "jack.svg")).read()
    x = d.X0
    heads = []
    # FREQ first, then WAVE (2026-11-30); the frame is TONE (not WAVEMAKER again, the device's
    # name over the screen), FREQ's heading clear of it
    if freq is None:
        fb, _ = freq_block(x, x + 66)
        body = fb
        heads.append((x + 66, "FREQ"))
        x += 118
    else:
        fb, fw, fh = freq(x)
        body = fb
        heads += fh
        x += fw
    body += f'<path d="M{x},32 V94" stroke="{BROWN}" stroke-width="1.2"/>'
    wave, ww = {"a": wave_keys, "b": wave_switch, "c": wave_list, "d": wave_slide}[variant](x)
    body += wave
    heads.append((x + ww / 2, "WAVE"))
    x += ww
    # OUT, then its VOLUME and MUTE right of it, its meter last: as every frame in the code has
    # a port's controls (2026-11-30: VOLUME stood before OUT)
    body += f'<path d="M{x},32 V94" stroke="{BROWN}" stroke-width="1.2"/>'
    m_out, _ = d.mult(jack, d.OUT_C, x + 2, "OUT")
    body += m_out
    x += 112
    body += f'<path d="M{x},32 V94" stroke="{BROWN}" stroke-width="1.2"/>'
    body += volume_block(x + 36)
    heads.append((x + 36, "VOLUME"))
    x += 72
    mt, mw = d.meter(x, 1, 5)
    body += mt
    x += mw + 6
    frame = d.frame_svg(d.X0 - 4, x - d.X0 + 4, 0, "TONE", split=False, band=BROWN, ink=INK)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, INK, "middle", word, 9, 1.2)
    W = x + 60
    lines = lines or [f"GENERATOR{' ' * 10}RUNNING", "MONO · SINE", "1 NODE  1 PORT  NO LINKS"]
    ident = d.ident_svg(lines).replace(">DENOISE<", ">WAVEMAKER<", 1)
    name = out or f"waves-{variant}"
    d.write(name, W, d.H, ident + frame + body)
    os.replace(os.path.join(d.HERE, f"{name}.png"), os.path.join(HERE, f"{name}.png"))


# --- setting the frequency exactly (2026-11-30): six ways, on D ---

def readout(cx, y, text, hot=None, w=68.0):
    """a small amber readout as the screen's, its digit `hot` (an index into text) marked: the one
    the wheel steps"""
    s = (f'<rect x="{cx - w / 2 - 2}" y="{y - 2}" width="{w + 4}" height="18" rx="3" fill="#0b0c0d"/>'
         f'<rect x="{cx - w / 2}" y="{y}" width="{w}" height="14" rx="2" fill="url(#gLcd)"/>')
    s += f'<text x="{cx}" y="{y + 10.6}" font-family="Noto Sans Mono" font-size="10" font-weight="bold" fill="#3a2408" text-anchor="middle" xml:space="preserve">{text}</text>'
    if hot is not None:
        cw = 6.02
        x0 = cx - len(text) * cw / 2
        s += f'<path d="M{x0 + hot * cw + .5:.2f},{y + 12.4} h{cw - 1:.2f}" stroke="#3a2408" stroke-width="1.2"/>'
    return s


def p1(x):
    """1: a readout under the knob, its digits stepped by the wheel (the one the pointer is on
    underlined), a click to type a number"""
    cx = x + 66
    # (the knob higher, its rows nearer: room for the readout under it)
    fb, _ = freq_block(x, cx, cy=52.0, row_gap=14.0)
    fb += readout(cx, 80, "  440.0 Hz", hot=4)
    return fb, 118, [(cx, "FREQ")]


def p2(x):
    """2: COARSE and FINE: FREQ as it is, a small FINE knob beside it (±5%); the exact value on
    the screen while it turns"""
    cx = x + 66
    fb, _ = freq_block(x, cx)
    fx, fy = x + 140, 58.0
    for i in range(9):
        a = -135 + 33.75 * i
        fb += f'<path d="M{d.pt(d.polar(fx, fy, a, 11.5))} L{d.pt(d.polar(fx, fy, a, 14 if i in (0, 4, 8) else 13))}" stroke="{d.PRINT}" stroke-width="{1.2 if i == 4 else .9}" opacity="{1 if i == 4 else .6}"/>'
    fb += d.knob(fx, fy, 9.6, .5)
    fb += d.text(fx - 13, fy + 19, d.PRINT, "middle", "−5%", 5.5, 0.4) + d.text(fx + 13, fy + 19, d.PRINT, "middle", "+5%", 5.5, 0.4)
    return fb, 168, [(cx, "FREQ"), (fx, "FINE")]


def p3(x):
    """3: FREQ, then RANGE (2026-11-30: chosen, FREQ first): a switch of three decades, the knob
    across the one chosen, its scale even (200 … 2k: at 440 Hz it points between 200 and 500, no
    value lit)"""
    import math
    cx = x + 66
    stops = [(200, "200", -135.0), (500, "500", -90.0), (800, "800", -45.0), (1100, "1.1k", 45.0), (1400, "1.4k", 90.0), (2000, "2k", 135.0)]
    # (its values beside their ticks round the knob, no lines out: 2026-11-30)
    # (the knob higher, what it is at under it as a DENOISE's knobs have: 2026-11-30)
    fb = freq_radial(cx, 54.0, stops, lit=None, at=(440 - 200) / 1800)
    fb += d.text(cx, d.KEY_Y + 10.8, d.PRINT, "middle", "440 Hz")
    sx, top, step = x + 136, 44.0, 18.0
    fb += f'<path d="M{x + 118},32 V94" stroke="{BROWN}" stroke-width="1.2"/>'
    fb += f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{2 * step + 10}" rx="4" fill="#0b0c0d"/>'
    for i, name in enumerate(["2k–20k", "200–2k", "20–200"]):
        y = top + i * step
        on = i == 1
        ink = d.AMBER if on else d.PRINT
        fb += f'<path d="M{sx + 8},{y} h5" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        fb += d.text(sx + 16, y + 2.8, ink, "start", name, 6.5, 0.4)
    ly = top + step
    fb += (f'<rect x="{sx - 9}" y="{ly - 5}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
           f'<path d="M{sx - 6},{ly} h12" stroke="#ffb02e" stroke-width="1.4"/>')
    del math
    return fb, 198, [(cx, "FREQ"), (x + 158, "RANGE")]


def p4(x):
    """4: notes: the readout says the note and how far off it is in cents; Ctrl+wheel a semitone"""
    cx = x + 66
    fb, _ = freq_block(x, cx, cy=52.0, row_gap=14.0)
    fb += readout(cx, 80, "A4 440.0 Hz", w=78)
    return fb, 118, [(cx, "FREQ")]


def p5(x):
    """5: typed on the screen: FREQ as it is; a double click on the screen (or Ctrl+click on the
    knob) and the number is typed there"""
    fb, _ = freq_block(x, x + 66)
    return fb, 118, [(x + 66, "FREQ")]


def p6(x):
    """6: more values round the knob: a third of an octave's standard ones a click goes to, in two
    columns of five evenly apart, each on a line from its tick; the wheel steps from one to the
    next"""
    import math
    cx, cy = x + 66, 63.0
    left = [(20, "20", -135.0), (50, "50", -105.0), (100, "100", -75.0), (250, "250", -45.0), (440, "440", -15.0)]
    right = [(1000, "1k", 15.0), (2000, "2k", 45.0), (5000, "5k", 75.0), (10000, "10k", 105.0), (20000, "20k", 135.0)]
    fb = ""
    for i in range(31):
        a = -135 + 270 * i / 30
        fb += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{d.pt(d.polar(cx, cy, a, 19))}" stroke="{d.PRINT}" stroke-width=".6" opacity=".5"/>'
    for col, side in ((left, -1), (right, 1)):
        # top to bottom: the left column from 440 down to 20, the right from 1k down to 20k
        order = sorted(col, key=lambda t: math.cos(math.radians(t[2])), reverse=True)
        for k, (hz, lab, a) in enumerate(order):
            ey = 38 + k * 12
            on = hz == 440
            ink = d.AMBER if on else d.PRINT
            tx, ty = d.polar(cx, cy, a, 21)
            ex = cx + side * 27
            fb += f'<path d="M{d.pt(d.polar(cx, cy, a, 17.5))} L{tx:.2f},{ty:.2f} L{ex:.2f},{ey:.2f}" fill="none" stroke="{ink}" stroke-width="{1.2 if on else .7}" opacity="{1 if on else .55}"/>'
            fb += d.text(ex + side * 2, ey + 2.6, ink, "end" if side < 0 else "start", lab, 6.5, 0.4)
    fb += d.knob(cx, cy, 14, (-15 + 135) / 270)
    return fb, 126, [(cx, "FREQ")]


if __name__ == "__main__":
    for v in "abcd":
        unit(v)
    base = [f"GENERATOR{' ' * 10}RUNNING", "MONO · SINE", "1 NODE  1 PORT  NO LINKS"]
    turning = [f"GENERATOR{' ' * 10}RUNNING", "TONE · FREQ", "440.0 Hz"]
    typing = [f"GENERATOR{' ' * 10}RUNNING", "TONE · FREQ: TYPE IT", "1250_ Hz"]
    for n, (f, lines) in enumerate([(p1, base), (p2, turning), (p3, base), (p4, base), (p5, typing), (p6, base)], 1):
        unit("d", f, lines, f"freq-{n}")
    del subprocess
