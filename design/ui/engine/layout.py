"""Engine's layout, a mockup: a node's block, its ports, links, groups, drivers, areas, selection.
Needs rsvg-convert, Pillow and the Atkinson Hyperlegible fonts (Next and Mono); colours from design/tokens/palette.json.

The graph is made up from cases seen in real graphs (spec/model/graph.md); no private data.
Writes layout.svg and layout.png next to this file; run: python3 -I layout.py
It also checks that no link passes nearer than CLEARANCE to a port's dot it doesn't end at.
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


def text_w(t, size, family='Atkinson Hyperlegible Next'):
    """The width of a line of text, measured with the font itself."""
    from PIL import ImageFont
    path = subprocess.run(['fc-match', '-f', '%{file}', f'{family}:style=Regular'], capture_output=True, text=True).stdout
    return ImageFont.truetype(path, size * 4).getlength(t) / 4


def mono_w(t, size):
    return text_w(t, size, 'Atkinson Hyperlegible Mono')


def pcol(port, media='audio'):
    if media == 'midi': return PT['MIDI']
    if media == 'video': return PT['video']
    for t, g in GROUP.items():
        if port.endswith('_' + t): return PT[g]
    return PT['AUX / other']

BG, PANEL, BLOCK, LINE, TEXT, DIM = '#1d1f23', '#23262b', '#2b2e34', '#3a3e46', '#e3e5e8', '#8b9098'
ORIGIN = PAL['origins']
SELECTED = '#f5bf5b'
SEL_INK = '#2a1d05'
ERROR = '#ff3b3b'  # a link or a node in error; checked against the palette: nearest is «unknown», ΔE2000 15
MEDIA = {'audio': '#8fb3e8', 'midi': '#f0a35e', 'video': '#e06c9f'}
LINK_W, LINK_SEL_W = 1.8, 2.6
DIM_ALPHA = .25
DIM_DASH = '2 3'  # what isn't tied to the selection: faded, grey and dotted
PILL = '#363a41'
PILL_GAP = 16  # between the pills of a row's input and output
PILL_FAR = 48  # room a one-sided node's pill always leaves to the frame across  # a port's click area: one neutral colour for every port  # what isn't the selected node nor tied to it  # one width for every link, one for the selected
SANS, MONO = 'Atkinson Hyperlegible Next, sans-serif', 'Atkinson Hyperlegible Mono, monospace'

W, HEAD, ROW, PAD = 230, 46, 17, 8  # PAD: under the last pill, just its frame's corner radius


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
         'Stream/Input/Audio/Internal', 'internal', ins=['input_MONO']),
    node('midi', 'Midi-Bridge', '', 33, 'Midi/Bridge', 'hardware',
         outs=['Keystep 37: (capture) Keystep 37 MIDI'], media='midi'),
    node('cam', 'Integrated Camera (V4L2)', '', 60, 'Video/Source', 'hardware',
         outs=['capture_1'], media='video'),
    node('eq', 'Speakers EQ', '', 102, 'Audio/Sink', 'virtual',
         ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('eqout', 'Speakers EQ', 'Speakers EQ output', 103, 'Stream/Output/Audio', 'virtual',
         outs=['output_FL', 'output_FR']),
    node('obs', 'OBS Studio', 'OBS Audio Capture', 120, 'Stream/Input/Audio', 'program',
         ins=['input_FL', 'input_FR']),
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

# columns: where sound comes in on the left, where it goes out on the right (P-3)
COLS = [['mic', 'midi', 'ff', 'btint'], ['bw', 'eq', 'eqout', 'bt'], ['spk', 'obs']]
GAP_X = 340


def esc(s):
    return s.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def clip(s, n):
    return s if len(s) <= n else s[:n - 1] + '…'


def place(variant, x0, y0):
    """Positions of the blocks. In B a group's nodes touch: the second right under the first."""
    pos, gx = {}, GAP_X
    for c, keys in enumerate(COLS):
        y = y0
        for k in keys:
            n = BY[k]
            in_group = next((g for g in GROUPS if k in g[1]), None)
            if variant == 'A' and in_group and in_group[1][0] == k:
                y += 22  # room for the frame's title
            pos[k] = (x0 + c * gx, y)
            joined = in_group and variant == 'B' and in_group[1][0] == k
            y += height(n) + (0 if joined else 26)
            if variant == 'A' and in_group and in_group[1][-1] == k:
                y += 14
    # the Bluetooth microphone and its internal half share a row; sound goes from the internal
    # stream into the microphone, so the internal half is on the left (P-3)
    row = max(pos['bt'][1], pos['btint'][1])
    pos['bt'] = (pos['bt'][0], row)
    pos['btint'] = (pos['bt'][0] - W if variant == 'B' else pos['btint'][0], row)
    # video last, in its own row: the camera on the left, what records it next to it
    vrow = row + height(BY['bt']) + 44
    pos['cam'] = (x0, vrow)
    pos['ffv'] = (x0 + gx, vrow)
    return pos


def port_y(n, y, side, port):
    i = (n['ins'] if side == 'in' else n['outs']).index(port)
    return y + HEAD + i * ROW + ROW / 2 + 2


def block(n, x, y, out, joined_top=False, joined_bottom=False, sel=(), chosen=False, dim=False):
    err = n.get('error')
    """chosen: the selected node: its frame and its ports' dots in the selection's colour, thicker.
    dim: not the selected node nor linked to it."""
    h = height(n)
    o = SELECTED if chosen else (ERROR if err else ORIGIN[n['origin']])
    if dim:  # under a dimmed block, an opaque ground: links under it and its dots stay hidden, as when bright
        # the ground: the block's fill faded onto the panel, as a faded block looked, but solid, so
        # nothing under it shows through
        out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="{mix(PANEL, BLOCK, DIM_ALPHA)}" filter="url(#desat)"/>')
        for side, ports in (('in', n['ins']), ('out', n['outs'])):
            for p in ports:
                out.append(f'<circle cx="{x if side == "in" else x + W}" cy="{port_y(n, y, side, p)}" r="5.5" fill="{PANEL}"/>')
        out.append(f'<g opacity="{DIM_ALPHA}" filter="url(#desat)">')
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
            # square against the inside of the frame's line, never over it; round at its inner end
            # a selected port's pill runs over the frame's line; an unselected one stops inside it
            r, t, b = 8, py - 8, py + 8
            e = -sw / 2 if on else sw / 2
            if side == 'in':
                d = f'M{x + e},{t} H{x + pw - r} A{r},{r} 0 0 1 {x + pw - r},{b} H{x + e} Z'
            else:
                d = f'M{x + W - e},{t} H{x + W - pw + r} A{r},{r} 0 0 0 {x + W - pw + r},{b} H{x + W - e} Z'
            out.append(f'<path d="{d}" fill="{SELECTED if on else PILL}"/>')
            if side == 'in':
                out.append(f'<circle cx="{x}" cy="{py}" r="4.6" fill="{c}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<text x="{x + 10}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" font-weight="{600 if on else 400}" fill="{SEL_INK if on else TEXT}">{esc(name)}</text>')
            else:
                out.append(f'<circle cx="{x + W}" cy="{py}" r="4.6" fill="{c}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<text x="{x + W - 10}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" font-weight="{600 if on else 400}" fill="{SEL_INK if on else TEXT}" text-anchor="end">{esc(name)}</text>')
    if err:  # over everything in the block: a cross in its middle, PipeWire's reason under it
        mx, my = x + W / 2, y + h / 2 - 6
        # one line, never past the frame: clipped with an ellipsis; the whole reason in a tooltip
        room = W - 24
        shown = err
        while text_w(shown, 10) + 16 > room and len(shown) > 4:
            shown = shown[:-2] + '…' if not shown.endswith('…') else shown[:-2] + '…'
        tw = text_w(shown, 10) + 16
        out.append(f'<circle cx="{mx}" cy="{my}" r="11" fill="{ERROR}" stroke="{BG}" stroke-width="2"/>')
        out.append(f'<path d="M{mx - 4.5},{my - 4.5} L{mx + 4.5},{my + 4.5} M{mx + 4.5},{my - 4.5} L{mx - 4.5},{my + 4.5}" stroke="{BG}" stroke-width="2.4" stroke-linecap="round"/>')
        out.append(f'<rect x="{mx - tw / 2}" y="{my + 15}" width="{tw}" height="17" rx="4" fill="#0f1013" stroke="{ERROR}"/>')
        out.append(f'<text x="{mx}" y="{my + 27}" font-family="{SANS}" font-size="10" fill="{ERROR}" text-anchor="middle">{esc(shown)}</text>')
        if n.get('hover'):  # the pointer over the reason: all of it, in a tooltip
            fw = text_w(err, 11) + 20
            out.append(f'<path d="M{mx + 20},{my + 22} l3,10 l3,-3 l3,6 l2,-1 l-3,-6 l4,0 z" fill="#e8e8e8" stroke="#111" stroke-width=".8"/>')
            out.append(f'<rect x="{mx + 6}" y="{my + 40}" width="{fw}" height="22" rx="4" fill="#0f1013" stroke="{LINE}"/>')
            out.append(f'<text x="{mx + 16}" y="{my + 55}" font-family="{SANS}" font-size="11" fill="{TEXT}">{esc(err)}</text>')
    if dim: out.append('</g>')


def draw(variant, x0, y0, out, sel=None, port=None):
    """sel: a selected node's key. It and all its links are in the selection's colour; the nodes
    linked to it stay as they are; everything else is dimmed."""
    pos = place(variant, x0, y0)
    near = {sel} | {b for a, _, b, _, _ in LINKS if a == sel} | {a for a, _, b, _, _ in LINKS if b == sel} if sel else set(pos)
    # port: a selected port (node key, port name): only it in the selection's colour; its links,
    # its node and the nodes it is linked to stay as they are; everything else dimmed
    plinks = [l for l in LINKS if port and ((l[0], l[1]) == port or (l[2], l[3]) == port)]
    if port:
        near = {port[0]} | {l[0] for l in plinks} | {l[2] for l in plinks}
    psel = {port[0]: {port[1]}} if port else {}
    # groups under the blocks
    for kind, keys in GROUPS:
        if not near & set(keys): out.append(f'<g opacity="{DIM_ALPHA}" filter="url(#desat)">')
        xs = [pos[k][0] for k in keys]; ys = [pos[k][1] for k in keys]
        x1 = min(xs) - 12; y1 = min(ys) - (24 if variant == 'A' else 6)
        x2 = max(xs) + W + 12; y2 = max(pos[k][1] + height(BY[k]) for k in keys) + 10
        if variant == 'A':
            out.append(f'<rect x="{x1}" y="{y1}" width="{x2 - x1}" height="{y2 - y1}" rx="8" fill="none" stroke="{DIM}" stroke-dasharray="5 4"/>')
            out.append(f'<text x="{x1 + 10}" y="{y1 + 14}" font-family="{MONO}" font-size="9" fill="{DIM}">GROUP · {kind.upper()} · SOUND PASSES INSIDE</text>')
        else:
            out.append(f'<rect x="{x1 + 6}" y="{y1}" width="{x2 - x1 - 12}" height="{y2 - y1 - 4}" rx="7" fill="#262a30" stroke="none"/>')
        if not near & set(keys): out.append('</g>')
    # sound passing inside a group: a dashed arrow from the half that takes it to the half that sends it on
    for kind, keys in GROUPS:
        if not near & set(keys): out.append(f'<g opacity="{DIM_ALPHA}" filter="url(#desat)">')
        a, b = BY[keys[0]], BY[keys[1]]
        (ax, ay), (bx, by) = pos[keys[0]], pos[keys[1]]
        if kind == 'filter-chain':  # sink on top, its output stream below
            sx, sy = ax + W / 2, ay + height(a); ex, ey = bx + W / 2, by
            if variant == 'A':
                out.append(f'<path d="M{sx},{sy + 2} L{ex},{ey - 4}" stroke="{DIM}" stroke-dasharray="3 3" fill="none" marker-end="url(#arr)"/>')
            else:
                out.append(f'<text x="{sx + 10}" y="{sy + 1}" font-family="{MONO}" font-size="8" fill="{DIM}">▼ inside</text>')
        else:  # the Bluetooth microphone: its internal stream (b) feeds it (a)
            sx, sy = bx + W, by + 24; ex, ey = ax, ay + 24
            if variant == 'A':
                out.append(f'<path d="M{sx + 4},{sy} L{ex - 6},{ey}" stroke="{DIM}" stroke-dasharray="3 3" fill="none" marker-end="url(#arr)"/>')
            else:
                out.append(f'<text x="{bx + W - 8}" y="{by + height(b) - 4}" font-family="{MONO}" font-size="8" fill="{DIM}" text-anchor="end">inside ▶</text>')
        if not near & set(keys): out.append('</g>')
    # links under the blocks
    for a, ap, b, bp, m in LINKS:
        (ax, ay), (bx, by) = pos[a], pos[b]
        sx, sy = ax + W, port_y(BY[a], ay, 'out', ap)
        ex, ey = bx, port_y(BY[b], by, 'in', bp)
        dx = max(40, (ex - sx) / 2)
        mine, tied = (a == sel or b == sel, False) if sel else (False, (a, ap, b, bp, m) in plinks)
        c, w = (SELECTED, LINK_SEL_W) if mine else (pcol(ap, m), LINK_W)
        op = '' if (mine or tied or not (sel or port)) else f' opacity="{DIM_ALPHA}" stroke-dasharray="{DIM_DASH}" filter="url(#desat)"'
        out.append(f'<path d="M{sx},{sy} C{sx + dx},{sy} {ex - dx},{ey} {ex},{ey}" stroke="{c}" stroke-width="{w}" fill="none"{op}/>')
    for k, (x, y) in pos.items():
        block(BY[k], x, y, out, chosen=(k == sel), dim=(k not in near), sel=psel.get(k, ()))


def combined(x0, y0, out):
    """A group of six from a real graph: a combined sink plays into five outputs at once.
    Firefox's FL is selected: its port, the link and the port it reaches are yellow."""
    sink = node('cs', 'My Combined Sink', 'Combine stream', 34, 'Audio/Sink', 'virtual',
                ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])
    ids = [74, 50, 62, 83, 122]
    outs = [node(f's{i}', 'My Combined Sink output', '', nid, 'Stream/Output/Audio', 'virtual',
                 outs=['output_FL', 'output_FR']) for i, nid in enumerate(ids)]
    targets = [node('h3', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 3 Output', '', 58, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR']),
               node('h2', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 2 Output', '', 51, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR']),
               node('h1', 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI / DisplayPort 1 Output', '', 80, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR']),
               node('sp', 'Ice Lake-LP Smart Sound Technology Audio Controller Speaker + Headphones', '', 59, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR']),
               node('ee', 'Easy Effects Sink', '', 104, 'Audio/Sink', 'virtual', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR'])]
    ff = node('ffc', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])
    gx = 290
    pos = {'ffc': (x0, y0 + 30), 'cs': (x0 + gx, y0 + 30)}
    y = y0 + 30
    for n in outs:
        pos[n['key']] = (x0 + gx + W + 30, y); y += height(n) + 10
    y = y0 + 30
    for n in targets:
        pos[n['key']] = (x0 + gx + 2 * W + 90, y); y += height(n) + 10
    allnodes = {n['key']: n for n in [ff, sink] + outs + targets}
    gxs = [pos[k][0] for k in ['cs'] + [n['key'] for n in outs]]; gys = [pos[k][1] for k in ['cs'] + [n['key'] for n in outs]]
    fx1, fy1 = min(gxs) - 12, min(gys) - 24
    fx2 = max(gxs) + W + 12; fy2 = max(pos[n['key']][1] + height(n) for n in outs) + 10
    out.append(f'<rect x="{fx1}" y="{fy1}" width="{fx2 - fx1}" height="{fy2 - fy1}" rx="8" fill="none" stroke="{DIM}" stroke-dasharray="5 4"/>')
    out.append(f'<text x="{fx1 + 10}" y="{fy1 + 14}" font-family="{MONO}" font-size="9" fill="{DIM}">GROUP · COMBINE-SINK · SOUND PASSES INSIDE · 6 NODES</text>')
    sx, sy = pos["cs"][0] + W / 2, pos["cs"][1] + height(sink)
    for n in outs:
        ex, ey = pos[n['key']][0], pos[n['key']][1] + 22
        out.append(f'<path d="M{sx},{sy + 4} C{sx},{ey} {ex - 40},{ey} {ex - 6},{ey}" stroke="{DIM}" stroke-dasharray="3 3" fill="none" marker-end="url(#arr)"/>')
    links = [('ffc', 'output_FL', 'cs', 'playback_FL'), ('ffc', 'output_FR', 'cs', 'playback_FR')]
    for n, t in zip(outs, targets):
        links += [(n['key'], 'output_FL', t['key'], 'playback_FL'), (n['key'], 'output_FR', t['key'], 'playback_FR')]
    for a, ap, b, bp in links:
        A, B = allnodes[a], allnodes[b]
        (ax, ay), (bx, by) = pos[a], pos[b]
        x1, y1 = ax + W, port_y(A, ay, 'out', ap); x2, y2 = bx, port_y(B, by, 'in', bp)
        dx = max(30, (x2 - x1) / 2)
        out.append(f'<path d="M{x1},{y1} C{x1 + dx},{y1} {x2 - dx},{y2} {x2},{y2}" stroke="{pcol(ap)}" stroke-width="{LINK_W}" fill="none"/>')
    for k, (x, y) in pos.items():
        block(allnodes[k], x, y, out, sel={'output_FL'} if k == 'ffc' else ())
    # the pointer over a clipped name: the whole name in a tooltip
    tx, ty = pos['h3']
    full = targets[0]['name']
    tw = text_w(full, 11) + 20
    out.append(f'<path d="M{tx + 60},{ty + 12} l3,10 l3,-3 l3,6 l2,-1 l-3,-6 l4,0 z" fill="#e8e8e8" stroke="#111" stroke-width=".8"/>')
    out.append(f'<rect x="{tx + W - tw + 10}" y="{ty - 30}" width="{tw}" height="22" rx="4" fill="#0f1013" stroke="{LINE}"/>')
    out.append(f'<text x="{tx + W - tw + 20}" y="{ty - 15}" font-family="{SANS}" font-size="11" fill="{TEXT}">{esc(full)}</text>')
    return fy2


CASES = [
    ('EVERY ORIGIN (MODEL-GRAPH-ORIGIN-01)', [
        ('1 patchcord', node('c1', 'Patchcord signal meter', 'Level meter — Firefox', 100, 'Stream/Input/Audio', 'patchcord', ins=['input_FL', 'input_FR'])),
        ('2 internal · /Internal class', node('c2', 'Bluetooth internal capture stream for WH-1000XM4', '', 91, 'Stream/Input/Audio/Internal', 'internal', ins=['input_MONO'])),
        ('3 hardware · device.id', node('c3', 'Scarlett 2i2 USB Analog Stereo', '', 47, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'])),
        ('4 network · AirPlay', node('c4', 'Headphones', 'RAOP to Headphones', 101, 'Audio/Sink', 'network', ins=['playback_FL', 'playback_FR'])),
        ('5 virtual · made by the system', node('c5', 'Dummy Output', '', 42, 'Audio/Sink', 'virtual', ins=['playback_FL', 'playback_FR'])),
        ('6 program', node('c6', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
        ('7 unknown · its client unseen', node('c7', 'ALSA Capture [fmit]', 'ALSA Capture', 270, 'Stream/Input/Audio', 'unknown', ins=['input_MONO'])),
    ]),
    ('EVERY WAY TO A NAME (MODEL-GRAPH-NAME-01)', [
        ('hardware · node.description', node('n1', 'Scarlett 2i2 USB Analog Stereo', '', 48, 'Audio/Source', 'hardware', outs=['capture_FL', 'capture_FR'])),
        ('hardware · node.nick (none seen yet)', node('n2', 'ALC287 Analog', '', 52, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'])),
        ('hardware · node.name', node('n3', 'Midi-Bridge', '', 33, 'Midi/Bridge', 'hardware', outs=['Midi Through: Port-0 (capture)'], media='midi')),
        ('program · its application.name', node('n4', 'PulseAudio Volume Control', 'Peak detect', 80, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'])),
        ('program · its client\'s application.name', node('n5', 'kwin_wayland', 'kwin-screencast-HDMI-A-1', 105, 'Stream/Output/Video', 'program', outs=['output_1'], media='video')),
        ('program · its client\'s binary', node('n6', 'plasmashell', 'PlasmaPA-VolumeMeter', 207, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'])),
        ('program · node.name (none seen yet)', node('n7', 'rec-bus-out', '', 140, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR'])),
        ('virtual · node.name', node('n8', '.xdg-desktop-portal-wlr-wrapped', 'xdpw-stream-fNPOBE', 66, 'Video/Source', 'virtual', outs=['output_1'], media='video')),
        ('no name at all · its id only', node('n9', '', '', 73, 'Stream/Output/Audio', 'unknown', outs=['output_FL', 'output_FR'])),
    ]),
    ('WHAT IS BELOW THE NAME (MODEL-GRAPH-NAME-02)', [
        ('node.description, unlike the name', node('s1', 'OBS Studio', 'OBS Audio Capture', 120, 'Stream/Input/Audio', 'program', ins=['input_FL', 'input_FR'])),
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
    """A link's state and whether it is passive. init, negotiating and allocating pass in a moment:
    drawn as paused."""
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
        ax, bx = x0, x0 + 330
        pair = ((ax, 'Scarlett 2i2', 'hardware'), (bx, 'OBS Studio', 'program')) if passive else ((ax, 'Firefox', 'program'), (bx, 'Scarlett 2i2', 'hardware'))
        for nx, title, origin in pair:
            out.append(f'<rect x="{nx}" y="{y}" width="150" height="38" rx="5" fill="{BLOCK}" stroke="{ORIGIN[origin]}" stroke-width="1.4"/>')
            out.append(f'<text x="{nx + 10}" y="{y + 14}" font-family="{SANS}" font-size="10.5" font-weight="600" fill="{TEXT}">{title}</text>')
        sel = note == 'sel'
        c = ERROR if error else (SELECTED if sel else pcol(op))
        x1, y1, x2, y2 = ax + 150, y + 25, bx, y + 25
        # every port's click area, as on a block; a selected link lights the ports at both its
        # ends, their pills over the frames' lines
        r, t, b = 7, y1 - 7, y1 + 7
        w1, w2 = mono_w(op, 8.5) + 20, mono_w(ip, 8.5) + 20
        e, fill = (.8, SELECTED) if sel else (-.8, PILL)
        out.append(f'<path d="M{x1 + e},{t} H{x1 - w1 + r} A{r},{r} 0 0 0 {x1 - w1 + r},{b} H{x1 + e} Z" fill="{fill}"/>')
        out.append(f'<path d="M{x2 - e},{t} H{x2 + w2 - r} A{r},{r} 0 0 1 {x2 + w2 - r},{b} H{x2 - e} Z" fill="{fill}"/>')
        ink, wt = (SEL_INK, 600) if sel else (TEXT, 400)
        out.append(f'<text x="{ax + 140}" y="{y + 28}" font-family="{MONO}" font-size="8.5" font-weight="{wt}" fill="{ink}" text-anchor="end">{op}</text>')
        out.append(f'<text x="{bx + 10}" y="{y + 28}" font-family="{MONO}" font-size="8.5" font-weight="{wt}" fill="{ink}">{ip}</text>')
        dash = ' stroke-dasharray="6 4"' if passive else ''
        out.append(f'<path d="{link_path(x1, y1, x2, y2)}" stroke="{c}" stroke-width="{LINK_SEL_W if sel else LINK_W}" fill="none" opacity="{alpha}"{dash}/>')
        for cx in (x1, x2):
            out.append(f'<circle cx="{cx}" cy="{y1}" r="3.8" fill="{c}" stroke="{BG}" stroke-width="1.2"/>')
        if error:
            mx = (x1 + x2) / 2
            out.append(f'<circle cx="{mx}" cy="{y1}" r="7" fill="{ERROR}"/>')
            out.append(f'<path d="M{mx - 3},{y1 - 3} L{mx + 3},{y1 + 3} M{mx + 3},{y1 - 3} L{mx - 3},{y1 + 3}" stroke="{BG}" stroke-width="1.8"/>')
            out.append(f'<text x="{mx}" y="{y1 + 20}" font-family="{MONO}" font-size="8.5" fill="{ERROR}" text-anchor="middle">{note}</text>')
        out.append(f'<text x="{bx + 175}" y="{y + 22}" font-family="{MONO}" font-size="9.5" fill="{DIM}">{esc(label)}</text>')
        y += 64 if error else 54
    return y


EXTRA = {n['key']: n for n in [
    node('spot', 'Spotify', '', 140, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
    node('hdmi', 'Radeon HDMI / DisplayPort 1 Output', '', 61, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    node('bia', 'Built-in Audio Analog Stereo', '', 52, 'Audio/Source', 'hardware', outs=['capture_FL', 'capture_FR']),
    node('disc', 'Discord', 'record', 150, 'Stream/Input/Audio', 'program', ins=['input_MONO']),
    node('mpvs', 'mpv', 'Big Buck Bunny.mkv - mpv', 133, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
    dict(node('usb', 'USB Audio Device Analog Stereo', '', 66, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
         error='error changing node state: Device or resource busy', hover=True),
]}
ALL = {**BY, **EXTRA}
ALL['bw'] = node('bw', 'Bitwig Studio', '', 130, '', 'program',
                 ins=['in_1', 'in_2', 'in_3', 'in_4', 'midi_in'], outs=['out_1', 'out_2', 'out_3', 'out_4'])
LOOP = [('bw', 'out_3', 'eq', 'playback_FL', 'audio'), ('bw', 'out_4', 'eq', 'playback_FR', 'audio')]
BACK = [('eqout', 'output_FL', 'bw', 'in_3', 'audio'), ('eqout', 'output_FR', 'bw', 'in_4', 'audio')]


def frame_box(x1, y1, x2, y2, title, out, dashed=False, dim=False):
    if dim: out.append(f'<g opacity="{DIM_ALPHA}" filter="url(#desat)">')
    dash = ' stroke-dasharray="5 4"' if dashed else ''
    col = DIM if dashed else '#5a5f68'
    out.append(f'<rect x="{x1}" y="{y1}" width="{x2 - x1}" height="{y2 - y1}" rx="8" fill="none" stroke="{col}"{dash}/>')
    out.append(f'<text x="{x1 + 10}" y="{y1 + 15}" font-family="{MONO}" font-size="9" fill="{DIM if dashed else TEXT}">{esc(title)}</text>')
    if dim: out.append('</g>')


CLEARANCE = 10  # a link keeps this far from every port's dot it doesn't end at


def clearance_check(pos, links, sag=0):
    """A link may pass under a block, never near a port's dot it doesn't end at: it would look
    linked there. Samples each link's curve and prints every dot it comes nearer than CLEARANCE."""
    dots = []
    for k, (x, y) in pos.items():
        n = ALL[k]
        dots += [(k, p, x, port_y(n, y, 'in', p)) for p in n['ins']]
        dots += [(k, p, x + W, port_y(n, y, 'out', p)) for p in n['outs']]
    bad = 0
    for a, ap, b, bp, m in links:
        (ax, ay), (bx, by) = pos[a], pos[b]
        x1, y1 = ax + W, port_y(ALL[a], ay, 'out', ap); x2, y2 = bx, port_y(ALL[b], by, 'in', bp)
        c1, c2 = link_ctrl(x1, y1, x2, y2, sag)
        pts = [(x1, y1), c1, c2, (x2, y2)]
        for i in range(101):
            t = i / 100
            px = sum(c * pt[0] for c, pt in zip(((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3), pts))
            py = sum(c * pt[1] for c, pt in zip(((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3), pts))
            for k, p, dxp, dyp in dots:
                if (k, p) in ((a, ap), (b, bp)): continue
                if (px - dxp) ** 2 + (py - dyp) ** 2 < CLEARANCE ** 2:
                    print(f'too near: {a}:{ap} -> {b}:{bp} passes {k}:{p}'); bad += 1; break
            else: continue
            break
    print('clearance: links too near a port they do not end at:', bad)
    return bad


def areas(x0, y0, out, sel_link=None):
    """With a link selected: it on top, yellow; only the two nodes it joins stay, the rest dims.
    One graph, three areas top to bottom: active (each driver's nodes in a frame of their own),
    asleep, not linked. Columns follow the sound left to right in each frame."""
    cx = [x0 + 30 + i * 310 for i in range(4)]
    pos = {}
    links = list(LINKS) + [('spot', 'output_FL', 'hdmi', 'playback_FL', 'audio'), ('spot', 'output_FR', 'hdmi', 'playback_FR', 'audio'),
                           ('mpvs', 'output_FL', 'usb', 'playback_FL', 'audio'), ('mpvs', 'output_FR', 'usb', 'playback_FR', 'audio')]
    links += LOOP
    asleep = {'spot', 'hdmi', 'mpvs', 'usb'}
    y = y0
    def area(title):
        nonlocal y
        out.append(f'<text x="{x0}" y="{y + 12}" font-family="{MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">{title}</text>')
        out.append(f'<line x1="{x0}" y1="{y + 20}" x2="{x0 + 1280}" y2="{y + 20}" stroke="{LINE}"/>')
        y += 36
    def stack(keys, col, top, gap=26):
        yy = top
        for k in keys:
            pos[k] = (cx[col], yy); yy += height(ALL[k]) + gap
        return yy
    area('ACTIVE · EACH DRIVER\'S NODES IN A FRAME OF THEIR OWN')
    # driver 1: the Scarlett: mic, MIDI and Firefox in; Bitwig and the EQ; the Scarlett's output
    top = y + 34
    b1 = stack(['mic', 'midi', 'ff'], 0, top)
    # by the sound: Bitwig sends into the EQ, so the EQ is a column further right; the EQ's output
    # goes back into Bitwig (the loop) and on to the Scarlett's output
    b2 = stack(['bw'], 1, top)
    b3 = stack(['eq', 'eqout'], 2, b2 + 24, gap=26)  # lower: higher, links pass too near Bitwig's and the EQ's dots
    b4 = stack(['spk'], 3, top)
    loop_y = max(b1, b2, b3, b4) + 4  # the loop's way back runs here, under the blocks, not through them
    bot = loop_y + 30
    frame_box(x0 + 10, y, x0 + 1270, bot, 'DRIVER · 47 · Scarlett 2i2 USB Analog Stereo · 48 kHz · quantum 1024 · 21.3 ms', out)
    y = bot + 18
    # driver 2: the headset in its headset profile: its internal half, its microphone, OBS
    top = y + 34 + 22
    pos['btint'] = (cx[0], top); pos['bt'] = (cx[1], top); pos['obs'] = (cx[2], top)
    bot = top + max(height(ALL[k]) for k in ('btint', 'bt', 'obs')) + 18
    frame_box(x0 + 10, y, x0 + 1270, bot, 'DRIVER · 90 · WH-1000XM4 · 16 kHz · quantum 512 · 32 ms', out, dim=bool(sel_link))
    y = bot + 18
    # driver 3: the camera
    top = y + 34
    pos['cam'] = (cx[0], top); pos['ffv'] = (cx[1], top)
    bot = top + height(ALL['cam']) + 18
    frame_box(x0 + 10, y, x0 + 1270, bot, 'DRIVER · 60 · Integrated Camera (V4L2) · 30 fps', out, dim=bool(sel_link))
    y = bot + 30
    area('ASLEEP · LINKED, NO DRIVER RUNS THEM NOW (IN ERROR TOO)')
    top = y + 4
    pos['spot'] = (cx[0], top); pos['hdmi'] = (cx[1], top)
    top += max(height(ALL['spot']), height(ALL['hdmi'])) + 26
    pos['mpvs'] = (cx[0], top); pos['usb'] = (cx[1], top)
    y = top + max(height(ALL['mpvs']), height(ALL['usb'])) + 30
    area('NOT LINKED')
    top = y + 4
    pos['bia'] = (cx[0], top); pos['disc'] = (cx[1], top)
    y = top + max(height(ALL['bia']), height(ALL['disc'])) + 10
    # groups, inside their driver's frame
    for kind, keys in GROUPS:
        xs = [pos[k][0] for k in keys]; ys = [pos[k][1] for k in keys]
        x1, y1 = min(xs) - 12, min(ys) - 24
        x2, y2 = max(xs) + W + 12, max(pos[k][1] + height(ALL[k]) for k in keys) + 10
        frame_box(x1, y1, x2, y2, f'GROUP · {kind.upper()} · SOUND PASSES INSIDE', out, dashed=True,
                  dim=bool(sel_link) and not ({sel_link[0], sel_link[2]} & set(keys)))
    (ax, ay), (bx, by) = pos['eq'], pos['eqout']
    out.append(f'<path d="M{ax + W / 2},{ay + height(ALL["eq"]) + 2} L{bx + W / 2},{by - 4}" stroke="{DIM}" stroke-dasharray="3 3" fill="none" marker-end="url(#arr)"/>')
    (ix, iy), (mx, my) = pos['btint'], pos['bt']
    out.append(f'<path d="M{ix + W + 4},{iy + 24} L{mx - 6},{my + 24}" stroke="{DIM}" stroke-dasharray="3 3" fill="none" marker-end="url(#arr)"/>')
    # links under the blocks; asleep ones paused
    for a, ap, b, bp, m in links:
        (sx, sy0), (ex, ey0) = pos[a], pos[b]
        x1, y1 = sx + W, port_y(ALL[a], sy0, 'out', ap); x2, y2 = ex, port_y(ALL[b], ey0, 'in', bp)
        op = ' opacity=".38"' if a in asleep else ''
        if sel_link: op = f' opacity="{DIM_ALPHA}" stroke-dasharray="{DIM_DASH}" filter="url(#desat)"'
        out.append(f'<path d="{link_path(x1, y1, x2, y2)}" stroke="{pcol(ap, m)}" stroke-width="{LINK_W}" fill="none"{op}/>')
    # a loop: the EQ's output back into Bitwig. Sound can't go left as the graph reads, so the link
    # leaves its port to the right, runs down and back under the blocks, and comes up into the input
    # from the left, through the gap between columns: never under a block, never past a port's dot
    # how far the way back swings below: down to the space under the frame's lowest blocks, so it
    # reads as one wide loop, then checked clear of every dot
    lowest = max(y1 for y1 in [pos['eqout'][1] + height(ALL['eqout'])])
    on_top = None
    sag = (loop_y - lowest) + (lowest - pos['eqout'][1]) * 1.25
    assert clearance_check(pos, BACK, sag) == 0
    for a, ap, b, bp, m in BACK:
        (ax, ay), (bx, by) = pos[a], pos[b]
        x1, y1 = ax + W, port_y(ALL[a], ay, 'out', ap)
        x2, y2 = bx, port_y(ALL[b], by, 'in', bp)
        if (a, ap, b, bp, m) == sel_link:
            on_top = link_path(x1, y1, x2, y2, sag); continue
        dl = f' opacity="{DIM_ALPHA}" stroke-dasharray="{DIM_DASH}" filter="url(#desat)"' if sel_link else ''
        out.append(f'<path d="{link_path(x1, y1, x2, y2, sag)}" stroke="{pcol(ap, m)}" stroke-width="{LINK_W}" fill="none"{dl}/>')
    clearance_check(pos, links)  # the way back has its own path, drawn clear of every dot
 
    lx = pos['eqout'][0] + W / 2
    out.append(f'<text x="{lx}" y="{loop_y + 26}" font-family="{MONO}" font-size="8.5" fill="{DIM}" text-anchor="middle">a loop: back from the EQ into Bitwig</text>')
    lit = {}
    if sel_link:
        lit = {sel_link[0]: {sel_link[1]}, sel_link[2]: {sel_link[3]}}
    for k, (x, yy) in pos.items():
        block(ALL[k], x, yy, out, sel=lit.get(k, ()), dim=bool(sel_link) and k not in lit)
    if sel_link:  # the selected link comes to the front: over the blocks it passes under
        out.append(f'<path d="{on_top}" stroke="{SELECTED}" stroke-width="{LINK_SEL_W}" fill="none"/>')
        for k, p, side in ((sel_link[0], sel_link[1], 'out'), (sel_link[2], sel_link[3], 'in')):
            x, yy = pos[k]; cx_ = x + W if side == 'out' else x
            out.append(f'<circle cx="{cx_}" cy="{port_y(ALL[k], yy, side, p)}" r="4.6" fill="{SELECTED}" stroke="#111215" stroke-width="1.8"/>')
    return y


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


def main():
    out = []
    width, h = 1360, 5000
    out.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{h}" viewBox="0 0 {width} {h}">')
    out.append('<defs><filter id="desat"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" markerHeight="8" refX="6" refY="4" orient="auto">'
               f'<path d="M0,0 L8,4 L0,8 z" fill="{DIM}"/></marker></defs>')
    out.append(f'<rect width="{width}" height="{h}" fill="{BG}"/>')
    out.append(f'<text x="30" y="38" font-family="{MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · LAYOUT · MOCKUP</text>')
    out.append(f'<text x="30" y="58" font-family="{SANS}" font-size="12" fill="{DIM}">A node\'s block, and the graph left to right as sound goes; a group in a frame.</text>')
    anatomy(30, 90, out)
    gtop = 250
    body = []
    gbot = areas(40, gtop + 44, body)
    out.append(f'<rect x="20" y="{gtop}" width="1320" height="{gbot - gtop + 20}" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{gtop + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">THE GRAPH · ACTIVE BY DRIVER, ASLEEP, NOT LINKED · A GROUP IN A FRAME</text>')
    out.extend(body)
    py = gbot + 40
    out.append(f'<rect x="20" y="{py}" width="1135" height="630" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{py + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">A GROUP OF SIX · A COMBINED SINK, FROM A REAL GRAPH · FIREFOX FL SELECTED</text>')
    combined(36, py + 50, out)
    cy = py + 660
    out.append(f'<rect x="20" y="{cy}" width="1135" height="1010" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{cy + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">CASES · REAL ONES FROM THE GRAPH BASE, EXCEPT WHERE «NONE SEEN YET»</text>')
    cases(40, cy + 56, out)
    ly0 = cy + 1030
    out.append(f'<rect x="20" y="{ly0}" width="1135" height="380" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{ly0 + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">LINKS · THEIR STATE, AND WHETHER THEY ARE PASSIVE</text>')
    links_panel(40, ly0 + 44, out)
    sy0 = ly0 + 400
    out.append(f'<rect x="20" y="{sy0}" width="1000" height="690" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{sy0 + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">A NODE SELECTED · BITWIG STUDIO: ITS FRAME, PORTS AND ALL ITS LINKS YELLOW; WHAT ISN\'T TIED TO IT, DIMMED</text>')
    draw('A', 50, sy0 + 50, out, sel='bw')
    py0 = sy0 + 710
    out.append(f'<rect x="20" y="{py0}" width="1000" height="690" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{py0 + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">A PORT SELECTED · SCARLETT\'S CAPTURE_FL: ONLY IT YELLOW; ITS LINKS, ITS NODE AND THE NODES IT REACHES STAY; THE REST DIMMED</text>')
    draw('A', 50, py0 + 50, out, port=('mic', 'capture_FL'))
    ly1 = py0 + 710
    body = []
    lbot = areas(40, ly1 + 44, body, sel_link=BACK[0])
    out.append(f'<rect x="20" y="{ly1}" width="1320" height="{lbot - ly1 + 20}" rx="8" fill="{PANEL}" stroke="{LINE}"/>')
    out.append(f'<text x="36" y="{ly1 + 22}" font-family="{MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">A LINK SELECTED · THE LOOP\'S WAY BACK: YELLOW, OVER THE BLOCKS IT PASSES UNDER; ONLY THE TWO NODES IT JOINS STAY, THE REST DIMMED</text>')
    out.extend(body)
    end = lbot + 40
    out.append('</svg>')
    out[0] = out[0].replace(f'height="{h}"', f'height="{end}"').replace(f'0 0 {width} {h}', f'0 0 {width} {end}')
    out[2] = out[2].replace(f'height="{h}"', f'height="{end}"')
    svg = os.path.join(HERE, 'layout.svg')
    with open(svg, 'w') as f:
        f.write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'layout.png'), svg], check=True)


if __name__ == '__main__':
    main()
