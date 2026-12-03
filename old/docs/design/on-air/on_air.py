# ON AIR (2026-11-30): a virtual input Patchcord makes, that apps see as a microphone, with
# push-to-talk built in. Anything patched into its IN (a mic, an app, AMBIENCE, WAVEMAKER) is
# summed by PipeWire (a simple mixer: one stereo jack, the levels set at the sources); Discord,
# Zoom or OBS record from its OUT. Stereo. Its modes: OPEN (always heard), PTT (heard while the key
# is held), PTM (heard but while it is held). Off is its MUTE, as any device's (2026-11-30: an OFF
# mode was the same thing twice), and MUTE comes first: muted, nothing is heard, TALK held or not,
# and the sign stays dark. TAIL keeps it open a moment after the key is
# let go, so the last word isn't cut. CLICK: a radio's click in your own ears as it opens and
# shuts, played by a stream of its own (a node more, so a frame more: CLICK, its OUT linked by
# WirePlumber to the default output as WAVEMAKER's, ADR 0035, and patched elsewhere at will); its
# MUTE is the click off, its VOLUME how loud.
# Its key: each ON AIR its own, chosen by the user in the desktop's own dialog (the XDG portal's
# GlobalShortcuts, which tells a key's press and release apart); the key it has is on its face, a
# dark key under the screen with the key's name (CTRL+SPACE), clicked to choose or change it (SET
# when it has none; 2026-11-30: a keyboard's white keycap on the face first). It goes
# when Patchcord does, as every unit.
#
# Two frames, as two nodes (ADR 0014): TX, the virtual input: IN at the left, its controls, OUT at
# the right with GAIN · BAL, SPLIT and MUTE, SIG (as any source's); then CLICK, a playing
# stream's: its OUT, VOLUME and MUTE, SIG. Black (Patchcord's node), its frame a virtual
# source's blue, named TX (not ON AIR again). Its screen by ADR 0005's rules: VIRTUAL INPUT and
# its state (ON AIR / MUTED); STEREO · its mode; its links. Its key and REMOVE under the screen.
#
#   A  a studio's sign: ON AIR in red behind dark glass, lit while it is heard; under it TALK, a key
#      as MUTE lit blue while held with the mouse (a big red round key first), and its key (KEY beside it); TAIL; the mode on a vertical
#      switch (2026-11-30: a rotary first; TALK and the key the other way round)
#   C  as WAVEMAKER and AMBIENCE: the mode on a vertical switch, a small ON AIR window beside it,
#      TALK in the row of keys, TAIL
#
#   python3 on_air.py   (writes a.png, a-off.png, c.png next to it; needs rsvg-convert)
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

BLUE, INK = "#2f6fa8", "#eef3f8"      # a virtual source's frame, and its band's lettering
OUT_C = "#2f6fa8"                     # CAPTURE's jacks
RED, RED_OFF = "#ff3b2f", "#3a1513"
MODES = ["OPEN", "PTT", "PTM"]
JACK = open(os.path.join(d.CODE, "jack.svg")).read()


def rule(x):
    return f'<path d="M{x},32 V94" stroke="{BLUE}" stroke-width="1.2"/>'


def dark_key(x, y, w, label, h=14.0):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
            + d.text(x + w / 2, y + h / 2 + 2.6, "#e6e7e8", "middle", label))


def small_knob(cx, cy, frac, lo, hi, value, vy=None):
    """a small knob (BAL's size) with its ends and what it is at"""
    s = ""
    for i in range(9):
        a = -135 + 33.75 * i
        s += f'<path d="M{d.pt(d.polar(cx, cy, a, 11.5))} L{d.pt(d.polar(cx, cy, a, 14 if i in (0, 8) else 13))}" stroke="{d.PRINT}" stroke-width=".9" opacity=".6"/>'
    s += d.knob(cx, cy, 9.6, frac)
    lx, ly = d.polar(cx, cy, -135, 17)
    rx, ry = d.polar(cx, cy, 135, 17)
    s += d.text(lx, ly + 6, d.PRINT, "end", lo, 5.5, 0.4) + d.text(rx, ry + 6, d.PRINT, "start", hi, 5.5, 0.4)
    s += d.text(cx, vy if vy is not None else d.KEY_Y + 10.8, d.PRINT, "middle", value)
    return s


def sign(x, y, w, h, on, size=15.0):
    """ON AIR behind dark glass: the letters red while it is heard, dark red when not (no glow)"""
    s = (f'<rect x="{x - 2}" y="{y - 2}" width="{w + 4}" height="{h + 4}" rx="4" fill="#0b0c0d"/>'
         f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="3" fill="#160707"/>'
         f'<path d="M{x + 2},{y + 1.5} h{w - 4}" stroke="#fff" stroke-opacity=".08"/>')
    s += d.text(x + w / 2, y + h / 2 + size * 0.36, RED if on else RED_OFF, "middle", "ON AIR", size, 2.4)
    return s


# --- the key's look (2026-11-30: a white keyboard keycap wasn't the rack's make), on short and
# long keys (F13 … CTRL+SHIFT+F12), three ways, `keys.png` ---

def text_w(t, size=7.5, spacing=0.8):
    """about how wide `d.text` draws it"""
    return len(t) * (size * 0.62 + spacing)


def key_window(x, y, label, w=70.0, h=16.0):
    """1: a small amber window, as the screen's: what the key is, in its font; a name longer than it
    scrolls, as a card's profile on the screen (here cut); KEY printed at its left"""
    t = label if len(label) <= 13 else label[:12] + "…"
    return (d.text(x - 5, y + h / 2 + 2, d.PRINT, "end", "KEY", 5.5, 0.4)
            + f'<rect x="{x - 2}" y="{y - 2}" width="{w + 4}" height="{h + 4}" rx="3" fill="#0b0c0d"/>'
            + f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2" fill="url(#gLcd)"/>'
            + f'<text x="{x + w / 2}" y="{y + h / 2 + 3}" font-family="Noto Sans Mono" font-size="8.5" font-weight="bold" fill="#3a2408" text-anchor="middle">{t}</text>')


def key_dark(x, y, label, h=14.0):
    """2: a dark key, as PROFILE ▾ and REMOVE: as wide as its name, from 40 to 86 (cut past it)"""
    t = label
    while text_w(t) + 14 > 86 and len(t) > 4:
        t = t[:-2] + "…"
    w = max(40.0, text_w(t) + 14)
    return (d.text(x - 5, y + h / 2 + 2.4, d.PRINT, "end", "KEY", 5.5, 0.4)
            + f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
            + d.text(x + w / 2, y + h / 2 + 2.6, "#e6e7e8", "middle", t))


def key_ivory(x, y, label, h=14.0):
    """3: an ivory key in its hole, as SPLIT and MUTE: as wide as its name, from 40 to 86"""
    t = label
    while text_w(t) + 12 > 86 and len(t) > 4:
        t = t[:-2] + "…"
    w = max(40.0, text_w(t) + 12)
    return (d.text(x - 5, y + h / 2 + 2.4, d.PRINT, "end", "KEY", 5.5, 0.4)
            + d.key_hole(x, y, w, h) + d.lit_key(x, y, w, h, t, "gS", False))


KEY_LOOKS = [("1 WINDOW", key_window), ("2 DARK KEY", key_dark), ("3 IVORY KEY", key_ivory)]
KEY_NAMES = ["F13", "MOUSE 5", "CTRL+SPACE", "CTRL+SHIFT+F12"]


def keys_sheet():
    """the three looks, each with a short and long key, on a plain black face"""
    body = ""
    for r, (name, look) in enumerate(KEY_LOOKS):
        y = 30 + r * 40
        body += d.text(20, y + 10, d.PRINT, "start", name, 7, 0.6)
        for k, key in enumerate(KEY_NAMES):
            body += look(140 + k * 130, y, key)
    d.write("on-air-keys", 700, 150, body)
    os.replace(os.path.join(d.HERE, "on-air-keys.png"), os.path.join(HERE, "keys.png"))


def slide(x, at, top=39.0, step=11.0):
    """the mode on a vertical switch, as WAVEMAKER's WAVE"""
    sx = x + 18
    n = len(MODES)
    s = (f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{(n - 1) * step + 10}" rx="4" fill="#0b0c0d"/>'
         f'<path d="M{sx - 2.5},{top - 3} v{(n - 1) * step + 6}" stroke="#000" stroke-opacity=".5"/>')
    for i, name in enumerate(MODES):
        y = top + i * step
        on = i == at
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{sx + 8},{y} h5" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        s += d.text(sx + 16, y + 2.6, ink, "start", name, 6.5, 0.4)
    ly = top + at * step
    s += (f'<rect x="{sx - 9}" y="{ly - 5}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
          f'<path d="M{sx - 6},{ly} h12" stroke="{d.AMBER}" stroke-width="1.4"/>')
    return s


def block_a(x, on, mode):
    """A: the sign, TALK under it; TAIL; MODE on a vertical switch"""
    # (the sign as narrow as TALK under it lets it be: 2026-11-30, it was 140 wide)
    s = sign(x + 12, 36, 100, 26, on)
    # TALK: a key as MUTE, lit blue (CUE's glass) while it is held (2026-11-30: a big red round key
    # first)
    s += d.key_hole(x + 32, d.KEY_Y + 1, 60, d.KEY_H) + d.lit_key(x + 32, d.KEY_Y + 1, 60, d.KEY_H, "TALK", "gC", on and mode == 1)
    s += rule(x + 124)
    s += small_knob(x + 156, 56, .25, "0", "1 s", "250 ms")
    s += rule(x + 188)
    # (its positions spread over the section's height, in its middle both ways: 2026-11-30)
    s += slide(x + 196, mode, top=44.0, step=20.0)
    return s, 272, [(x + 156, "TAIL"), (x + 228, "MODE")]


def block_c(x, on, mode):
    """C: the mode's switch, TALK under it; a small ON AIR window; TAIL"""
    s = slide(x, mode)
    s += d.key_hole(x + 10, d.KEY_Y + 1, 46, d.KEY_H) + d.lit_key(x + 10, d.KEY_Y + 1, 46, d.KEY_H, "TALK", "gC", on)
    s += sign(x + 78, 38, 76, 16, on, 8.5)
    s += small_knob(x + 116, 66, .25, "0", "1 s", "250 ms", vy=d.KEY_Y + 12.8)
    return s, 214, [(x + 40, "MODE"), (x + 116, "TAIL")]


def out_controls(x):
    """GAIN · BAL, SPLIT and MUTE under them, SIG: as any source's"""
    s = rule(x)
    vx, bx = x + 32, x + 74
    for i in range(13):
        a = -135 + 22.5 * i
        s += f'<path d="M{d.pt(d.polar(vx, 50, a, 17.5))} L{d.pt(d.polar(vx, 50, a, 21 if i % 4 == 0 else 19.5))}" stroke="{d.PRINT}" stroke-width=".9" opacity=".6"/>'
    s += d.knob(vx, 50, 14, .66)
    for i in range(9):
        a = -135 + 33.75 * i
        s += f'<path d="M{d.pt(d.polar(bx, 54, a, 11.5))} L{d.pt(d.polar(bx, 54, a, 14 if i in (0, 4, 8) else 13))}" stroke="{d.PRINT}" stroke-width="{1.2 if i == 4 else .9}" opacity="{1 if i == 4 else .6}"/>'
    s += d.knob(bx, 54, 9.6, .5)
    s += d.text(bx - 9, 72, d.PRINT, "middle", "L", 5.5, 0.4) + d.text(bx + 9, 72, d.PRINT, "middle", "R", 5.5, 0.4)
    s += d.key_hole(vx - 20, d.KEY_Y + 1, 38, d.KEY_H) + d.lit_key(vx - 20, d.KEY_Y + 1, 38, d.KEY_H, "SPLIT", "gS", False)
    s += d.key_hole(vx + 22, d.KEY_Y + 1, 38, d.KEY_H) + d.lit_key(vx + 22, d.KEY_Y + 1, 38, d.KEY_H, "MUTE", "gM", False)
    heads = [(x + 53, "GAIN · BAL")]
    x += 100
    mt, mw = d.meter(x, 2, 7)
    heads.append((x + mw / 2, "SIG"))
    return s + mt, x + mw + 6, heads


SOUNDS = ["CLICK", "SQUELCH", "ROGER", "QUINDAR", "BLIP"]


def sound_glyph(k, x, y, ink, op):
    """a sound's little picture, 16 wide and about 6 high, its middle at y: what it does in time"""
    st = f'fill="none" stroke="{ink}" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" opacity="{op}"'
    if k == 0:
        # CLICK: a tick as it goes on, one as it goes off
        return f'<path d="M{x},{y} h3 l1,-3 l1,6 l1,-3 h5 l1,-2 l1,4 l1,-2 h2" {st}/>'
    if k == 1:
        # SQUELCH: a rush of noise as it goes off, dying away
        pts = [(0, 0), (2, 0), (3, -3), (4, 3), (5, -3), (6, 2.6), (7, -2.4), (8, 2), (9, -1.6), (10, 1.2), (11, -.8), (12, .5), (13, -.3), (16, 0)]
        return f'<path d="M' + " L".join(f"{x + px:.1f},{y + py:.1f}" for px, py in pts) + f'" {st}/>'
    if k == 2:
        # ROGER: a beep at the end
        return f'<path d="M{x},{y} h9 v-3 h4 v3 h3" {st}/>'
    if k == 3:
        # QUINDAR: a tone at the start, a tone at the end
        return f'<path d="M{x},{y} v-3 h3 v3 h7 v-3 h3 v3 h3" {st}/>'
    # BLIP: two soft dots
    return f'<circle cx="{x + 5}" cy="{y}" r="1.4" {st}/><circle cx="{x + 11}" cy="{y}" r="1.4" {st}/>'


def notice_frame(x, at=1):
    """NOTICE (2026-11-30: CLICK first): a playing stream's frame (brown), stereo: its SOUND on a
    vertical switch (each named, its picture beside it), its OUT, VOLUME · BAL with SPLIT and MUTE
    under them, SIG"""
    brown, ink = "#bb5a2a", "#f3efe6"
    s, x0 = "", x
    sx, top, step = x + 20, 40.0, 11.0
    n = len(SOUNDS)
    s += (f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{(n - 1) * step + 10}" rx="4" fill="#0b0c0d"/>'
          f'<path d="M{sx - 2.5},{top - 3} v{(n - 1) * step + 6}" stroke="#000" stroke-opacity=".5"/>')
    for k, name in enumerate(SOUNDS):
        y = top + k * step
        on = k == at
        ink_k = d.AMBER if on else d.PRINT
        s += f'<path d="M{sx + 8},{y} h5" stroke="{ink_k}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        s += d.text(sx + 16, y + 2.5, ink_k, "start", name, 6.5, 0.4)
        s += sound_glyph(k, sx + 70, y, ink_k, 1 if on else .7)
    ly = top + at * step
    s += (f'<rect x="{sx - 9}" y="{ly - 5}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
          f'<path d="M{sx - 6},{ly} h12" stroke="{d.AMBER}" stroke-width="1.4"/>')
    # (no SOUND heading: the frame's name, NOTICE, stands over the switch, as NATURE over AMBIENCE's)
    heads = []
    x += 112
    s += f'<path d="M{x},32 V94" stroke="{brown}" stroke-width="1.2"/>'
    m, w = d.mult(JACK, d.OUT_C, x + 2, "OUT")
    s += m
    x += w + 4
    s += f'<path d="M{x},32 V94" stroke="{brown}" stroke-width="1.2"/>'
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
    heads.append((x + 53, "VOLUME · BAL"))
    x += 100
    mt, mw = d.meter(x, 2, 3)
    s += mt
    heads.append((x + mw / 2, "SIG"))
    x += mw + 6
    frame = d.frame_svg(x0, x - x0, 0, "NOTICE", split=False, band=brown, ink=ink)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, ink, "middle", word, 9, 1.2)
    return frame + s, x


def ident(lines, key="CTRL+SPACE"):
    """the name, the screen; under it its key, a dark key as REMOVE (2026-11-30: chosen, `keys.png`
    look 2, under the screen), and REMOVE"""
    s = d.ident_svg(lines).replace(">DENOISE<", ">ON AIR<", 1)
    lx = d.LCD[0]
    old = f'<rect x="{lx + 30.5}" y="86" width="154" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
    s = s.replace(old, "").replace(d.text(lx + 30.5 + 77, 95.6, "#e6e7e8", "middle", "REMOVE"), "")
    # (REMOVE first, the key after it: 2026-11-30, the other way round first)
    # (KEY: inside the key, 2026-11-30: printed beside it first)
    return s + dark_key(lx + 30.5, 86, 60, "REMOVE") + dark_key(lx + 30.5 + 64, 86, 154 - 64, f"KEY: {key}")


def device(out, block, lines, on, mode):
    x = d.X0
    body, heads = "", []
    m, w = d.mult(JACK, d.IN_C, x + 2, "IN")
    body += m
    x += w + 4
    body += rule(x)
    b, bw, h = block(x, on, mode)
    body += b
    heads += h
    x += bw
    body += rule(x)
    m, w = d.mult(JACK, OUT_C, x + 2, "OUT")
    body += m
    x += w + 4
    s, x, h = out_controls(x)
    body += s
    heads += h
    frame = d.frame_svg(d.X0 - 4, x - d.X0 + 4, 0, "TX", split=False, band=BLUE, ink=INK)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, INK, "middle", word, 9, 1.2)
    c, x = notice_frame(x + 10)
    frame += c
    W = x + 60
    # (denoise.write draws into its own folder: under a name of our own there, then moved here)
    d.write(f"on-air-{out}", W, d.H, ident(lines) + frame + body)
    os.replace(os.path.join(d.HERE, f"on-air-{out}.png"), os.path.join(HERE, f"{out}.png"))


if __name__ == "__main__":
    talking = [f"VIRTUAL INPUT{' ' * 7}ON AIR", "STEREO · PTT", "2 NODES  5 PORTS  4 LINKS"]
    muted = [f"VIRTUAL INPUT{' ' * 8}MUTED", "STEREO · PTT", "2 NODES  5 PORTS  4 LINKS"]
    device("a", block_a, talking, True, 1)
    device("a-off", block_a, muted, False, 1)
    device("c", block_c, muted, False, 1)
    keys_sheet()
