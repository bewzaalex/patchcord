"""Port colours: 12 types, far apart from each other (strong), from the selection's yellow (strong),
from the origin colours (moderate); readable on a dark frame. Writes palette.json with origins too.
Run from this folder: python3 -I ports.py (it searches at random from a fixed seed; the result is
palette.json as committed)."""
import sys, random, json, itertools
sys.path.insert(0, '.')
from colour import *
ORIGIN = {'hardware': (.74, .12, 248), 'program': (.74, .13, 305), 'virtual': (.77, .11, 190),
          'network': (.77, .12, 52), 'internal': (.72, 0, 0), 'patchcord': (.76, .13, 145), 'unknown': (.72, .14, 15)}
O = {k: oklch2rgb(*v)[0] for k, v in ORIGIN.items()}
SEL = hex2rgb('#f5bf5b')
DARK = [hex2rgb('#1d1f23')] + [oklch2rgb(.30, v[1] * .45, v[2])[0] for v in ORIGIN.values()]  # Engine's ground, and each rackmount's dark frame
TYPES = ['front', 'center', 'LFE', 'rear', 'side', 'mono', 'AUX / other', 'MIDI', 'video']

def ok(p):
    L, C, h = p
    if 85 < h < 130 and L < .80: return False  # olive and khaki: muddy
    rgb, inside = oklch2rgb(*p)
    return inside and all(contrast(rgb, d) >= 4.0 for d in DARK)

def rand():
    while True:
        p = (random.uniform(.70, .87), random.uniform(.09, .15), random.uniform(0, 360))
        if ok(p): return p

def score(ps):
    cs = [oklch2rgb(*p)[0] for p in ps]
    pp = min(de2000(a, b) for a, b in itertools.combinations(cs, 2))
    py = min(de2000(c, SEL) for c in cs)
    po = min(de2000(c, o) for c in cs for o in O.values())
    return min(pp, py, 1.25 * po), pp, py, po

random.seed(7)
best = None
for restart in range(40):
    cur = [rand() for _ in TYPES]; cs = score(cur)[0]
    for it in range(1500):
        i = random.randrange(len(cur)); L, C, h = cur[i]
        p = (min(.87, max(.70, L + random.gauss(0, .02))), min(.15, max(.09, C + random.gauss(0, .01))), (h + random.gauss(0, 8)) % 360)
        if not ok(p): continue
        cand = cur[:i] + [p] + cur[i + 1:]; s = score(cand)[0]
        if s >= cs: cur, cs = cand, s
    if best is None or cs > best[0]: best = (cs, cur)
s, pp, py, po = score(best[1])
# channels in hue order round the wheel, so a pair's two sides sit next to each other
ports = sorted(best[1], key=lambda p: p[2])
print(f'ports among themselves ΔE ≥ {pp:.1f}; from the yellow ≥ {py:.1f}; from origin colours ≥ {po:.1f}')
out = {'origins': {k: rgb2hex(v) for k, v in O.items()}, 'selected': '#f5bf5b',
       'ports': {t: rgb2hex(oklch2rgb(*p)[0]) for t, p in zip(TYPES, ports)},
       'frames': {k: rgb2hex(oklch2rgb(.30, v[1] * .45, v[2])[0]) for k, v in ORIGIN.items()}}
for t, hx in out['ports'].items():
    r = hex2rgb(hx)
    print(f'  {t:12} {hx}  on Engine ground {contrast(r, DARK[0]):.1f}:1   on darkest frame {min(contrast(r, d) for d in DARK[1:]):.1f}:1')
json.dump(out, open('palette.json', 'w'), indent=1)
