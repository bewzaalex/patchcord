"""The edges between Engine's graph and its panels: thin as every line parting Engine's parts,
1 in area-line, three dots beside them inside the panel to say they drag. At rest, with the
pointer over one, dragged. Writes edges.svg and edges.png; run: python3 -I edges.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L
import toolbar as TB

PANEL_G, SHEET = '#202226', '#2a2d33'
W, H = 1448, 420          # one window drawn
IW, UH = 300, 150        # the inspector's width, Under the hood's height, in it


def window(o, x, y, edge, inspector_state, uth_state):
    """A corner of Engine: the graph, the inspector at its right, Under the hood at its bottom;
    their edges drawn by `edge`, each in its state: resting, hover (the pointer over it) or
    dragging."""
    cid = f'w{x}_{y}'
    o.append(f'<clipPath id="{cid}"><rect x="{x}" y="{y}" width="{W}" height="{H}" rx="6"/></clipPath>')
    o.append(f'<g clip-path="url(#{cid})"><rect x="{x}" y="{y}" width="{W}" height="{H}" fill="{L.BG}"/>')
    g = []
    L.scene(x, y + 30, g, **L.GRAPH)
    o.extend(g)
    gx, uy = x + W - IW, y + H - UH
    # the panels' grounds
    o.append(f'<rect x="{gx}" y="{y + TB.H}" width="{IW}" height="{uy - y - TB.H}" fill="{PANEL_G}"/>')
    o.append(f'<rect x="{x}" y="{uy}" width="{W}" height="{UH}" fill="{PANEL_G}"/>')
    mid = (y + TB.H + uy) / 2      # the inspector empty: its caption over what to do (inspector.py)
    o.append(f'<text x="{gx + IW / 2}" y="{mid - 28}" font-family="{L.MONO}" font-size="14" fill="{L.DIM}" letter-spacing="1.6" text-anchor="middle">INSPECTOR</text>')
    o.append(f'<text x="{gx + IW / 2}" y="{mid}" font-family="{L.SANS}" font-size="12" fill="{L.DIM}" text-anchor="middle">Select a node, a port or a link</text>')
    o.append(f'<text x="{x + 12}" y="{uy + 22}" font-family="{L.MONO}" font-size="9" fill="{L.DIM}" letter-spacing="1">UNDER THE HOOD</text>')
    TB.strip(o, x, y, W, inspector=True, uth=True)
    edge(o, gx, y + TB.H, uy, 'up', inspector_state)     # the inspector's left edge
    edge(o, x, uy, x + W, 'across', uth_state)           # Under the hood's top edge
    o.append('</g>')
    o.append(f'<rect x="{x}" y="{y}" width="{W}" height="{H}" rx="6" fill="none" stroke="{L.LINE}"/>')


def line(o, a, b, c, way, colour=L.LINE, width=1):
    """A thin line: up from b to c at x=a, or across from a to c at y=b."""
    if way == 'up':
        o.append(f'<line x1="{a}" y1="{b}" x2="{a}" y2="{c}" stroke="{colour}" stroke-width="{width}"/>')
    else:
        o.append(f'<line x1="{a}" y1="{b}" x2="{c}" y2="{b}" stroke="{colour}" stroke-width="{width}"/>')


def dots(o, cx, cy, way, colour=L.DIM):
    for i in (-1, 0, 1):
        dx, dy = (0, i * 6) if way == 'up' else (i * 6, 0)
        o.append(f'<circle cx="{cx + dx}" cy="{cy + dy}" r="1.4" fill="{colour}"/>')


def middle(a, b, c, way):
    return (a, (b + c) / 2) if way == 'up' else ((a + c) / 2, b)


def edge(o, a, b, c, way, state):
    """A panel's edge: the thin line, three dots beside it in its middle, inside the panel; with
    the pointer over it the dots in `text`; dragged, the line in `selected` too."""
    line(o, a, b, c, way, L.SELECTED if state == 'dragging' else L.LINE)
    cx, cy = middle(a, b, c, way)
    # 5 inside the panel from its line, either way (grip-inset)
    cx, cy = (cx + 5, cy) if way == 'up' else (cx, cy + 5)
    dots(o, cx, cy, way, L.TEXT if state != 'resting' else L.DIM)


out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
       f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · THE PANELS\' EDGES, THIN · DRAFTS</text>')
y = 60
for title, states in (
        ('1 · AT REST: EVERY LINE PARTING ENGINE\'S PARTS THIN, 1 IN AREA-LINE; A PANEL\'S EDGE THAT DRAGS, THREE DOTS BESIDE IT INSIDE THE PANEL', ('resting', 'resting')),
        ('2 · THE POINTER OVER THE INSPECTOR\'S EDGE: ITS DOTS IN TEXT, THE THEME\'S RESIZE POINTER · 3 · UNDER THE HOOD\'S EDGE DRAGGED: ITS LINE IN SELECTED', ('hover', 'dragging'))):
    out.append(f'<rect x="20" y="{y}" width="1480" height="{H + 60}" rx="8" fill="{L.PANEL}" stroke="{L.LINE}"/>')
    out.append(f'<text x="36" y="{y + 22}" font-family="{L.MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">{L.esc(title)}</text>')
    window(out, 36, y + 36, edge, *states)
    y += H + 80
width = 1520
out.append('</svg>')
out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
open(os.path.join(HERE, 'edges.svg'), 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'edges.png'), os.path.join(HERE, 'edges.svg')], check=True)
