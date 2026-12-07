"""Engine: carrying a new link, and moving an end of the selected link, on the same graph and by
the same rules as layout.py (its scene()). Needs what layout.py needs.
Writes drag.svg and drag.png; run: python3 -I drag.py"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L
import toolbar as TB

EQ_FL = ('ff', 'output_FL', 'eq', 'playback_FL', 'audio')
PANELS = [
    ('1 · CARRYING A NEW LINK FROM FIREFOX\'S OUTPUT_FL: THE PORTS THAT CAN TAKE IT AND ITS OWN LINKS STAY, THE REST DIMMED',
     lambda y: ('carry', 'ff', 'output_FL', None, None)),
    ('2 · NEAR A PORT THAT CAN TAKE IT, THE SCARLETT\'S PLAYBACK_FL: THE LINK HOLDS TO IT, A YELLOW RING ROUND ITS DOT',
     lambda y: ('carry', 'ff', 'output_FL', None, ('spk', 'playback_FL'))),
    ('3 · A LINK SELECTED, FIREFOX TO THE EQ: THE PORTS AT ITS ENDS LIT; PRESSED AND MOVED, ONE CARRIES THAT END',
     lambda y: ('link', EQ_FL)),
    ('4 · ITS EQ END CARRIED TO THE SCARLETT: THE OLD LINE YELLOW AND DASHED, THE NEW ONE SOLID; LET GO, THE NEW IS MADE, THEN THE OLD TAKEN AWAY',
     lambda y: ('move', EQ_FL, None, ('spk', 'playback_FL'))),
]


def main():
    out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
           f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
    out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">ENGINE · CARRYING AND MOVING A LINK · MOCKUP</text>')
    y = 60
    for title, sel in PANELS:
        first = []
        # the pointer for a link carried to nowhere yet: in an empty place of the graph
        def draw(o, t, sel=sel):
            s = sel(t)
            if s[0] == 'carry' and s[3] is None and s[4] is None:
                # the pointer on its way to the Scarlett, clear of other links, short of holding
                s = ('carry', 'ff', 'output_FL', (40 + 30 + L.COL_W * 4 - 70, t + 190), None)
            bottom = L.scene(40, t + TB.H + 20, o, sel=s, **L.GRAPH)
            TB.strip(o, 40, t, 1440)
            return bottom
        y = L.panel(out, y, title, draw)
    width = 1520
    out.append('</svg>')
    out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
    out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
    svg = os.path.join(HERE, 'drag.svg')
    with open(svg, 'w') as f:
        f.write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'drag.png'), svg], check=True)


if __name__ == '__main__':
    main()
