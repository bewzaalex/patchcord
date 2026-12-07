"""Engine: finding a node, on the same graph and rules as layout.py. Needs what layout.py needs.
Writes find.svg and find.png; run: python3 -I find.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L


import toolbar as TB

out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
       f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · FINDING A NODE · MOCKUP</text>')
y = 60
for title, sel, said in (
        ('1 · CTRL+F, «FIREFOX» TYPED: THE NODES THAT MATCH STAY, THE REST DIMMED', ('find', ['ff', 'ffv']), '2 found'),
        ('2 · ENTER: THE FIRST IS SELECTED, THE GRAPH MOVED TO SHOW IT', ('node', 'ff'), '1 of 2'),
        ('3 · A LONG SEARCH: THE FIELD AT ITS WIDEST, THE TEXT CUT AT ITS START', ('find', []), 'none')):
    def draw(o, t, sel=sel, said=said):
        b = L.scene(40, t + TB.H + 20, o, sel=sel, **L.GRAPH)
        typed = 'Ice Lake-LP Smart Sound Technology Audio Controller HDMI' if said == 'none' else 'firefox'
        TB.strip(o, 40, t, 1440, typed=typed, said=said)
        return b
    y = L.panel(out, y, title, draw)
width = 1520
out.append('</svg>')
out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
open(os.path.join(HERE, 'find.svg'), 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'find.png'), os.path.join(HERE, 'find.svg')], check=True)
