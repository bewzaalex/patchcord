"""Engine's inspector, beside the graph, on the same graph and rules as layout.py; needs what
layout.py needs. Writes inspector.svg and inspector.png; run: python3 -I inspector.py. The node's data is shaped on a real Scarlett's
(13-ee-scarlett4i4 in the graph base), made stereo to match the graph; named as the
Scarlett 2i2 USB of 66-jdsp-scarlett2i2, as the graph names it; its serial number masked (P-6)."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L
import toolbar as TB

NODE = {
    'title': 'Scarlett 2i2 USB Analog Stereo', 'what': 'node 47 · Audio/Sink',
    'origin': 'origin: hardware · inferred from device.id',
    'Info': {'id': 47, 'type': 'PipeWire:Interface:Node', 'version': 3, 'permissions': ['r', 'w', 'x', 'm'],
             'max-input-ports': 65, 'max-output-ports': 0,
             'change-mask': ['input-ports', 'output-ports', 'state', 'props', 'params'],
             'n-input-ports': 2, 'n-output-ports': 2, 'state': 'running', 'error': None},
    'Props': {'alsa.card': 0, 'alsa.card_name': 'Scarlett 2i2 USB', 'alsa.class': 'generic', 'alsa.device': 0,
              'alsa.driver_name': 'snd_usb_audio', 'alsa.id': 'USB Audio',
              'alsa.long_card_name': 'Focusrite Scarlett 2i2 USB at usb-0000:09:00.3-6.4, high speed',
              'api.alsa.path': 'front:0', 'api.alsa.pcm.stream': 'playback', 'api.alsa.period-size': 128,
              'audio.channels': 2, 'audio.position': 'FL,FR', 'client.id': 43, 'device.api': 'alsa',
              'device.id': 238, 'device.profile.description': 'Analog Stereo', 'device.profile.name': 'analog-stereo',
              'factory.name': 'api.alsa.pcm.sink', 'media.class': 'Audio/Sink',
              'node.description': 'Scarlett 2i2 USB Analog Stereo', 'node.driver': True,
              'node.name': 'alsa_output.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo',
              'node.nick': 'Scarlett 2i2 USB', 'object.id': 47, 'object.path': 'alsa:pcm:0:front:0:playback',
              'object.serial': 4994, 'priority.driver': 1009, 'priority.session': 1009},
    'Params': {'EnumFormat': [{'mediaType': 'audio', 'mediaSubtype': 'raw', 'format': {'default': 'S32P', 'alt1': 'S32P', 'alt2': 'S32LE'},
                               'rate': {'default': 48000, 'min': 44100, 'max': 192000}, 'channels': 2, 'position': ['FL', 'FR']}],
               'Format': [{'mediaType': 'audio', 'mediaSubtype': 'raw', 'format': 'S32P', 'rate': 48000, 'channels': 2, 'position': ['FL', 'FR']}],
               'Props': [{'volume': 1.0, 'mute': False, 'channelVolumes': [1.0, 1.0], 'channelMap': ['FL', 'FR'], 'softMute': False,
                          'softVolumes': [1.0, 1.0], 'monitorMute': False, 'monitorVolumes': [1.0, 1.0]}],
               'Latency': [{'direction': 'Input', 'minQuantum': 1.0, 'maxQuantum': 1.0, 'minRate': 128, 'maxRate': 128, 'minNs': 0, 'maxNs': 0}],
               'ProcessLatency': [{'quantum': 0.0, 'rate': 0, 'ns': 0}]},
}
LINK = {
    'title': 'Firefox → Speakers EQ', 'what': 'link 85 · output_FL → playback_FL',
    'Info': {'id': 85, 'type': 'PipeWire:Interface:Link', 'version': 3, 'permissions': ['r', 'x'],
             'output-node-id': 71, 'output-port-id': 76, 'input-node-id': 102, 'input-port-id': 167,
             'change-mask': ['state', 'format', 'props'], 'state': 'active', 'error': None,
             'format': {'mediaType': 'audio', 'mediaSubtype': 'dsp', 'format': 'F32P'}},
    'Props': {'client.id': 34, 'factory.id': 20, 'link.input.node': 102, 'link.input.port': 167,
              'link.output.node': 71, 'link.output.port': 76, 'object.id': 85, 'object.serial': 7636},
    'Params': {},
}
OWN = dict(LINK, title='Firefox → Patchcord signal meter', what='link 92 · output_FL → input_FL', own=True,
           Info=dict(LINK['Info'], id=92, **{'input-node-id': 100, 'input-port-id': 181}),
           Props=dict(LINK['Props'], **{'object.id': 92, 'object.serial': 7702, 'link.input.node': 100, 'link.input.port': 181}))


def val(v):
    return 'null' if v is None else ('true' if v is True else 'false' if v is False else (v if isinstance(v, str) else json.dumps(v)))


def wrap(text, width, size):
    """Lines of mono text no wider than width, broken where it can, else anywhere."""
    lines, cur = [], ''
    for ch in text:
        if L.mono_w(cur + ch, size) > width:
            cut = max(cur.rfind(', '), cur.rfind(' '))
            if cut > len(cur) // 2:
                lines.append(cur[:cut + 1].rstrip()); cur = cur[cut + 1:].lstrip()
            else:
                lines.append(cur); cur = ''
        cur += ch
    return lines + [cur]


def inspector(out, x, y, w, h, obj, tab='Info', scroll=0):
    """The inspector: a header, then tabs INFO · PROPS · PARAMS, one shown; its content clipped
    to the panel and scrolled on its own, a scrollbar at its right when it is longer."""
    # one line, the one parting it from the graph (UI-ENGINE-LINE-01): none at the window's edges
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#202226"/>')
    out.append(f'<line x1="{x}" y1="{y}" x2="{x}" y2="{y + h}" stroke="{L.LINE}"/>')
    # the edge that drags: the panel's own thin line, three dots 5 inside it (edges.py)
    for i in (-1, 0, 1):
        out.append(f'<circle cx="{x + 5}" cy="{y + h / 2 + i * 6}" r="1.4" fill="{L.DIM}"/>')
    if obj is None:  # the caption only when the panel is empty: a title over what to do
        out.append(f'<text x="{x + w / 2}" y="{y + h / 2 - 18}" font-family="{L.MONO}" font-size="14" fill="{L.DIM}" letter-spacing="1.6" text-anchor="middle">INSPECTOR</text>')
        out.append(f'<text x="{x + w / 2}" y="{y + h / 2}" font-family="{L.SANS}" font-size="12" fill="{L.DIM}" text-anchor="middle">Select a node, a port or a link</text>')
        return
    yy = y + 18  # no caption: the name at the panel's top, 14 from it as from its side
    out.append(f'<text x="{x + 14}" y="{yy + 8}" font-family="{L.SANS}" font-size="14" font-weight="700" fill="{L.TEXT}">{L.esc(obj["title"])}</text>')
    out.append(f'<text x="{x + 14}" y="{yy + 26}" font-family="{L.MONO}" font-size="9.5" fill="{L.DIM}">{L.esc(obj["what"])}</text>')
    yy += 42
    if obj.get('origin'):  # a node's origin is inferred: what it was told by (UI-ENGINE-SHOWN-08)
        out.append(f'<text x="{x + 14}" y="{yy - 1}" font-family="{L.MONO}" font-size="9.5" fill="{L.DIM}">{L.esc(obj["origin"])}</text>')
        yy += 16
    if obj.get('own'):
        out.append(f'<rect x="{x + 14}" y="{yy}" width="{w - 28}" height="40" rx="5" fill="#2a2618" stroke="{L.SELECTED}" stroke-opacity=".6"/>')
        for i, line in enumerate(('Patchcord runs this link: it makes it and takes it', 'away itself, so it can\'t be changed by hand.')):
            out.append(f'<text x="{x + 26}" y="{yy + 17 + i * 14}" font-family="{L.SANS}" font-size="11" fill="{L.TEXT}">{L.esc(line)}</text>')
        yy += 52
    # classic tabs: the shown one joins the sheet under it, the others stand behind
    SHEET = '#2a2d33'
    tab_h, tx = 26, x + 14
    sheet_top = yy + tab_h
    out.append(f'<rect x="{x + 10}" y="{sheet_top}" width="{w - 20}" height="{y + h - sheet_top - 10}" fill="{SHEET}" stroke="{L.LINE}"/>')
    active = None
    for name in ('Info', 'Props', 'Params'):
        label = f'{name.upper()} {len(obj[name])}'
        tw = L.mono_w(label, 10) + 24
        on = name == tab
        r = 5
        d = f'M{tx},{sheet_top} V{yy + r} Q{tx},{yy} {tx + r},{yy} H{tx + tw - r} Q{tx + tw},{yy} {tx + tw},{yy + r} V{sheet_top}'
        if on:
            active = (d, tx, tw)
        else:
            out.append(f'<path d="{d} Z" fill="#1c1e22" stroke="{L.LINE}"/>')
            out.append(f'<text x="{tx + 12}" y="{yy + 17}" font-family="{L.MONO}" font-size="10" fill="{L.DIM}" letter-spacing="1">{label}</text>')
        tx += tw + 2
    d, atx, atw = active
    out.append(f'<path d="{d} Z" fill="{SHEET}"/>')
    out.append(f'<path d="{d}" fill="none" stroke="{L.LINE}"/>')  # its sides and top; no line where it meets the sheet
    out.append(f'<line x1="{atx + .5}" y1="{sheet_top}" x2="{atx + atw - .5}" y2="{sheet_top}" stroke="{SHEET}" stroke-width="2"/>')
    label = f'{tab.upper()} {len(obj[tab])}'
    out.append(f'<text x="{atx + 12}" y="{yy + 17}" font-family="{L.MONO}" font-size="10" fill="{L.TEXT}" letter-spacing="1">{label}</text>')
    top = sheet_top + 2
    # the content, clipped to the sheet, moved by scroll
    cid = f'insp{y}'
    out.append(f'<defs><clipPath id="{cid}"><rect x="{x + 11}" y="{top}" width="{w - 22}" height="{y + h - top - 11}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#{cid})"><g transform="translate(0,{-scroll})">')
    cy = top + 18
    data, size = obj[tab], 9.5
    if tab == 'Params':
        if not data:
            out.append(f'<text x="{x + 24}" y="{cy}" font-family="{L.MONO}" font-size="{size}" fill="{L.DIM}">none</text>'); cy += 18
        for name, items in data.items():
            out.append(f'<text x="{x + 24}" y="{cy}" font-family="{L.MONO}" font-size="{size}" fill="{L.TEXT}">▾ {name} · {len(items)}</text>')
            cy += 18
            for line in json.dumps(items, indent=2).split('\n'):
                ind = len(line) - len(line.lstrip(' '))
                for j, part in enumerate(wrap(line.lstrip(' '), w - 60 - ind * 6, size)):
                    out.append(f'<text x="{x + 36 + ind * 6 + (12 if j else 0)}" y="{cy}" font-family="{L.MONO}" font-size="{size}" fill="{L.TEXT}" xml:space="preserve">{L.esc(part)}</text>')
                    cy += 14
            cy += 8
    else:
        for k, v in data.items():
            cy = row(out, x + 24, cy, w - 50, k, v, size)
    out.append('</g></g>')
    full, seen = cy - top, y + h - top - 11
    if full > seen:  # a scrollbar: where what is seen sits in the whole
        bh = max(30, seen * seen / full); by = top + (seen - bh) * scroll / max(1, full - seen)
        out.append(f'<rect x="{x + w - 18}" y="{by}" width="4" height="{bh}" rx="2" fill="#4a4e56"/>')
    return cy


def row(out, x, y, w, k, v, size):
    """A key and its value as PipeWire gives them; a value too long for one line goes on."""
    kwid = L.mono_w(k, size) + 12
    lines = wrap(val(v), w - kwid, size)
    out.append(f'<text x="{x}" y="{y}" font-family="{L.MONO}" font-size="{size}" fill="{L.DIM}">{L.esc(k)}</text>')
    for i, line in enumerate(lines):
        out.append(f'<text x="{x + kwid}" y="{y + i * 14}" font-family="{L.MONO}" font-size="{size}" fill="{L.TEXT}">{L.esc(line)}</text>')
    return y + 14 * len(lines) + 3


# the graph with Patchcord's level meter listening to Firefox, its links Patchcord's own
METER = L.node('meter', 'Patchcord signal meter', 'Level meter — Firefox', 100, 'Stream/Input/Audio', 'patchcord',
               ins=['input_FL', 'input_FR'])
METERED = dict(L.GRAPH, nodes={**L.GRAPH['nodes'], 'meter': METER},
               links=L.GRAPH['links'] + [('ff', 'output_FL', 'meter', 'input_FL', 'audio'),
                                         ('ff', 'output_FR', 'meter', 'input_FR', 'audio')])


def viewport(out, x, y, w, h, sel, shift, graph=L.GRAPH):
    """A piece of the approved graph, as Engine shows it beside the inspector."""
    out.append(f'<defs><clipPath id="vp{y}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#vp{y})">')
    L.lit(out, x, y, w, h, f'vp{y}', (shift, 0))
    out.append(f'<g transform="translate({shift},0)">')
    L.scene(x, y + 10, out, sel=sel, **graph)
    L.GROUND = L.BG
    out.append('</g></g>')


if __name__ == '__main__':
    out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
           f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
    out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · THE INSPECTOR · MOCKUP</text>')
    y = 60
    H = 560
    for title, sel, obj, iw, tab, scroll in (
            ('1 · A NODE SELECTED, THE INSPECTOR ON (I): ALL PIPEWIRE HAS ON IT, AS IT HAS IT; ITS LEFT EDGE DRAGS', ('node', 'spk'), NODE, 460, 'Info', 0),
            ('2 · THE SAME NODE, PARAMS: LONGER THAN THE PANEL, IT SCROLLS ON ITS OWN, A SCROLLBAR AT ITS RIGHT', ('node', 'spk'), NODE, 460, 'Params', 120),
            ('3 · A LINK SELECTED, PROPS; THE INSPECTOR DRAGGED WIDER', ('link', ('ff', 'output_FL', 'eq', 'playback_FL', 'audio')), LINK, 600, 'Props', 0),
            ('4 · A LINK OF PATCHCORD\'S OWN: SHOWN, AND WHY IT CAN\'T BE CHANGED', ('link', ('ff', 'output_FL', 'meter', 'input_FL', 'audio')), OWN, 460, 'Info', 0),
            ('5 · NOTHING SELECTED', None, None, 460, 'Info', 0)):
        out.append(f'<rect x="20" y="{y}" width="1480" height="{H + 50}" rx="8" fill="{L.BG}" stroke="{L.LINE}"/>')
        out.append(f'<text x="36" y="{y + 22}" font-family="{L.MONO}" font-size="11" fill="#d99a3c" letter-spacing="1">{L.esc(title)}</text>')
        gx, gw = 36, 1448 - iw
        viewport(out, gx, y + 36 + TB.H, gw, H - TB.H, sel, -560 if obj is NODE else 0 if obj is OWN else -200,
                 METERED if obj is OWN else L.GRAPH)
        # the panel's shadow on the graph (UI-ENGINE-LINE-02)
        L.shadow(out, (gx, y + 36 + TB.H, 1448, H - TB.H), [(gx + gw, y + 36 + TB.H, iw, H - TB.H)], f'i{y}')
        inspector(out, gx + gw, y + 36 + TB.H, iw, H - TB.H, obj, tab, scroll)
        TB.strip(out, gx, y + 36, 1448, inspector=True)
        y += H + 70
    width = 1520
    out.append('</svg>')
    out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
    out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
    open(os.path.join(HERE, 'inspector.svg'), 'w').write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'inspector.png'), os.path.join(HERE, 'inspector.svg')], check=True)
