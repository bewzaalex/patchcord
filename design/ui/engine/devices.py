"""Engine's devices: every audio device's profile, its nodes' ports, and the default input and
output, seen and chosen in a card over the graph's corner, off the graph so nothing jumps as a
profile changes its blocks. Turned on and off by DEVICES in the toolbar (D). On the same graph
and rules as layout.py; needs what layout.py needs. Writes devices.svg and devices.png; run:
python3 -I devices.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L
import toolbar as TB

# panel-ground, sheet, tip-ground (spec/tokens.md)
PANEL, SHEET, TIP = '#202226', '#2a2d33', '#0f1013'
AMBER = '#d99a3c'

# what the graph has: a device, its profile, its nodes (direction, port chosen, ports there are)
DEVICES = [
    dict(name='Scarlett 2i2 USB', profile='Analog Stereo Duplex', icon='card',
         nodes=[('out', 'Line Out', ['Line Out'], True), ('in', 'Line In', ['Line In'], False)]),
    dict(name='Built-in Audio', profile='Analog Stereo Duplex', icon='card',
         nodes=[('out', 'Speakers', ['Speakers', 'Headphones'], False),
                ('in', 'Internal Microphone', ['Internal Microphone', 'Headset Microphone'], False)]),
    dict(name='WH-1000XM4', profile='Headset (HFP, mSBC)', icon='headset',
         nodes=[('out', 'Headset', ['Headset'], False), ('in', 'Headset', ['Headset'], True)]),
    dict(name='Radeon HDMI / DisplayPort', profile='Digital Stereo (HDMI)', icon='screen',
         nodes=[('out', 'HDMI / DisplayPort', ['HDMI / DisplayPort'], False)]),
    dict(name='USB Webcam', profile='Off', icon='camera', nodes=[]),
]

def t(o, x, y, s, c=L.TEXT, size=11, family=None, anchor='start', weight=None, ls=0):
    extra = (f' font-weight="{weight}"' if weight else '') + (f' letter-spacing="{ls}"' if ls else '')
    o.append(f'<text x="{x}" y="{y}" font-family="{family or L.SANS}" font-size="{size}" fill="{c}" '
             f'text-anchor="{anchor}"{extra}>{L.esc(s)}</text>')


def viewport(o, x, y, w, h, shift=-200):
    """A piece of the approved graph, as Engine shows it."""
    o.append(f'<defs><clipPath id="vp{x}{y}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath></defs>')
    o.append(f'<g clip-path="url(#vp{x}{y})"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{L.BG}"/>'
             f'<g transform="translate({shift},0)">')
    L.scene(x, y + 10, o, **L.GRAPH)
    o.append('</g></g>')


def star(o, x, y, on):
    """The default sink or source, as a radio button among each direction's nodes: the default one
    a ring with its dot, in yellow; another an empty ring, which a click makes the default. (x, y):
    where a glyph's baseline was, the ring centred on it."""
    cx, cy = x + 5, y - 4
    if on:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="5" fill="none" stroke="{L.SELECTED}" stroke-width="1.3"/>')
        o.append(f'<circle cx="{cx}" cy="{cy}" r="2.4" fill="{L.SELECTED}"/>')
    else:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="5" fill="none" stroke="{L.DIM}" stroke-width="1.3"/>')

EDGE = 14          # the card from the graph's room's edges

# the profiles each device offers (EnumProfile), as PipeWire names them
PROFILES = {
    'Scarlett 2i2 USB': ['Analog Stereo Duplex', 'Analog Stereo Output', 'Analog Stereo Input', 'Pro Audio', 'Off'],
    'Built-in Audio': ['Analog Stereo Duplex', 'Analog Stereo Output + Mono Input', 'Analog Stereo Duplex + HDMI Output',
                       'Analog Stereo Output', 'Pro Audio', 'Off'],
    'WH-1000XM4': ['High Fidelity Playback (A2DP Sink, codec LDAC)', 'Headset (HFP, mSBC)', 'Off'],
    'Radeon HDMI / DisplayPort': ['Digital Stereo (HDMI)', 'Digital Surround 5.1 (HDMI)', 'Off'],
    'USB Webcam': ['Mono Input', 'Off'],
}


def glyph(o, kind, x, y, c):
    """A device's kind, drawn small: a card, a headset, a screen, a camera."""
    s = f'fill="none" stroke="{c}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"'
    if kind == 'card':
        o.append(f'<rect x="{x}" y="{y + 3}" width="14" height="10" rx="1.5" {s}/><circle cx="{x + 4.5}" cy="{y + 8}" r="1.6" {s}/><circle cx="{x + 9.5}" cy="{y + 8}" r="1.6" {s}/>')
    elif kind == 'headset':
        o.append(f'<path d="M{x + 2},{y + 10} v-2 a5,5 0 0 1 10,0 v2" {s}/><rect x="{x + 1}" y="{y + 9}" width="3" height="5" rx="1" {s}/><rect x="{x + 10}" y="{y + 9}" width="3" height="5" rx="1" {s}/>')
    elif kind == 'screen':
        o.append(f'<rect x="{x}" y="{y + 2}" width="14" height="9" rx="1" {s}/><path d="M{x + 5},{y + 14} h4 M{x + 7},{y + 11} v3" {s}/>')
    else:
        o.append(f'<rect x="{x}" y="{y + 4}" width="10" height="8" rx="1.5" {s}/><path d="M{x + 10},{y + 7} l4,-2 v6 l-4,-2" {s}/>')


# Sizes, as the panels' already are (ROADMAP: the panels' sizes as shared tokens):
ROW = 24           # a line, and a list's line: as toolbar-height, Under the hood's tabs
SIZE = 11          # words, font-sans: as the find field's, a tooltip's
HEADING = 9        # a column's title, font-mono tracked: as Under the hood's columns'
FIELD_H = 20       # a field to choose from: as the find field
FIELD_PAD = 30     # a chosen value's field: its words, then ▾
# the narrowest a column gets in a narrow window, its words cut with … and whole in a tooltip
MIN_NAME, MIN_PROFILE, MIN_PORT = 90, 130, 100
EDGE = 14          # the card from the graph's room's edges

# the profiles each device offers (EnumProfile), as PipeWire names them
PROFILES = {
    'Scarlett 2i2 USB': ['Analog Stereo Duplex', 'Analog Stereo Output', 'Analog Stereo Input', 'Pro Audio', 'Off'],
    'Built-in Audio': ['Analog Stereo Duplex', 'Analog Stereo Output + Mono Input', 'Analog Stereo Duplex + HDMI Output',
                       'Analog Stereo Output', 'Pro Audio', 'Off'],
    'WH-1000XM4': ['High Fidelity Playback (A2DP Sink, codec LDAC)', 'Headset (HFP, mSBC)', 'Off'],
    'Radeon HDMI / DisplayPort': ['Digital Stereo (HDMI)', 'Digital Surround 5.1 (HDMI)', 'Off'],
    'USB Webcam': ['Mono Input', 'Off'],
}


def shown_name(d, devices):
    """A device's name, device.description; where another device has that name too, its
    device.nick after it, or where that is the same too, its device.name."""
    same = [e for e in devices if e['name'] == d['name']]
    if len(same) < 2:
        return d['name']
    nicks = [e.get('nick') for e in same]
    other = d.get('nick') if nicks.count(d.get('nick')) == 1 else d.get('device')
    return f"{d['name']} · {other}"


def words_w(s):
    return L.text_w(s, SIZE)


def cut(s, w):
    """As much of s as fits w, … where it is cut."""
    if words_w(s) <= w:
        return s
    while s and words_w(s + '…') > w:
        s = s[:-1]
    return s + '…'


class Columns:
    """Each column as wide as the longest it may ever show, not what is chosen now, so choosing
    never moves it: every device's name; every profile any device offers; every port either
    direction offers, input and output one width. In a window too narrow, each shrinks by its share,
    to no less than its least."""

    def __init__(self, devices, room):
        name = max(L.text_w(shown_name(d, devices), SIZE) * 1.04 for d in devices)
        profile = max(words_w(p) for d in devices for p in PROFILES.get(d['name'], [d['profile']])) + FIELD_PAD
        port = max(words_w(n.rstrip(' -')) for d in devices for side, _, ports, _ in d['nodes'] for n in ports) + FIELD_PAD
        widths = [name, profile, port]
        least = [MIN_NAME, MIN_PROFILE, MIN_PORT]
        fixed = 12 + 12 + 30 + 30 + 12  # the edges, the gaps, the ☆ before each port
        room = room - 2 * EDGE - fixed
        need = widths[0] + widths[1] + 2 * widths[2]
        if need > room:
            spare = [w - m for w, m in zip(widths, least)]
            spare_all = spare[0] + spare[1] + 2 * spare[2]
            cut_by = min(1, (need - room) / spare_all)
            widths = [w - s * cut_by for w, s in zip(widths, spare)]
        self.name, self.profile, self.port = widths
        self.x_name = 12
        self.x_profile = self.x_name + self.name + 12
        self.x_in = self.x_profile + self.profile + 30   # ☆ then its port: sound comes in at the left (P-3)
        self.x_out = self.x_in + self.port + 30
        self.width = self.x_out + self.port + 12


def soft_shadow(o, x, y, w, h, rx):
    """What floats over the graph casts a soft shadow: its shape, blurred, a little below it."""
    o.append(f'<rect x="{x}" y="{y + 6}" width="{w}" height="{h}" rx="{rx}" fill="#000" opacity=".8" filter="url(#soft)"/>')


def field(o, x, y, w, s, c=L.TEXT):
    """A chosen value: its words, cut to fit, then ▾, on sheet."""
    o.append(f'<rect x="{x}" y="{y + 2}" width="{w}" height="{FIELD_H}" rx="3" fill="{SHEET}" stroke="{L.LINE}"/>')
    t(o, x + 7, y + 16, cut(s, w - FIELD_PAD + 6), c, SIZE)
    t(o, x + w - 11, y + 16, '▾', L.DIM, 10)


def devices_button(o, x, y, w, on, narrow=0):
    """DEVICES beside the panels' buttons, its icon and word; on, in yellow. Where the panels'
    words go in a narrow window (the toolbar's last narrowing), its word goes with them."""
    c = L.SELECTED if on else L.DIM
    if narrow >= 3:
        rx = x + w - 12 - 2 * (TB.ICON + 16) - TB.ICON
        glyph(o, 'card', rx, y + 4, c)
        return
    rx = x + w - 12 - TB.word_w('INSPECTOR') - 5 - TB.ICON - 16 - TB.word_w('UNDER THE HOOD') - 5 - TB.ICON - 16
    rx -= TB.word_w('DEVICES')
    t(o, rx, y + 16, 'DEVICES', c, TB.SIZE, L.MONO, ls=TB.SPACE)
    glyph(o, 'card', rx - 20, y + 4, c)


def lines(d):
    """A device's lines: as many as it has nodes of one direction, one at least."""
    outs = [n for n in d['nodes'] if n[0] == 'out']
    ins = [n for n in d['nodes'] if n[0] == 'in']
    return max(len(outs), len(ins), 1), outs, ins


def card_height(devices):
    return 30 + sum(lines(d)[0] for d in devices) * ROW + 8


def card(o, cx, cy, col, opened=None, bottom=10**6, devices=DEVICES, hover=None, port_open=None, docked=0):
    """Every device a line: its name, its profile chosen, its output's and input's port, ★ on the
    default ones; a device with two outputs, or two inputs, a line more for each. opened: the
    device whose profile's list is open; hover: the device whose cut name the pointer is over."""
    ch = card_height(devices)
    if docked:  # a band across the window, as Under the hood is at its bottom; one line under it
        o.append(f'<rect x="{cx}" y="{cy}" width="{docked}" height="{ch}" fill="{PANEL}"/>')
        o.append(f'<line x1="{cx}" y1="{cy + ch}" x2="{cx + docked}" y2="{cy + ch}" stroke="{L.LINE}"/>')
    else:
        soft_shadow(o, cx, cy, col.width, ch, 6)
        o.append(f'<rect x="{cx}" y="{cy}" width="{col.width}" height="{ch}" rx="6" fill="{PANEL}" stroke="{L.LINE}"/>')
    # the radio buttons' columns titled for what they choose, from the buttons' left edge
    for name, dx in (('DEVICE', col.x_name), ('PROFILE', col.x_profile),
                     ('DEFAULT INPUT', col.x_in - 18), ('DEFAULT OUTPUT', col.x_out - 18)):
        t(o, cx + dx, cy + 19, name, L.DIM, HEADING, L.MONO, ls=1)
    yy = cy + 30
    rows = {}
    for i, d in enumerate(devices):
        off = d['profile'] == 'Off'
        name = cut(shown_name(d, devices), col.name / 1.04)
        own, _, told = name.partition(' · ')
        t(o, cx + col.x_name, yy + 16, own, L.DIM if off else L.TEXT, SIZE, weight=600)
        if told:  # what tells it from another of its name: dim, not bold
            t(o, cx + col.x_name + L.text_w(own, SIZE) * 1.09, yy + 16, ' · ' + told, L.DIM, SIZE)
        field(o, cx + col.x_profile, yy, col.profile, d['profile'], L.DIM if off else L.TEXT)
        count, outs, ins = lines(d)
        for k in range(count):
            for dx, nodes in ((col.x_in, ins), (col.x_out, outs)):
                if k < len(nodes):
                    side, port, ports, default = nodes[k]
                    star(o, cx + dx - 18, yy + k * ROW + 17, default)
                    if len(ports) > 1:  # a port to choose: as a profile is chosen
                        field(o, cx + dx, yy + k * ROW, col.port, port)
                    else:               # one port: said, where a chosen one's words stand
                        t(o, cx + dx + 7, yy + k * ROW + 16, cut(port, col.port - 7), L.TEXT, SIZE)
        rows[i] = yy
        yy += count * ROW
    if port_open is not None:
        # a node's ports, as its device offers them; one PipeWire says is not available
        # (`available: no`) dim, said so in its words, and not to be chosen
        i, k = port_open
        d = devices[i]
        outs = [n for n in d['nodes'] if n[0] == 'out']
        ports = outs[k][2]
        lh = len(ports) * ROW + 8
        px, lw = cx + col.x_out, max(col.port, words_w('Digital Output (S/PDIF)') + 90)
        ly = rows[i] + k * ROW + FIELD_H + 2
        if ly + lh > bottom:
            ly = rows[i] + k * ROW - 2 - lh
        soft_shadow(o, px, ly, lw, lh, 4)
        o.append(f'<rect x="{px}" y="{ly}" width="{lw}" height="{lh}" rx="4" fill="{PANEL}" stroke="{L.LINE}"/>')
        hovered = 2  # the pointer over Line Out: sheet under it
        for j, (name, plugged) in enumerate(ports_of(ports)):
            iy = ly + 4 + j * ROW
            if j == hovered:
                o.append(f'<rect x="{px + 2}" y="{iy}" width="{lw - 4}" height="{ROW}" rx="3" fill="{SHEET}"/>')
            # the port chosen now: its words in yellow; one with nothing plugged in: dim
            c = L.SELECTED if name == outs[k][1] else (L.TEXT if plugged else L.DIM)
            t(o, px + 10, iy + 16, name, c, SIZE)
            if not plugged:
                t(o, px + lw - 8, iy + 16, 'not available', L.DIM, 9, L.MONO, 'end')
        L.cursor(px + 70, ly + 4 + hovered * ROW + 12, o)
    if hover is not None:
        # cut: the whole name in a tooltip beside the pointer, over all (as a block's, UI-ENGINE-TIP-01)
        hy, name = rows[hover], shown_name(devices[hover], devices)
        tw = L.text_w(name, 11) + 20
        px = cx + col.x_name + col.name - 20
        o.append(f'<rect x="{px + 12}" y="{hy + 22}" width="{tw}" height="22" rx="4" fill="{TIP}" stroke="{L.LINE}"/>')
        t(o, px + 22, hy + 37, name, L.TEXT, 11)
        L.cursor(px, hy + 8, o)
    if opened is not None:
        # the profiles the device offers, Off among them
        items = PROFILES[devices[opened]['name']]
        lh = len(items) * ROW + 8
        # under its field; where the window ends first, over it
        ly = rows[opened] + FIELD_H + 2
        if ly + lh > bottom:
            ly = rows[opened] - 2 - lh
        lx = cx + col.x_profile
        soft_shadow(o, lx, ly, col.profile, lh, 4)
        o.append(f'<rect x="{lx}" y="{ly}" width="{col.profile}" height="{lh}" rx="4" fill="{PANEL}" stroke="{L.LINE}"/>')
        hovered = min(3, len(items) - 1)  # the pointer over a profile: sheet under it
        for k, it in enumerate(items):
            iy = ly + 4 + k * ROW
            if k == hovered:
                o.append(f'<rect x="{lx + 2}" y="{iy}" width="{col.profile - 4}" height="{ROW}" rx="3" fill="{SHEET}"/>')
            # the profile the device has now: its words in yellow, as a chosen port's
            t(o, lx + 10, iy + 16, it, L.SELECTED if it == devices[opened]['profile'] else L.TEXT, SIZE)
        L.cursor(lx + 66, ly + 4 + hovered * ROW + 12, o)
    return ch


def least_width():
    """The card with each column at its least (UI-ENGINE-DEVICES-03)."""
    return 2 * 12 + 12 + 2 * 30 + MIN_NAME + MIN_PROFILE + 2 * MIN_PORT


def window(o, x, y, w, h, on, opened=None, uth=False, inspector=False, devices=DEVICES, hover=None, port_open=None,
           narrow=0, iw=None):
    """Devices over the graph's upper left corner; where its least doesn't fit beside the
    inspector, a band across the top, the graph and the inspector under it."""
    iw = iw if iw is not None else (320 if inspector else 0)
    uh = 170 if uth else 0
    gw = w - iw
    ch = card_height(devices)
    docked = on and gw - 2 * EDGE < least_width()
    top = y + TB.H + (ch if docked else 0)
    gh = y + h - uh - top
    viewport(o, x, top, gw, gh)
    if iw:
        # one line between parts (UI-ENGINE-LINE-01): its left edge; its top the band's line
        o.append(f'<rect x="{x + gw}" y="{top}" width="{iw}" height="{gh}" fill="{PANEL}"/>')
        o.append(f'<line x1="{x + gw}" y1="{top}" x2="{x + gw}" y2="{top + gh}" stroke="{L.LINE}"/>')
        t(o, x + gw + 18, top + 26, 'Scarlett 2i2 USB Analog Stereo', L.TEXT, 13, weight=700)
        t(o, x + gw + 18, top + 44, 'node 47 · Audio/Sink', L.DIM, 9.5, L.MONO)
    if uth:
        uy = y + h - uh
        o.append(f'<rect x="{x}" y="{uy}" width="{w}" height="{uh}" fill="{PANEL}" stroke="{L.LINE}"/>')
        t(o, x + 24, uy + 28, 'SYSTEM   OBJECTS 114   PW-TOP   EVENTS 7   PROBLEMS 0   MESSAGES 0', L.DIM, 9, L.MONO, ls=1)
    if on and docked:
        card(o, x, y + TB.H, Columns(devices, w + 2 * EDGE), opened, bottom=y + h, devices=devices, hover=hover,
             port_open=port_open, docked=w)
    elif on:
        card(o, x + EDGE, y + TB.H + EDGE, Columns(devices, gw), opened, bottom=y + h, devices=devices,
             hover=hover, port_open=port_open)
    TB.strip(o, x, y, w, uth=uth, inspector=bool(iw), narrow=narrow)
    devices_button(o, x, y, w, on, narrow)


# Built-in Audio in a profile that gives it two outputs, analog and HDMI: one profile, a port each
TWO = [dict(d) for d in DEVICES]
TWO[1] = dict(name='Built-in Audio', profile='Analog Stereo Duplex + HDMI Output', icon='card',
              nodes=[('out', 'Speakers', ['Speakers', 'Headphones'], False), ('out', 'HDMI 1', ['HDMI 1', 'HDMI 2'], False),
                     ('in', 'Internal Microphone', ['Internal Microphone', 'Headset Microphone'], False)])

# a device with many ports on one output: a laptop's card, its speakers, its headphone jack,
# its line out, and its HDMI; nothing in the headphone jack
MANY = [dict(d) for d in DEVICES]
MANY[1] = dict(name='Built-in Audio', profile='Analog Stereo Duplex', icon='card',
               nodes=[('out', 'Speakers', ['Speakers', 'Headphones -', 'Line Out', 'Digital Output (S/PDIF)'], False),
                      ('in', 'Internal Microphone', ['Internal Microphone', 'Headset Microphone'], False)])


def ports_of(ports):
    """A port's name, and whether PipeWire says it is available («-» at its end: `no`;
    `yes` and `unknown` alike)."""
    return [(p.rstrip(' -'), not p.endswith(' -')) for p in ports]


# two devices PipeWire names alike, a computer's sound and its HDMI (as 7 graphs of 80 in the
# graph base): told apart by their nicks; ordered by name, then by device.name
SAME = [dict(d) for d in DEVICES]
SAME[1] = dict(SAME[1], nick='HDA Intel PCH', device='alsa_card.pci-0000_00_1b.0')
SAME[3] = dict(SAME[3], name='Built-in Audio', nick='HDA Intel HDMI', device='alsa_card.pci-0000_00_03.0')
SAME = sorted(SAME, key=lambda d: (d['name'].lower(), d.get('device', '')))

W, H = 1180, 560
out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000">'
       '<feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" markerHeight="8" refX="6" refY="4" '
       f'orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker>'
       '<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="10"/></filter></defs>', 'GROUND']
t(out, 30, 38, 'ENGINE · DEVICES · MOCKUP', AMBER, 13, L.MONO, ls=1)
y = 60
for title, kw in (
        ('A · DEVICES OFF: ITS BUTTON IN THE TOOLBAR, BESIDE THE PANELS\'', dict(on=False)),
        ('B · DEVICES ON (D): A CARD OVER THE GRAPH\'S UPPER LEFT CORNER, UNDER THE TOOLBAR, FIXED TO THE WINDOW', dict(on=True)),
        ('C · A PROFILE\'S ▾ CLICKED: THE PROFILES THE DEVICE OFFERS, OFF AMONG THEM', dict(on=True, opened=1)),
        ('D · THE INSPECTOR AND UNDER THE HOOD ON TOO: THE CARD IN THE GRAPH\'S ROOM\'S CORNER', dict(on=True, uth=True, inspector=True)),
        ('E · ONE PROFILE, TWO OUTPUTS: A LINE A NODE, EACH ITS OWN PORT', dict(on=True, devices=TWO)),
        ('F · A NODE WITH MANY PORTS, ITS ▾ CLICKED: EVERY PORT; ONE PIPEWIRE SAYS IS NOT AVAILABLE, DIM, NOT TO BE CHOSEN', dict(on=True, devices=MANY, port_open=(1, 0))),
        ('G · A NARROW WINDOW: THE TOOLBAR ITS ICONS; EACH COLUMN SHRINKS BY ITS SHARE, ITS WORDS CUT, WHOLE UNDER THE POINTER', dict(on=True, hover=3, w=700, narrow=3)),
        ('I · THE INSPECTOR WIDE, DEVICES\' LEAST NOT BESIDE IT: A BAND ACROSS THE TOP, THE INSPECTOR UNDER IT', dict(on=True, uth=True, iw=640)),
        ('H · TWO DEVICES OF ONE NAME: THEIR NICKS AFTER IT; IN ORDER OF NAME, THEN DEVICE.NAME', dict(on=True, devices=SAME))):
    ww = kw.pop('w', W)
    out.append(f'<rect x="20" y="{y}" width="{W + 32}" height="{H + 50}" rx="8" fill="{L.BG}" stroke="{L.LINE}"/>')
    t(out, 36, y + 22, title, AMBER, 11, L.MONO, ls=1)
    window(out, 36, y + 36, ww, H, **kw)
    out.append(f'<rect x="36" y="{y + 36}" width="{ww}" height="{H}" fill="none" stroke="{L.LINE}"/>')
    y += H + 70
width = W + 72
out.append('</svg>')
out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
open(os.path.join(HERE, 'devices.svg'), 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'devices.png'), os.path.join(HERE, 'devices.svg')], check=True)
