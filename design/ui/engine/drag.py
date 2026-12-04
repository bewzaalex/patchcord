"""Engine: carrying a new link, and moving an end of the selected link. Built on layout.py's
pieces; needs what layout.py needs. Writes drag.svg and drag.png; run: python3 -I drag.py"""
import os, sys, subprocess
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import layout as L

N = {
    'ff': L.node('ff', 'Firefox', 'AudioStream', 71, 'Stream/Output/Audio', 'program', outs=['output_FL', 'output_FR']),
    'midi': L.node('midi', 'Midi-Bridge', '', 33, 'Midi/Bridge', 'hardware', outs=['Keystep 37: (capture) Keystep 37 MIDI'], media='midi'),
    'spk': L.node('spk', 'Scarlett 2i2 USB Analog Stereo', '', 47, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    'hdmi': L.node('hdmi', 'Radeon HDMI / DisplayPort 1 Output', '', 61, 'Audio/Sink', 'hardware', ins=['playback_FL', 'playback_FR'], outs=['monitor_FL', 'monitor_FR']),
    'bw': L.node('bw', 'Bitwig Studio', '', 130, '', 'program', ins=['in_1', 'in_2', 'midi_in'], outs=['out_1', 'out_2']),
    'met': L.node('met', 'Patchcord signal meter', 'Level meter — Firefox', 100, 'Stream/Input/Audio', 'patchcord', ins=['input_FL', 'input_FR']),
}
POS = {'ff': (0, 0), 'midi': (0, 300), 'bw': (330, 280), 'spk': (660, 0), 'hdmi': (660, 130), 'met': (660, 260)}
LINKS = [('ff', 'output_FL', 'hdmi', 'playback_FL'), ('ff', 'output_FR', 'hdmi', 'playback_FR'),
         ('ff', 'output_FL', 'met', 'input_FL'), ('ff', 'output_FR', 'met', 'input_FR')]
MEDIA = {('midi', 'Keystep 37: (capture) Keystep 37 MIDI'): 'midi', ('bw', 'midi_in'): 'midi'}

def takes(src, k, p):
    """Can port p of node k take a link carried from src (node, port, side)? Patchcord's own: never."""
    sk, sp, side = src
    n = N[k]
    if n['origin'] == 'patchcord': return False
    want = 'in' if side == 'out' else 'out'
    if p not in (n['ins'] if want == 'in' else n['outs']): return False
    if MEDIA.get((k, p), n['media']) != MEDIA.get((sk, sp), N[sk]['media']): return False
    linked = any((a, ap, b, bp) == (sk, sp, k, p) or (a, ap, b, bp) == (k, p, sk, sp) for a, ap, b, bp in LINKS)
    return not linked

def grey(hx):
    r, g, b = (int(hx[i:i + 2], 16) for i in (1, 3, 5))
    v = round(.2126 * r + .7152 * g + .0722 * b)
    return f'#{v:02x}{v:02x}{v:02x}'


def on_curve(x1, y1, x2, y2, t):
    (c1x, c1y), (c2x, c2y) = L.link_ctrl(x1, y1, x2, y2)
    k = ((1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3)
    xs, ys = (x1, c1x, c2x, x2), (y1, c1y, c2y, y2)
    return sum(a * b for a, b in zip(k, xs)), sum(a * b for a, b in zip(k, ys))


def handle(x, y, out):
    out.append(f'<circle cx="{x}" cy="{y}" r="6" fill="{L.SELECTED}" stroke="#111215" stroke-width="2"/>')


def select_scene(x0, y0, out, moving=None, pointer=None, snap=None):
    """3: a link selected, a handle at each end. 4: its input end carried to another port: the old
    link stays as it is until let go; the new end yellow, as a carried link."""
    pos = {k: (x0 + x, y0 + y) for k, (x, y) in POS.items()}
    sel = ('ff', 'output_FL', 'hdmi', 'playback_FL')
    src = ('ff', 'output_FL', 'out')
    if moving:
        ok = {(k, p) for k, n in N.items() for p in n['ins'] + n['outs'] if takes(src, k, p)}
        bright = {k for k, _ in ok} | {'ff', 'hdmi'}
    else:
        bright = {'ff', 'hdmi'}
        ok = None
    for a, ap, b, bp in LINKS:
        (ax, ay), (bx, by) = pos[a], pos[b]
        x1, y1 = ax + L.W, L.port_y(N[a], ay, 'out', ap); x2, y2 = bx, L.port_y(N[b], by, 'in', bp)
        if (a, ap, b, bp) == sel and not moving:
            continue  # drawn on top, below
        mine = moving and ((a, ap) == ('ff', 'output_FL'))
        if moving and (a, ap, b, bp) == sel:
            continue  # the old line: drawn yellow and dashed, below
        keep = mine
        dim = '' if keep else f' opacity="{L.DIM_ALPHA}" stroke-dasharray="{L.DIM_DASH}" filter="url(#desat)"'
        out.append(f'<path d="{L.link_path(x1, y1, x2, y2)}" stroke="{L.pcol(ap)}" stroke-width="{L.LINK_W}" fill="none"{dim}/>')
    for k, (x, y) in pos.items():
        n = N[k]
        if k not in bright: out.append('<g filter="url(#desat)">')
        # both ends of the selected link stay lit while one of them is carried
        lit = {'ff': {'output_FL'}, 'hdmi': {'playback_FL'}}.get(k, set())
        L.block(n, x, y, out, dim=k not in bright, sel=lit)
        if k not in bright: out.append('</g>')
        if moving and k in bright:
            for p in n['ins'] + n['outs']:
                if (k, p) in ok or (k, p) in (('ff', 'output_FL'), ('hdmi', 'playback_FL')): continue
                side = 'in' if p in n['ins'] else 'out'
                py = L.port_y(n, y, side, p); cx = x if side == 'in' else x + L.W
                px = x if side == 'in' else x + L.W - 120
                out.append(f'<rect x="{px + (2 if side == "in" else 0)}" y="{py - 9}" width="118" height="18" fill="{L.BLOCK}" opacity="{1 - L.DIM_ALPHA}"/>')
                out.append(f'<circle cx="{cx}" cy="{py}" r="4.6" fill="{grey(L.pcol(p, MEDIA.get((k, p), n["media"])))}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<circle cx="{cx}" cy="{py}" r="5.6" fill="{L.BLOCK}" opacity="{1 - L.DIM_ALPHA}"/>')
    (ax, ay), (bx, by) = pos['ff'], pos['hdmi']
    x1, y1 = ax + L.W, L.port_y(N['ff'], ay, 'out', 'output_FL'); x2, y2 = bx, L.port_y(N['hdmi'], by, 'in', 'playback_FL')
    if not moving:
        out.append(f'<path d="{L.link_path(x1, y1, x2, y2)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" fill="none"/>')
    else:
        out.append(f'<path d="{L.link_path(x1, y1, x2, y2)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" stroke-dasharray="6 4" fill="none"/>')
        if snap:
            k, p = snap
            tx, ty = pos[k][0], L.port_y(N[k], pos[k][1], 'in', p)
            out.append(f'<path d="{L.link_path(x1, y1, tx, ty)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" fill="none"/>')
            out.append(f'<circle cx="{tx}" cy="{ty}" r="9" fill="none" stroke="{L.SELECTED}" stroke-width="2"/>')
        else:
            px, py = pointer
            out.append(f'<path d="{L.link_path(x1, y1, px, py)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" fill="none"/>')
    if pointer:
        px, py = pointer
        out.append(f'<path d="M{px},{py} l3,10 l3,-3 l3,6 l2,-1 l-3,-6 l4,0 z" fill="#e8e8e8" stroke="#111" stroke-width=".8"/>')


def scene(x0, y0, out, pointer, snap=None):
    src = ('ff', 'output_FL', 'out')
    pos = {k: (x0 + x, y0 + y) for k, (x, y) in POS.items()}
    ok = {(k, p) for k, n in N.items() for p in n['ins'] + n['outs'] if takes(src, k, p)}
    nodes_ok = {k for k, _ in ok} | {'ff'}
    for a, ap, b, bp in LINKS:
        (ax, ay), (bx, by) = pos[a], pos[b]
        x1, y1 = ax + L.W, L.port_y(N[a], ay, 'out', ap); x2, y2 = bx, L.port_y(N[b], by, 'in', bp)
        mine = (a, ap) == (src[0], src[1]) or (b, bp) == (src[0], src[1])  # the carried port's own links: as they are
        dim = '' if mine else f' opacity="{L.DIM_ALPHA}" stroke-dasharray="{L.DIM_DASH}" filter="url(#desat)"'
        out.append(f'<path d="{L.link_path(x1, y1, x2, y2)}" stroke="{L.pcol(ap)}" stroke-width="{L.LINK_W}" fill="none"{dim}/>')
    for k, (x, y) in pos.items():
        n = N[k]
        # a block stays bright if any port of it can take the link (or it is where the link comes from);
        # in it, the ports that can't take it are dimmed one by one
        dim_ports = {p for p in n['ins'] + n['outs'] if (k, p) not in ok and (k, p) != (src[0], src[1])}
        if k not in nodes_ok: out.append('<g filter="url(#desat)">')
        L.block(n, x, y, out, dim=k not in nodes_ok, sel={'output_FL'} if k == 'ff' else ())
        if k not in nodes_ok: out.append('</g>')
        if k in nodes_ok:  # in a bright block, the ports that can't take it dimmed and grey one by one
            for p in dim_ports:
                side = 'in' if p in n['ins'] else 'out'
                py = L.port_y(n, y, side, p)
                px = x if side == 'in' else x + L.W - 120
                out.append(f'<rect x="{px + (2 if side == "in" else 0)}" y="{py - 9}" width="118" height="18" fill="{L.BLOCK}" opacity="{1 - L.DIM_ALPHA}"/>')
                cx = x if side == 'in' else x + L.W
                out.append(f'<circle cx="{cx}" cy="{py}" r="4.6" fill="{grey(L.pcol(p, MEDIA.get((k, p), n["media"])))}" stroke="#111215" stroke-width="1.8"/>')
                out.append(f'<circle cx="{cx}" cy="{py}" r="5.6" fill="{L.BLOCK}" opacity="{1 - L.DIM_ALPHA}"/>')
    sx, sy = pos['ff'][0] + L.W, L.port_y(N['ff'], pos['ff'][1], 'out', 'output_FL')
    if snap:
        k, p = snap
        tx, ty = pos[k][0], L.port_y(N[k], pos[k][1], 'in', p)
        out.append(f'<path d="{L.link_path(sx, sy, tx, ty)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" fill="none"/>')
        out.append(f'<circle cx="{tx}" cy="{ty}" r="9" fill="none" stroke="{L.SELECTED}" stroke-width="2"/>')
    else:
        px, py = pointer
        out.append(f'<path d="{L.link_path(sx, sy, px, py)}" stroke="{L.SELECTED}" stroke-width="{L.LINK_SEL_W}" fill="none"/>')
    px, py = pointer
    out.append(f'<path d="M{px},{py} l3,10 l3,-3 l3,6 l2,-1 l-3,-6 l4,0 z" fill="#e8e8e8" stroke="#111" stroke-width=".8"/>')

out = []
Wd, H = 1080, 2125
out.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{Wd}" height="{H}" viewBox="0 0 {Wd} {H}">')
out.append('<defs><filter id="desat"><feColorMatrix type="saturate" values="0"/></filter></defs>')
out.append(f'<rect width="{Wd}" height="{H}" fill="{L.BG}"/>')
for i, (title, pointer, snap) in enumerate((
        ('1 · CARRYING · FROM FIREFOX OUTPUT_FL: PORTS THAT CAN TAKE IT AND ITS OWN LINKS STAY, THE REST DIMMED', (520, 200), None),
        ('2 · NEAR A PORT THAT CAN TAKE IT: THE LINK HOLDS TO IT, A RING ROUND ITS DOT', (650, 76), ('spk', 'playback_FL')))):
    y0 = 20 + i * 520
    out.append(f'<rect x="20" y="{y0}" width="1040" height="500" rx="8" fill="{L.PANEL}" stroke="{L.LINE}"/>')
    out.append(f'<text x="36" y="{y0 + 22}" font-family="{L.MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">{title}</text>')
    scene(50, y0 + 60, out, (pointer[0] + 50, pointer[1] + y0 + 60), snap)
 
for i, (title, kw) in enumerate((
        ('3 · A LINK SELECTED: THE PORTS AT ITS ENDS LIT; PRESS ON ONE AND MOVE TO CARRY THAT END', dict()),
        ('4 · ITS HDMI END CARRIED: THE OLD LINE YELLOW AND DASHED, THE NEW ONE YELLOW AND SOLID; LET GO, THE NEW IS MADE, THEN THE OLD TAKEN AWAY', dict(moving=True, pointer=(650, 76), snap=('spk', 'playback_FL'))))):
    y0 = 20 + (i + 2) * 520
    out.append(f'<rect x="20" y="{y0}" width="1040" height="500" rx="8" fill="{L.PANEL}" stroke="{L.LINE}"/>')
    out.append(f'<text x="36" y="{y0 + 22}" font-family="{L.MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">{title}</text>')
    if 'pointer' in kw: kw['pointer'] = (kw['pointer'][0] + 50, kw['pointer'][1] + y0 + 60)
    select_scene(50, y0 + 60, out, **kw)
out.append(f'<text x="36" y="{H - 14}" font-family="{L.SANS}" font-size="11" fill="{L.DIM}">Dimmed and grey: the HDMI output\'s ports (already linked to output_FL), Patchcord\'s meter (Patchcord\'s own, never by hand), the MIDI ports (another media type), every output.</text>')
out.append('</svg>')
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'drag.svg'), 'w').write('\n'.join(out))
HERE = os.path.dirname(os.path.abspath(__file__))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'drag.png'), os.path.join(HERE, 'drag.svg')], check=True)
