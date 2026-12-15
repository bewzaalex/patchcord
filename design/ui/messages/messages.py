"""Patchcord's messages: toasts at the bottom middle of the window, over Engine's graph (layout.py).
Needs what layout.py needs. Writes messages.svg and messages.png; run: python3 -I messages.py"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'engine'))
import layout as L

TOAST_SHARE, TOAST_MIN, TOAST_MAX = .4, 360, 640  # a toast's width: this share of the window, within these
PAD, SPINE, CLOSE = 14, 9, 30


def toast_width(window_w):
    """Every toast is one width, set by the window's: TOAST_SHARE of it, within its bounds."""
    return max(TOAST_MIN, min(TOAST_MAX, window_w * TOAST_SHARE))


def lines_of(text, width):
    words, lines, cur = text.split(' '), [], ''
    for w in words:
        if cur and L.text_w(cur + ' ' + w, 12) > width:
            lines.append(cur); cur = w
        else:
            cur = (cur + ' ' + w).strip()
    return lines + [cur]


def toast(out, cx, bottom, w, text, error=False, hover=False, left=None, closable=True):
    """A toast, its middle at cx, its bottom at bottom: a coloured spine down its left edge for its
    severity, the text left-aligned and wrapped, so it grows in height; a close cross at its right on
    every one but the lost connection's (closable False), whose text takes its room. One that goes
    by itself has a ring round its cross showing the time left (left:
    0..1). Returns its top."""
    room = w - SPINE - 2 * PAD - (CLOSE if closable else 0)
    ls = lines_of(text, room)
    h = 18 * len(ls) + 2 * 12
    x, y = cx - w / 2, bottom - h
    colour = L.ERROR if error else L.DIM
    out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7" fill="#16181b"/>')
    # the spine: the left edge, the toast's whole height, rounded with the toast on its left
    out.append(f'<path d="M{x + 7},{y} H{x + SPINE} V{y + h} H{x + 7} Q{x},{y + h} {x},{y + h - 7} V{y + 7} Q{x},{y} {x + 7},{y} Z" fill="{colour}"/>')
    for i, l in enumerate(ls):
        out.append(f'<text x="{x + SPINE + PAD}" y="{y + 12 + 13 + i * 18}" font-family="{L.SANS}" font-size="12" fill="{L.TEXT}">{L.esc(l)}</text>')
    cx2, cy2 = x + w - PAD - 6, y + 12 + 9
    if closable: out.append(f'<path d="M{cx2 - 3.5},{cy2 - 3.5} L{cx2 + 3.5},{cy2 + 3.5} M{cx2 + 3.5},{cy2 - 3.5} L{cx2 - 3.5},{cy2 + 3.5}" stroke="{L.DIM}" stroke-width="1.6" stroke-linecap="round"/>')
    if left is not None:  # the time left: a ring round the cross, its arc shrinking as time goes
        import math
        r = 9
        out.append(f'<circle cx="{cx2}" cy="{cy2}" r="{r}" fill="none" stroke="{L.LINE}" stroke-width="2"/>')
        a = 2 * math.pi * left
        ex, ey = cx2 + r * math.sin(a), cy2 - r * math.cos(a)
        large = 1 if left > .5 else 0
        out.append(f'<path d="M{cx2},{cy2 - r} A{r},{r} 0 {large} 1 {ex:.2f},{ey:.2f}" fill="none" stroke="{L.DIM}" stroke-width="2" stroke-linecap="round"/>')
    if hover:
        L.cursor(x + w * .6, y + h / 2, out)
    return y


def viewport(out, x, y, w, h):
    out.append(f'<defs><clipPath id="vp{y}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath></defs>')
    out.append(f'<g clip-path="url(#vp{y})">')
    # the graph's room lit (UI-ENGINE-LIGHT-01)
    L.lit(out, x, y, w, h, f'vp{y}')
    L.scene(x, y + 10, out, **L.GRAPH)
    L.GROUND = L.BG
    out.append('</g>')


out = ['HEAD', '<defs><filter id="desat" filterUnits="userSpaceOnUse" x="-50" y="-50" width="4000" height="20000"><feColorMatrix type="saturate" values="0"/></filter><marker id="arr" markerWidth="8" '
       f'markerHeight="8" refX="6" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="{L.DIM}"/></marker></defs>', 'GROUND']
out.append(f'<text x="30" y="38" font-family="{L.MONO}" font-size="13" fill="#d99a3c" letter-spacing="1">PATCHCORD · MESSAGES · MOCKUP</text>')
y = 60
VH = 420
NOTE = ("In ~/.config/patchcord/config.toml, undo.steps = -5 can't be used: it must be a whole "
        "number from 1. Patchcord uses 100 until you change it.")
GONE = ("Can't undo the last change: WH-1000XM4 playback_FL is no longer in PipeWire. The change "
        "is taken off the undo list.")
LOST = ("Patchcord lost its connection to PipeWire: connection error. What is shown is as it was "
        "then, and changes can't be made until it connects again; it tries every 3 s.")
# connected again after a loss: a notice that can come after errors the user's own doing made
BACK = "Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made."
# PipeWire's words as it gives them, refusing a link the client may not make (1.6.9:
# module-link-factory.c, error_create_link; impl-link.c, error_link_not_allowed, -EPERM)
LONG = ("PipeWire didn't make the link from Firefox output_FL to USB Audio Device Analog Stereo "
        "playback_FL: link-factory: can't link ports 76 and 67: Operation not permitted.")
for title, ww, toasts in (
        ('1 · A NOTICE: GOES BY ITSELF, A RING ROUND ITS CROSS SHOWING THE TIME LEFT; THE CROSS CLOSES IT SOONER', 1448,
         [(NOTE, False, False, .55)]),
        ('2 · AN ERROR: NO RING, IT STAYS TILL CLOSED; THE SPINE\'S COLOUR SAYS ITS SEVERITY', 1448,
         [(GONE, True, False, None)]),
        ('3 · SEVERAL, THE NEWEST AT THE BOTTOM; ONE WIDTH FOR ALL; A LONG ONE GROWS IN HEIGHT', 1448,
         [(GONE, True, False, None), (LONG, True, False, None), (BACK, False, False, .8)]),
        ('4 · A NARROWER WINDOW: THE TOASTS NARROWER WITH IT, THE TEXT ON MORE LINES', 900,
         [(LONG, True, False, None), (BACK, False, False, .3)]),
        ('5 · THE CONNECTION TO PIPEWIRE LOST: NO CROSS, IT CAN\'T BE CLOSED; IT GOES ONCE CONNECTED AGAIN', 1448,
         [(GONE, True, False, None), (LOST, True, False, None, False)])):
    out.append(f'<rect x="20" y="{y}" width="1480" height="{VH + 50}" rx="8" fill="{L.PANEL}" stroke="{L.LINE}"/>')
    out.append(f'<text x="36" y="{y + 22}" font-family="{L.MONO}" font-size="10" fill="#d99a3c" letter-spacing="1">{L.esc(title)}</text>')
    viewport(out, 36, y + 36, ww, VH)
    bottom = y + 36 + VH - 16
    tw = toast_width(ww)
    for t in reversed(toasts):
        top = toast(out, 36 + ww / 2, bottom, tw, *t)
        bottom = top - 8
    y += VH + 70
width = 1520
out.append('</svg>')
out[0] = f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">'
out[2] = f'<rect width="{width}" height="{y}" fill="{L.BG}"/>'
open(os.path.join(HERE, 'messages.svg'), 'w').write('\n'.join(out))
subprocess.run(['rsvg-convert', '-z', '1.5', '-o', os.path.join(HERE, 'messages.png'), os.path.join(HERE, 'messages.svg')], check=True)
