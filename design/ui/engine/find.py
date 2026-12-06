"""Engine: finding a node, on the same graph and rules as layout.py. Needs what layout.py needs.
Writes find.svg and find.png; run: python3 -I find.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L


FIND_MIN, FIND_MAX = 200, 360  # the field's width, empty or short / at its widest


ICON = 11  # the magnifier's box


def magnifier(out, x, y, colour):
    """The magnifier in an ICON-square box at (x, y)."""
    out.append(f'<circle cx="{x + 4.4}" cy="{y + 4.4}" r="3.6" fill="none" stroke="{colour}" stroke-width="1.4"/>')
    out.append(f'<line x1="{x + 7.2}" y1="{y + 7.2}" x2="{x + ICON - .7}" y2="{y + ICON - .7}" stroke="{colour}" stroke-width="1.6" stroke-linecap="round"/>')


def field(out, x, y, typed, said):
    """The find field, over the graph's top left while Engine has no toolbar: a magnifier, what is
    typed, how many found. As wide as it needs, between FIND_MIN and FIND_MAX; text too long for
    it is cut at its start, so the end being typed stays in sight."""
    said_w = L.mono_w(said, 9.5)
    pad = (30 - ICON) / 2  # the magnifier's room above and below, and so at the sides too
    tx = pad + ICON + 8  # where the text starts
    room = FIND_MAX - tx - said_w - 16 - pad
    shown = typed
    while L.text_w(shown, 12) > room:
        shown = '…' + shown.lstrip('…')[1:]
    w = max(FIND_MIN, min(FIND_MAX, tx + L.text_w(shown, 12) + 16 + said_w + pad))
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="30" rx="6" fill="#16181b" stroke="{L.SELECTED}" stroke-width="1.4"/>')
    magnifier(out, x + pad, y + (30 - ICON) / 2, L.DIM)
    out.append(f'<text x="{x + tx}" y="{y + 19.5}" font-family="{L.SANS}" font-size="12" fill="{L.TEXT}">{L.esc(shown)}</text>')
    tw = L.text_w(shown, 12)
    out.append(f'<line x1="{x + tx + tw + 2}" y1="{y + 8}" x2="{x + tx + tw + 2}" y2="{y + 22}" stroke="{L.TEXT}" stroke-width="1.2"/>')
    out.append(f'<text x="{x + w - pad}" y="{y + 19}" font-family="{L.MONO}" font-size="9.5" fill="{L.TEXT}" text-anchor="end">{said}</text>')

out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
       f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · FINDING A NODE · MOCKUP</text>')
y = 60
for title, sel, said in (
        ('1 · CTRL+F, «FIREFOX» TYPED: THE NODES THAT MATCH STAY, THE REST DIMMED', ('find', ['ff', 'ffv']), '2 found'),
        ('2 · ENTER: THE FIRST IS SELECTED, THE GRAPH MOVED TO SHOW IT', ('node', 'ff'), '1 of 2'),
        ('3 · A LONG SEARCH: THE FIELD AT ITS WIDEST, THE TEXT CUT AT ITS START', ('find', []), 'none')):
    def draw(o, t, sel=sel, said=said):
        b = L.scene(40, t + 44, o, sel=sel, **L.GRAPH)
        field(o, 60, t, 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI' if said == 'none' else 'firefox', said)
        return b
    y = L.panel(out, y, title, draw)
width = 1520
out.append('</svg>')
out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
open(os.path.join(HERE, 'find.svg'), 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'find.png'), os.path.join(HERE, 'find.svg')], check=True)
