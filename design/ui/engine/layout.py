"""Engine's layout, a mockup: a node's block, its ports, links, groups, chains, selection.
Needs rsvg-convert, Pillow and Inter and JetBrains Mono; colours from design/tokens/palette.json.

The graph is made up from cases seen in real graphs (spec/model/graph.md); no private data.
Writes layout.svg and layout.png next to this file; run: python3 -I layout.py
"""
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
import json
PAL = json.load(open(os.path.join(HERE, '..', '..', 'tokens', 'palette.json')))
PT = PAL['ports']


GROUP = {'FL': 'front', 'FR': 'front', 'FC': 'center', 'LFE': 'LFE', 'RL': 'rear', 'RR': 'rear',
         'SL': 'side', 'SR': 'side', 'MONO': 'mono'}  # one colour a group: left and right alike


def mix(a, b, t):
    """Colour b laid over a at opacity t, as one solid colour."""
    ca = [int(a[i:i + 2], 16) for i in (1, 3, 5)]; cb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return '#' + ''.join(f'{round(x + (y - x) * t):02x}' for x, y in zip(ca, cb))


def text_w(t, size, family='Inter'):
    """The width of a line of text, measured with the font itself."""
    from PIL import ImageFont
    path = subprocess.run(['fc-match', '-f', '%{file}', f'{family}:style=Regular'], capture_output=True, text=True).stdout
    return ImageFont.truetype(path, size * 4).getlength(t) / 4


def mono_w(t, size):
    return text_w(t, size, 'JetBrains Mono')


def pcol(port, media='audio'):
    if media == 'midi': return PT['MIDI']
    if media == 'video': return PT['video']
    for t, g in GROUP.items():
        if port.endswith('_' + t): return PT[g]
    return PT['AUX / other']

BG, BLOCK, LINE, TEXT, DIM = '#1d1f23', '#2b2e34', '#3a3e46', '#e3e5e8', '#8b9098'
ORIGIN = PAL['origins']
SELECTED = '#f5bf5b'
SEL_INK = '#2a1d05'
# scene-light: the graph's room lit, a light a little above its middle, warm, darker toward its
# edges; an oval as the room is, fixed to it, not to the graph (approved: B4)
LIGHT_CENTRE, LIGHT_RADIUS = (.5, .45), .7
LIGHT_STOPS = [(0, '#302f31'), (.55, '#1e1f22'), (1, '#111214')]


# what lies under the graph where it must look like its ground: a dimmed block's body, the
# ground under a dimmed port's dot, an error mark's ring and cross; `background`, or the light
# where the room is lit (lit() sets it)
GROUND = BG


def shadow(out, clip, shapes, key):
    """The panels' one shadow on the graph (UI-ENGINE-LINE-02): every panel's shape, as one,
    blurred `shadow-blur`, no drop, within the window `clip` (x, y, w, h); drawn after the graph,
    before any panel, as devices.py draws it."""
    x, y, w, h = clip
    out.append(f'<defs><filter id="soft{key}" x="-20%" y="-20%" width="140%" height="140%">'
               f'<feGaussianBlur stdDeviation="10"/></filter>'
               f'<clipPath id="shade{key}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#shade{key})"><g opacity=".8" filter="url(#soft{key})">'
               + ''.join(f'<rect x="{a}" y="{b}" width="{c}" height="{d}" fill="#000"/>' for a, b, c, d in shapes)
               + '</g></g>')


def lit(out, x, y, w, h, key, at=(0, 0)):
    """The graph's room's ground, lit (scene-light); `at`: how far the graph drawn over it is
    moved, so what takes the ground's colour takes the light where it stands."""
    global GROUND
    stops = ''.join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in LIGHT_STOPS)
    cx, cy = LIGHT_CENTRE
    out.append(f'<defs><radialGradient id="light{key}" cx="{cx:.0%}" cy="{cy:.0%}" r="{LIGHT_RADIUS:.0%}">'
               f'{stops}</radialGradient>'
               f'<radialGradient id="lightg{key}" gradientUnits="userSpaceOnUse" cx="{cx}" cy="{cy}" r="{LIGHT_RADIUS}" '
               f'gradientTransform="translate({x - at[0]},{y - at[1]}) scale({w},{h})">{stops}</radialGradient></defs>')
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#light{key})"/>')
    GROUND = f'url(#lightg{key})'


ERROR = '#ff3b3b'  # a link or a node in error; checked against the palette: nearest is «unknown», ΔE2000 15
LINK_W, LINK_SEL_W = 1.8, 2.6
DIM_ALPHA = .25
LINK_PAUSED = .38
DIM_DASH = '2 3'  # what isn't tied to the selection: faded, grey and dotted
PILL = '#363a41'
PILL_GAP = 16  # between the pills of a row's input and output
PILL_FAR = 48  # room a one-sided node's pill always leaves to the frame across  # a port's click area: one neutral colour for every port  # what isn't the selected node nor tied to it  # one width for every link, one for the selected
SANS, MONO = 'Inter, sans-serif', 'JetBrains Mono, monospace'

W, HEAD, ROW, PAD = 230, 46, 17, 6  # PAD: under the last pill, just its frame's corner radius (BLOCK-07)


def node(key, name, second, nid, cls, origin, ins=(), outs=(), media='audio'):
    return dict(key=key, name=name, second=second, id=nid, cls=cls, origin=origin,
                ins=list(ins), outs=list(outs), media=media)


def height(n):
    return HEAD + max(len(n['ins']), len(n['outs']), 1) * ROW + PAD


NODES = [
    node('mic', 'Scarlett 2i2 USB Analog Stereo', '', 48, 'Audio/Source', 'hardware',
         outs=['capture_FL', 'capture_FR']),
    node('ff', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program',
         outs=['output_FL', 'output_FR']),
    node('bt', 'WH-1000XM4', '', 90, 'Audio/Source', 'hardware', outs=['capture_MONO']),
    node('btint', 'Bluetooth internal capture stream for WH-1000XM4', '', 91,
         'Stream/Input/Audio/Internal', 'internal', ins=['input_MONO'], outs=['monitor_MONO']),
    node('midi', 'Midi-Bridge', '', 33, 'Midi/Bridge', 'hardware',
         outs=['Keystep 37: (capture) Keystep 37 MIDI'], media='midi'),
    node('cam', 'Integrated Camera (V4L2)', '', 60, 'Video/Source', 'hardware',
         outs=['capture_1'], media='video'),
    node('eq', 'Speakers EQ', '', 102, 'Audio/Sink', 'virtual',
         ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('eqout', 'Speakers EQ', 'Speakers EQ output', 103, 'Stream/Output/Audio', 'virtual',
         outs=['output_FL', 'output_FR']),
    node('obs', 'OBS Studio', 'OBS Audio Capture', 120, 'Stream/Input/Audio', 'program',
         ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('bw', 'Bitwig Studio', '', 130, '', 'program',
         ins=['in_1', 'in_2', 'midi_in'], outs=['out_1', 'out_2'], media='audio'),
    node('spk', 'Scarlett 2i2 USB Analog Stereo', '', 47, 'Audio/Sink', 'hardware',
         ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('ffv', 'Firefox', 'webrtc camera', 72, 'Stream/Input/Video', 'program',
         ins=['input_1'], media='video'),
]
BY = {n['key']: n for n in NODES}
GROUPS = [('filter-chain', ['eq', 'eqout']), ('loopback', ['bt', 'btint'])]  # first: the half that sends on
LINKS = [
    ('ff', 'output_FL', 'eq', 'playback_FL', 'audio'), ('ff', 'output_FR', 'eq', 'playback_FR', 'audio'),
    ('eqout', 'output_FL', 'spk', 'playback_FL', 'audio'), ('eqout', 'output_FR', 'spk', 'playback_FR', 'audio'),
    ('bt', 'capture_MONO', 'obs', 'input_FL', 'audio'), ('bt', 'capture_MONO', 'obs', 'input_FR', 'audio'),
    ('mic', 'capture_FL', 'bw', 'in_1', 'audio'), ('mic', 'capture_FR', 'bw', 'in_2', 'audio'),
    ('midi', 'Keystep 37: (capture) Keystep 37 MIDI', 'bw', 'midi_in', 'midi'),
    ('bw', 'out_1', 'spk', 'playback_FL', 'audio'), ('bw', 'out_2', 'spk', 'playback_FR', 'audio'),
    ('cam', 'capture_1', 'ffv', 'input_1', 'video'),
]
PORT_MEDIA = {('bw', 'midi_in'): 'midi'}



def esc(s):
    return s.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def clip(s, n):
    return s if len(s) <= n else s[:n - 1] + '…'



def port_y(n, y, side, port):
    i = (n['ins'] if side == 'in' else n['outs']).index(port)
    return y + HEAD + i * ROW + ROW / 2 + 1  # the last pill stops above the frame's corner


def block(n, x, y, out, joined_top=False, joined_bottom=False, sel=(), chosen=False, dim=False, hover_err=False, faded=()):
    err = n.get('error')
    """chosen: the selected node: its frame and its ports' dots in the selection's colour, thicker.
    dim: not the selected node nor linked to it."""
    h = height(n)
    o = SELECTED if chosen else (ERROR if err else ORIGIN[n['origin']])
    if dim:  # under a dimmed block, an opaque ground: links under it and its dots stay hidden, as when bright
        # the ground: the block's fill faded onto the panel, as a faded block looked, but solid, so
        # nothing under it shows through
        if GROUND == BG:
            out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="{mix(BG, BLOCK, DIM_ALPHA)}"/>')
        else:  # on the light: the block's fill faded onto the light where it stands
            out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="{GROUND}"/>'
                       f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="{BLOCK}" opacity="{DIM_ALPHA}"/>')
        for side, ports in (('in', n['ins']), ('out', n['outs'])):
            for p in ports:
                out.append(f'<circle cx="{x if side == "in" else x + W}" cy="{port_y(n, y, side, p)}" r="5.5" fill="{GROUND}"/>')
        # faded to dim, its colours kept; its frame's line and its dots grey, as Patchcord draws
        # them (UI-ENGINE-SELECT)
        out.append(f'<g opacity="{DIM_ALPHA}">')
        o = DIM
    sw = LINK_SEL_W if chosen else 1.6  # the frame's line; a pill stops against its inside
    dash = f' stroke-dasharray="{DIM_DASH}"' if dim else ''
    out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="{"none" if dim else BLOCK}" stroke="{o}" stroke-width="{sw}"{dash}/>')
    if n['name']:
        out.append(f'<text x="{x + 12}" y="{y + 17}" font-family="{SANS}" font-size="12.5" font-weight="600" fill="{TEXT}">{esc(clip(n["name"], 30))}</text>')
    else:  # no name anywhere: known by its id only (MODEL-GRAPH-NAME-01, 03)
        out.append(f'<text x="{x + 12}" y="{y + 17}" font-family="{SANS}" font-size="12.5" font-weight="600" fill="{DIM}">{n["id"]}</text>')
    sub = clip(f'{n["id"]}' + (f' · {n["cls"]}' if n['cls'] else ' · no media class'), 38)
    out.append(f'<text x="{x + 12}" y="{y + 31}" font-family="{MONO}" font-size="9" fill="{DIM}">{esc(sub)}</text>')
    if n['second']:
        out.append(f'<text x="{x + 12}" y="{y + 42}" font-family="{SANS}" font-size="10" font-style="italic" fill="{DIM}">{esc(clip(n["second"], 38))}</text>')
    for side, ports in (('in', n['ins']), ('out', n['outs'])):
        for p in ports:
            py = port_y(n, y, side, p)
            m = PORT_MEDIA.get((n['key'], p), n['media'])
            c = SELECTED if chosen else pcol(p, m)
            fade = p in faded and p not in sel
            if fade: c = grey(c)
            if dim: c = DIM
            on = p in sel
            # the place to click a port: a pill from the frame's edge past its name, one neutral
            # colour; a selected port's pill is the selection's colour
            # the widest a pill may be: half the block when the node has ports on both sides, else
            # the block less PILL_FAR, so it never reaches the frame across; the name cut to fit
            both = bool(n['ins']) and bool(n['outs'])
            maxw = (W - PILL_GAP) / 2 if both else W - PILL_FAR
            name = p
            while mono_w(name, 9.5) + 22 > maxw and len(name) > 2:
                name = name[:-2] + '…'
            pw = mono_w(name, 9.5) + 22
            px = x if side == 'in' else x + W - pw
            if on: c = SELECTED
            # square against the inside of the frame's line, never over it, selected or not; round
            # at its inner end
            r, t, b = 8, py - 8, py + 8
            e = sw / 2
            if side == 'in':
                d = f'M{x + e},{t} H{x + pw - r} A{r},{r} 0 0 1 {x + pw - r},{b} H{x + e} Z'
            else:
                d = f'M{x + W - e},{t} H{x + W - pw + r} A{r},{r} 0 0 0 {x + W - pw + r},{b} H{x + W - e} Z'
            out.append(f'<path d="{d}" fill="{SELECTED if on else PILL}"/>')
            if side == 'in':
                out.append(f'<circle cx="{x}" cy="{py}" r="4.6" fill="{c}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<text x="{x + 10}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" font-weight="{600 if on else 400}" fill="{SEL_INK if on else TEXT}"{' opacity="%s"' % DIM_ALPHA if fade else ''}>{esc(name)}</text>')
            else:
                out.append(f'<circle cx="{x + W}" cy="{py}" r="4.6" fill="{c}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<text x="{x + W - 10}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" font-weight="{600 if on else 400}" fill="{SEL_INK if on else TEXT}" text-anchor="end"{' opacity="%s"' % DIM_ALPHA if fade else ''}>{esc(name)}</text>')
    if err:  # over everything in the block: a cross in its middle, PipeWire's reason under it
        mx, my = x + W / 2, y + h / 2 - 6
        # one line, never past the frame: clipped with an ellipsis; the whole reason in a tooltip
        room = W - 24
        shown = err
        while text_w(shown, 10) + 16 > room and len(shown) > 4:
            shown = shown[:-2] + '…' if not shown.endswith('…') else shown[:-2] + '…'
        tw = text_w(shown, 10) + 16
        out.append(f'<circle cx="{mx}" cy="{my}" r="11" fill="{ERROR}" stroke="{GROUND}" stroke-width="2"/>')
        out.append(f'<path d="M{mx - 4.5},{my - 4.5} L{mx + 4.5},{my + 4.5} M{mx + 4.5},{my - 4.5} L{mx - 4.5},{my + 4.5}" stroke="{GROUND}" stroke-width="2.4" stroke-linecap="round"/>')
        out.append(f'<rect x="{mx - tw / 2}" y="{my + 15}" width="{tw}" height="17" rx="4" fill="#0f1013" stroke="{ERROR}"/>')
        out.append(f'<text x="{mx}" y="{my + 27}" font-family="{SANS}" font-size="10" fill="{ERROR}" text-anchor="middle">{esc(shown)}</text>')
        if hover_err:  # the pointer over the reason: all of it, in a tooltip
            cursor(mx + 20, my + 22, out)
            tip(out, mx + 20, my + 22, err)
    if dim: out.append('</g>')




CASES = [
    ('EVERY ORIGIN (MODEL-GRAPH-ORIGIN-01)', [
        ('1 patchcord', node('c1', 'Patchcord signal meter', 'Level meter — Firefox', 100, 'Stream/Input/Audio', 'patchcord', ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('2 internal · /Internal class', node('c2', 'Bluetooth internal capture stream for WH-1000XM4', '', 91, 'Stream/Input/Audio/Internal', 'internal', ins=['input_MONO'], outs=['monitor_MONO'])),
        ('3 hardware · device.id', node('c3', 'Scarlett 2i2 USB Analog Stereo', '', 47, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('4 network · AirPlay', node('c4', 'Headphones', 'RAOP to Headphones', 101, 'Audio/Sink', 'network', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('5 virtual · factory.name', node('c5', 'Dummy Output', '', 42, 'Audio/Sink', 'virtual', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('6 program', node('c6', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
        ('7 unknown · its client unseen', node('c7', 'ALSA Capture [fmit]', 'ALSA Capture', 270, 'Stream/Input/Audio', 'unknown', ins=['input_MONO'], outs=['monitor_MONO'])),
    ]),
    ('EVERY WAY TO A NAME (MODEL-GRAPH-NAME-01)', [
        ('hardware · node.description', node('n1', 'Scarlett 2i2 USB Analog Stereo', '', 48, 'Audio/Source', 'hardware', outs=['capture_FL', 'capture_FR'])),
        ('hardware · node.nick (none seen yet)', node('n2', 'ALC287 Analog', '', 52, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('program · its application.name', node('n4', 'PulseAudio Volume Control', 'Peak detect', 80, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('hardware · node.name · port name hovered', node('n3', 'Midi-Bridge', '', 33, 'Midi/Bridge', 'hardware', outs=['Midi Through: Port-0 (capture) Midi Through Port-0'], media='midi')),
        ('program · its client\'s application.name', node('n5', 'kwin_wayland', 'kwin-screencast-HDMI-A-1', 105, 'Stream/Output/Video', 'program', outs=['output_1'], media='video')),
        ('program · its client\'s binary', node('n6', 'plasmashell', 'PlasmaPA-VolumeMeter', 207, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('program · node.name (none seen yet)', node('n7', 'rec-bus-out', '', 140, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
        ('virtual · node.name', node('n8', '.xdg-desktop-portal-wlr-wrapped', 'xdpw-stream-fNPOBE', 66, 'Video/Source', 'virtual', outs=['output_1'], media='video')),
        ('no name at all · its id only', node('n9', '', '', 73, 'Stream/Output/Audio', 'unknown', outs=['output_FL', 'output_FR'])),
    ]),
    ('WHAT IS BELOW THE NAME (MODEL-GRAPH-NAME-02)', [
        ('node.description, unlike the name', node('s1', 'OBS Studio', 'OBS Audio Capture', 120, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR'])),
        ('media.name, unlike the name', node('s2', 'mpv', 'Big Buck Bunny.mkv - mpv', 133, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
        ('both the same as the name: nothing', node('s3', 'mpv', '', 134, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
    ]),
]


def cases(x0, y0, out):
    y = y0
    for title, items in CASES:
        out.append(f'<text x="{x0}" y="{y}" font-family="{MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">{title}</text>')
        y += 18
        row_h = 0
        for i, (cap, n) in enumerate(items):
            cx = x0 + (i % 4) * (W + 40); 
            if i and i % 4 == 0:
                y += row_h + 30; row_h = 0
            out.append(f'<text x="{cx}" y="{y + 8}" font-family="{MONO}" font-size="8.5" fill="{DIM}">{esc(cap)}</text>')
            block(n, cx, y + 14, out)
            if n['key'] == 'n3':  # the pointer over a cut port name: the whole name (UI-ENGINE-PORT-04)
                py = port_y(n, y + 14, 'out', n['outs'][0])
                cursor(cx + 150, py, out)
                tip(out, cx + 150, py, n['outs'][0], family=MONO, size=10)
            row_h = max(row_h, height(n) + 14)
        y += row_h + 40
    return y




def link_ctrl(x1, y1, x2, y2, sag=0):
    """A link's curve: it leaves its output to the right and enters its input from the left. Going
    back (a loop), it swings out wide and below, a smooth curve like every other."""
    if x2 > x1 + 40:
        dx = max(40, (x2 - x1) / 2)
        return (x1 + dx, y1), (x2 - dx, y2)
    dx = max(160, (x1 - x2) * .45)
    return (x1 + dx, y1 + sag), (x2 - dx, y2 + sag)


def link_path(x1, y1, x2, y2, sag=0):
    (c1x, c1y), (c2x, c2y) = link_ctrl(x1, y1, x2, y2, sag)
    return f'M{x1},{y1} C{c1x},{c1y} {c2x},{c2y} {x2},{y2}'


def links_panel(x0, y0, out):
    """A link's state and whether it is passive, between blocks as Engine draws them. init,
    negotiating and allocating pass in a moment: drawn as paused."""
    rows = [
        ('active · sound goes', 'output_FL', 'playback_FL', 1, False, False, ''),
        ('paused · linked, the nodes asleep (also init, negotiating, allocating)', 'output_FL', 'playback_FL', .38, False, False, ''),
        ('passive, active · listens, keeps nothing awake', 'monitor_FL', 'input_FL', 1, True, False, ''),
        ('passive, paused', 'monitor_FL', 'input_FL', .38, True, False, ''),
        ('error · with PipeWire\'s reason', 'output_FL', 'playback_FL', 1, False, True, 'no common format'),
        ('selected · it and the ports at both its ends', 'output_FL', 'playback_FL', 1, False, False, 'sel'),
    ]
    y = y0
    for label, op, ip, alpha, passive, error, note in rows:
        ax, bx = x0, x0 + W + 130
        if passive:
            a = node('a', 'Scarlett 2i2', '', 47, 'Audio/Sink', 'hardware', outs=[op])
            b = node('b', 'OBS Studio', '', 120, 'Stream/Input/Audio', 'program', ins=[ip])
        else:
            a = node('a', 'Firefox', '', 71, 'Stream/Output/Audio', 'program', outs=[op])
            b = node('b', 'Scarlett 2i2', '', 47, 'Audio/Sink', 'hardware', ins=[ip])
        sel = note == 'sel'
        x1, y1 = ax + W, port_y(a, y, 'out', op)
        x2, y2 = bx, port_y(b, y, 'in', ip)
        c = ERROR if error else (SELECTED if sel else pcol(op))
        dash = ' stroke-dasharray="6 4"' if passive else ''
        if not sel:
            out.append(f'<path d="{link_path(x1, y1, x2, y2)}" stroke="{c}" stroke-width="{LINK_W}" fill="none" opacity="{alpha}"{dash}/>')
        block(a, ax, y, out, sel={op} if sel else ())
        block(b, bx, y, out, sel={ip} if sel else ())
        if sel:  # a selected link over the blocks, its ends' dots over it, their rings whole
            out.append(f'<path d="{link_path(x1, y1, x2, y2)}" stroke="{c}" stroke-width="{LINK_SEL_W}" fill="none"/>')
            for cx, cy in ((x1, y1), (x2, y2)):
                out.append(f'<circle cx="{cx}" cy="{cy}" r="4.6" fill="{SELECTED}" stroke="#111215" stroke-width="1.8"/>')
        if error:
            mx = (x1 + x2) / 2
            out.append(f'<circle cx="{mx}" cy="{y1}" r="7" fill="{ERROR}"/>')
            out.append(f'<path d="M{mx - 3},{y1 - 3} L{mx + 3},{y1 + 3} M{mx + 3},{y1 - 3} L{mx - 3},{y1 + 3}" stroke="{GROUND}" stroke-width="1.8"/>')
            out.append(f'<text x="{mx}" y="{y1 + 20}" font-family="{MONO}" font-size="8.5" fill="{ERROR}" text-anchor="middle">{note}</text>')
        out.append(f'<text x="{bx + W + 25}" y="{y + 30}" font-family="{MONO}" font-size="9.5" fill="{DIM}">{esc(label)}</text>')
        y += height(a) + (34 if error else 20)
    return y

EXTRA = {n['key']: n for n in [
    node('spot', 'Spotify', '', 140, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
    node('hdmi', 'Radeon HDMI / DisplayPort 1 Output', '', 61, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('bia', 'Built-in Audio Analog Stereo', '', 52, 'Audio/Source', 'hardware', outs=['capture_FL', 'capture_FR']),
    node('disc', 'Discord', 'record', 150, 'Stream/Input/Audio', 'program', ins=['input_MONO'], outs=['monitor_MONO']),
    node('mpvs', 'mpv', 'Big Buck Bunny.mkv - mpv', 133, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
    dict(node('usb', 'USB Audio Device Analog Stereo', '', 66, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
         error='error changing node state: Device or resource busy', hover=True),
]}
ALL = {**BY, **EXTRA}
ALL['bw'] = node('bw', 'Bitwig Studio', '', 130, '', 'program',
                 ins=['in_1', 'in_2', 'in_3', 'in_4', 'midi_in'], outs=['out_1', 'out_2', 'out_3', 'out_4'])
LOOP = [('bw', 'out_3', 'eq', 'playback_FL', 'audio'), ('bw', 'out_4', 'eq', 'playback_FR', 'audio')]
BACK = [('eqout', 'output_FL', 'bw', 'in_3', 'audio'), ('eqout', 'output_FR', 'bw', 'in_4', 'audio')]


GROUP_TOP, GROUP_MARGIN, GROUP_BOTTOM = 12, 8, 8  # group-top, group-margin, group-bottom
CHAIN_GAP = 52  # chain-gap: between two rows of chains


def frame_box(x1, y1, x2, y2, title, out, dim=False):
    """A group's frame, dashed, its title on its top line, the line broken for it
    (UI-ENGINE-AREA-03)."""
    if dim: out.append(f'<g opacity="{DIM_ALPHA}">')
    r, tx = 8, x1 + 16
    tw = mono_w(title, 9) + 12
    d = (f'M{tx - 6},{y1} H{x1 + r} A{r},{r} 0 0 0 {x1},{y1 + r} V{y2 - r} A{r},{r} 0 0 0 {x1 + r},{y2} '
         f'H{x2 - r} A{r},{r} 0 0 0 {x2},{y2 - r} V{y1 + r} A{r},{r} 0 0 0 {x2 - r},{y1} H{tx - 6 + tw}')
    out.append(f'<path d="{d}" fill="none" stroke="{DIM}" stroke-dasharray="5 4"/>')
    out.append(f'<text x="{tx}" y="{y1 + 3.2}" font-family="{MONO}" font-size="9" fill="{DIM}">{esc(title)}</text>')
    if dim: out.append('</g>')


# the program whose client made a group's nodes, by its application.name (MODEL-GRAPH-REL-02)
GROUP_PROGRAM = {'filter-chain': 'pipewire', 'loopback': 'WirePlumber', 'combine-sink': 'pipewire'}


def group_title(kind):
    """What a group's frame says: only what PipeWire tells, its program first
    (UI-ENGINE-AREA-03)."""
    prog = GROUP_PROGRAM.get(kind)
    return (f'{prog.upper()} · ' if prog else '') + f'{kind.upper()} · INTERNALLY LINKED'


LOOP_GAP = 13  # from the lower of a loop's two blocks to its lowest point


def loop_sag(x1, y1, x2, y2, lowest):
    """How far a loop's curve is pulled down so that its lowest point is LOOP_GAP under `lowest`."""
    def bottom(sag):
        c1, c2 = link_ctrl(x1, y1, x2, y2, sag)
        pts = [(x1, y1), c1, c2, (x2, y2)]
        return max(sum(c * pt[1] for c, pt in zip(((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3), pts))
                   for t in (i / 200 for i in range(201)))
    lo, hi = 0.0, 4000.0
    for _ in range(40):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if bottom(mid) < lowest + LOOP_GAP else (lo, mid)
    return hi



def anatomy(x, y, out):
    n = node('a', 'OBS Studio', 'OBS Audio Capture', 120, 'Stream/Input/Audio', 'program',
             ins=['input_FL', 'input_FR'], outs=['monitor_FL', 'monitor_FR'])
    block(n, x, y, out)
    notes = [
        (y + 17, 'name (MODEL-GRAPH-NAME-01); the frame\'s colour: its origin (MODEL-GRAPH-ORIGIN-01)'),
        (y + 31, 'id · media.class, as PipeWire spells it (MODEL-GRAPH-NAME-03)'),
        (y + 42, 'what it carries (MODEL-GRAPH-NAME-02)'),
        (y + 56, 'ports: inputs on the left edge, outputs on the right (P-3); port.name (NAME-04)'),
        (y + 73, 'a port\'s dot: its port\'s colour; a link: its output port\'s colour'),
    ]
    for ty, t in notes:
        out.append(f'<line x1="{x + W + 8}" y1="{ty - 3}" x2="{x + W + 30}" y2="{ty - 3}" stroke="{LINE}"/>')
        out.append(f'<text x="{x + W + 36}" y="{ty}" font-family="{MONO}" font-size="9.5" fill="{DIM}">{esc(t)}</text>')
    lx = x + W + 36; ly = y + 114
    out.append(f'<text x="{x}" y="{ly}" font-family="{MONO}" font-size="9.5" fill="{DIM}">ORIGIN</text>')
    for i, (k, c) in enumerate(ORIGIN.items()):
        out.append(f'<rect x="{x + 60 + i * 92}" y="{ly - 9}" width="10" height="10" rx="2" fill="{c}"/>')
        out.append(f'<text x="{x + 75 + i * 92}" y="{ly}" font-family="{MONO}" font-size="9.5" fill="{TEXT}">{k}</text>')
    out.append(f'<text x="{x}" y="{ly + 20}" font-family="{MONO}" font-size="9.5" fill="{DIM}">PORTS</text>')
    for i, (k, c) in enumerate(PT.items()):
        out.append(f'<circle cx="{x + 66 + i * 84}" cy="{ly + 16}" r="4" fill="{c}"/>')
        out.append(f'<text x="{x + 74 + i * 84}" y="{ly + 20}" font-family="{MONO}" font-size="9.5" fill="{TEXT}">{k.split(" ")[0]}</text>')


GRAPH = dict(
    nodes={k: ALL[k] for k in ['mic', 'midi', 'ff', 'bw', 'eq', 'eqout', 'spk', 'btint', 'bt', 'obs', 'cam', 'ffv',
                               'spot', 'mpvs', 'hdmi', 'usb', 'bia', 'disc']},
    links=LINKS + LOOP + BACK + [('spot', 'output_FL', 'hdmi', 'playback_FL', 'audio'), ('spot', 'output_FR', 'hdmi', 'playback_FR', 'audio'),
                                ('mpvs', 'output_FL', 'usb', 'playback_FL', 'audio'), ('mpvs', 'output_FR', 'usb', 'playback_FR', 'audio')],
    groups=[('filter-chain', ['eq', 'eqout'], [('eq', ['eqout'])]), ('loopback', ['btint', 'bt'], [('btint', ['bt'])])],
    asleep=['spot', 'mpvs', 'hdmi', 'usb'], unlinked=['bia', 'disc'], back=BACK)


def combined_graph():
    """A group of six from a real graph (15-ee-combined in the graph base): a combined sink plays
    into five outputs at once, each to a device of its own."""
    ns = [node('ffc', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
          node('cs', 'My Combined Sink', 'Combine stream', 34, 'Audio/Sink', 'virtual', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])]
    outs = [node(f's{i}', 'My Combined Sink output', '', nid, 'Stream/Output/Audio', 'virtual', outs=['output_FL', 'output_FR'])
            for i, nid in enumerate([74, 50, 62, 83, 122])]
    tg = [node('h3', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 3 Output', '', 58, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
          node('h2', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 2 Output', '', 51, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
          node('h1', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 1 Output', '', 80, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
          node('sp', 'Ice Lake-LP Smart Sound Technology Audio Controller Speaker + Headphones', '', 59, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
          node('ee', 'Easy Effects Sink', '', 104, 'Audio/Sink', 'virtual', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])]
    links = [('ffc', 'output_FL', 'cs', 'playback_FL', 'audio'), ('ffc', 'output_FR', 'cs', 'playback_FR', 'audio')]
    for o, t in zip(outs, tg):
        links += [(o['key'], 'output_FL', t['key'], 'playback_FL', 'audio'), (o['key'], 'output_FR', t['key'], 'playback_FR', 'audio')]
    keys = [n['key'] for n in ns + outs + tg]
    return dict(nodes={n['key']: n for n in ns + outs + tg}, links=links,
                groups=[('combine-sink', ['cs'] + [o['key'] for o in outs], [('cs', [o['key'] for o in outs])])])


def panel(out, y, title, draw, width=1480, light=True):
    """A sheet's panel; the graph in it on its room's ground, lit (UI-ENGINE-LIGHT-01), unless
    the panel lights its own window (`light` false)."""
    global GROUND
    bottom = draw([], y + 44)  # how far down it goes, so its ground is lit before it is drawn
    height = bottom - y + 24
    out.append(f'<rect x="20" y="{y}" width="{width}" height="{height}" rx="8" fill="{BG}" stroke="{LINE}"/>')
    if light:
        out.append(f'<defs><clipPath id="room{y}"><rect x="20" y="{y}" width="{width}" height="{height}" rx="8"/>'
                   f'</clipPath></defs><g clip-path="url(#room{y})">')
        lit(out, 20, y + 30, width, height - 30, f'room{y}')
        out.append('</g>')
    out.append(f'<text x="36" y="{y + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">{esc(title)}</text>')
    body = []
    draw(body, y + 44)
    GROUND = BG
    out.extend(body)
    return bottom + 44


def main():
    out = []
    width = 1520
    out.append('HEAD')
    out.append('<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" markerHeight="8" refX="6" refY="4" orient="auto">'
               f'<path d="M0,0 L8,4 L0,8 z" fill="{DIM}"/></marker></defs>')
    out.append('GROUND')
    out.append(f'<text x="30" y="38" font-family="{MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · LAYOUT · MOCKUP</text>')
    out.append(f'<text x="30" y="58" font-family="{SANS}" font-size="12" fill="{DIM}">A node\'s block; the graph as chains in rows, columns as the sound goes, blocks at whole positions, a group in a frame, not linked under a line; links; what is selected.</text>')
    anatomy(30, 90, out)
    y = 250
    import sys
    sys.path.insert(0, HERE)
    import toolbar as TB  # it draws with this file's blocks: taken in here, not at its top

    def window(o, t):
        bottom = scene(40, t + TB.H + 20, o, hover=('error', 'usb'), **GRAPH)
        TB.strip(o, 40, t, 1440)
        return bottom
    y = panel(out, y, 'THE GRAPH · CHAINS, THEN NOT LINKED · THE TOOLBAR OVER IT · THE POINTER OVER A NODE IN ERROR', window)
    y = panel(out, y, 'A GROUP · THE POINTER OVER ITS ARROW: IT TELLS THE ARROW IS INFERRED, AND FROM WHAT',
              lambda o, t: scene(40, t, o, hover=('arrow', 'eq', 'eqout'), **GRAPH))
    y = panel(out, y, 'A GROUP OF SIX · A COMBINED SINK, FROM A REAL GRAPH · THE POINTER OVER A CUT NAME',
              lambda o, t: scene(40, t + 24, o, hover=('name', 'h3'), **combined_graph()))
    out.append(f'<rect x="20" y="{y}" width="1135" height="1010" rx="8" fill="{BG}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{y + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">CASES · REAL ONES FROM THE GRAPH BASE, EXCEPT WHERE «NONE SEEN YET»</text>')
    cases(40, y + 56, out)
    y += 1030
    y = panel(out, y, 'LINKS · THEIR STATE, AND WHETHER THEY ARE PASSIVE',
              lambda o, t: links_panel(40, t, o))
    y = panel(out, y, 'A NODE SELECTED · BITWIG STUDIO: ITS FRAME, PORTS AND ALL ITS LINKS YELLOW; WHAT ISN\'T TIED TO IT, DIMMED',
              lambda o, t: scene(40, t, o, sel=('node', 'bw'), **GRAPH))
    y = panel(out, y, 'A PORT SELECTED · SCARLETT\'S CAPTURE_FL: ONLY IT YELLOW; ITS NODE, ITS LINKS AND THE NODES THEY REACH STAY',
              lambda o, t: scene(40, t, o, sel=('port', 'mic', 'capture_FL'), **GRAPH))
    y = panel(out, y, 'A LINK SELECTED · THE LOOP\'S WAY BACK: YELLOW, OVER THE BLOCKS; ONLY THE TWO NODES IT JOINS STAY',
              lambda o, t: scene(40, t, o, sel=('link', BACK[0]), **GRAPH))
    out.append('</svg>')
    out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
    out[2] = f'<rect width="{width}" height="{y}" fill="{BG}"/>'
    svg = os.path.join(HERE, 'layout.svg')
    with open(svg, 'w') as f:
        f.write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'layout.png'), svg], check=True)




# ---------------------------------------------------------------------------------------------
# One way to draw a graph, used by every panel: chains, columns by the sound (a group's
# inside counting as a link, LAYOUT-01 and AREA-03), groups, links, and what is selected or
# carried. A panel names its nodes, links and groups; places follow from the rules.

COL_W = 290  # from a column's left edge to the next's


def columns(keys, edges):
    """LAYOUT-01: a node no edge comes into is in column 0; else one right of the furthest
    node coming into it. edges: links that don't close a loop, and each group's inside."""
    col = {k: 0 for k in keys}
    for _ in range(len(keys)):
        for a, b in edges:
            if a in col and b in col and col[b] < col[a] + 1:
                col[b] = col[a] + 1
    return col


def takes(nodes, links, src, k, p):
    """Can port p of node k take a link carried from src = (node, port, side)?"""
    sk, sp, side = src
    n = nodes[k]
    if n['origin'] == 'patchcord' or nodes[sk]['origin'] == 'patchcord':
        return False
    want = n['ins'] if side == 'out' else n['outs']
    if p not in want:
        return False
    if PORT_MEDIA.get((k, p), n['media']) != PORT_MEDIA.get((sk, sp), nodes[sk]['media']):
        return False
    return not any({(a, ap), (b, bp)} == {(sk, sp), (k, p)} for a, ap, b, bp, _ in links)


# ---------------------------------------------------------------------------------------------
# Chains: the layout (AREA-01, LAYOUT-01..03)

GAP = 26           # block-gap
SLOT = HEAD + 2 * ROW + PAD + GAP  # slot, 112: whole positions, a two-row block and the gap
LEFT = 30          # from the graph's left edge to the first column


def chains(keys, edges):
    """Sets of nodes joined by an edge, either way."""
    up = {k: k for k in keys}
    def find(k):
        while up[k] != k:
            up[k] = up[up[k]]
            k = up[k]
        return k
    for a, b in edges:
        up[find(a)] = find(b)
    sets = {}
    for k in keys:
        sets.setdefault(find(k), []).append(k)
    return list(sets.values())


def columns(keys, edges):
    """Column by how far the sound has come; a link back (a loop, found walking the edges)
    doesn't count. Returns columns and the edges that go back."""
    out = {k: [] for k in keys}
    for a, b in edges:
        out[a].append(b)
    state, back = {}, set()
    def walk(k):
        state[k] = 1
        for n in out[k]:
            if state.get(n) == 1:
                back.add((k, n))
            elif n not in state:
                walk(n)
        state[k] = 2
    for k in sorted(keys, key=lambda k: sum(1 for a, b in edges if b == k)):
        if k not in state:
            walk(k)
    fwd = [(a, b) for a, b in edges if (a, b) not in back]
    col = {k: 0 for k in keys}
    for _ in range(len(keys)):
        for a, b in fwd:
            if col[b] < col[a] + 1:
                col[b] = col[a] + 1
    return col, back


def isotonic(desired, heights):
    """Tops for blocks one under another, in this order, each as near its desired top as can
    be: the least squares under 'no two overlap' (pool-adjacent-violators)."""
    shift, s = [], 0.0
    for h in heights:
        shift.append(s)
        s += h + GAP
    target = [d - sh for d, sh in zip(desired, shift)]
    blocks = []  # [sum, count]
    for t in target:
        blocks.append([t, 1])
        while len(blocks) > 1 and blocks[-2][0] / blocks[-2][1] > blocks[-1][0] / blocks[-1][1]:
            s2, c2 = blocks.pop()
            blocks[-1][0] += s2
            blocks[-1][1] += c2
    z = []
    for s_, c in blocks:
        z += [s_ / c] * c
    return [zz + sh for zz, sh in zip(z, shift)]


def slots(tops, heights):
    """Tops at whole positions, in this order, each at the slot nearest its top that is free."""
    out, free = [], -10**9
    for t, h in zip(tops, heights):
        s_ = max(round(t / SLOT), free)
        out.append(s_ * SLOT)
        free = s_ + -(-int(h + GAP) // SLOT)  # a taller block takes as many slots as it needs
    return out


def settled(tops, heights):
    """Tops at whole positions as near the wanted ones as can be."""
    return slots(isotonic(tops, heights), heights)


UP = 0.35  # how much a whole position up is worth against a pixel of link: room used, not kept


def span(nodes, k):
    return -(-int(height(nodes[k]) + GAP) // SLOT)


FRAME_CLEAR = 12  # the least room between a group's frame and a block outside it
WRONG = 100000  # a block in a group's frame not its own, or a link passing under a block it doesn't end at


def curve_points(x1, y1, x2, y2):
    c1, c2 = link_ctrl(x1, y1, x2, y2)
    pts = [(x1, y1), c1, c2, (x2, y2)]
    out = []
    for i in range(1, 40):
        t = i / 40
        w = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3)
        out.append((sum(c * p[0] for c, p in zip(w, pts)), sum(c * p[1] for c, p in zip(w, pts))))
    return out


def compact(nodes, keys, col, top, pairs, drawn, groups):
    """Blocks moved, one at a time, to the free whole position where links are shortest and the
    chain highest, until no move helps. Ours follow what they listen to: their links don't pull it.
    No block where a link it doesn't end at would pass under it, nor in a group's frame not its own."""
    ours = {k for k in keys if nodes[k]['origin'] == 'patchcord'}
    slot = {k: round(top[k] / SLOT) for k in keys}
    base = min(slot.values())
    for k in keys:
        slot[k] -= base
    x = {k: col[k] * COL_W for k in keys}
    def rect(k, s_):
        return (x[k], s_ * SLOT, x[k] + W, s_ * SLOT + height(nodes[k]))
    def under(link, k, s_, at):
        """Whether `link` (a, ay, b, by), its ends where `at` says, passes under block k at s_."""
        a, ay, b, by = link
        x1, y1 = x[a] + W, at(a) * SLOT + ay
        x2, y2 = x[b], at(b) * SLOT + by
        if x2 <= x1:
            return False  # a loop swings round below: left to the drawing
        r = rect(k, s_)
        return any(r[0] + 2 < px < r[2] - 2 and r[1] - 4 < py < r[3] + 4 for px, py in curve_points(x1, y1, x2, y2))
    def frame(ks, at):
        xs = [x[m] for m in ks]
        return (min(xs) - GROUP_MARGIN, min(at(m) for m in ks) * SLOT - GROUP_TOP,
                max(xs) + W + GROUP_MARGIN, max(at(m) * SLOT + height(nodes[m]) for m in ks) + GROUP_BOTTOM)
    def wrong(k, s_):
        at = lambda m: s_ if m == k else slot[m]
        n = 0
        for link in drawn:
            if k not in (link[0], link[2]) and under(link, k, s_, at):
                n += 1
            if k in (link[0], link[2]):
                n += sum(1 for o in keys if o not in (link[0], link[2]) and under(link, o, slot[o], at))
        for ks in groups:
            f = frame(ks, at)
            for o in keys:
                if o in ks:
                    continue
                r = rect(o, at(o))
                c = FRAME_CLEAR  # a frame's line kept clear of blocks round it, not only off them
                if r[0] < f[2] + c and f[0] - c < r[2] and r[1] < f[3] + c and f[1] - c < r[3]:
                    n += 1
        return n
    def cost_of(k, s_):
        c = UP * s_ * SLOT + WRONG * wrong(k, s_)
        for a, ay, b, by in pairs:
            if k == a:
                other, mine, theirs = b, ay, by
            elif k == b:
                other, mine, theirs = a, by, ay
            else:
                continue
            if k not in ours and other in ours:
                continue  # a meter's link doesn't pull what it listens to
            c += abs((s_ * SLOT + mine) - (slot[other] * SLOT + theirs))
        return c
    def free(k, s_):
        for o in keys:
            if o != k and col[o] == col[k] and s_ < slot[o] + span(nodes, o) and slot[o] < s_ + span(nodes, k):
                return False
        return s_ >= 0
    for _ in range(50):
        moved = False
        top_slot = max(slot[k] + span(nodes, k) for k in keys)
        for k in sorted(keys, key=lambda k: (k in ours, col[k], slot[k])):
            best, best_s = cost_of(k, slot[k]), slot[k]
            for s_ in range(0, top_slot + 2):
                if s_ != slot[k] and free(k, s_):
                    c = cost_of(k, s_)
                    if c < best - 1e-6:
                        best, best_s = c, s_
            if best_s != slot[k]:
                slot[k] = best_s
                moved = True
        if not moved:
            break
    for k in keys:
        top[k] = slot[k] * SLOT


def lay_chain(nodes, keys, links, arrows, groups=()):
    """One chain: columns, an order in each, and tops that keep links short."""
    edges = [(a, b) for a, _, b, _, *_ in links if a in keys and b in keys and a != b] + arrows
    col, back = columns(keys, edges)
    ncol = max(col.values()) + 1
    order = [[k for k in sorted(keys, key=lambda k: (nodes[k]['name'], k)) if col[k] == c] for c in range(ncol)]
    # every link as (a, a's port y offset, b, b's port y offset), arrows from the top
    pairs = []
    for a, pa, b, pb, *_ in links:
        if a in keys and b in keys and a != b:
            pairs.append((a, port_y(nodes[a], 0, 'out', pa), b, port_y(nodes[b], 0, 'in', pb)))
    drawn = list(pairs)
    for a, b in arrows:
        pairs += [(a, 24, b, 24)] * 4  # a group's inside holds hard: its halves side by side
    top = {}
    for c in range(ncol):
        y = 0
        for k in order[c]:
            top[k] = y
            y += height(nodes[k]) + GAP
    def settle(cols):
        for c in cols:
            want = []
            for k in order[c]:
                ws = [top[o] + oy - my for a, my, o, oy in
                      [(a, ay, b, by) for a, ay, b, by in pairs if a == k] +
                      [(b, by, a, ay) for a, ay, b, by in pairs if b == k]]
                want.append(sum(ws) / len(ws) if ws else top[k])
            # the order by where they want to be, then placed as near it as can be
            ranked = sorted(zip(want, order[c]), key=lambda t: t[0])
            order[c] = [k for _, k in ranked]
            tops = settled([w for w, _ in ranked], [height(nodes[k]) for k in order[c]])
            for k, t in zip(order[c], tops):
                top[k] = t
    for _ in range(12):
        settle(range(ncol))
        settle(range(ncol - 1, -1, -1))
    compact(nodes, keys, col, top, pairs, drawn, [g for g in groups if set(g) <= set(keys)])
    lift = min(top.values())
    pos = {k: (LEFT + col[k] * COL_W, top[k] - lift) for k in keys}
    bottom = max(pos[k][1] + height(nodes[k]) for k in keys)
    return pos, bottom, back, ncol


def lay_out(nodes, links, groups, running, x0, y0, width):
    """AREA-01, LAYOUT-01..03: chains one under another, the bigger first, then by the lowest id;
    nodes linked only to Patchcord's own, and those of its own listening only to them, with the
    nodes with no link under a line, in rows as wide as the chains, by id."""
    keys = list(nodes)
    own = [k for k in keys if nodes[k]['origin'] == 'patchcord']
    others = [k for k in keys if k not in own]
    arrows = [a for _, _, arr in groups for a in arr]
    joined = [(a, b) for a, _, b, _, *_ in links if a in others and b in others] + arrows
    linked = {k for e in joined for k in e}
    sets = chains([k for k in others if k in linked], joined)
    for s_ in sets:  # Patchcord's own stand with what they listen to
        s_ += [b for a, _, b, _, *_ in links if a in s_ and b in own and b not in s_]
    sets.sort(key=lambda s: (-len(s), min(nodes[k]['id'] for k in s)))
    pos, back, y = {}, set(), y0
    laid = []
    for s in sets:
        p, bottom, b, ncol = lay_chain(nodes, s, links, [a for a in arrows if a[0] in s], [ks for _, ks, _ in groups])
        # how far the chain's frames reach above its top and below its bottom
        framed = [ks for _, ks, _ in groups if set(ks) <= set(s)]
        room = max([0] + [GROUP_TOP - min(p[k][1] for k in ks) for ks in framed])
        low = max([bottom] + [max(p[k][1] + height(nodes[k]) for k in ks) + GROUP_BOTTOM for ks in framed])
        laid.append((p, low + room, room, ncol))
        back |= b
    # in rows: beside the one before, a column left empty between, while the row stays as wide
    # as the widest chain; else the next row, chain-gap under the lowest block or frame
    widest = max((ncol for *_, ncol in laid), default=0)
    used, row_h = 0, 0
    for p, tall, room, ncol in laid:
        if used and used + 1 + ncol > widest:
            y += row_h + CHAIN_GAP
            used, row_h = 0, 0
        left = used + 1 if used else 0
        for k, (x, yy) in p.items():
            pos[k] = (x0 + x + left * COL_W, y + room + yy)
        used, row_h = left + ncol, max(row_h, tall)
    alone = [k for k in keys if k not in pos]
    lines = []
    if used:
        y += row_h  # the last row's bottom
    if alone:
        # «not linked»: its title block-gap under the lowest block or frame, its first row
        # block-gap under its line
        lowest = max([pos[k][1] + height(nodes[k]) for k in pos] +
                     [max(pos[k][1] + height(nodes[k]) for k in ks) + GROUP_BOTTOM for _, ks, _ in groups if set(ks) <= set(pos)],
                     default=y)
        y = lowest + GAP
        lines.append(y)
        y += 20 + GAP
        cols = {int(round((pos[k][0] - x0 - LEFT) / COL_W)) for k in pos}
        per = max(cols) + 1 if cols else max(1, int((width - LEFT) // COL_W))
        row_h = 0
        for i, k in enumerate(sorted(alone, key=lambda k: nodes[k]['id'])):
            if i and i % per == 0:
                y += -(-int(row_h + GAP) // SLOT) * SLOT
                row_h = 0
            pos[k] = (x0 + LEFT + (i % per) * COL_W, y)
            row_h = max(row_h, height(nodes[k]))
        y += row_h
    return pos, back, lines, y


def scene(x0, y0, out, nodes, links, groups, asleep=(), unlinked=(), back=(), sel=None,
          hover=None, width=1440):
    """sel: ('node', k) | ('port', k, p) | ('link', l) | ('carry', k, p, pointer, snap) |
    ('move', l, pointer, snap); hover: ('error', k) | ('name', k) | ('arrow', s, d). Returns the bottom."""
    running = {k for k in nodes if k not in set(asleep)}
    group_pairs = [(kind, keys, [(s_, d) for s_, ds in arr for d in ds]) for kind, keys, arr in groups]
    pos, found_back, lines, y = lay_out(nodes, links, group_pairs, running, x0, y0, width)
    back = list(back) + [l for l in links if (l[0], l[2]) in found_back and l not in back]
    for ly in lines:  # NOT LINKED, its line as wide as the graph
        right = max(x + W for x, _ in pos.values())
        out.append(f'<text x="{x0}" y="{ly + 12}" font-family="{MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">NOT LINKED</text>')
        out.append(f'<line x1="{x0}" y1="{ly + 20}" x2="{right}" y2="{ly + 20}" stroke="{LINE}"/>')

    # what stays as it is, what is lit, what turns yellow; everything else dimmed
    kind = sel[0] if sel else None
    keep, lit, yellow, normal, chosen = set(nodes), {}, set(), set(links), None
    can = None
    if kind == 'node':
        k = sel[1]; chosen = k
        mine = {l for l in links if k in (l[0], l[2])}
        keep = {k} | {l[0] for l in mine} | {l[2] for l in mine}
        yellow, normal = mine, set()
        lit = {}
    elif kind == 'port':
        k, p = sel[1], sel[2]
        mine = {l for l in links if (l[0], l[1]) == (k, p) or (l[2], l[3]) == (k, p)}
        keep = {k} | {l[0] for l in mine} | {l[2] for l in mine}
        normal, lit = mine, {k: {p}}
    elif kind == 'link':
        l = sel[1]
        keep, yellow, normal = {l[0], l[2]}, {l}, set()
        lit = {l[0]: {l[1]}, l[2]: {l[3]}}
    elif kind == 'find':  # the nodes found stay as they are; the rest dimmed
        keep, normal = set(sel[1]), {l for l in links if l[0] in sel[1] and l[2] in sel[1]}
    elif kind in ('carry', 'move'):
        if kind == 'carry':
            k, p = sel[1], sel[2]
            side = 'out' if p in nodes[k]['outs'] else 'in'
            src = (k, p, side)
        else:
            l = sel[1]
            src = (l[0], l[1], 'out')  # the input end is carried: the new link comes from the output
        can = {(n, q) for n in nodes for q in nodes[n]['ins'] + nodes[n]['outs'] if takes(nodes, links, src, n, q)}
        keep = {n for n, _ in can} | {src[0]}
        normal = {l for l in links if (l[0], l[1]) == src[:2] or (l[2], l[3]) == src[:2]}
        lit = {src[0]: {src[1]}}
        if kind == 'move':
            l = sel[1]
            keep |= {l[2]}; lit.setdefault(l[2], set()).add(l[3])
            normal = normal - {l}
    dimmed = (lambda k: sel is not None and k not in keep)
    # a dimmed link: grey, faded, dotted, as Patchcord draws it (UI-ENGINE-SELECT)
    dim_attr = f' opacity="{DIM_ALPHA}" stroke-dasharray="{DIM_DASH}"'

    # groups' frames
    for gk, keys, arrows in groups:
        xs = [pos[k][0] for k in keys]; ys = [pos[k][1] for k in keys]
        gd = sel is not None and not (set(keys) & keep)
        frame_box(min(xs) - GROUP_MARGIN, min(ys) - GROUP_TOP, max(xs) + W + GROUP_MARGIN,
                  max(pos[k][1] + height(nodes[k]) for k in keys) + GROUP_BOTTOM,
                  group_title(gk), out, dim=gd)
        for s, ds in arrows:
            sx, sy = pos[s][0] + W, pos[s][1] + 24
            for d in ds:
                ex, ey = pos[d][0], pos[d][1] + 24
                g = f' opacity="{DIM_ALPHA}"' if gd else ''
                out.append(f'<path d="M{sx + 4},{sy} C{sx + 30},{sy} {ex - 30},{ey} {ex - 6},{ey}" stroke="{DIM}" stroke-dasharray="5 4" fill="none" marker-end="url(#arr)"{g}/>')

    # links under the blocks; a loop's way back swings round just under the lower of its blocks
    sags = {}
    for l in back:
        a, ap, b, bp, m = l
        x1, y1 = pos[a][0] + W, port_y(nodes[a], pos[a][1], 'out', ap)
        x2, y2 = pos[b][0], port_y(nodes[b], pos[b][1], 'in', bp)
        lowest = max(pos[k][1] + height(nodes[k]) for k in (a, b))
        sags[l] = loop_sag(x1, y1, x2, y2, lowest)
    on_top = []
    for l in links:
        a, ap, b, bp, m = l
        x1, y1 = pos[a][0] + W, port_y(nodes[a], pos[a][1], 'out', ap)
        x2, y2 = pos[b][0], port_y(nodes[b], pos[b][1], 'in', bp)
        d = link_path(x1, y1, x2, y2, sags.get(l, 0))
        if kind == 'move' and l == sel[1]:
            on_top.append(f'<path d="{d}" stroke="{SELECTED}" stroke-width="{LINK_SEL_W}" stroke-dasharray="6 4" fill="none"/>')
            continue
        if l in yellow:
            path = f'<path d="{d}" stroke="{SELECTED}" stroke-width="{LINK_SEL_W}" fill="none"/>'
            (on_top if kind == 'link' else out).append(path)
            if kind == 'link':  # its ends' dots over it, their rings whole
                for cx, cy in ((x1, y1), (x2, y2)):
                    on_top.append(f'<circle cx="{cx}" cy="{cy}" r="4.6" fill="{SELECTED}" stroke="#111215" stroke-width="1.8"/>')
            continue
        extra, colour = '', pcol(ap, m)
        if sel is not None and l not in normal:
            extra, colour = dim_attr, DIM
        elif a in asleep or b in asleep:
            extra = f' opacity="{LINK_PAUSED}"'
        out.append(f'<path d="{d}" stroke="{colour}" stroke-width="{LINK_W}" fill="none"{extra}/>')

    # blocks
    for k, (x, yy) in pos.items():
        n = nodes[k]
        faded = set()
        if can is not None and k in keep:  # in a bright block, the ports that can't take the link
            faded = {p for p in n['ins'] + n['outs'] if (k, p) not in can and p not in lit.get(k, ())}
        block(n, x, yy, out, sel=lit.get(k, ()), chosen=(k == chosen), dim=dimmed(k), hover_err=(hover == ('error', k)), faded=faded)
    out.extend(on_top)

    # what is carried, over everything
    if kind in ('carry', 'move'):
        if kind == 'carry':
            k, p = sel[1], sel[2]; pointer, snap = sel[3], sel[4]
        else:
            k, p = sel[1][0], sel[1][1]; pointer, snap = sel[2], sel[3]
        sx, sy = pos[k][0] + W, port_y(nodes[k], pos[k][1], 'out', p)
        if snap:
            tk, tp = snap
            tx, ty = pos[tk][0], port_y(nodes[tk], pos[tk][1], 'in', tp)
            out.append(f'<path d="{link_path(sx, sy, tx, ty)}" stroke="{SELECTED}" stroke-width="{LINK_SEL_W}" fill="none"/>')
            out.append(f'<circle cx="{tx}" cy="{ty}" r="9" fill="none" stroke="{SELECTED}" stroke-width="2"/>')
            px, py = tx - 6, ty + 8
        else:
            px, py = pointer
            # held to no port: out of the port's side, pulled half the way there and no more
            # than carry-pull, then on to the pointer (BEHAVIOR-ENGINE-LINK-01)
            pull = min(((px - sx) ** 2 + (py - sy) ** 2) ** 0.5 / 2, 80)
            hx, hy = sx + pull, sy
            carried = f'M{sx},{sy} C{hx},{hy} {(hx + px) / 2},{(hy + py) / 2} {px},{py}'
            out.append(f'<path d="{carried}" stroke="{SELECTED}" stroke-width="{LINK_SEL_W}" fill="none"/>')
        cursor(px, py, out)

    # the pointer over a group's arrow: it tells it is inferred, and from what (UI-ENGINE-SHOWN-08)
    if hover and hover[0] == 'arrow':
        s_, d = hover[1], hover[2]
        mx = (pos[s_][0] + W + pos[d][0]) / 2
        my = (pos[s_][1] + pos[d][1]) / 2 + 24
        cursor(mx - 2, my - 2, out)
        lines = ['inferred from their classes:',
                 f'{nodes[s_]["id"]} · {nodes[s_]["cls"]} takes the sound in,',
                 f'{nodes[d]["id"]} · {nodes[d]["cls"]} sends it on']
        tip(out, mx - 2, my - 2, lines)

    # a hovered name: the whole of it
    if hover and hover[0] == 'name':
        k = hover[1]; x, yy = pos[k]
        cursor(x + 60, yy + 12, out)
        tip(out, x + 60, yy + 12, nodes[k]['name'])
    return y


def cursor(x, y, out):
    """The pointer: an arrow, its tip at (x, y)."""
    out.append(f'<path d="M{x},{y} l0,17 l4.2,-4 l3.3,7.4 l2.9,-1.3 l-3.2,-7.1 l5.8,0 z" fill="#f2f2f2" stroke="#0b0b0c" stroke-width="1.2" stroke-linejoin="round"/>')


TIP_OFFSET = (14, 18)  # tip-offset
TIP_GROUND = '#0f1013'  # tip-ground


def tip(out, px, py, said, window=None, family=None, size=11):
    """A tooltip for the pointer at (px, py), as UI-ENGINE-TIP-01 places it: tip-offset right of
    and below it; where it would cross the window's (x0, y0, x1, y1) right edge, moved left as
    far as it must, from its left edge when wider; where it would cross its bottom, above the
    pointer. said: a line, or several."""
    lines = [said] if isinstance(said, str) else said
    family = family or SANS
    width = mono_w if family == MONO else text_w
    w = max(width(t, size) for t in lines) + 20
    h = 22 if len(lines) == 1 else 14 * len(lines) + 12
    x, y = px + TIP_OFFSET[0], py + TIP_OFFSET[1]
    if window:
        x = max(min(x, window[2] - w), window[0])
        if y + h > window[3]:
            y = max(py - h, window[1])
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="{TIP_GROUND}" stroke="{LINE}"/>')
    for i, t in enumerate(lines):
        out.append(f'<text x="{x + 10}" y="{y + 15 + (3 if len(lines) > 1 else 0) + i * 14}" font-family="{family}" font-size="{size}" fill="{TEXT}">{esc(t)}</text>')
    return x, y, w, h


def grey(hx):
    r, g, b = (int(hx[i:i + 2], 16) for i in (1, 3, 5))
    v = round(.2126 * r + .7152 * g + .0722 * b)
    return f'#{v:02x}{v:02x}{v:02x}'

if __name__ == '__main__':
    main()
