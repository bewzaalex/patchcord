# Variant A of the test tone, built on the program's own drawing: the face of a mono source of
# PipeWire's own as `face.rs` draws it (its frame TONE, the OUT jack, VOLUME with MUTE, the meter,
# the vents), widened in the middle for the FREQ block, which is drawn with the code's own pieces
# (`face::knob`, its ticks as VOLUME's without the red past 100%, `mixer::key_hole`,
# `mixer::lit_key`). The left of the frame stays as drawn; its VOLUME block, the meter, the
# frame's right end and the vents move right by the FREQ block's width (the frame's own lines
# widened, the groups after it moved: nothing cut); the vents past the rail are left out.
#
# The code's drawing comes from the rack's offline picture (`code/`):
#   PATCHCORD_PIC=/tmp/t.png PATCHCORD_PIC_SIZE=1200x260 PATCHCORD_PIC_TONE=docs/design/testtone/code \
#     cargo test rack_picture -- --ignored
# writes face.svg (the face, without its paint, which goes under it), mix.svg (VOLUME's knob and
# MUTE), jack.svg (a jack's picture), geo.json (where they are, the keys' glass).
#   A  SINE and SQUARE side by side under the FREQ knob, as MUTE under VOLUME; its scale VOLUME's
#      13 even ticks, the values on every second one but the top, in two columns of three even
#      rows either side of it, each on a level line from its tick
#   B  SINE over SQUARE at the FREQ knob's left; no keys under them, so both in the middle of the
#      frame's height; round the knob the values a click goes to (20, 100, 440, 1k, 5k,
#      20k; the one it is at lit), its ticks at them
#   python3 from_code.py   (writes a.png and b.png next to it; needs rsvg-convert)
import json
import math
import os
import re
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
CODE = os.path.join(HERE, "code")
ASSETS = os.path.join(HERE, "..", "..", "..", "assets")
SCALE = 2.5

PAD = 2.0                  # face::FACE_PAD: the face's picture is this much bigger on each side
LIFT = 10.0                # face::LIFT: the top unit's drawing is lifted this much
PRINT, BAND_INK, SOURCE = "#ebedd9", "#f3efe6", "#206ea6"
OLIVE, NOISE = "#45512f", 0.8   # face::fin(Olive)
# the FREQ block's width: A two keys of 40 (as SPLIT and MUTE), 2 between, 7 each side; B a
# column of keys 40 wide, 8 to the knob's scale, the knob and its scale
FREQ_W = {"a": 116.0, "b": 150.0}
# A's scale: VOLUME's 13 ticks, 22.5° apart; the values on every second one but the top, so their
# ticks end at three heights evenly apart and the lines out to them run level
A_ANGLES = [-135.0, -90.0, -45.0, 45.0, 90.0, 135.0]
# B's values round the knob, a click on one takes the knob there
STOPS = [(20, "20"), (100, "100"), (440, "440"), (1000, "1k"), (5000, "5k"), (20000, "20k")]
KEY = (40.0, 14.0)
VOL_MAX = 1.5


def polar(x, y, a, r):
    a = math.radians(a)
    return f"{x + r * math.sin(a):.2f},{y - r * math.cos(a):.2f}"


def angle(f):
    """A knob's angle for 0…1 of its way: -135° to 135°, as `vol_angle` over its range."""
    return -135.0 + 270.0 * f


def knob(x, y, r, a):
    """face::knob"""
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="url(#gVol)" stroke="#0c0c0d"/><circle cx="{x}" cy="{y}" r="{r * .75}" fill="none" stroke="rgba(255,255,255,.08)"/>'
            f'<path d="M{polar(x, y, a, r * .29)} L{polar(x, y, a, r * .86)}" stroke="#ffb02e" stroke-width="{2.4 if r > 12 else 2.0}" stroke-linecap="round"/>')


def knob_shadow(x, y, r, lift):
    """face::knob_shadow"""
    return f'<circle cx="{x + .5 * lift}" cy="{y + lift}" r="{r + .3 * lift}" fill="#000" opacity=".5"/>'


def text(x, y, fill, anchor, t, size=9.0, spacing=1.2):
    """print::Style::text (SECTION 9 / 1.2, SMALL 7.5 / 0.8)"""
    shift = spacing / 2 if anchor == "middle" else spacing if anchor == "end" else 0
    return f'<text x="{x + shift}" y="{y}" font-size="{size}" letter-spacing="{spacing}" fill="{fill}" text-anchor="{anchor}">{t}</text>'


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
            + text(x + w / 2, y + h / 2 + 2.9, "#1d1408" if on else "#2a2720", "middle", label, 7.5, 0.8))


def inner(svg):
    """An SVG document's content (its defs kept), to place in another."""
    return re.sub(r"^.*?<svg[^>]*>", "", svg, count=1, flags=re.S).rsplit("</svg>", 1)[0]


def main(variant):
    geo = json.load(open(os.path.join(CODE, "geo.json")))
    face = open(os.path.join(CODE, "face.svg")).read()
    mix = open(os.path.join(CODE, "mix.svg")).read()
    jack = open(os.path.join(CODE, "jack.svg")).read()
    W, H = geo["w"], geo["h"]
    x0 = geo["mix_x"]              # the rule before VOLUME: the FREQ block goes right after it
    d = FREQ_W[variant]
    # the vents: only the holes that still fit before the rail once moved right
    holes = re.findall(r'd="([^"]{400,})"', face)
    last = max(float(m) for m in re.findall(r"M([\d.]+),", holes[0])) if holes else W
    def keep(dpath):
        return "".join(p + "Z" for p in dpath.split("Z") if p.strip() and float(re.match(r"\s*M([\d.]+)", p).group(1)) + d <= last)
    # the face's groups as face.rs writes them (each frame part lifted: translate(0,-10)): the
    # frame (widened), VOLUME's block and the meter (moved right); the vents (moved, fewer)
    groups = re.findall(r'<g transform="translate\(0,-10\)">.*?</g>', face, flags=re.S)
    frame, vol, meter = groups[0], groups[1], groups[2]
    fx, fw = (float(v) for v in re.search(r'<rect x="([\d.]+)" y="18" width="([\d.]+)" height="92"', frame).groups())
    wide = frame
    for old, new in ((f'width="{fw:g}" height="92"', f'width="{fw + d:g}" height="92"'), (f"h{fw - 12:g}", f"h{fw - 12 + d:g}"), (f"H{fx + fw - 6:g}", f"H{fx + fw - 6 + d:g}"), (f"H{fx + fw:g}", f"H{fx + fw + d:g}"), (f'width="{fw - 1.2:g}"', f'width="{fw - 1.2 + d:g}"')):
        assert old in wide, old
        wide = wide.replace(old, new)
    # (the rule before the knobs stays after OUT: FREQ and VOLUME are one block after it)
    rule = re.search(r'<path d="M[\d.]+,42 V104"[^>]*/>', vol).group(0)
    moved = vol.replace(rule, "")
    right_face = face.replace(frame, wide).replace(vol, f'<g transform="translate(0,-10)">{rule}</g><g transform="translate({d},0)">{moved}</g>').replace(meter, f'<g transform="translate({d},0)">{meter}</g>')
    right_face = re.sub(r'(<path d=")([^"]{400,})(")([^>]*)/>', lambda m: f'<g transform="translate({d},0)">{m.group(1)}{keep(m.group(2))}{m.group(3)}{m.group(4)}/></g>', right_face)
    # the meter's lowest LEDs lit, as the level's layer would
    leds = sorted(set(float(y) for y in re.findall(r'<rect x="[\d.]+" y="([\d.]+)" width="4" height="[\d.]+" rx="1" fill="#1c2a1f"/>', right_face)))
    for y in leds[-6:]:
        right_face = re.sub(rf'(<rect x="[\d.]+" y="{y:g}" width="4" height="[\d.]+" rx="1" fill=")#1c2a1f', r"\g<1>#5cff7a", right_face)
    # FREQ: its name on the band over it, its scale (VOLUME's ticks, no red), the knob at 440 Hz on
    # a log scale from 20 Hz to 20 kHz, SINE and SQUARE under it in one hole
    # A: level with VOLUME's knob (its keys in the row under it); B: in the middle of the frame
    # under its band (36.5…110), no keys under it
    cy = geo["knob"][1] + LIFT if variant == "a" else (36.5 + 110) / 2
    cx = x0 + d / 2 if variant == "a" else x0 + 7 + KEY[0] + 46
    # the knob's way: the values evenly round it (a step of 270° / 5 each), log within a step,
    # as a synth's frequency knob: tidy, 440 and 1k either side of the top
    def log(hz):
        hs = [h for h, _ in STOPS]
        n = len(hs) - 1
        # (the values' places on the knob's way, 0…1: B evenly; A at A_ANGLES)
        at = [i / n for i in range(n + 1)] if variant == "b" else [(a + 135.0) / 270.0 for a in A_ANGLES]
        for i in range(n):
            if hz <= hs[i + 1]:
                t = max(0.0, min(1.0, math.log(hz / hs[i]) / math.log(hs[i + 1] / hs[i])))
                return at[i] + (at[i + 1] - at[i]) * t
        return 1.0
    # (its name over the knob, as VOLUME's over its own)
    f = text(cx, 31, BAND_INK, "middle", "FREQ")
    if True:
        # one even scale: a long tick at each value, a small one halfway between two (a tick
        # every 27°), the value beyond the long one: lit (the knob's amber) where the knob is
        steps = len(STOPS) - 1
        smalls = [(i + 0.5) / steps for i in range(steps)] if variant == "b" else [i / 12 for i in range(13) if -135.0 + 22.5 * i not in A_ANGLES]
        for fr in smalls:
            a = angle(fr)
            f += f'<path d="M{polar(cx, cy, a, 17.5)} L{polar(cx, cy, a, 19.5)}" stroke="{PRINT}" stroke-width=".9" opacity=".6"/>'
        for hz, lab in STOPS:
            a = angle(log(hz))
            on = hz == 440
            f += f'<path d="M{polar(cx, cy, a, 17.5)} L{polar(cx, cy, a, 21.0)}" stroke="{"#ffb02e" if on else PRINT}" stroke-width="{1.4 if on else .9}" opacity="{1 if on else .6}"/>'
            x, y = (float(v) for v in polar(cx, cy, a, 26.0).split(","))
            ink = "#ffb02e" if on else PRINT
            if variant == "a":
                # A: the values in two columns, the left ones' right edges and the right ones'
                # left edges in line, each on a level line from its tick
                tx, ty = (float(v) for v in polar(cx, cy, a, 21.0).split(","))
                side = -1 if tx < cx else 1
                ex = cx + side * 32
                f += f'<path d="M{tx:.2f},{ty:.2f} L{ex:.2f},{ty:.2f}" stroke="{ink}" stroke-width=".8" opacity="{1 if on else .6}"/>'
                f += text(ex + side * 2, ty + 2.8, ink, "end" if side < 0 else "start", lab, 7.5, 0.8)
                continue
            if y < 43:
                # no room under the band: a short level line out to the side, the value at its end
                tx, ty = (float(v) for v in polar(cx, cy, a, 21.5).split(","))
                side = -1 if tx < cx else 1
                ex, ey = tx + side * 16, ty
                f += f'<path d="M{tx:.2f},{ty:.2f} L{ex:.2f},{ey:.2f}" stroke="{ink}" stroke-width=".8" opacity="{1 if on else .6}"/>'
                f += text(ex + side * 2, ey + 2.8, ink, "end" if side < 0 else "start", lab, 7.5, 0.8)
                continue
            anchor = "end" if x < cx - 3 else "start" if x > cx + 3 else "middle"
            f += text(x, y + 2.8, ink, anchor, lab, 7.5, 0.8)
    kx = x0 + 7 if variant == "b" else cx - KEY[0] - 1
    if variant == "a":
        # in the row of keys, as MUTE
        ky = geo["mute"][1] + LIFT
        f += key_hole(kx, ky, 2 * KEY[0] + 2, KEY[1])
        f += lit_key(kx, ky, KEY[0], KEY[1], "SINE", "gS", True) + lit_key(kx + KEY[0] + 2, ky, KEY[0], KEY[1], "SQUARE", "gS", False)
    else:
        # one over the other, in the middle of the knob's height, one hole
        ky = cy - KEY[1] - 1
        f += key_hole(kx, ky, KEY[0], 2 * KEY[1] + 2)
        f += lit_key(kx, ky, KEY[0], KEY[1], "SINE", "gS", True) + lit_key(kx, ky + KEY[1] + 2, KEY[0], KEY[1], "SQUARE", "gS", False)
    fknob = knob_shadow(cx, cy, 14, 2.5) + knob(cx, cy, 14, angle(log(440)))
    # the pictures over the face: the jack, VOLUME's knob and MUTE (moved), FREQ's knob
    jx, jy = geo["jack"]
    jack_img = inner(jack)
    mw = geo["mix_w"]
    mix_svg = f'<svg x="{geo["mix_x"] + d}" y="{geo["mix_y"] + 18}" width="{mw}" height="92" viewBox="{geo["mix_x"]} 18 {mw} 92">{inner(mix)}</svg>'
    # REMOVE under the screen, where a card has PROFILE (the face's key: dark, its name small)
    remove = ('<rect x="68.4" y="86" width="154" height="14" rx="2.5" fill="#1b1c1e" stroke="rgba(255,255,255,.18)"/>'
              + text(68.4 + 77, 86 + 9.6, "#e6e7e8", "middle", "REMOVE", 7.5, 0.8))
    lcd = ('<g transform="translate(37.9,33)" font-family="Noto Sans Mono" fill="#3a2408" xml:space="preserve">'
           '<text x="7.5" y="13" font-size="10.5" font-weight="bold">TEST TONE          RUNNING</text>'
           '<text x="7.5" y="26.5" font-size="10.5">SINE · 440 Hz · 10%</text>'
           '<text x="7.5" y="40" font-size="10.5">1 NODE  1 PORT  NO LINKS</text></g>')
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{(W + 2 * PAD) * SCALE}" height="{(H + 2 * PAD) * SCALE}" viewBox="0 0 {W + 2 * PAD} {H + 2 * PAD}" font-family="Noto Sans" font-weight="bold">
<defs>{geo["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<pattern id="noise" width="128" height="128" patternUnits="userSpaceOnUse"><image href="{os.path.join(ASSETS, "noise.png")}" width="128" height="128"/></pattern>
</defs>
<rect width="{W + 2 * PAD}" height="{H + 2 * PAD}" fill="#17181a"/>
<g transform="translate({PAD},{PAD})"><rect width="{W}" height="{H}" rx="3" fill="{OLIVE}"/><rect width="{W}" height="{H}" rx="3" fill="url(#noise)" opacity="{NOISE}"/></g>
{inner(right_face)}
<g transform="translate({PAD},{PAD - LIFT})">{f}{fknob}</g>
<g transform="translate({PAD},{PAD})"><g transform="translate({jx - 22},{jy - 22})">{jack_img}</g>{mix_svg}{lcd}{remove}</g>
</svg>'''
    out = os.path.join(HERE, f"{variant}.svg")
    with open(out, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{variant}.png"), out], check=True)
    os.remove(out)


if __name__ == "__main__":
    main("a")
    main("b")
