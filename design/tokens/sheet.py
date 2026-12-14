"""The palette on its three layers: a rackmount filled with its origin's colour, frames in it a
darker tone of the same colour, ports on the frames in their own colours; and the same ports on
Engine's blocks. Writes palette.svg and palette.png.
Needs rsvg-convert and Inter and JetBrains Mono; run from this folder: python3 -I sheet.py"""
import json, os, subprocess, sys
sys.path.insert(0, '.')
from colour import hex2rgb, contrast
P = json.load(open('palette.json'))
O, F, PT, SEL = P['origins'], P['frames'], P['ports'], P['selected']
BG, TEXT, DIM, INK = '#1d1f23', '#e3e5e8', '#8b9098', '#16181b'
SANS, MONO = 'Inter, sans-serif', 'JetBrains Mono, monospace'
out = []
esc = lambda s: s.replace('&', '&amp;').replace('<', '&lt;')

def chan(port):
    for t, g in GROUP.items():
        if port.endswith('_' + t): return g
    return None

GROUP = {'FL': 'front', 'FR': 'front', 'FC': 'center', 'LFE': 'LFE', 'RL': 'rear', 'RR': 'rear',
         'SL': 'side', 'SR': 'side', 'MONO': 'mono'}  # one colour a group: left and right alike


def pcol(port, media='audio'):
    if media == 'midi': return PT['MIDI']
    if media == 'video': return PT['video']
    return PT.get(chan(port) or '', PT['AUX / other'])

BODY, BODY_EDGE, PLATE = '#26282d', '#34373d', '#1b1d21'  # the rackmount's body: a stand-in, chosen with Rack

def frame(x, y, w, name, origin, ins=(), outs=(), media='audio'):
    """A node's frame in a rackmount: in its origin's colour; its ports' rings in theirs.
    Inputs on the left, outputs on the right (P-3)."""
    rows = max(len(ins), len(outs), 1)
    h = 24 + rows * 20 + 6
    c = O[origin]
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="5" fill="{PLATE}" stroke="{c}" stroke-width="1.6"/>')
    out.append(f'<path d="M{x},{y + 18} V{y + 5} Q{x},{y} {x + 5},{y} H{x + w - 5} Q{x + w},{y} {x + w},{y + 5} V{y + 18} Z" fill="{c}"/>')
    out.append(f'<text x="{x + 8}" y="{y + 13}" font-family="{SANS}" font-size="10" font-weight="700" fill="{INK}">{esc(name)}</text>')
    for side, ps in (('in', ins), ('out', outs)):
        for i, p in enumerate(ps):
            py = y + 33 + i * 20
            pc = pcol(p, media)
            cx = x + 14 if side == 'in' else x + w - 14
            out.append(f'<circle cx="{cx}" cy="{py}" r="6.2" fill="#0e0f11" stroke="{pc}" stroke-width="2.8"/>')
            tx, anc = (cx + 13, 'start') if side == 'in' else (cx - 13, 'end')
            out.append(f'<text x="{tx}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" fill="{TEXT}" text-anchor="{anc}">{esc(p)}</text>')
    return h

def rackmount(x, y, w, name, frames):
    """frames: (name, origin, ins, outs[, media], width share)"""
    hs = [24 + max(len(f[2]), len(f[3]), 1) * 20 + 6 for f in frames]
    h = 34 + max(hs) + 12
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{BODY}" stroke="{BODY_EDGE}"/>')
    out.append(f'<text x="{x + 12}" y="{y + 21}" font-family="{SANS}" font-size="12.5" font-weight="700" fill="{TEXT}">{esc(name)}</text>')
    fx = x + 10; gap = 8
    shares = [f[5] if len(f) > 5 else 1 for f in frames]; unit = (w - 20 - gap * (len(frames) - 1)) / sum(shares)
    for f, sh in zip(frames, shares):
        fname, origin, ins, outs = f[:4]; media = f[4] if len(f) > 4 else 'audio'
        frame(fx, y + 34, unit * sh, fname, origin, ins, outs, media); fx += unit * sh + gap
    return h

W, H = 1500, 1250
out.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">')
out.append(f'<rect width="{W}" height="{H}" fill="{BG}"/>')
out.append(f'<text x="30" y="38" font-family="{MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">PALETTE · ORIGINS, FRAMES, PORTS, THE SELECTED</text>')
out.append(f'<text x="30" y="58" font-family="{SANS}" font-size="12" fill="{DIM}">A frame is a node: in its origin\'s colour, in Rack and in Engine alike; a port\'s ring or dot is in its port\'s colour. The rackmount\'s body is chosen later, with Rack.</text>')
# swatches
y = 90
out.append(f'<text x="30" y="{y}" font-family="{MONO}" font-size="10" fill="{DIM}">ORIGINS · A NODE\'S FRAME, IN RACK AND IN ENGINE · DARK TEXT ON THEM</text>')
for i, (k, c) in enumerate(O.items()):
    x = 30 + i * 140
    out.append(f'<rect x="{x}" y="{y + 10}" width="128" height="56" rx="5" fill="{c}"/>')
    out.append(f'<text x="{x + 8}" y="{y + 28}" font-family="{SANS}" font-size="11" font-weight="700" fill="{INK}">{k}</text>')
    out.append(f'<text x="{x + 8}" y="{y + 43}" font-family="{MONO}" font-size="8.5" fill="{INK}">{c} · {contrast(hex2rgb(c), hex2rgb(INK)):.1f}:1</text>')
x = 30 + 7 * 140
out.append(f'<rect x="{x}" y="{y + 10}" width="128" height="56" rx="5" fill="{SEL}"/>')
out.append(f'<text x="{x + 8}" y="{y + 28}" font-family="{SANS}" font-size="11" font-weight="700" fill="#2a1d05">selected</text>')
out.append(f'<text x="{x + 8}" y="{y + 43}" font-family="{MONO}" font-size="8.5" fill="#2a1d05">{SEL}</text>')
y = 190
out.append(f'<text x="30" y="{y}" font-family="{MONO}" font-size="10" fill="{DIM}">PORTS · ON A DARK FRAME</text>')
for i, (k, c) in enumerate(PT.items()):
    x = 30 + i * 118
    out.append(f'<rect x="{x}" y="{y + 10}" width="110" height="44" rx="5" fill="#26282d"/>')
    out.append(f'<circle cx="{x + 18}" cy="{y + 32}" r="8" fill="#111215" stroke="{c}" stroke-width="3.2"/>')
    out.append(f'<text x="{x + 34}" y="{y + 30}" font-family="{MONO}" font-size="10" fill="{TEXT}">{esc(k)}</text>')
    out.append(f'<text x="{x + 34}" y="{y + 44}" font-family="{MONO}" font-size="8" fill="{c}">{c}</text>')
# rackmounts
y = 290
out.append(f'<text x="30" y="{y}" font-family="{MONO}" font-size="10" fill="{DIM}">IN RACK · NOT SPECIFIED YET: A STAND-IN UNTIL RACK IS; ITS BODY, PLATES AND FRAMES\' COLOURS ARE NO TOKENS</text>')
y += 14
rows = [
    [(30, 560, 'WH-1000XM4 · one device, and its internal half', [
        ('Bluetooth internal capture', 'internal', ['input_MONO'], []),
        ('WH-1000XM4', 'hardware', [], ['capture_MONO']),
        ('WH-1000XM4', 'hardware', ['playback_FL', 'playback_FR'], [])]),
     (610, 860, 'Easy Effects · one program: its sink, its effects', [
        ('Easy Effects Sink', 'virtual', ['playback_FL', 'playback_FR'], ['monitor_FL', 'monitor_FR'], 'audio', 1.3),
        ('Equalizer', 'program', ['input_FL', 'input_FR'], ['output_FL', 'output_FR'], 'audio', 1.2),
        ('Output Level Meter', 'program', ['input_FL', 'input_FR'], ['output_FL', 'output_FR'], 'audio', 1.2)])],
    [(30, 700, 'Radeon HDMI · Digital Surround 7.1', [
        ('Digital Surround 7.1 (HDMI)', 'hardware', ['playback_FL', 'playback_FR', 'playback_FC', 'playback_LFE', 'playback_RL', 'playback_RR', 'playback_SL', 'playback_SR'], ['monitor_FL', 'monitor_FR', 'monitor_FC', 'monitor_LFE', 'monitor_RL', 'monitor_RR', 'monitor_SL', 'monitor_SR'])]),
     (750, 340, 'Midi-Bridge', [('Midi-Bridge', 'hardware', [], ['Keystep 37 MIDI', 'Midi Through Port-0'], 'midi')]),
     (1110, 360, 'Integrated Camera', [('Integrated Camera (V4L2)', 'hardware', [], ['capture_1'], 'video')])],
    [(30, 330, 'Firefox', [('Firefox', 'program', [], ['output_FL', 'output_FR'])]),
     (380, 330, 'Kitchen', [('Kitchen', 'network', ['playback_FL', 'playback_FR'], [])]),
     (730, 330, 'Patchcord signal meter', [('Patchcord signal meter', 'patchcord', ['input_FL', 'input_FR'], [])]),
     (1080, 390, 'ALSA Capture [fmit]', [('ALSA Capture [fmit]', 'unknown', ['input_MONO'], [])])],
]
for row in rows:
    hmax = 0
    for x, w, n, fr in row:
        hmax = max(hmax, rackmount(x, y, w, n, fr))
    y += hmax + 18
y += 12
# Engine blocks with 5.1 and 7.1 ports
out.append(f'<text x="30" y="{y}" font-family="{MONO}" font-size="10" fill="{DIM}">IN ENGINE · THE SAME PORT COLOURS, ON THE DARK BLOCK</text>')
y += 14
def eblock(x, y, name, origin, ins=(), outs=(), media='audio', nid=0, cls=''):
    """A block as Engine draws it, at the tokens' sizes (spec/tokens.md): block-width, its head,
    a port-row a port, frame-radius under the last; pills to click, dots ringed."""
    W, HEAD, ROW, FOOT = 230, 46, 17, 6
    rows = max(len(ins), len(outs)); h = HEAD + rows * ROW + FOOT
    out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="6" fill="#2b2e34" stroke="{O[origin]}" stroke-width="1.6"/>')
    out.append(f'<text x="{x + 12}" y="{y + 17}" font-family="{SANS}" font-size="12.5" font-weight="600" fill="{TEXT}">{esc(name)}</text>')
    out.append(f'<text x="{x + 12}" y="{y + 31}" font-family="{MONO}" font-size="9" fill="{DIM}">{nid} · {esc(cls)}</text>')
    both = bool(ins) and bool(outs)
    for side, ps in (('in', ins), ('out', outs)):
        for i, p in enumerate(ps):
            py = y + HEAD + i * ROW + ROW / 2 + 1; c = pcol(p, media)
            pw = min(len(p) * 9.5 * 0.6 + 22, (W - 16) / 2 if both else W - 48)
            r = 8
            if side == 'in':
                d = f'M{x + 0.8},{py - r} H{x + pw - r} A{r},{r} 0 0 1 {x + pw - r},{py + r} H{x + 0.8} Z'
            else:
                d = f'M{x + W - 0.8},{py - r} H{x + W - pw + r} A{r},{r} 0 0 0 {x + W - pw + r},{py + r} H{x + W - 0.8} Z'
            out.append(f'<path d="{d}" fill="#363a41"/>')
            cx = x if side == 'in' else x + W
            out.append(f'<circle cx="{cx}" cy="{py}" r="4.6" fill="{c}" stroke="#111215" stroke-width="1.8"/>')
            tx, anc = (x + 10, 'start') if side == 'in' else (x + W - 10, 'end')
            out.append(f'<text x="{tx}" y="{py + 3.5}" font-family="{MONO}" font-size="9.5" fill="{TEXT}" text-anchor="{anc}">{esc(p)}</text>')
    return h
heights = [eblock(30, y, 'Ryzen HD Audio · Surround 5.1', 'hardware', nid=58, cls='Audio/Sink', ins=['playback_FL', 'playback_FR', 'playback_FC', 'playback_LFE', 'playback_RL', 'playback_RR'], outs=['monitor_FL', 'monitor_FR', 'monitor_FC', 'monitor_LFE', 'monitor_RL', 'monitor_RR']),
eblock(300, y, 'Radeon HDMI · Surround 7.1', 'hardware', nid=61, cls='Audio/Sink', ins=['playback_FL', 'playback_FR', 'playback_FC', 'playback_LFE', 'playback_RL', 'playback_RR', 'playback_SL', 'playback_SR'], outs=['monitor_FL', 'monitor_FR', 'monitor_FC', 'monitor_LFE', 'monitor_RL', 'monitor_RR', 'monitor_SL', 'monitor_SR']),
eblock(570, y, 'UMC404HD · pro audio', 'hardware', nid=66, cls='Audio/Source', outs=['capture_AUX0', 'capture_AUX1', 'capture_AUX2', 'capture_AUX3']),
eblock(840, y, 'mpv', 'program', nid=104, cls='Stream/Output/Audio', outs=['output_FL', 'output_FR']),
eblock(1110, y, 'Discord', 'program', nid=150, cls='Stream/Input/Audio', ins=['input_MONO'])]
# as tall as what is drawn: the tallest block and a margin under it
bottom = y + max(heights) + 30
out[0] = out[0].replace(f'height="{H}" viewBox="0 0 {W} {H}"', f'height="{bottom}" viewBox="0 0 {W} {bottom}"')
out[1] = out[1].replace(f'height="{H}"', f'height="{bottom}"')
out.append('</svg>')
open('palette.svg', 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.3', '-o', 'palette.png', 'palette.svg'], check=True)
