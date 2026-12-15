"""Under the hood, under Engine's graph: six classic tabs: all PipeWire has, as it has it, and what Patchcord said. On the
same graph and rules as layout.py; needs what layout.py needs. Writes uth.svg and uth.png; run:
python3 -I uth.py.
Values shaped on a real graph; its user and host names and MACs replaced (P-6)."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L
import toolbar as TB

SHEET, BACKTAB = '#2a2d33', '#1c1e22'
SIZE = 9.5

SYSTEM = [
    ('Core', {'id': 0, 'name': 'pipewire-0', 'version': '1.6.9', 'cookie': 306079354, 'user-name': 'user', 'host-name': 'host'}),
    ('Core props', {'application.name': 'pipewire', 'config.name': 'pipewire.conf', 'core.daemon': True,
                    'default.clock.rate': 48000, 'default.clock.quantum': 1024, 'default.clock.min-quantum': 32,
                    'default.clock.max-quantum': 2048, 'default.clock.quantum-limit': 8192, 'link.max-buffers': 16,
                    'log.level': 2, 'mem.allow-mlock': True}),
    ('Metadata settings', {'clock.rate': 48000, 'clock.allowed-rates': '[ 48000 ]', 'clock.quantum': 1024,
                           'clock.min-quantum': 32, 'clock.max-quantum': 2048, 'clock.force-quantum': 0, 'clock.force-rate': 0,
                           'log.level': 2}),
    ('Metadata default', {'default.audio.sink': {'name': 'alsa_output.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'},
                          'default.audio.source': {'name': 'alsa_input.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'},
                          'default.configured.audio.sink': {'name': 'alsa_output.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'}}),
    ('Session manager (client 33)', {'application.name': 'WirePlumber', 'application.version': '0.5.15', 'core.version': '1.6.9'}),
]
OBJECTS = [  # id, type, version, serial, the name PipeWire gives it
    (0, 'PipeWire:Interface:Core', 4, 0, 'pipewire-0'),
    (1, 'PipeWire:Interface:Module', 3, 1, 'libpipewire-module-rt'),
    (14, 'PipeWire:Interface:Factory', 3, 14, 'support.node.driver'),
    (29, 'PipeWire:Interface:Node', 3, 29, 'Dummy-Driver'),
    (30, 'PipeWire:Interface:Node', 3, 30, 'Freewheel-Driver'),
    (33, 'PipeWire:Interface:Client', 3, 33, 'WirePlumber'),
    (38, 'PipeWire:Interface:Metadata', 3, 38, 'default'),
    (39, 'PipeWire:Interface:Metadata', 3, 39, 'settings'),
    (47, 'PipeWire:Interface:Node', 3, 4994, 'alsa_output.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'),
    (48, 'PipeWire:Interface:Node', 3, 4995, 'alsa_input.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'),
    (54, 'PipeWire:Interface:Port', 3, 5003, 'playback_FL'),
    (71, 'PipeWire:Interface:Node', 3, 6011, 'Firefox'),
    (85, 'PipeWire:Interface:Link', 3, 7636, ''),
    (238, 'PipeWire:Interface:Device', 3, 238, 'alsa_card.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00'),
]
TOP = [  # S, ID, QUANT, RATE, WAIT, BUSY, W/Q, B/Q, ERR, FORMAT, NAME
    ('R', 47, 1024, 48000, '63.6us', '11.2us', 0.00, 0.00, 0, 'S32P 2 48000', 'alsa_output.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'),
    ('R', 48, 1024, 48000, '25.3us', '8.9us', 0.00, 0.00, 0, 'S32P 2 48000', ' + alsa_input.usb-Focusrite_Scarlett_2i2_USB_Y8XXXXXXXXXXXX-00.analog-stereo'),
    ('R', 71, 1024, 48000, '35.8us', '4.2us', 0.00, 0.00, 0, 'F32P 2 48000', ' + Firefox'),
    ('R', 130, 1024, 48000, '41.2us', '93.9us', 0.00, 0.01, 0, 'F32P 4 48000', ' + Bitwig Studio'),
    ('R', 102, 1024, 48000, '46.2us', '12.0us', 0.00, 0.00, 0, 'F32P 2 48000', ' + Speakers EQ'),
    ('R', 90, 512, 16000, '51.4us', '14.0us', 0.00, 0.00, 3, 'S16LE 1 16000', 'bluez_input.XX'),
    ('R', 120, 512, 16000, '56.9us', '4.0us', 0.00, 0.00, 0, 'F32P 2 48000', ' + OBS Studio'),
]
EVENTS = [
    ('12:03:41.120', 'added', 'Node', 140, 'Spotify'),
    ('12:03:41.122', 'added', 'Port', 141, 'output_FL'),
    ('12:03:41.122', 'added', 'Port', 142, 'output_FR'),
    ('12:03:41.180', 'added', 'Link', 143, '140:141 → 61:62'),
    ('12:03:44.501', 'changed', 'Node', 140, 'state → idle'),
    ('12:03:52.009', 'changed', 'Node', 66, 'state → error, error → "error changing node state: Device or resource busy"'),
    ('12:04:02.330', 'removed', 'Link', 93, ''),
]
MESSAGES = [  # time, error or notice, what Patchcord said, word for word
    ('12:01:07.412', 'notice', "In ~/.config/patchcord/config.toml, undo.steps = -5 can't be used: it must be a whole number from 1. Patchcord uses 100 until you change it."),
    ('12:03:58.230', 'error', "PipeWire didn't make the link from Firefox output_FL to Radeon HDMI / DisplayPort 1 Output playback_FL: link-factory: can't link ports 76 and 57: Operation not permitted."),
    ('12:05:12.901', 'error', "Patchcord lost its connection to PipeWire: connection error. What is shown is as it was then, and changes can't be made until it connects again; it tries every 3 s."),
    ('12:05:16.022', 'notice', 'Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made.'),
]
PROBLEMS = [
    ('Node', 66, 'error', 'error changing node state: Device or resource busy'),
    ('Link', 97, 'error', 'no common format'),
    ('Driver', 90, 'xruns', '3 (from the profiler, ERR)'),
]


# what PROBLEMS counts: the nodes and links in error always; the profiler's xruns only while it
# is listened to, while Under the hood shows PW-TOP or PROBLEMS (UI-ENGINE-UTH-04, UTH-06)
LISTENED = ('PW-TOP', 'PROBLEMS')


def problems(active):
    return [p for p in PROBLEMS if active in LISTENED or p[2] != 'xruns']


def tabs(out, x, y, w, names, active):
    tab_h, tx = 24, x + 12
    sheet_top = y + tab_h
    for name in names:
        tw = L.mono_w(name, 10) + 24
        r = 5
        d = f'M{tx},{sheet_top} V{y + r} Q{tx},{y} {tx + r},{y} H{tx + tw - r} Q{tx + tw},{y} {tx + tw},{y + r} V{sheet_top}'
        if name == active:
            act = (d, tx, tw)
        else:
            out.append(f'<path d="{d} Z" fill="{BACKTAB}" stroke="{L.LINE}"/>')
            out.append(f'<text x="{tx + 12}" y="{y + 16}" font-family="{L.MONO}" font-size="10" fill="{L.DIM}" letter-spacing="1">{name}</text>')
        tx += tw + 2
    d, atx, atw = act
    out.append(f'<path d="{d} Z" fill="{SHEET}"/>')
    out.append(f'<path d="{d}" fill="none" stroke="{L.LINE}"/>')
    out.append(f'<line x1="{atx + .5}" y1="{sheet_top}" x2="{atx + atw - .5}" y2="{sheet_top}" stroke="{SHEET}" stroke-width="2"/>')
    out.append(f'<text x="{atx + 12}" y="{y + 16}" font-family="{L.MONO}" font-size="10" fill="{L.TEXT}" letter-spacing="1">{active}</text>')
    return sheet_top


def val(v):
    return 'null' if v is None else ('true' if v is True else 'false' if v is False else (v if isinstance(v, str) else json.dumps(v)))


def wrap(text, width):
    lines, cur = [], ''
    for ch in text:
        if L.mono_w(cur + ch, SIZE) > width:
            lines.append(cur); cur = ''
        cur += ch
    return lines + [cur]


def table(out, x, y, w, cols, rows, sel=None, widths=None):
    """A table: a heading row, then a row each; a selected row marked, its text bright."""
    cx = [x]
    for cw in widths[:-1]:
        cx.append(cx[-1] + cw)
    for c, name in zip(cx, cols):
        out.append(f'<text x="{c}" y="{y}" font-family="{L.MONO}" font-size="9" fill="{L.DIM}" letter-spacing="1">{name}</text>')
    out.append(f'<line x1="{x}" y1="{y + 6}" x2="{x + w}" y2="{y + 6}" stroke="{L.LINE}"/>')
    yy = y + 22
    for i, r in enumerate(rows):
        if sel is not None and i == sel:
            out.append(f'<rect x="{x - 8}" y="{yy - 12}" width="{w + 16}" height="17" fill="{L.SELECTED}" opacity=".18"/>')
            out.append(f'<rect x="{x - 8}" y="{yy - 12}" width="3" height="17" fill="{L.SELECTED}"/>')
        for c, cell, cw in zip(cx, r, widths):
            t = val(cell) if not isinstance(cell, str) else cell
            while L.mono_w(t, SIZE) > cw - 10 and len(t) > 2:
                t = t[:-2] + '…'
            out.append(f'<text x="{c}" y="{yy}" font-family="{L.MONO}" font-size="{SIZE}" fill="{L.TEXT}" xml:space="preserve">{L.esc(t)}</text>')
        yy += 17
    return yy


def under_the_hood(out, x, y, w, h, active):
    # one line, the one parting it from what is above (UI-ENGINE-LINE-01): none at the window's edges
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#202226"/>')
    out.append(f'<line x1="{x}" y1="{y}" x2="{x + w}" y2="{y}" stroke="{L.LINE}"/>')
    # the edge that drags: the panel's own thin line, three dots 5 inside it (edges.py)
    for i in (-1, 0, 1):
        out.append(f'<circle cx="{x + w / 2 + i * 6}" cy="{y + 5}" r="1.4" fill="{L.DIM}"/>')
    names = ['SYSTEM', f'OBJECTS {len(OBJECTS)}', 'PW-TOP', f'EVENTS {len(EVENTS)}', f'PROBLEMS {len(problems(active))}', f'MESSAGES {len(MESSAGES)}']
    act = next(n for n in names if n.startswith(active.split('-NONE')[0]))
    top = tabs(out, x, y + 12, w, names, act)
    out.append(f'<rect x="{x + 10}" y="{top}" width="{w - 20}" height="{y + h - top - 10}" fill="{SHEET}" stroke="{L.LINE}"/>')
    tabs(out, x, y + 12, w, names, act)  # again over the sheet, so the shown one joins it
    cy, cx = top + 22, x + 24
    cid = f'uth{y}'
    out.append(f'<defs><clipPath id="{cid}"><rect x="{x + 11}" y="{top + 1}" width="{w - 22}" height="{y + h - top - 12}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#{cid})">')
    end = draw_tab(out, x, w, cx, cy, active)
    out.append('</g>')
    seen, full = y + h - top - 12, end - top
    if full > seen:
        bh = max(30, seen * seen / full)
        out.append(f'<rect x="{x + w - 18}" y="{top + 4}" width="4" height="{bh}" rx="2" fill="#4a4e56"/>')


def draw_tab(out, x, w, cx, cy, active):
    if active == 'SYSTEM':  # sections side by side, a key and its value a line
        col_w = (w - 48) / 3
        cols = [[], [], []]
        for i, sec in enumerate(SYSTEM):
            cols[[0, 1, 2, 2, 0][i]].append(sec)
        for ci, secs in enumerate(cols):
            yy = cy
            for name, data in secs:
                own = name.startswith('Patchcord')
                if own:
                    out.append(f'<line x1="{cx + ci * col_w}" y1="{yy - 14}" x2="{cx + ci * col_w + col_w - 30}" y2="{yy - 14}" stroke="{L.LINE}"/>')
                out.append(f'<text x="{cx + ci * col_w}" y="{yy}" font-family="{L.MONO}" font-size="10" fill="{L.DIM if own else "#d99a3c"}" letter-spacing="1">{name.upper()}</text>')
                yy += 18
                for k, v in data.items():
                    kw = L.mono_w(k, SIZE) + 10
                    out.append(f'<text x="{cx + ci * col_w}" y="{yy}" font-family="{L.MONO}" font-size="{SIZE}" fill="{L.DIM}">{L.esc(k)}</text>')
                    for line in wrap(val(v), col_w - kw - 20):
                        out.append(f'<text x="{cx + ci * col_w + kw}" y="{yy}" font-family="{L.MONO}" font-size="{SIZE}" fill="{L.TEXT}">{L.esc(line)}</text>')
                        yy += 15
                yy += 12
            end = yy
        return end
    elif active == 'OBJECTS':
        return table(out, cx, cy, w - 48, ['ID', 'TYPE', 'VERSION', 'SERIAL', 'NAME'], OBJECTS, sel=8, widths=[60, 250, 80, 80, 600])
    elif active == 'PW-TOP-NONE':
        out.append(f'<text x="{cx}" y="{cy + 10}" font-family="{L.SANS}" font-size="12" fill="{L.DIM}">PipeWire\'s profiler module isn\'t loaded, so there are no figures. Patchcord doesn\'t load it.</text>')
        return cy + 20
    elif active == 'PW-TOP':
        return table(out, cx, cy, w - 48, ['S', 'ID', 'QUANT', 'RATE', 'WAIT', 'BUSY', 'W/Q', 'B/Q', 'ERR', 'FORMAT', 'NAME'],
              TOP, widths=[30, 50, 70, 70, 80, 80, 60, 60, 50, 140, 500])
    elif active == 'EVENTS':
        return table(out, cx, cy, w - 48, ['TIME', 'EVENT', 'TYPE', 'ID', 'WHAT'], EVENTS, widths=[130, 90, 80, 60, 600])
    elif active == 'PROBLEMS':
        return table(out, cx, cy, w - 48, ['TYPE', 'ID', 'STATE', 'PIPEWIRE SAYS'], PROBLEMS, widths=[90, 60, 80, 700])
    elif active == 'MESSAGES':
        return table(out, cx, cy, w - 48, ['TIME', 'SEVERITY', 'MESSAGE'], MESSAGES, widths=[130, 100, 1130])


def viewport(out, x, y, w, h, sel):
    out.append(f'<defs><clipPath id="vp{y}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#vp{y})">')
    L.lit(out, x, y, w, h, f'vp{y}', (0, 4))
    out.append('<g transform="translate(0,4)">')
    L.scene(x, y + 10, out, sel=sel, **L.GRAPH)
    L.GROUND = L.BG
    out.append('</g></g>')


if __name__ == '__main__':
    out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
           f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
    out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · UNDER THE HOOD · MOCKUP</text>')
    y = 60
    GH, UH = 300, 330
    for title, tab, sel in (
            ('1 · UNDER THE HOOD ON (U), UNDER THE GRAPH; ITS TOP EDGE DRAGS · SYSTEM: PIPEWIRE\'S CORE, SETTINGS, DEFAULTS, THE SESSION MANAGER', 'SYSTEM', None),
            ('2 · OBJECTS: EVERY OBJECT PIPEWIRE LISTS; A ROW CLICKED SELECTS IT, ON THE GRAPH TOO', 'OBJECTS', ('node', 'spk')),
            ('3 · PW-TOP: EACH DRIVER AND THE NODES IT RUNS, AS PW-TOP SHOWS THEM', 'PW-TOP', None),
            ('4 · EVENTS: WHAT PIPEWIRE REPORTED, AS IT CAME', 'EVENTS', None),
            ('5 · PROBLEMS: ONLY WHAT PIPEWIRE ITSELF CALLS ONE: ERRORS, XRUNS', 'PROBLEMS', None),
            ('6 · PW-TOP WITH NO PROFILER: SAID SO', 'PW-TOP-NONE', None),
            ('7 · MESSAGES: WHAT PATCHCORD SAID WHILE IT RUNS, WORD FOR WORD, ERRORS AND NOTICES, AFTER THEIR TOASTS ARE GONE', 'MESSAGES', None)):
        out.append(f'<rect x="20" y="{y}" width="1480" height="{GH + UH + 60}" rx="8" fill="{L.BG}" stroke="{L.LINE}"/>')
        out.append(f'<text x="36" y="{y + 22}" font-family="{L.MONO}" font-size="10.5" fill="#d99a3c" letter-spacing="1">{L.esc(title)}</text>')
        viewport(out, 36, y + 36 + TB.H, 1448, GH - TB.H, sel)
        # the panel's shadow on the graph (UI-ENGINE-LINE-02)
        L.shadow(out, (36, y + 36 + TB.H, 1448, GH + UH - TB.H), [(36, y + 36 + GH, 1448, UH)], f'u{y}')
        under_the_hood(out, 36, y + 36 + GH, 1448, UH, tab)
        TB.strip(out, 36, y + 36, 1448, uth=True)
        y += GH + UH + 80
    width = 1520
    out.append('</svg>')
    out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
    out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
    open(os.path.join(HERE, 'uth.svg'), 'w').write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'uth.png'), os.path.join(HERE, 'uth.svg')], check=True)
