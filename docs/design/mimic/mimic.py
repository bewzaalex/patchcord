# MIMIC (named VOICE while drawn; 2026-12-01): voice effects made simple, a device Patchcord makes (as DENOISE, ADR 0030):
# no flangers and reverbs to set up, characters to choose instead. A mic patched into its IN, its
# OUT where the voice goes (an app, ON AIR). Stereo (microphones may be: each side through the same
# character, a SPACE's reverb wider in two; a mono mic patched in goes into both, as any mono into
# a stereo jack), its IN and OUT one jack each, tagged, as ON AIR's: a recording stream's green
# frame on black (Patchcord's node; its own paint later).
#
# The characters, five groups of four (what each is made of, inside: filters, drive, delay,
# pitch; the user sees only its name):
#
#   STUDIO    BROADCAST (a presenter's voice: warmth, compressor, de-esser), CLEAR (heard in a
#             call: lows cut, 2–4 kHz up), WHISPER (the pitch taken away, a noise shaped by the
#             voice), ANON (the news' witness: lower, muffled)
#   LINE      PHONE (300 Hz … 3.4 kHz, a little line noise), RADIO (narrower, driven hard, a hiss),
#             MEGAPHONE (a horn's resonance, overdriven), INTERCOM (a tank's: a carbon
#             mic driven to breaking, a narrow band, static, the engine's rumble under it; dull and
#             grainy until 2026-12-01)
#   SPACE     ROOM, HALL, CAVE, STADIUM (a reverb, from small to an echoing announcement)
#   CREATURE  ROBOT (ring modulation), GIANT and CHIPMUNK (the pitch down, up), MONSTER (down,
#             and a growl)
#   RETRO     GRAMOPHONE, VINYL (a record's band, crackle), CASSETTE (wow, the highs gone), 8-BIT
#             (fewer bits, a lower rate)
#
# Its knobs, the same for every character, as a real voice processor's (Roland VT-4): the face
# never grows or loses a knob (its jacks would move, and the cords with them). What CHARACTER does
# in the character is its name on the band, its value under it, its ends its own (RADIO: NOISE,
# CLEAN … HISS; PHONE: LINE; ROOM: SIZE…; first its name and value were under it, CHARACTER on the
# band: 2026-12-01); where a character has no use for it, CHARACTER on the band, a dash under it.
#   AMOUNT     how much: a hint … a caricature
#   CHARACTER  one knob of the character's own (its name on the band: NOISE)
#   MIX        DRY … WET, as DENOISE's
#
# Three ways to choose the character, each in one unit:
#   A  two vertical switches: GROUP (five) and PRESET (four), PRESET's names on a small amber
#      window beside it, changing with GROUP, the one it is at shown dark on amber (a radio's band
#      switch and its dial)
#   B  the whole matrix printed: GROUP's switch at its rows, a horizontal switch under its columns;
#      the chosen group's row bright, the chosen character lit
#   C  GROUP's switch, then four keys, each with its name on a small amber strip over it, changing
#      with GROUP (as soft labels); the chosen one lit
#
#   python3 mimic.py   (writes a.png … e.png, names.png, names-2.png next to it; needs
#   rsvg-convert)
import os
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

GREEN, INK = d.IN_C, "#f3efe6"        # a recording stream's frame, and its band's lettering
GROUPS = ["STUDIO", "LINE", "SPACE", "CREATURE", "RETRO"]
VOICES = [
    ["BROADCAST", "CLEAR", "WHISPER", "ANON"],
    ["PHONE", "RADIO", "MEGAPHONE", "INTERCOM"],
    ["ROOM", "HALL", "CAVE", "STADIUM"],
    ["ROBOT", "GIANT", "CHIPMUNK", "MONSTER"],
    ["GRAMOPHONE", "VINYL", "CASSETTE", "8-BIT"],
]
G, V = 1, 1                           # LINE, RADIO
JACK = open(os.path.join(d.CODE, "jack.svg")).read()
LCD_INK = "#3a2408"


def rule(x):
    return f'<path d="M{x},32 V94" stroke="{GREEN}" stroke-width="1.2"/>'


def cap(cx, cy, w, h):
    """a switch's lever: dark, its grip lines, an amber line across"""
    across = h < w
    s = (f'<rect x="{cx - w / 2 + .8}" y="{cy - h / 2 + 1.6}" width="{w}" height="{h}" rx="2" fill="#000" opacity=".5"/>'
         f'<rect x="{cx - w / 2}" y="{cy - h / 2}" width="{w}" height="{h}" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>')
    if across:
        s += "".join(f'<path d="M{cx - w / 2 + 3},{cy - 2 + k * 2}h{w - 6}" stroke="#fff" stroke-opacity=".12" stroke-width=".7"/>' for k in range(3))
        s += f'<path d="M{cx - w / 2 + 3},{cy} h{w - 6}" stroke="{d.AMBER}" stroke-width="1.4"/>'
    else:
        s += "".join(f'<path d="M{cx - 2 + k * 2},{cy - h / 2 + 3}v{h - 6}" stroke="#fff" stroke-opacity=".12" stroke-width=".7"/>' for k in range(3))
        s += f'<path d="M{cx},{cy - h / 2 + 3} v{h - 6}" stroke="{d.AMBER}" stroke-width="1.4"/>'
    return s


def lever(sx, ys, at, names=None):
    """a vertical switch at x `sx`, its positions at `ys`, at `at`; each named beside it (or not)"""
    top, bottom = ys[0], ys[-1]
    s = (f'<rect x="{sx - 4}" y="{top - 5}" width="8" height="{bottom - top + 10}" rx="4" fill="#0b0c0d"/>'
         f'<path d="M{sx - 2.5},{top - 3} v{bottom - top + 6}" stroke="#000" stroke-opacity=".5"/>'
         f'<path d="M{sx + 3.5},{top - 3} v{bottom - top + 6}" stroke="#fff" stroke-opacity=".12"/>')
    for i, y in enumerate(ys):
        on = i == at
        ink = d.AMBER if on else d.PRINT
        s += f'<path d="M{sx + 8},{y} h5" stroke="{ink}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .7}"/>'
        if names:
            s += d.text(sx + 16, y + 2.5, ink, "start", names[i], 6.5, 0.4)
    return s + cap(sx, ys[at], 18, 10)


GROUP_YS = [41 + 10.5 * i for i in range(5)]  # (centred in the frame below its band: 2026-12-01)


def group_switch(x):
    """GROUP: five positions, named beside it"""
    return lever(x + 20, GROUP_YS, G, GROUPS), 86


def chooser_a(x):
    """A: GROUP, then PRESET's switch and its names on an amber window, the one it is at dark"""
    s, w = group_switch(x)
    heads = [(x + 40, "GROUP")]
    x += w
    ys = [41 + 14 * i for i in range(4)]
    s += lever(x + 12, ys, V)
    lx, lw = x + 28, 76.0
    s += (f'<rect x="{lx - 2}" y="{ys[0] - 9}" width="{lw + 4}" height="{ys[-1] - ys[0] + 18}" rx="3" fill="#0b0c0d"/>'
          f'<rect x="{lx}" y="{ys[0] - 7}" width="{lw}" height="{ys[-1] - ys[0] + 14}" rx="2" fill="url(#gLcd)"/>')
    for i, (y, name) in enumerate(zip(ys, VOICES[G])):
        if i == V:
            s += f'<rect x="{lx + 2}" y="{y - 5.5}" width="{lw - 4}" height="11" rx="1" fill="{LCD_INK}"/>'
        s += f'<text x="{lx + 6}" y="{y + 3}" font-family="Noto Sans Mono" font-size="8" font-weight="bold" fill="{"#ffb956" if i == V else LCD_INK}">{name}</text>'
    heads.append((lx + lw / 2 - 8, "PRESET"))
    return s, w + 28 + lw + 12, heads


def chooser_b(x):
    """B: the matrix printed, GROUP's switch at its rows, a horizontal switch under its columns"""
    s, w = group_switch(x)
    heads = [(x + 40, "GROUP")]
    x += w - 4
    cw = 50.0
    for r, row in enumerate(VOICES):
        y = GROUP_YS[r]
        for c, name in enumerate(row):
            cx = x + c * cw + cw / 2
            if r == G and c == V:
                s += f'<rect x="{cx - cw / 2 + 2}" y="{y - 5}" width="{cw - 4}" height="10" rx="2" fill="none" stroke="{d.AMBER}" stroke-width=".9"/>'
                s += d.text(cx, y + 2.3, d.AMBER, "middle", name, 6, 0.3)
            else:
                s += f'<g opacity="{.95 if r == G else .45}">' + d.text(cx, y + 2.3, d.PRINT, "middle", name, 6, 0.3) + "</g>"
    # the columns' switch: a horizontal slot under them, its stops at their middles
    sy, x0, x1 = 92.0, x + cw / 2, x + 3.5 * cw
    s += (f'<rect x="{x0 - 5}" y="{sy - 4}" width="{x1 - x0 + 10}" height="8" rx="4" fill="#0b0c0d"/>'
          f'<path d="M{x0 - 3},{sy - 2.5} h{x1 - x0 + 6}" stroke="#000" stroke-opacity=".5"/>'
          f'<path d="M{x0 - 3},{sy + 3.5} h{x1 - x0 + 6}" stroke="#fff" stroke-opacity=".12"/>')
    # (no ticks over it: the columns' names are its stops; the lever under the chosen one)
    s += cap(x + V * cw + cw / 2, sy, 10, 11)
    heads.append((x + 2 * cw, "PRESET"))
    return s, w - 4 + 4 * cw + 8, heads


def chooser_c(x):
    """C: GROUP, then four keys, each named on a small amber strip over it, the chosen one lit"""
    s, w = group_switch(x)
    heads = [(x + 40, "GROUP")]
    x += w
    kw = 52.0
    for i, name in enumerate(VOICES[G]):
        kx, ky = x + 4 + (i % 2) * (kw + 6), 34 + (i // 2) * 27
        s += (f'<rect x="{kx - 1}" y="{ky - 1}" width="{kw + 2}" height="11" rx="2" fill="#0b0c0d"/>'
              f'<rect x="{kx}" y="{ky}" width="{kw}" height="9" rx="1.5" fill="url(#gLcd)"/>'
              f'<text x="{kx + kw / 2}" y="{ky + 6.8}" font-family="Noto Sans Mono" font-size="6.5" font-weight="bold" fill="{LCD_INK}" text-anchor="middle">{name}</text>')
        s += d.key_hole(kx, ky + 12, kw, 12) + d.lit_key(kx, ky + 12, kw, 12, "", "gS", i == V)
    heads.append((x + 4 + kw + 3, "PRESET"))
    return s, w + 2 * kw + 6 + 14, heads


def knobs(x):
    """AMOUNT, CHARACTER (what it does under it: RADIO's NOISE), MIX"""
    s, heads = "", []
    for frac, left, right, name, value, head in ((.6, "HINT", "MAX", "", "60%", "AMOUNT"),
                                                 (.4, "CLEAN", "HISS", "", "40%", "NOISE"),
                                                 (1.0, "DRY", "WET", "", "100%", "MIX")):
        cx = x + 40
        s += d.plain_knob(cx, 52.0, 14, frac, left, right, name, value)
        heads.append((cx, head))
        x += 80
    return s, x, heads


def device(out, chooser, name="MIMIC", bypass=None):
    x = d.X0
    body, _ = d.mult(JACK, d.IN_C, x, "IN")
    x += 110
    mt, mw = d.meter(x, 2, 7)
    body += mt
    x += mw + 6
    body += rule(x)
    sel, sw, heads = chooser(x)
    body += sel
    x += sw
    body += rule(x)
    k, x, h = knobs(x)
    body += k
    heads += h
    if bypass == "column":
        # D: BYPASS a column of its own after MIX, its key by the jacks' row (DENOISE's glass: lit
        # while the voice goes through as it came)
        body += rule(x)
        body += d.key_hole(x + 10, d.JACK_Y - 7, 48, 14) + d.lit_key(x + 10, d.JACK_Y - 7, 48, 14, "BYPASS", "gM", True)
        x += 68
    body += rule(x)
    x += 2
    m, w = d.mult(JACK, d.OUT_C, x, "OUT")
    body += m
    out_mid = x + 7 + 24 + 24          # (the middle of OUT's jacks' outline)
    x += w
    mt, mw = d.meter(x, 2, 6)
    body += mt
    x += mw + 6
    frame = d.frame_svg(d.X0 - 4, x - d.X0 + 4, 0, "VOICE", split=True, band=GREEN, ink=INK)
    if bypass == "band":
        # E: BYPASS on the band, over OUT, centred on its jacks (chosen 2026-12-01; at the band's
        # right end first)
        bx = out_mid - 26
        frame += d.key_hole(bx, d.FRAME_Y + 2.5, 52, 13) + d.lit_key(bx, d.FRAME_Y + 2.5, 52, 13, "BYPASS", "gM", True)
    for hx, word in heads:
        frame += d.text(hx, d.FRAME_Y + 13, INK, "middle", word, 9, 1.2)
    lines = [f"EFFECT{' ' * 13}RUNNING", "STEREO · LINE · RADIO", "1 NODE  4 PORTS  4 LINKS"]
    ident = d.ident_svg(lines).replace(">DENOISE<", f">{name}<", 1)
    # (denoise.write draws into its own folder: under a name of our own there, then moved here)
    d.write(f"mimic-{out}", x + 60, d.H, ident + frame + body)
    os.replace(os.path.join(d.HERE, f"mimic-{out}.png"), os.path.join(HERE, f"{out}.png"))


# Its name (2026-12-01): clear (what it does, at a glance in ADD DEVICE ▾ and in the rack) and
# with some fun to it; each on A, one under another, as names.png
NAMES = [("VOICE", "plain: what it works on"),
         ("VOICEBOX", "a box the voice goes through, a talk box's cousin"),
         ("MASK", "a voice mask: the voice disguised"),
         ("ALTER EGO", "another you"),
         ("CHAMELEON", "takes on any voice"),
         ("MIMIC", "speaks as someone else")]


MORE_NAMES = [("VOICE CHANGER", "what people search for: no doubt what it is"),
              ("MORPH", "the voice morphed into another"),
              ("MOUTHPIECE", "what you speak through, and who speaks for you"),
              ("PERSONA", "a character you put on"),
              ("DISGUISE", "the voice hidden behind another"),
              ("SHAPESHIFTER", "any voice it likes"),
              ("VOICE FX", "voice effects, plainly"),
              ("TRANSFORMER", "the voice transformed (a transformer is gear too)")]


def sheet(rows, out):
    """PNGs one under another, each with its line over it, as `out`.png; the PNGs removed"""
    width, y, parts = 1600.0, 0.0, []
    for line, path in rows:
        with open(path, "rb") as f:
            w, h = struct.unpack(">II", f.read(24)[16:24])
        hh = h * width / w
        parts.append(f'<text x="8" y="{y + 26}" font-family="Noto Sans" font-weight="bold" font-size="20" fill="#e6e7e8">{line}</text>')
        parts.append(f'<image href="{path}" x="0" y="{y + 36}" width="{width}" height="{hh:.1f}"/>')
        y += 36 + hh + 14
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y:.0f}"><rect width="{width}" height="{y:.0f}" fill="#17181a"/>{"".join(parts)}</svg>'
    p = os.path.join(HERE, f"{out}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{out}.png"), p], check=True)
    os.remove(p)
    for _, path in rows:
        os.remove(path)


if __name__ == "__main__":
    # MIMIC on INDIGO (chosen 2026-12-01: names.png, names-2.png, unit-paint/mimic.png)
    black = d.BLACK
    d.BLACK = "#262446"
    device("a", chooser_a)
    device("b", chooser_b)
    device("c", chooser_c)
    # BYPASS (2026-12-01), shown pressed: D a column of its own after MIX; E on the band over OUT
    device("d", chooser_a, bypass="column")
    device("e", chooser_a, bypass="band")
    d.BLACK = black
    rows = []
    for k, (name, why) in enumerate(NAMES, 1):
        device(f".name-{k}", chooser_a, name)  # (on black, as first drawn)
        rows.append((f"{k} · {name} · {why}", os.path.join(HERE, f".name-{k}.png")))
    sheet(rows, "names")
    # more names, on its paint (INDIGO, chosen 2026-12-01)
    d.BLACK = "#262446"
    rows = []
    for k, (name, why) in enumerate(MORE_NAMES, 1):
        device(f".name2-{k}", chooser_a, name)
        rows.append((f"{k} · {name} · {why}", os.path.join(HERE, f".name2-{k}.png")))
    sheet(rows, "names-2")
