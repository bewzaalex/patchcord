# AMBIENCE (2026-11-30): a background-sound generator Patchcord makes itself, as WAVEMAKER (ADR
# 0032): no samples, every sound worked out as it plays (filtered noise, random events), stereo
# (left and right apart: a mono rain sounds like a radio). Six scenes: WIND, SEA, RAIN, STREAM,
# FIRE, CRICKETS. GENERATOR on its screen, a playing stream's brown frame on black (Patchcord's
# node), its OUT one stereo jack (tagged OUT: L and R apart only after SPLIT, as every stereo pair
# in the code) with VOLUME · BAL, SPLIT and MUTE under them, SIG, as an app's OUTPUT is drawn.
#
# Its knobs, the same for every scene (what they do depends on it):
#   INTENSITY  how much: a breeze … a gale, a calm sea … a rough one, a drizzle … a downpour, a
#              trickle … a torrent, embers … a blaze, a few crickets … a field of them
#   TONE       far … near: the sound darker and softer, or brighter and closer
#   WIDTH      how far apart the left and the right are: MONO … WIDE
#
# Three ways to choose the scene, each in one unit:
#   A  a vertical switch, as WAVEMAKER's WAVE: a lever in a slot, six positions, each scene's name
#      and a little picture of it beside it, the one it is at lit
#   B  six lit keys, two by three, the lit one is what plays
#   C  a rotary switch: a small knob (BAL's size) clicking between six positions, their names
#      round it
#
# A sample of the user's own, mixed in:
#   D  A with a SAMPLE block in the same frame: the file's name on a little screen, OPEN… (the
#      desktop's file dialog), CLEAR, LOOP; MIX: the scene … the sample
#   E  a device of its own instead, LOOPER: a file played in a loop, its own stereo OUT and VOLUME;
#      it and AMBIENCE patched into the same input, PipeWire mixes them (each its own VOLUME)
#
#   python3 ambience.py   (writes a.png … e.png next to it; needs rsvg-convert)
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

BROWN, INK = "#bb5a2a", "#f3efe6"     # a playback stream's frame, and its band's lettering
SCENES = ["WIND", "SEA", "RAIN", "STREAM", "FIRE", "CRICKETS"]
AT = 1                                # SEA plays
JACK = open(os.path.join(d.CODE, "jack.svg")).read()


def rule(x):
    return f'<path d="M{x},32 V94" stroke="{BROWN}" stroke-width="1.2"/>'


def glyph(name, x, y, ink, op):
    """a scene's little picture, 16 wide and about 6 high, its middle at y"""
    st = f'fill="none" stroke="{ink}" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" opacity="{op}"'
    if name == "WIND":
        # two gusts: lines that curl at their ends
        return (f'<path d="M{x},{y - 1.5} h10 a2,2 0 1 0 -2,-2" {st}/>'
                f'<path d="M{x + 2},{y + 2} h11 a1.8,1.8 0 1 1 -1.8,1.8" {st}/>')
    if name == "SEA":
        # a wave rolling over
        pts = " ".join(f"{x + 16 * i / 24:.2f},{y + 1.2 - 2.2 * math.sin(i / 24 * 2 * math.pi):.2f}" for i in range(25))
        return f'<polyline points="{pts}" {st}/><path d="M{x},{y + 3.5} h16" {st} stroke-dasharray="2 2"/>'
    if name == "RAIN":
        return "".join(f'<path d="M{x + 2 + 4 * k},{y - 3 + (k % 2) * 1.5} l-1.5,3.5" {st}/>' for k in range(4))
    if name == "STREAM":
        # bubbles
        return "".join(f'<circle cx="{x + cx}" cy="{y + cy}" r="{r}" {st}/>' for cx, cy, r in ((2.5, 1, 1.6), (7.5, -1, 2.2), (13, 1.2, 1.4)))
    if name == "FIRE":
        return f'<path d="M{x + 8},{y + 3.5} c-5,0 -5,-4 -1,-7 c0,2 1,3 2,3 c0,-2 1,-3 2,-4 c2,3 2,8 -3,8 Z" {st}/>'
    # CRICKETS: chirps, short bursts of a pulse
    return "".join(f'<path d="M{x + 1 + 5.5 * k},{y} ' + " ".join(f"l.6,{-2.5 if j % 2 == 0 else 2.5}" for j in range(5)) + f'" {st}/>' for k in range(3))


def scene_switch(x):
    """A: the vertical switch, its lever at SEA"""
    sx, top, step = x + 20, 37.0, 10.5
    n = len(SCENES)
    s = (f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{(n - 1) * step + 10}" rx="4" fill="#0b0c0d"/>'
         f'<path d="M{sx - 2.5},{top - 3} v{(n - 1) * step + 6}" stroke="#000" stroke-opacity=".5"/>'
         f'<path d="M{sx + 3.5},{top - 3} v{(n - 1) * step + 6}" stroke="#fff" stroke-opacity=".12"/>')
    for i, name in enumerate(SCENES):
        y = top + i * step
        on = i == AT
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{sx + 8},{y} h5" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        s += d.text(sx + 16, y + 2.5, ink, "start", name, 6.5, 0.4)
        s += glyph(name, sx + 66, y, ink, 1 if on else .7)
    ly = top + AT * step
    s += (f'<rect x="{sx - 9 + .8}" y="{ly - 5 + 1.6}" width="18" height="10" rx="2" fill="#000" opacity=".5"/>'
          f'<rect x="{sx - 9}" y="{ly - 5}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
          + "".join(f'<path d="M{sx - 6},{ly - 2 + k * 2}h12" stroke="#fff" stroke-opacity=".12" stroke-width=".7"/>' for k in range(3))
          + f'<path d="M{sx - 6},{ly} h12" stroke="{d.AMBER}" stroke-width="1.4"/>')
    return s, 112


def scene_keys(x):
    """B: six lit keys, two by three"""
    s = ""
    for i, name in enumerate(SCENES):
        kx, ky = x + 12 + (i % 2) * 52, 38 + (i // 2) * 20
        s += d.key_hole(kx, ky, 48, 13) + d.lit_key(kx, ky, 48, 13, name, "gS", i == AT)
    return s, 124


def scene_rotary(x):
    """C: a small knob clicking between six positions, their names round it"""
    cx, cy = x + 62, 60.0
    s = ""
    angles = [-125, -75, -25, 25, 75, 125]
    for i, (name, a) in enumerate(zip(SCENES, angles)):
        on = i == AT
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 12.5))} L{d.pt(d.polar(cx, cy, a, 16))}" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        lx, ly = d.polar(cx, cy, a, 20)
        anchor = "end" if a < 0 else "start"
        s += d.text(lx, ly + (3 if abs(a) > 90 else 2), ink, anchor, name, 6, 0.4)
    s += d.knob(cx, cy, 9.6, (angles[AT] + 135) / 270)
    return s, 124


def big_knob(x, frac, left, right, value):
    """a big knob (VOLUME's size) with its scale, its ends round it, what it is at under it"""
    cx = x + 40
    return d.plain_knob(cx, 52.0, 14, frac, left, right, "", value), 80, cx


def knobs(x):
    """INTENSITY, TONE, WIDTH"""
    s, heads = "", []
    for frac, left, right, value, name in ((.6, "LOW", "HIGH", "60%", "INTENSITY"), (.45, "FAR", "NEAR", "45%", "TONE"), (.8, "MONO", "WIDE", "80%", "WIDTH")):
        k, w, cx = big_knob(x, frac, left, right, value)
        s += k
        heads.append((cx, name))
        x += w
    return s, x, heads


def stereo_out(x):
    """OUT: one stereo jack (a mult) carrying L and R, tagged OUT, as the code draws a stereo pair
    (L and R apart only once SPLIT is pressed); VOLUME · BAL (L and R by BAL), SPLIT and MUTE
    under them; SIG, the meter, two columns: as an app's OUTPUT in the code"""
    s = rule(x)
    m, w = d.mult(JACK, d.OUT_C, x + 2, "OUT")
    s += m
    x += w + 4
    s += rule(x)
    vx, bx = x + 32, x + 74
    s += f'<path d="M{d.pt(d.polar(vx, 50, 45, 19.5))} A19.5,19.5 0 0 1 {d.pt(d.polar(vx, 50, 135, 19.5))}" fill="none" stroke="#d2402f" stroke-width="2.2" opacity=".85"/>'
    for i in range(13):
        a = -135 + 22.5 * i
        s += f'<path d="M{d.pt(d.polar(vx, 50, a, 17.5))} L{d.pt(d.polar(vx, 50, a, 21 if i % 4 == 0 else 19.5))}" stroke="{d.PRINT}" stroke-width=".9" opacity=".6"/>'
    s += d.knob(vx, 50, 14, .5)
    for i in range(9):
        a = -135 + 33.75 * i
        s += f'<path d="M{d.pt(d.polar(bx, 54, a, 11.5))} L{d.pt(d.polar(bx, 54, a, 14 if i in (0, 4, 8) else 13))}" stroke="{d.PRINT}" stroke-width="{1.2 if i == 4 else .9}" opacity="{1 if i == 4 else .6}"/>'
    s += d.knob(bx, 54, 9.6, .5)
    s += d.text(bx - 9, 72, d.PRINT, "middle", "L", 5.5, 0.4) + d.text(bx + 9, 72, d.PRINT, "middle", "R", 5.5, 0.4)
    s += d.key_hole(vx - 20, d.KEY_Y + 1, 38, d.KEY_H) + d.lit_key(vx - 20, d.KEY_Y + 1, 38, d.KEY_H, "SPLIT", "gS", False)
    s += d.key_hole(vx + 22, d.KEY_Y + 1, 38, d.KEY_H) + d.lit_key(vx + 22, d.KEY_Y + 1, 38, d.KEY_H, "MUTE", "gM", False)
    heads = [(x + 53, "VOLUME · BAL")]
    x += 100
    mt, mw = d.meter(x, 2, 6)
    heads.append((x + mw / 2, "SIG"))
    return s + mt, x + mw + 6, heads


def sample_block(x):
    """D: SAMPLE: the file's name on a little screen, OPEN… and CLEAR, LOOP lit; then MIX"""
    s = rule(x)
    w = 150.0
    lx, ly, lw = x + 12, 36.0, w - 24
    s += (f'<rect x="{lx - 2}" y="{ly - 2}" width="{lw + 4}" height="18" rx="3" fill="#0b0c0d"/>'
          f'<rect x="{lx}" y="{ly}" width="{lw}" height="14" rx="2" fill="url(#gLcd)"/>'
          f'<text x="{lx + 5}" y="{ly + 10.2}" font-family="Noto Sans Mono" font-size="8.5" font-weight="bold" fill="#3a2408">gulls-harbour.flac</text>')
    s += d.text(lx + lw / 2, ly + 27, d.PRINT, "middle", "STEREO · 2:41 · 44.1 kHz", 5.5, 0.4)
    ky = 70.0
    s += (f'<rect x="{lx}" y="{ky}" width="58" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
          + d.text(lx + 29, ky + 9.6, "#e6e7e8", "middle", "OPEN…")
          + f'<rect x="{lx + 62}" y="{ky}" width="36" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
          + d.text(lx + 80, ky + 9.6, "#e6e7e8", "middle", "CLEAR"))
    s += d.key_hole(lx + 102, ky, 24, 14) + d.lit_key(lx + 102, ky, 24, 14, "LOOP", "gS", True).replace('font-size="7.5"', 'font-size="5.5"')
    heads = [(x + w / 2, "SAMPLE")]
    x += w
    s += rule(x)
    k, kw, cx = big_knob(x, .35, "SCENE", "SAMPLE", "35%")
    s += k
    heads.append((cx, "MIX"))
    return s, x + kw, heads


def device(name, out, lines, chooser=None, sample=False, looper=False):
    x = d.X0
    body, heads = "", []
    if looper:
        # E: the file and how it plays, then its OUT
        s, x2, h = sample_block(x - 0)
        # (no MIX in a LOOPER: drop the last 70 and its heading)
        s = s.rsplit(rule(x + 150), 1)[0].replace(rule(x), "", 1)
        body += s
        heads += h[:1]
        x += 150
    else:
        sel, sw = chooser(x)
        # (no SCENE heading: the frame's name, NATURE, stands over the switch)
        body += sel
        x += sw
        body += rule(x)
        k, x, h = knobs(x)
        body += k
        heads += h
        if sample:
            s, x, h = sample_block(x)
            body += s
            heads += h
    s, x, h = stereo_out(x)
    body += s
    heads += h
    frame = d.frame_svg(d.X0 - 4, x - d.X0 + 4, 0, "LOOP" if looper else "NATURE", split=False, band=BROWN, ink=INK)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, INK, "middle", word, 9, 1.2)
    W = x + 60
    ident = d.ident_svg(lines).replace(">DENOISE<", f">{name}<", 1)
    # (denoise.write draws into its own folder: under a name of our own there, then moved here)
    d.write(f"ambience-{out}", W, d.H, ident + frame + body)
    os.replace(os.path.join(d.HERE, f"ambience-{out}.png"), os.path.join(HERE, f"{out}.png"))


if __name__ == "__main__":
    rest = [f"GENERATOR{' ' * 10}RUNNING", "STEREO · SEA", "1 NODE  2 PORTS  NO LINKS"]
    turning = [f"GENERATOR{' ' * 10}RUNNING", "NATURE · INTENSITY", "SEA ROUGH 60%"]
    device("AMBIENCE", "a", rest, scene_switch)
    device("AMBIENCE", "b", turning, scene_keys)
    device("AMBIENCE", "c", rest, scene_rotary)
    device("AMBIENCE", "d", [f"GENERATOR{' ' * 10}RUNNING", "STEREO · SEA + SAMPLE", "1 NODE  2 PORTS  NO LINKS"], scene_switch, sample=True)
    device("LOOPER", "e", [f"GENERATOR{' ' * 10}RUNNING", "STEREO · LOOP", "1 NODE  2 PORTS  NO LINKS"], looper=True)
