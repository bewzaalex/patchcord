# What everything on a rack face is called, front and rear (2026-12-02). With the front and the
# rear apart (ADR 0041) the front lost its jacks, and with them much of what said what a knob is:
# knobs no one could tell (VOLUME, GAIN?), frames with only a meter (empty, SIG of what?), MIDI
# frames with nothing at all, a torn frame's second part with no name, BYPASS running into VOICE
# into GROUP, frames named three ways (TX, VOICE, RNNOISE). Rules, then every case drawn:
#
#   N1  A frame is named only where a device can have more than one: a card (HEADPHONES, MIC),
#       an app (INPUT, OUTPUT 1…), a surround node's parts, ON AIR (TX, NOTICE). A unit that is
#       one frame (WAVEMAKER, AMBIENCE, DENOISE, MIMIC) has no frame name: its plate says it all.
#       The same on the rear.
#   N2  Every control says what it does: VOLUME or GAIN, BAL, and a unit's own (FREQ, TAIL…),
#       on the front always. Two ways to print it, drawn both:
#         A  over each control, inside the frame (as on a mixer's channel strip)
#         B  a strip under the frame's band, every heading in it over its column
#   N3  Every meter says what it measures: IN and OUT where a frame has two (an effect's, ON AIR's
#       TX), SIG where it has one.
#   N4  The front shows only what can be turned, pressed or watched. A frame with only a meter is
#       as narrow as its name and meter (no room left for jacks that aren't there). A frame with
#       nothing (MIDI) is not on the front: its device shows its screen, which says MIDI; its
#       jacks are on the rear, as every frame's.
#   N5  A frame torn onto the next unit says its name once, at its start (2026-12-02: not again on
#       every part, as first drawn).
#   N6  On a band a key (BYPASS) and a name or heading never share room: key, a gap, then text.
#
# Settled (2026-12-02): A for the front. The rear: no plate where the screen is (PATCHCORD, SEE THE
# FRONT…), the device's name as big as the front's; SPLIT at the right end of each stereo frame's
# top (its name at the left), where the jacks it splits are: a dark key as those under a screen, a
# red LED at its left lit while split, as much room at its right (the name in the middle).
#
# Again (2026-12-02, in code with A): SIG here, IN and OUT there read as two systems; VOLUME and
# BAL inside the frame while every other heading is on a band looks patchy; the rear has screws,
# but gear is screwed to the rack at its front. So:
#   N3' Every meter says which way the sound it measures goes, IN or OUT, its frame's (a sink's,
#       a recording's IN; a source's, a playback's OUT); no SIG.
#   The rear has no screws.
#   Where the headings go, all of them alike (front-1, front-2, front-3):
#     1 INSIDE  the name on the band, every heading inside over its control or meter
#     2 BAND    the name and every heading on the band, in one row
#     3 PRINT   no band: the outline in its kind's colour, the name and every heading printed in
#               one row at its top
#
#   Settled (2026-12-02): 2, BAND; N3' (IN or OUT, no SIG); the rear without screws.
#   Then (2026-12-03) the frames' names on the band spoil it (long names, Easy Effects'): 4 SIDE,
#   the band for the controls' headings only; the frame's name in a field at the frame's left,
#   not filled (only the band is), the frame itself as it was, a rule after the field, a word a
#   line, in the middle of its height (front-4.png). Settled, 2026-12-03.
#
#   python3 names.py   (writes front-a.png, front-b.png (the first round), front-1.png …
#   front-3.png, rear.png, rear-split.png)

import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "denoise"))
import denoise as d  # noqa: E402

W, U, GAP = 1400.0, 108.0, 4.0
X0 = 242.0
REAR, REAR_PRINT = "#34373b", "#aeb2b7"
LABEL = 6.4                                         # a control's heading, in the frame
TEAL, BLUE, BROWN, GREEN, PLUM = "#007c7d", "#206ea6", "#bb5a2a", "#427935", "#8a3f7a"
JACK = open(os.path.join(d.CODE, "jack.svg")).read()

STYLE = "INSIDE"                                    # where headings go: INSIDE, BAND, PRINT


# ---------------------------------------------------------------- columns: what is in a frame
# Each column is (heading, width, draw(x, ink) -> svg). A frame is its columns side by side.

def col_knob(head, big=True, frac=.62, scale=True):
    r = 14.0 if big else 9.6
    w = 48.0 if big else 32.0

    def draw(x, ink):
        cx = x + w / 2
        s = (d.ticks(cx, 56, r).replace(d.PRINT, ink) if scale else "") + d.knob(cx, 56, r, frac)
        return s
    return (head, w, draw)


def col_keys(*labels, lit=None):
    """keys in the row under the knobs: drawn by the volume column before them"""
    return labels


def col_volume(gain=False, bal=True, mute_on=False):
    """VOLUME (GAIN) and BAL, MUTE under them: one column whose heading covers both"""
    head = ("GAIN" if gain else "VOLUME") + (" · BAL" if bal else "")
    w = 84.0 if bal else 48.0

    def draw(x, ink):
        s = d.ticks(x + 24, 56, 14).replace(d.PRINT, ink) + d.knob(x + 24, 56, 14, .62)
        if bal:
            s += d.ticks(x + 66, 52, 9.6).replace(d.PRINT, ink) + d.knob(x + 66, 52, 9.6, .5)
            s += d.text(x + 58, 70, ink, "middle", "L", 5.5, 0) + d.text(x + 74, 70, ink, "middle", "R", 5.5, 0)
        kw = w - 12
        s += d.key_hole(x + 6, d.KEY_Y + 1, kw, d.KEY_H) + d.lit_key(x + 6, d.KEY_Y + 1, kw, d.KEY_H, "MUTE", "gM", mute_on)
        return s
    if bal:
        # (a heading over each knob)
        return [("GAIN" if gain else "VOLUME", 48.0, lambda x, ink: ""), ("BAL", 36.0, lambda x, ink: "")], w, draw
    return [(head.split(" · ")[0], w, lambda x, ink: "")], w, draw


def col_meter(head, cols=2, lit=5):
    """a meter, IN or OUT: which way the sound it measures goes (no SIG: one word for every meter)"""
    def draw(x, ink):
        return d.meter(x + 3, cols, lit)[0].replace('y="32"', 'y="36"').replace("height=\"64\"", "height=\"60\"")
    return (head, 22.0, draw)


def col_switch(head, options, at=0, w=None, icons=False):
    w = w or (30 + max(len(o) for o in options) * 5.4 + (18 if icons else 0))

    def draw(x, ink):
        n = len(options)
        top, step = 44, min(10.0, 46.0 / max(n - 1, 1))
        s = f'<rect x="{x + 8}" y="{top - 2}" width="7" height="{step * (n - 1) + 8}" rx="3.5" fill="#0b0c0d"/>'
        s += f'<rect x="{x + 3}" y="{top + step * at - 4}" width="17" height="9" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/>'
        for k, o in enumerate(options):
            s += d.text(x + 24, top + step * k + 2.5, d.AMBER if k == at else ink, "start", o, 6, .4)
        return s
    return (head, w, draw)


def col_box(head, w, inner):
    """a unit's own block: a scope, a sign, a preset window"""
    return (head, w, lambda x, ink: inner(x))


def scope(x):
    s = f'<rect x="{x + 4}" y="36" width="160" height="34" rx="2" fill="#0a0d0f"/>'
    s += f'<path d="M{x + 6},58 l12,-8 l10,6 l14,-12 l10,10 l12,-6 l18,4 l14,-10 l16,8 l20,-4 l18,2" fill="none" stroke="#6cc8dc" stroke-width="1"/>'
    s += f'<path d="M{x + 6},52 H{x + 162}" stroke="#6cc8dc" stroke-dasharray="3 2" stroke-width=".7"/>'
    for k, (lab, lit) in enumerate((("BYPASS", False), ("LEARN", False))):
        s += d.key_hole(x + 4 + 46 * k, d.KEY_Y + 1, 40, d.KEY_H) + d.lit_key(x + 4 + 46 * k, d.KEY_Y + 1, 40, d.KEY_H, lab, "gS", lit)
    return s


def sign(x):
    s = f'<rect x="{x + 4}" y="38" width="80" height="24" rx="3" fill="#0b0c0d"/><rect x="{x + 6}" y="40" width="76" height="20" rx="2" fill="#2a0806"/>'
    s += d.text(x + 44, 54.5, "#ff4a32", "middle", "ON AIR", 11, 2)
    s += d.key_hole(x + 14, d.KEY_Y + 1, 60, d.KEY_H) + d.lit_key(x + 14, d.KEY_Y + 1, 60, d.KEY_H, "TALK", "gS", False)
    return s


def presets(x):
    s = f'<rect x="{x + 4}" y="38" width="72" height="50" rx="3" fill="#0b0c0d"/><rect x="{x + 6}" y="40" width="68" height="46" rx="2" fill="#f2efe6"/>'
    for k, p in enumerate(("PHONE", "RADIO", "MEGAPHONE", "INTERCOM")):
        if k == 1:
            s += f'<rect x="{x + 8}" y="{42 + 11 * k}" width="64" height="9" fill="#1d1e20"/>'
        s += d.text(x + 11, 49 + 11 * k, "#f2efe6" if k == 1 else "#1d1e20", "start", p, 6, .4)
    return s


# ---------------------------------------------------------------- devices

def frame(name, band, cols, ink_band="#f3efe6", key=None, torn=None, field=None, ink=None):
    return {"name": name, "band": band, "cols": cols, "ink_band": ink_band, "key": key, "torn": torn, "field": field, "ink": ink}


def card(name, paint, prn, lcd, key, rows, rear_frames, units=1):
    return {"name": name, "paint": paint, "print": prn, "lcd": lcd, "key": key, "rows": rows, "rear": rear_frames, "units": units}


def devices():
    V = col_volume
    return [
        card("JLAB GO WORK 2", "#2b3950", "#dde5f0", ["HEADSET            RUNNING", "A2DP Sink · AAC", "2 NODES  5 PORTS  2 LINKS"], "PROFILE ▾",
             [[frame("HEADPHONES", TEAL, [V(), col_meter("IN")]), frame("MIC", BLUE, [V(gain=True, bal=False), col_meter("OUT", cols=1)])]],
             [("HEADPHONES", TEAL, [("IN", "in", 1), ("MON", "out", 0)], True), ("MIC", BLUE, [("OUT", "out", 1)])]),
        card("FOOYIN", "#232427", "#d5d7d9", ["APP                RUNNING", "STEREO", "1 NODE  2 PORTS  1 LINK"], "",
             [[frame("OUTPUT", BROWN, [V(), col_meter("OUT")])]],
             [("OUTPUT", BROWN, [("OUT", "out", 1)], True)]),
        card("TEAMS FOR LINUX", "#232427", "#d5d7d9", ["APP                RUNNING", "STEREO", "3 NODES  6 PORTS  3 LINKS"], "",
             [[frame("INPUT", GREEN, [V(gain=True), col_meter("IN")]), frame("OUTPUT 1", BROWN, [V(bal=False), col_meter("OUT", cols=1)]), frame("OUTPUT 2", BROWN, [V(bal=False), col_meter("OUT", cols=1)])]],
             [("INPUT", GREEN, [("IN", "in", 1), ("MON", "out", 0)], True), ("OUTPUT 1", BROWN, [("OUT", "out", 1)]), ("OUTPUT 2", BROWN, [("OUT", "out", 0)])]),
        # an app whose node has no volume in PipeWire: only a meter (N4: as narrow as name and meter)
        card("BITWIG STUDIO", "#232427", "#d5d7d9", ["APP                RUNNING", "8 CH", "1 NODE  8 PORTS  2 LINKS"], "",
             [[frame("OUTPUT", BROWN, [col_meter("OUT", cols=2)])]],
             [("OUTPUT", BROWN, [("OUT · OUT1", "out", 1), ("OUT · OUT2", "out", 1)])]),
        card("HDMI SURROUND", "#4b5a2e", "#e6ead8", ["VIRTUAL SINK       RUNNING", "6 CH", "1 NODE  12 PORTS  NO LINKS"], "",
             [[frame("MASTER", TEAL, [V(bal=False), col_meter("IN", cols=1)]), frame("FRONT", TEAL, [V(), col_meter("IN")]), frame("CENTER", TEAL, [V(bal=False), col_meter("IN", cols=1)]), frame("LFE", TEAL, [V(bal=False), col_meter("IN", cols=1)])]],
             [("FRONT", TEAL, [("IN", "in", 0)], True), ("CENTER", TEAL, [("IN", "in", 0)]), ("LFE", TEAL, [("IN", "in", 0)])]),
        # long frame names, several frames (Easy Effects): the name on the side strip, a word a line
        card("EASYEFFECTS", "#232427", "#d5d7d9", ["APP                RUNNING", "STEREO", "7 NODES  26 PORTS  5 LINKS"], "",
             [[frame("EASY EFFECTS SOURCE", BLUE, [V(gain=True), col_meter("OUT")]), frame("EASY EFFECTS SINK", TEAL, [V(), col_meter("IN")]),
               frame("OUTPUT LEVEL METER", "#c79a3f", [col_meter("IN", cols=2), col_meter("OUT", cols=2)], ink_band="#1d1e20"), frame("SPECTRUM", "#c79a3f", [col_meter("OUT", cols=2)], ink_band="#1d1e20")]],
             [("EASY EFFECTS SOURCE", BLUE, [("OUT", "out", 1)], True), ("EASY EFFECTS SINK", TEAL, [("IN", "in", 1)], True)]),
        card("RYZEN HD AUDIO CONTROLLER", "#2b3950", "#dde5f0", ["SOUND CARD             OFF", "Off", "NO INPUTS OR OUTPUTS"], "PROFILE ▾", [[]], []),
        # MIDI: nothing on the front (N4); its jacks on the rear, one frame there, no name (N1)
        card("MIDI-BRIDGE", "#4b5a2e", "#e6ead8", ["MIDI             SUSPENDED", "MIDI", "1 NODE  2 PORTS  NO LINKS"], "", [[]],
             [("", PLUM, [("IN", "in", 0), ("OUT", "out", 0)])]),
        card("WAVEMAKER", "#b7b4aa", "#1d1e20", ["GENERATOR          RUNNING", "STEREO · SINE", "1 NODE  2 PORTS  1 LINK"], "REMOVE",
             [[frame("", "#1f2022", [col_knob("FREQ", frac=.55), col_switch("RANGE", ["2k–20k", "200–2k", "20–200"], at=1), col_switch("WAVE", ["SINE", "SQUARE", "SAW", "WHITE", "PINK"], icons=True), V(), col_meter("OUT")], field="#9b988e", ink="#1d1e20")]],
             [("", "#1f2022", [("OUT", "out", 1)], True)]),
        card("AMBIENCE", "#c3c6c9", "#1b1c1e", ["GENERATOR          RUNNING", "STEREO · SEA", "1 NODE  2 PORTS  1 LINK"], "REMOVE",
             [[frame("", "#24262a", [col_switch("NATURE", ["WIND", "SEA", "RAIN", "STREAM", "FIRE", "CRICKETS"], at=1, icons=True), col_knob("INTENSITY", frac=.5), col_knob("TONE", frac=.6), col_knob("WIDTH", frac=.8), V(), col_meter("OUT")], field="#2a2d31", ink="#dfe3e7")]],
             [("", "#24262a", [("OUT", "out", 1)], True)]),
        card("DENOISE", "#272c30", "#dfe3e7", ["EFFECT             RUNNING", "MONO · 48 kHz", "1 NODE  2 PORTS  2 LINKS"], "REMOVE",
             [[frame("", "#1b1f22", [col_meter("IN", cols=1), col_box("THRESHOLD", 170, scope), col_knob("HOLD", frac=.3), col_knob("RANGE", frac=.0), col_knob("MIX", frac=1.0), col_meter("OUT", cols=1)], field="#1f2427", ink="#dfe3e7")]],
             [("", "#1b1f22", [("IN", "in", 1), ("OUT", "out", 1)])]),
        card("MIMIC", "#435465", "#e6e8ea", ["EFFECT             RUNNING", "STEREO · LINE · RADIO", "1 NODE  4 PORTS  2 LINKS"], "REMOVE",
             [[frame("", "#243c4e", [col_meter("IN"), col_switch("GROUP", ["STUDIO", "LINE", "SPACE", "CREATURE", "RETRO"], at=1), col_box("PRESET", 80, presets), col_knob("AMOUNT", frac=.6), col_knob("NOISE", frac=.5), col_knob("MIX", frac=1.0), col_meter("OUT")], key="BYPASS", field="#cdc7bd", ink="#2b2926")]],
             [("", "#243c4e", [("IN", "in", 1), ("OUT", "out", 1)], True)]),
        # ON AIR: two frames, so named (N1); TX torn onto its second unit, its name at its start only (N5)
        card("ON AIR", "#4a5a50", "#efe6cf", ["VIRTUAL INPUT       ON AIR", "STEREO · OPEN", "3 NODES  10 PORTS  2 LINKS"], "REMOVE",
             [[frame("TX", "#141516", [col_meter("IN"), col_box("", 92, sign), col_knob("TAIL", big=False, frac=.25), col_switch("MODE", ["OPEN", "PTT", "PTM"], at=0)], ink_band="#efe6cf", torn="right")],
              [frame("", "#141516", [V(gain=True), col_meter("OUT")], ink_band="#efe6cf", torn="left"),
               frame("NOTICE", "#141516", [col_switch("SOUND", ["CLICK", "SQUELCH", "ROGER", "QUINDAR", "BLIP"], icons=True), V(), col_meter("OUT")], ink_band="#efe6cf")]],
             [("TX", "#141516", [("IN", "in", 1), ("OUT", "out", 1)], True), ("NOTICE", "#141516", [("OUT", "out", 1)], True)], units=2),
    ]


# ---------------------------------------------------------------- drawing

def cols_of(f):
    """each column: (headings [(text, width)], width, draw)"""
    out = []
    for c in f["cols"]:
        if isinstance(c, tuple) and len(c) == 3 and isinstance(c[0], list):
            heads, w, draw = c
            out.append(([(h, hw) for h, hw, _ in heads], w, draw))
        else:
            h, w, draw = c
            out.append(([(h, w)], w, draw))
    return out


def frame_w(f, named):
    cols = cols_of(f)
    w = sum(c[1] for c in cols) + 8 * (len(cols) - 1) + 20
    # (room on the band for its key and name, N6)
    band = (len(f["name"]) * 7.6 + 24 if named and f["name"] else 0) + (58 if f["key"] else 0)
    return max(w, band)


def band_and_field(fx, fw, f, named, dev_print, key=True):
    y, h = d.FRAME_Y, d.FRAME_H
    field = f["field"] or "rgba(0,0,0,.08)"
    s = f'<rect x="{fx}" y="{y}" width="{fw}" height="{h}" rx="6" fill="{field}" stroke="rgba(0,0,0,.35)"/>'
    if STYLE == "PRINT":
        # (no band: the frame's outline in its kind's colour, its name and headings printed)
        s += f'<rect x="{fx + .6}" y="{y + .6}" width="{fw - 1.2}" height="{h - 1.2}" rx="5.6" fill="none" stroke="{f["band"]}" stroke-width="1.4"/>'
    else:
        s += f'<path d="M{fx},{y + 18} V{y + 6} a6,6 0 0 1 6,-6 H{fx + fw - 6} a6,6 0 0 1 6,6 V{y + 18} Z" fill="{f["band"]}"/>'
        s += f'<path d="M{fx},{y + 18.5} H{fx + fw}" stroke="rgba(0,0,0,.35)"/>'
    if f["torn"]:
        tx = fx + fw if f["torn"] == "right" else fx
        pts = " ".join(f"{tx + (2.2 if k % 2 else -2.2):.1f},{y + 7 * k:.1f}" for k in range(14))
        s += f'<polyline points="{pts}" fill="none" stroke="#000" stroke-opacity=".6" stroke-width="1.2"/>'
    nx = fx + 9
    if f["key"] and key:
        s += d.key_hole(fx + 7, y + 2.5, 44, 13) + d.lit_key(fx + 7, y + 2.5, 44, 13, f["key"], "gS", False)
        nx = fx + 7 + 44 + 8
    if named and f["name"]:
        ink = (f["ink"] or dev_print) if STYLE == "PRINT" else f["ink_band"]
        s += d.text(nx, y + 13, ink, "start", f["name"], 9, 1.2)
    return s


HEAD = 7.0                                          # a heading in the top row (BAND, PRINT)


def head_w(t):
    return len(t) * HEAD * .72 + 2


SIDE_LINE = 10.5                                    # a line of a name on the side strip


def side_w(f, named):
    """the side strip's width (SIDE): its longest word and room round it; none without a name"""
    if not (named and f["name"]):
        return 0.0
    return max(len(w) for w in f["name"].split()) * 6.6 + 16


def side_svg(fx, fw, f, ink):
    """SIDE: the frame as it was, a field inside it at its left with its name (unfilled: only the
    top band is), a rule between it and the controls; a word a line, the lines in the middle of
    the frame's height under its band"""
    y, h, sw = d.FRAME_Y, d.FRAME_H, side_w(f, True)
    s = f'<path d="M{fx + sw + .5},{y + 24} V{y + h - 6}" stroke="{f["band"]}" stroke-opacity=".8"/>'
    words = f["name"].split()
    y0 = y + 9 + (h - 9) / 2 - (len(words) - 1) * SIDE_LINE / 2 + 3.2
    for k, w in enumerate(words):
        s += d.text(fx + sw / 2 + 1, y0 + k * SIDE_LINE, ink, "middle", w, 8.5, 1.0)
    return s


def frame_svg(fx, f, named, dev_print):
    """a frame and what is in it; its headings where STYLE puts them:
    INSIDE  the name on the band, every heading inside over its control or meter
    BAND    the name and every heading on the band, in one row
    PRINT   no band: the outline in its kind's colour, the name and every heading printed in one
            row at its top"""
    ink = f["ink"] or dev_print
    cols = cols_of(f)
    if STYLE == "SIDE":
        # the band for the controls' headings only, the name on a strip at the left
        sw = side_w(f, named)
        fw = frame_w(f, False) + sw
        if f["key"]:
            # (room on the band for the key before the last column, as the code keeps for BYPASS)
            cols = cols[:-1] + [([("", 52.0)], 52.0, lambda x, ink: "")] + cols[-1:]
            fw += 60
        s = band_and_field(fx, fw, f, False, dev_print, key=False) + (side_svg(fx, fw, f, ink) if sw else "")
        if f["key"]:
            # (a key on the band at its right, before the last column's heading: MIMIC's BYPASS before OUT)
            kx = fx + fw - 10 - cols[-1][1] - 8 - 48
            s += d.key_hole(kx, d.FRAME_Y + 2.5, 44, 13) + d.lit_key(kx, d.FRAME_Y + 2.5, 44, 13, f["key"], "gS", False)
        x = fx + sw + 10
        for heads, w, draw in cols:
            hx = x
            for h, hw in heads:
                if h:
                    s += d.text(hx + hw / 2, d.FRAME_Y + 13, f["ink_band"], "middle", h, HEAD, .8)
                hx += hw
            s += draw(x, ink)
            x += w + 8
        return s, fw
    top = STYLE in ("BAND", "PRINT")
    # (in one row with the name: the columns move right as far as the name and its key need)
    shift = 0.0
    if top:
        name_end = 9 + (52 if f["key"] else 0) + (len(f["name"]) * 7.6 + 12 if named and f["name"] else 0)
        x, first = 10.0, None
        for heads, w, _ in cols:
            for h, hw in heads:
                if h and first is None:
                    first = x + hw / 2 - head_w(h) / 2
            x += w + 8
        if first is not None:
            shift = max(0.0, name_end - first)
    fw = frame_w(f, named) + shift
    s = band_and_field(fx, fw, f, named, dev_print)
    x = fx + 10 + shift
    row_ink = ink if STYLE == "PRINT" else f["ink_band"]
    for heads, w, draw in cols:
        hx = x
        for h, hw in heads:
            if h:
                if top:
                    s += d.text(hx + hw / 2, d.FRAME_Y + 13, row_ink, "middle", h, HEAD, .8)
                else:
                    s += d.text(hx + hw / 2, 35.5, ink, "middle", h, LABEL, .6)
            hx += hw
        s += draw(x, ink)
        x += w + 8
    return s, fw


def ident(dev, rear=False):
    lx, ly, lw, lh = d.LCD
    if rear:
        # (the rear: its name only, as big as the front's, stencilled; no plate where the screen is)
        return d.text(lx, 23, REAR_PRINT, "start", dev["name"], 14, 1.6)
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


def vents(x0, x1, y0, y1):
    """the grille where a face has nothing: dots, as the code's honeycomb, plainly"""
    s = ""
    yy = y0 + 6
    row = 0
    while yy < y1 - 4:
        xx = x0 + 6 + (4 if row % 2 else 0)
        while xx < x1 - 4:
            s += f'<circle cx="{xx:.1f}" cy="{yy:.1f}" r="2.6" fill="#0b0c0d" opacity=".75"/>'
            xx += 8
        yy += 7
        row += 1
    return s


def screws(h):
    return "".join(f'<circle cx="{sx}" cy="{sy}" r="5.5" fill="#c9ccd0" stroke="#000" stroke-opacity=".5"/><path d="M{sx - 3},{sy - 3} L{sx + 3},{sy + 3} M{sx + 3},{sy - 3} L{sx - 3},{sy + 3}" stroke="#55585d" stroke-width="1.2"/>' for sx in (16, W - 16) for sy in (12, h - 12))


def named(dev):
    """N1: frame names only where the device has (or can have) more than one"""
    return not dev["name"] in ("WAVEMAKER", "AMBIENCE", "DENOISE", "MIMIC", "MIDI-BRIDGE")


def front_sheet():
    body, y = "", 0.0
    for dev in devices():
        h = dev["units"] * U + (dev["units"] - 1) * GAP
        g = f'<rect x="0" y="0" width="{W}" height="{h}" rx="3" fill="{dev["paint"]}"/>' + screws(h) + ident(dev)
        for ui, row in enumerate(dev["rows"]):
            oy = ui * (U + GAP)
            x = X0 if ui == 0 else 38.0
            part = ""
            for f in row:
                s, fw = frame_svg(x, f, named(dev), dev["print"])
                part += s
                x += fw + 10
            # (a first unit with no frames: the vents after the device's name, which runs on)
            if ui == 0 and not row:
                x = max(x, d.LCD[0] + len(dev["name"]) * 10.2 + 16)
            part += vents(x, W - 30, 8, 100)
            g += f'<g transform="translate(0,{oy})">{part}</g>'
        body += f'<g transform="translate(0,{y})">{g}</g>'
        y += h + GAP
    return body, y


ROWS = (44.0, 78.0)                                 # a split pair's rows, L over R (the code's ROWS_BAND − LIFT)


def tag_at(cx, cy, t):
    """a port's tag centred on (cx, cy), outlined in the rear's print"""
    w = len(t) * 5.6 + 10
    return (f'<rect x="{cx - w / 2:.2f}" y="{cy - d.KEY_H / 2:.2f}" width="{w:.2f}" height="{d.KEY_H}" rx="2.5" fill="none" stroke="{REAR_PRINT}" stroke-width=".9"/>'
            + d.text(cx, cy + 2.8, REAR_PRINT, "middle", t))


def port_w(label, cords, split):
    """a port's room in its frame: its mult, or (split) its tag and the longer of its two rows"""
    n = max(cords) + 1 if split else cords + 1
    if split:
        return len(f"{label} L") * 5.6 + 10 + 8 + 48.0 * (n - 1) + 44 + 12
    return 48.0 * (n - 1) + 44 + 20


def port_svg(x, label, ring, cords, split):
    """a port from x: a row of jacks (a jack a cord and a free one) with its tag under it; split,
    an L row over an R row, each its tag at its left and its own cords"""
    s = ""
    if not split:
        n = cords + 1
        cx = x + 10 + 22
        s += f'<rect x="{cx - 21}" y="{d.JACK_Y - 21}" width="{(n - 1) * 48 + 42}" height="42" rx="21" fill="rgba(0,0,0,.12)" stroke="{REAR_PRINT}" stroke-width=".9" opacity=".5"/>'
        for k in range(n):
            s += d.jack_pic(JACK, ring, cx + 48 * k, d.JACK_Y, free=k == cords)
        return s + d.tag(cx + (n - 1) * 24, label).replace(d.PRINT, REAR_PRINT)
    tw = len(f"{label} L") * 5.6 + 10
    jx = x + 6 + tw + 8 + 22
    for side, cy, c in (("L", ROWS[0], cords[0]), ("R", ROWS[1], cords[1])):
        n = c + 1
        s += f'<rect x="{jx - 16}" y="{cy - 16}" width="{(n - 1) * 48 + 32}" height="32" rx="16" fill="rgba(0,0,0,.12)" stroke="{REAR_PRINT}" stroke-width=".9" opacity=".5"/>'
        for k in range(n):
            s += d.jack_pic(JACK, ring, jx + 48 * k, cy, free=k == c)
        s += tag_at(x + 6 + tw / 2, cy, f"{label} {side}")
    return s


SPLIT_W, KEY_H = 58.0, 14.0                         # SPLIT: a dark key as those under a screen


def split_key(x, y, on):
    """SPLIT as the dark keys under a device's screen (docs/design/keys): its cap in a dark hole,
    the top edge lit; a red LED at its left, lit while the frame is split, as much room at its right,
    so the name stays in the middle. The LED the top panel's (MIXER, RACK, CUE)"""
    w, h = SPLIT_W, KEY_H
    s = (f'<rect x="{x - 1.3}" y="{y - 1.3}" width="{w + 2.6}" height="{h + 2.6}" rx="3.6" fill="#08090a"/>'
         f'<path d="M{x + 2},{y + h + 2.2} H{x + w - 2}" stroke="#fff" stroke-opacity=".09" stroke-width=".8"/>'
         f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.8" fill="url(#gKey)"/>'
         f'<path d="M{x + 2.6},{y + .55} H{x + w - 2.6}" stroke="#fff" stroke-opacity=".2" stroke-width=".8"/>'
         f'<path d="M{x + 2.6},{y + h - .5} H{x + w - 2.6}" stroke="#000" stroke-opacity=".45" stroke-width=".8"/>')
    # (the top panel's LED, `panel::led_svg`: r 2.6, #ff4a32 lit, #3a1512 dark)
    lx, ly = x + 8, y + h / 2
    if on:
        s += f'<circle cx="{lx}" cy="{ly}" r="5" fill="#ff4a32" opacity=".35"/><circle cx="{lx}" cy="{ly}" r="2.6" fill="#ff4a32"/>'
    else:
        s += f'<circle cx="{lx}" cy="{ly}" r="2.6" fill="#3a1512"/>'
    s += (f'<text x="{x + w / 2 + .25:.2f}" y="{y + 9.8:.2f}" font-family="Noto Sans" font-size="6.8" letter-spacing=".5" '
          f'font-weight="bold" fill="#e6e7e8" text-anchor="middle">SPLIT</text>')
    return s


def rear_sheet(devs=None):
    """each frame printed round its ports, which are centred in it; SPLIT at the right end of a
    stereo frame's top (lit while it is split: its ports L over R)"""
    body, y = "", 0.0
    for dev in devs or devices():
        h = dev["units"] * U + (dev["units"] - 1) * GAP
        # (no screws: gear is screwed to the rack at its front)
        g = f'<rect x="0" y="0" width="{W}" height="{h}" rx="3" fill="{REAR}"/>' + ident(dev, rear=True)
        x = X0
        for name, band, ports, *rest in dev["rear"]:
            state = rest[0] if rest else None
            key, split = bool(state), state == "split"
            title = named(dev) and name
            cw = sum(port_w(l, c, split) for l, _, c in ports) + 12 * (len(ports) - 1)
            jw = max(cw + 16, (len(name) * 7.6 + 24 if title else 0) + (SPLIT_W + 14 if key else 0), 90)
            g += f'<rect x="{x}" y="{d.FRAME_Y}" width="{jw}" height="{d.FRAME_H}" rx="6" fill="none" stroke="{REAR_PRINT}" stroke-opacity=".5" stroke-dasharray="4 3"/>'
            if key:
                g += split_key(x + jw - 7 - SPLIT_W, d.FRAME_Y + 2.5, split)
            if title:
                g += d.text(x + 9, d.FRAME_Y + 13, REAR_PRINT, "start", name, 9, 1.2)
            px = x + (jw - cw) / 2
            for k, (label, way, cords) in enumerate(ports):
                ring = {"in": GREEN if band not in (TEAL, BLUE, PLUM) else band, "out": BROWN if band not in (TEAL, BLUE, PLUM) else band}[way]
                if k and split:
                    # (a rule between a split frame's ports, as the code's before MON)
                    g += f'<path d="M{px - 6},{d.FRAME_Y + 24} V{d.FRAME_Y + d.FRAME_H - 6}" stroke="{REAR_PRINT}" stroke-opacity=".5" stroke-dasharray="4 3"/>'
                g += port_svg(px, label, ring, cords, split)
                px += port_w(label, cords, split) + 12
            x += jw + 8
        body += f'<g transform="translate(0,{y})">{g}</g>'
        y += h + GAP
    return body, y


def split_devices():
    """split pairs, several ways: a headset's HEADPHONES (its IN and MON), an app's OUTPUT with a
    cord on L only, MIMIC's IN and OUT, ON AIR's TX split and NOTICE not"""
    def dev(name, frames, units=1):
        return {"name": name, "rear": frames, "units": units, "lcd": [], "key": "", "paint": REAR, "print": REAR_PRINT, "rows": []}
    return [
        dev("JLAB GO WORK 2", [("HEADPHONES", TEAL, [("IN", "in", (2, 2)), ("MON", "out", (0, 0))], "split"), ("MIC", BLUE, [("OUT", "out", 1)])]),
        dev("FOOYIN", [("OUTPUT", BROWN, [("OUT", "out", (1, 0))], "split")]),
        dev("TEAMS FOR LINUX", [("INPUT", GREEN, [("IN", "in", (1, 1)), ("MON", "out", (0, 0))], "split"), ("OUTPUT 1", BROWN, [("OUT", "out", 1)], True), ("OUTPUT 2", BROWN, [("OUT", "out", (0, 1))], "split")]),
        dev("MIMIC", [("", "#243c4e", [("IN", "in", (1, 1)), ("OUT", "out", (1, 1))], "split")]),
        dev("ON AIR", [("TX", "#141516", [("IN", "in", (1, 1)), ("OUT", "out", (2, 2))], "split"), ("NOTICE", "#141516", [("OUT", "out", 1)], True)]),
    ]


def write(out, inner, h):
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W * 1.4:.0f}" height="{h * 1.4:.0f}" viewBox="0 0 {W} {h}" font-family="Noto Sans">
<defs>{d.json.load(open(os.path.join(d.CODE, "geo.json")))["glass"]}<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffb956"/><stop offset="1" stop-color="#ec9a3a"/></linearGradient>
<linearGradient id="gKey" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2d3034"/><stop offset="1" stop-color="#1a1d20"/></linearGradient></defs>
<rect width="{W}" height="{h}" fill="#17181a"/>{inner}</svg>'''
    p = os.path.join(HERE, f"{out}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{out}.png"), p], check=True)
    os.remove(p)


if __name__ == "__main__":
    for k, STYLE in enumerate(("INSIDE", "BAND", "PRINT", "SIDE"), 1):
        body, h = front_sheet()
        write(f"front-{k}", body, h)
    body, h = rear_sheet()
    write("rear", body, h)
    body, h = rear_sheet(split_devices())
    write("rear-split", body, h)
