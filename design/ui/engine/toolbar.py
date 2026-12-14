"""Engine's toolbar, a mockup: one strip, 24 high, the window's whole width, no boxes; the view,
undo, redo and the zoom's − + as icons; arrange, fit and 1:1 in words; the find field; the panels
at the right. Its states, and the window narrowing. Other mockups draw it with strip().
Needs what layout.py needs. Writes toolbar.svg and toolbar.png; run: python3 -I toolbar.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import layout as L

H = 24                  # the strip's height
ICON = 14               # an icon's size in it
SIZE = 9.5              # its words, JetBrains Mono
SPACE = .8
GROUND = '#202226'      # panel-ground
SHEET = '#2a2d33'       # under an icon the pointer is over
FIELD = '#16181b'       # field-ground
INK = L.SEL_INK
FIND_MIN, FIND_MAX = 140, 360  # find-min, find-max


def text(o, x, y, t, c=L.TEXT, size=11, family=None, anchor='start', ls=0):
    extra = f' letter-spacing="{ls}"' if ls else ''
    o.append(f'<text x="{x}" y="{y}" font-family="{family or L.SANS}" font-size="{size}" fill="{c}" text-anchor="{anchor}"{extra}>{L.esc(t)}</text>')


def word_w(t):
    return L.mono_w(t, SIZE) + SPACE * len(t)


def toolbar_icon(o, name, x, top, c):
    """An icon as the toolbar draws every one of its own: toolbar-icon across, its lines 1.4."""
    o.append(f'<g transform="translate({x},{top}) scale({ICON / 16})">')
    icon(o, name, 0, 0, c, 1.4 * 16 / ICON)
    o.append('</g>')


def icon(o, name, x, y, c, w=1.4):
    """An icon in a 16 px box at (x, y)."""
    s = f'fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"'
    if name == 'undo':
        o.append(f'<path d="M{x+4},{y+6} h6 a4,4 0 0 1 0,8 h-4" {s}/><path d="M{x+6.5},{y+3} l-3,3 l3,3" {s}/>')
    elif name == 'redo':
        o.append(f'<path d="M{x+12},{y+6} h-6 a4,4 0 0 0 0,8 h4" {s}/><path d="M{x+9.5},{y+3} l3,3 l-3,3" {s}/>')
    elif name == 'arrange':
        for bx, by in ((1, 2), (1, 10), (10, 6)):
            o.append(f'<rect x="{x+bx}" y="{y+by}" width="5" height="4.5" rx="1" {s}/>')
        o.append(f'<path d="M{x+6},{y+4.2} C{x+8},{y+4.2} {x+8},{y+8.2} {x+10},{y+8.2}" {s}/>')
        o.append(f'<path d="M{x+6},{y+12.2} C{x+8},{y+12.2} {x+8},{y+8.2} {x+10},{y+8.2}" {s}/>')
    elif name == 'fit':
        for cx, cy, dx, dy in ((2, 2, 1, 1), (14, 2, -1, 1), (2, 14, 1, -1), (14, 14, -1, -1)):
            o.append(f'<path d="M{x+cx},{y+cy+4*dy} v{-4*dy} h{4*dx}" {s}/>')
        o.append(f'<rect x="{x+5.5}" y="{y+5.5}" width="5" height="5" rx="1" {s}/>')
    elif name == 'plus':
        o.append(f'<path d="M{x+3},{y+8} h10 M{x+8},{y+3} v10" {s}/>')
    elif name == 'minus':
        o.append(f'<path d="M{x+3},{y+8} h10" {s}/>')
    elif name == 'find':
        o.append(f'<circle cx="{x+7}" cy="{y+7}" r="4.6" {s}/><path d="M{x+10.5},{y+10.5} l3.5,3.5" {s}/>')
    elif name == 'inspector':
        o.append(f'<rect x="{x+1.5}" y="{y+2.5}" width="13" height="11" rx="1.5" {s}/><path d="M{x+9.5},{y+2.5} v11" {s}/>')
        o.append(f'<path d="M{x+11.2},{y+5.5} h1.8 M{x+11.2},{y+8} h1.8" {s}/>')
    elif name == 'devices':  # a sound card: its box, two sockets in it
        o.append(f'<rect x="{x+1}" y="{y+3}" width="14" height="10" rx="1.5" {s}/>')
        o.append(f'<circle cx="{x+4.5}" cy="{y+8}" r="1.6" {s}/><circle cx="{x+9.5}" cy="{y+8}" r="1.6" {s}/>')
    elif name == 'uth':
        o.append(f'<rect x="{x+1.5}" y="{y+2.5}" width="13" height="11" rx="1.5" {s}/><path d="M{x+1.5},{y+9.5} h13" {s}/>')
        o.append(f'<path d="M{x+4},{y+11.5} h3 M{x+8.5},{y+11.5} h3" {s}/>')
    elif name == 'engine':
        o.append(f'<rect x="{x+1}" y="{y+3}" width="5" height="4" rx="1" {s}/><rect x="{x+10}" y="{y+9}" width="5" height="4" rx="1" {s}/>')
        o.append(f'<path d="M{x+6},{y+5} C{x+9},{y+5} {x+7},{y+11} {x+10},{y+11}" {s}/>')
    elif name == 'hundred':
        o.append(f'<text x="{x+8}" y="{y+11.5}" font-family="{L.MONO}" font-size="8.5" fill="{c}" text-anchor="middle">1:1</text>')


class Bar:
    """Draws along the strip, left to right; `at` keeps where each thing went."""
    def __init__(self, o, x, y):
        self.o, self.x, self.y, self.at = o, x, y, {}

    def word(self, t, c=L.TEXT, gap=14):
        self.at[t] = self.x
        text(self.o, self.x, self.y + 16, t, c, SIZE, L.MONO, ls=SPACE)
        self.x += word_w(t) + gap

    def ic(self, name, c=L.TEXT, gap=8, hover=False):
        self.at[name] = self.x
        top = self.y + (H - ICON) / 2
        if hover:
            self.o.append(f'<rect x="{self.x-4}" y="{self.y+2}" width="{ICON+8}" height="{H-4}" rx="4" fill="{SHEET}"/>')
        toolbar_icon(self.o, name, self.x, top, c)
        self.x += ICON + gap

    def zoom(self, said, gap=4):
        """The zoom, its number ending at the same place whatever it is: room for «300%», the
        most it can be, kept at its left, so the − and + don't move."""
        room = word_w('300%')
        text(self.o, self.x + room, self.y + 16, said, L.DIM, SIZE, L.MONO, 'end', ls=SPACE)
        self.x += room + gap

    def sep(self):
        self.o.append(f'<line x1="{self.x-3}" y1="{self.y+6}" x2="{self.x-3}" y2="{self.y+H-6}" stroke="{L.LINE}"/>')
        self.x += 8


def field(o, x, y, typed, said):
    """The find field, open in the strip: as wide as it needs, between FIND_MIN and FIND_MAX;
    text too long for it cut at its start, so the end being typed stays in sight."""
    # its magnifier where the closed field's stands, 4 in from its left (find_x): so it and the
    # words don't move as it opens; 3 above it and 3 under, the field 20 high
    h, before, pad = 20, 4, 6
    said_w = L.mono_w(said, 9)
    tx = before + 14 + 6
    room = FIND_MAX - tx - said_w - 14 - pad
    shown = typed
    while L.text_w(shown, 11) > room:
        shown = '…' + shown.lstrip('…')[1:]
    w = max(FIND_MIN, min(FIND_MAX, tx + L.text_w(shown, 11) + 14 + said_w + pad))
    o.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="5" fill="{FIELD}" stroke="{L.SELECTED}" stroke-width="1.2"/>')
    # the toolbar's magnifier, drawn as its icons are
    toolbar_icon(o, 'find', x + before, y + 3, L.DIM)
    text(o, x + tx, y + 14.5, shown, L.TEXT, 11)
    tw = L.text_w(shown, 11)
    o.append(f'<line x1="{x+tx+tw+2}" y1="{y+4}" x2="{x+tx+tw+2}" y2="{y+h-4}" stroke="{L.TEXT}" stroke-width="1.2"/>')
    text(o, x + w - pad, y + 14, said, L.TEXT, 9, L.MONO, 'end')


def panels(o, x, y, w, inspector, uth, devices, words):
    """At the strip's right Devices, Under the hood, then the inspector, rightmost, as it stands
    at the window's right; one that is on, icon and word, in yellow; in a narrow window, the
    icon alone. Returns where each went."""
    rx, at = x + w - 12, {}
    for name, t, on in (('inspector', 'INSPECTOR', inspector), ('uth', 'UNDER THE HOOD', uth),
                        ('devices', 'DEVICES', devices)):
        c = L.SELECTED if on else L.DIM
        if words:
            rx -= word_w(t)
            text(o, rx, y + 16, t, c, SIZE, L.MONO, ls=SPACE)
            rx -= 5
        rx -= ICON
        toolbar_icon(o, name, rx, y + (H - ICON) / 2, c)
        at[name] = rx
        rx -= 16
    # a line parting them from the find field, as each group from the next (UI-ENGINE-TOOLBAR-01):
    # as far before Devices as a line stands before the group after it
    o.append(f'<line x1="{at["devices"] - 11}" y1="{y + 6}" x2="{at["devices"] - 11}" y2="{y + H - 6}" stroke="{L.LINE}"/>')
    return at


def strip(o, x, y, w, *, hover=None, undo=True, redo=False, typed=None, said='', inspector=False,
          uth=False, devices=False, narrow=0, zoom='64%'):
    """The toolbar over a window w wide. narrow: 0 all of it; 1 the find field a magnifier; 2
    arrange, fit and 1:1 icons too; 3 the panels' words gone too. Returns where things went."""
    o.append(f'<rect x="{x}" y="{y}" width="{w}" height="{H}" fill="{GROUND}"/>')
    o.append(f'<line x1="{x}" y1="{y+H}" x2="{x+w}" y2="{y+H}" stroke="{L.LINE}"/>')
    b = Bar(o, x + 12, y)
    # the view: Engine alone while Mixer and Rack aren't made
    b.ic('engine', L.SELECTED, gap=5); b.word('ENGINE', L.SELECTED, 18)
    b.sep()
    b.ic('undo', L.TEXT if undo else L.LINE, hover=hover == 'undo')
    b.ic('redo', L.TEXT if redo else L.LINE, 16, hover=hover == 'redo')
    b.sep()
    if narrow >= 2:
        b.ic('arrange'); b.ic('fit'); b.ic('hundred', gap=16)
    else:
        b.word('ARRANGE'); b.word('FIT'); b.word('1:1', gap=16)
    b.sep()
    b.ic('minus', gap=4); b.zoom(zoom); b.ic('plus', gap=16)
    b.sep()
    find_x = b.x - 4
    if typed:
        pass  # drawn last: where its room is less than find-min, over the panels' buttons
    elif narrow >= 1:
        b.ic('find', L.DIM)
    else:
        # the toolbar's magnifier, drawn as its icons are
        toolbar_icon(o, 'find', b.x, y + (H - ICON) / 2, L.DIM)
        text(o, b.x + 20, y + 16, 'Find a node', L.DIM, 11)
    b.at.update(panels(o, x, y, w, inspector, uth, devices, words=narrow < 3))
    if typed:
        field(o, find_x, y + 2, typed, said)
    b.at['field'] = find_x
    return b


def least(narrow=3):
    """The narrowest window (UI-ENGINE-TOOLBAR-04): the toolbar at its narrowest with the find
    field closed, or the find field opened there, find-min wide, whole in it."""
    b = strip([], 0, 0, 2000, narrow=narrow)
    closed = b.at['find'] + ICON + 16 + 3 * ICON + 2 * 16 + 12
    opened = b.at['field'] + FIND_MIN + 12
    return max(closed, opened)


GRAPH_H = 230  # how much of the window under the strip is shown here


def window(out, y, title, w, state, inspector=False, uth=False, hover_tip=None, graph_h=None, sel=None):
    """A window w wide: the strip over its whole width, the graph under it; the inspector at the
    right and Under the hood at its bottom, its whole width, both under the strip. With the
    panels on, the whole window, no lower than small-height (BEHAVIOR-ENGINE-PANELS-01)."""
    gh = graph_h or GRAPH_H
    def draw(o, t):
        x0 = 40
        h = H + gh
        cid = f'c{len(out)}_{t}'
        o.append(f'<clipPath id="{cid}"><rect x="{x0}" y="{t}" width="{w}" height="{h}" rx="6"/></clipPath>')
        o.append(f'<g clip-path="url(#{cid})">')
        # the graph's room lit (UI-ENGINE-LIGHT-01)
        L.lit(o, x0, t + H, w, gh, cid)
        g = []
        L.scene(x0, t + H - 20, g, sel=sel, **L.GRAPH, width=max(w, 900))
        L.GROUND = L.BG
        o.extend(g)
        # the panels as their own mockups draw them: taken in here, as they draw with this file
        import inspector as INSP, uth as UTH
        uh = 160 if uth else 0   # uth-min
        iw = 320 if inspector else 0  # inspector-min
        # their one shadow on the graph (UI-ENGINE-LINE-02)
        shapes = ([(x0, t + H + gh - uh, w, uh)] if uth else []) + \
                 ([(x0 + w - iw, t + H, iw, gh - uh)] if inspector else [])
        if shapes:
            L.shadow(o, (x0, t + H, w, gh), shapes, cid)
        if uth:
            UTH.under_the_hood(o, x0, t + H + gh - uh, w, uh, 'SYSTEM')
        if inspector:
            INSP.inspector(o, x0 + w - iw, t + H, iw, gh - uh, None)
        b = strip(o, x0, t, w, inspector=inspector, uth=uth, **state)
        if hover_tip:
            name, said = hover_tip
            px, py = b.at[name] + 9, t + 13
            L.cursor(px, py, o)
            L.tip(o, px, py, said, (x0, t, x0 + w, t + h))
        o.append('</g>')
        o.append(f'<rect x="{x0}" y="{t}" width="{w}" height="{h}" rx="6" fill="none" stroke="{L.LINE}"/>')
        return t + h
    return L.panel(out, y, title, draw, width=max(w, 640) + 40, light=False)


STATES = [
    ('1 · THE TOOLBAR: THE VIEW (ENGINE ALONE, MIXER AND RACK NOT MADE YET), UNDO, REDO, ARRANGE, FIT, 1:1, THE ZOOM, FIND, DEVICES, THE PANELS', 1280, {}, {}, None),
    ('2 · THE POINTER OVER UNDO: WHAT IT WILL UNDO, EXACTLY, AND ITS KEY', 1280, {'hover': 'undo', 'redo': True}, {},
     ('undo', 'Undo · take the link Firefox output_FL → Speakers EQ playback_FL away · Ctrl+Z')),
    ('3 · THE POINTER OVER REDO: WHAT IT WILL DO AGAIN', 1280, {'hover': 'redo', 'redo': True}, {},
     ('redo', 'Redo · link Firefox output_FL → Scarlett 2i2 USB Analog Stereo playback_FL again · Ctrl+Shift+Z')),
    ('4 · NOTHING TO REDO: ITS ICON DIMMED, AND THE POINTER OVER IT SAYS SO', 1280, {'hover': 'redo'}, {},
     ('redo', 'Nothing to redo · Ctrl+Shift+Z')),
    ('5 · THE FIND FIELD OPEN IN THE STRIP (CTRL+F, OR A CLICK ON IT), «FIREFOX» TYPED: THE MATCHES STAY, THE REST DIMMED', 1280,
     {'typed': 'firefox', 'said': '2 found'}, {'sel': ('find', ['ff', 'ffv'])}, None),
    ('6 · THE INSPECTOR AND UNDER THE HOOD ON: BOTH UNDER THE STRIP, WHICH KEEPS THE WINDOW\'S WIDTH; UNDER THE HOOD ITS WHOLE WIDTH', 1280,
     {}, {'inspector': True, 'uth': True, 'graph_h': 436}, None),
    ('7 · A WINDOW 1000 WIDE, WHERE ALL OF IT NO LONGER FITS: THE FIND FIELD A MAGNIFIER FIRST', 1000, {'narrow': 1}, {}, None),
    ('8 · 880 WIDE: THEN ARRANGE, FIT AND 1:1 ICONS', 880, {'narrow': 2}, {}, None),
    ('9 · 720 WIDE: THEN THE PANELS AND DEVICES THEIR ICONS ALONE', 720, {'narrow': 3}, {}, None),
]
STATES.append(('10 · AT ITS NARROWEST, THE FIND FIELD OPEN: FIND-MIN, OVER THE BUTTONS',
               least(), {'narrow': 3, 'typed': 'firefox', 'said': '2 found'}, {'sel': ('find', ['ff', 'ffv'])}, None))

if __name__ == '__main__':
    out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
           f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
    text(out, 30, 38, 'ENGINE · THE TOOLBAR · MOCKUP', '#d99a3c', 13, L.MONO, ls=1)
    y = 60
    for title, w, state, panes, hover_tip in STATES:
        y = window(out, y, title, w, state, hover_tip=hover_tip, **panes)
    width = 1280 + 80
    out.append('</svg>')
    out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
    out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
    open(os.path.join(HERE, 'toolbar.svg'), 'w').write('\n'.join(out))
    subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'toolbar.png'), os.path.join(HERE, 'toolbar.svg')], check=True)
