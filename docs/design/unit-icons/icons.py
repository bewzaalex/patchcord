# An icon of its own for each device Patchcord makes (2026-12-01): its paint (ADR 0037) tells it
# apart only beside other paints; an icon printed by its name (silkscreen, the name's ink) says
# which of Patchcord's devices it is at a glance, as a pedal's or a synth's front does.
#
#   WAVEMAKER  a sine: what it makes
#   AMBIENCE   hills and a sun: nature's sound
#   DENOISE    a noisy line, a filter, a clean one
#   ON AIR     a microphone, sending
#   MIMIC      a mask: a voice of another
#
#   A  the icon after the name, its height the name's capitals'
#   B  the icon at the name row's right end, over the screen's right edge
#   C  the icon before the name, at the screen's left edge, the name after it (chosen 2026-12-01)
#
#   MIMIC's mask (a face's outline, its eyes and a smile) read as a shield or a smiley: three
#   more (2026-12-01): 1 the theatre's two masks, 2 a masquerade's mask, 3 a parrot's head (it
#   speaks in another's voice)
#
#   The masquerade's mask chosen, but drawn otherwise (2026-12-01): A a cat-eye mask, B on a
#   stick, C with its ribbons, D the cat-eye solid, its eyes cut out
#
#   A mask as a face, then (2026-12-01): the face's oval, almond eyes, its features calm (the
#   first one's smile made it a smiley): E eyes, nose and lips, F with its ribbons, G eyes
#   alone, H solid, its eyes and lips cut out
#
#   The theatre's masks after all, as a theatre's icon draws them (2026-12-01): a big mask in
#   front, laughing (its eyes arcs, its mouth a crescent), the other behind it, turned away, its
#   top and its side peeking out: I the two, J the front one alone
#
#   I and J read badly (a wavy shield, a filled mouth): drawn again (2026-12-01), the front mask
#   rounder and bigger, its mouth an outlined crescent, the back one sad and turned away: K its
#   top peeking over the front one's, L turned further, its side out
#
#   K and L too fine at the name's size, a smudge (2026-12-01): drawn simpler, the back mask its
#   outline alone, the front one's eyes and smile three arcs, bigger and bolder than the other
#   icons: M 15 high, its line 1.3; N 17 high, its line 1.4
#
#   One mask, not two, and even (2026-12-01): its two sides alike, a rounded top, a chin; its
#   eyes and smile three arcs: O 15 high, its line 1.3
#
#   No mask after all (2026-12-01): a voice made another's, said otherwise: P a speech bubble,
#   a wave in it turning jagged; Q two speech bubbles, one behind the other; R lips; S a head,
#   waves from its mouth
#
#   python3 icons.py   (writes icons.png: the five icons large; a.png, b.png and c.png: the five
#   devices in their paints, each with its icon; mimic.png: MIMIC's three, large and on it;
#   masks.png: its masks, so; faces.png: its faces, so;
#   theatre.png: the theatre's masks, so;
#   theatre-2.png: drawn again;
#   theatre-3.png: simpler;
#   mask.png: one, even;
#   voice.png: no mask)
import os
import subprocess
import sys

from PIL import ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "unit-paint"))
import paint  # noqa: E402

d = paint.d

# (each in a 16 × 16 box, strokes only, round ends)
ICONS = {
    "wavemaker": '<path d="M1,8 C3.5,0.5 5.5,0.5 8,8 S12.5,15.5 15,8"/>',
    "ambience": '<path d="M1,14 L6,6 L9,10.5 L11,8 L15,14 Z"/><circle cx="12" cy="3.6" r="1.8"/>',
    "denoise": '<path d="M1,8 L2,4.5 L3,11.5 L4,5 L5,11 L6,8"/><path d="M8.5,2.5 V13.5"/>'
               '<path d="M10.5,8 Q12.75,2.5 15,8"/>',
    "on-air": '<rect x="6" y="1.5" width="4" height="7.5" rx="2"/><path d="M4,7 A4,4 0 0 0 12,7"/>'
              '<path d="M8,11 V14.5 M5.5,14.5 H10.5"/><path d="M2.2,3.2 Q0.6,6 2.2,8.8 M13.8,3.2 Q15.4,6 13.8,8.8"/>',
    "mimic": '<path d="M2,2.5 Q8,0.5 14,2.5 Q14.5,11 8,15 Q1.5,11 2,2.5 Z"/>'
             '<path d="M4.3,6.8 Q5.6,5.6 6.9,6.8 Q5.6,8 4.3,6.8 Z M9.1,6.8 Q10.4,5.6 11.7,6.8 Q10.4,8 9.1,6.8 Z" fill="currentColor"/>'
             '<path d="M5.3,10.8 Q8,13 10.7,10.8"/>',
}
# MIMIC's three more (the first in front of the second: it is filled with the paint)
MIMICS = {
    "mimic-masks": '<g transform="translate(0.5,0.5)"><path d="M0.5,1.5 Q5,0 9.5,1.5 Q9.8,8 5,11 Q0.2,8 0.5,1.5 Z"/>'
                   '<path d="M2.6,5 L4,4.3 M6,4.3 L7.4,5 M3.3,8.2 Q5,6.9 6.7,8.2"/></g>'
                   '<g transform="translate(5.5,4.5)"><path d="M0.5,1.5 Q5,0 9.5,1.5 Q9.8,8 5,11 Q0.2,8 0.5,1.5 Z" fill="PAINT"/>'
                   '<path d="M2.6,4.3 L4,5 M6,5 L7.4,4.3 M3.3,6.9 Q5,8.6 6.7,6.9"/></g>',
    "mimic-domino": '<path d="M1,6.5 Q1,3.5 4.2,3.5 Q6.6,3.5 8,5.2 Q9.4,3.5 11.8,3.5 Q15,3.5 15,6.5 Q15,10.4 11.6,10.8 '
                    'Q9,11 8,9.3 Q7,11 4.4,10.8 Q1,10.4 1,6.5 Z"/>'
                    '<ellipse cx="4.9" cy="7" rx="1.8" ry="1.1"/><ellipse cx="11.1" cy="7" rx="1.8" ry="1.1"/>',
    "mimic-parrot": '<path d="M5,15 Q2.5,11 3.5,7 Q4.5,2 9,1.8 Q13.4,1.8 14.6,5.6 Q15.4,8.6 13.6,10.4 Q13.6,8.4 11.8,8 '
                    'Q11,10.5 9,12 Q8,13.6 8.5,15"/><circle cx="9.6" cy="5" r="0.9" fill="currentColor"/>'
                    '<path d="M11.8,8 Q12.6,6.4 14.6,5.6"/>',
}
# the masquerade's mask, drawn otherwise
MIMICS.update({
    "mask-cat": '<path d="M0.8,4 Q4,5 8,6.8 Q12,5 15.2,4 Q15.4,9 12.6,11.2 Q10,12.4 8,10.2 Q6,12.4 3.4,11.2 Q0.6,9 0.8,4 Z"/><path d="M3.2,8 Q4.8,6.6 6.4,8.2 Q4.8,9.2 3.2,8 Z M12.8,8 Q11.2,6.6 9.6,8.2 Q11.2,9.2 12.8,8 Z"/>',
    "mask-stick": '<path d="M1,3.5 Q4,4.2 8,5.6 Q12,4.2 15,3.5 Q15,8 12.4,9.6 Q10,10.6 8,8.8 Q6,10.6 3.6,9.6 Q1,8 1,3.5 Z"/>'
                  '<path d="M3.3,6.9 Q4.8,5.7 6.3,7.1 Q4.8,8 3.3,6.9 Z M12.7,6.9 Q11.2,5.7 9.7,7.1 Q11.2,8 12.7,6.9 Z"/>'
                  '<path d="M12.6,9.5 L14.8,15.2"/>',
    "mask-ribbons": '<path d="M3,6.5 Q3,4 5.4,4 Q7.2,4 8,5.4 Q8.8,4 10.6,4 Q13,4 13,6.5 Q13,9.6 10.4,9.8 Q8.7,9.9 8,8.6 '
                    'Q7.3,9.9 5.6,9.8 Q3,9.6 3,6.5 Z"/>'
                    '<ellipse cx="5.6" cy="6.8" rx="1.2" ry="0.8"/><ellipse cx="10.4" cy="6.8" rx="1.2" ry="0.8"/>'
                    '<path d="M3,6.2 Q1.5,8 0.8,11.5 M3.2,7.2 Q2.6,9.5 2.6,12.5 M13,6.2 Q14.5,8 15.2,11.5 M12.8,7.2 Q13.4,9.5 13.4,12.5"/>',
    "mask-solid": '<path d="M0.8,4 Q4,5 8,6.8 Q12,5 15.2,4 Q15.4,9 12.6,11.2 Q10,12.4 8,10.2 Q6,12.4 3.4,11.2 Q0.6,9 0.8,4 Z M3.2,8 Q4.8,6.6 6.4,8.2 Q4.8,9.2 3.2,8 Z M12.8,8 Q11.2,6.6 9.6,8.2 Q11.2,9.2 12.8,8 Z" fill="currentColor" fill-rule="evenodd"/>',
})
# a mask as a face
MIMICS.update({
    "face": '<path d="M8,0.8 C12.2,0.8 13.8,3.8 13.6,7.6 C13.4,11.8 10.8,15.2 8,15.2 C5.2,15.2 2.6,11.8 2.4,7.6 C2.2,3.8 3.8,0.8 8,0.8 Z"/><path d="M4.4,6.6 Q5.7,5.5 7,6.6 Q5.7,7.5 4.4,6.6 Z M9,6.6 Q10.3,5.5 11.6,6.6 Q10.3,7.5 9,6.6 Z"/><path d="M8,7.2 L7.4,10 Q8,10.5 8.6,10 M6.4,12.2 Q8,12.9 9.6,12.2"/>',
    "face-ribbons": '<path d="M8,0.8 C12.2,0.8 13.8,3.8 13.6,7.6 C13.4,11.8 10.8,15.2 8,15.2 C5.2,15.2 2.6,11.8 2.4,7.6 C2.2,3.8 3.8,0.8 8,0.8 Z"/><path d="M4.4,6.6 Q5.7,5.5 7,6.6 Q5.7,7.5 4.4,6.6 Z M9,6.6 Q10.3,5.5 11.6,6.6 Q10.3,7.5 9,6.6 Z"/><path d="M8,7.2 L7.4,10 Q8,10.5 8.6,10 M6.4,12.2 Q8,12.9 9.6,12.2"/>'
                    '<path d="M2.4,6 Q0.7,8 0.6,11.2 M13.6,6 Q15.3,8 15.4,11.2"/>',
    "face-eyes": '<path d="M8,0.8 C12.2,0.8 13.8,3.8 13.6,7.6 C13.4,11.8 10.8,15.2 8,15.2 C5.2,15.2 2.6,11.8 2.4,7.6 C2.2,3.8 3.8,0.8 8,0.8 Z"/><path d="M4.4,6.6 Q5.7,5.5 7,6.6 Q5.7,7.5 4.4,6.6 Z M9,6.6 Q10.3,5.5 11.6,6.6 Q10.3,7.5 9,6.6 Z"/>',
    "face-solid": '<path d="M8,0.8 C12.2,0.8 13.8,3.8 13.6,7.6 C13.4,11.8 10.8,15.2 8,15.2 C5.2,15.2 2.6,11.8 2.4,7.6 C2.2,3.8 3.8,0.8 8,0.8 Z M4.4,6.6 Q5.7,5.5 7,6.6 Q5.7,7.5 4.4,6.6 Z M9,6.6 Q10.3,5.5 11.6,6.6 Q10.3,7.5 9,6.6 Z M6.4,12 Q8,13.1 9.6,12 Q8,12.6 6.4,12 Z" fill="currentColor" fill-rule="evenodd"/>',
})
# the theatre's masks, as its icon draws them (the front one filled with the paint, over the other)
MIMICS.update({
    "theatre": '<g transform="rotate(-24 8 8) translate(-3.4,0.6) scale(0.92)"><path d="M4.2,3 Q6.8,1.4 9.6,2.4 Q12.6,1.4 15.2,3 Q15.8,10.2 10.8,14.6 Q9.6,15.5 8.4,14.6 Q3.6,10.6 4.2,3 Z"/><path d="M5.9,6.2 Q7.3,7.8 8.7,6.2 M10.5,6.2 Q11.9,7.8 13.3,6.2 M7,12 Q9.7,9.8 12.4,12"/></g>'
               '<path d="M4.2,3 Q6.8,1.4 9.6,2.4 Q12.6,1.4 15.2,3 Q15.8,10.2 10.8,14.6 Q9.6,15.5 8.4,14.6 Q3.6,10.6 4.2,3 Z" fill="PAINT"/><path d="M5.9,6.9 Q7.3,5.3 8.7,6.9 M10.5,6.9 Q11.9,5.3 13.3,6.9"/><path d="M6.1,9.2 Q9.7,10.5 13.3,9.2 Q12.3,12.7 9.7,12.7 Q7.1,12.7 6.1,9.2 Z" fill="currentColor"/>',
    "theatre-one": '<g transform="translate(-1.7,0)"><path d="M4.2,3 Q6.8,1.4 9.6,2.4 Q12.6,1.4 15.2,3 Q15.8,10.2 10.8,14.6 Q9.6,15.5 8.4,14.6 Q3.6,10.6 4.2,3 Z"/><path d="M5.9,6.9 Q7.3,5.3 8.7,6.9 M10.5,6.9 Q11.9,5.3 13.3,6.9"/><path d="M6.1,9.2 Q9.7,10.5 13.3,9.2 Q12.3,12.7 9.7,12.7 Q7.1,12.7 6.1,9.2 Z" fill="currentColor"/></g>',
})
# drawn again
MIMICS.update({
    "theatre-k": '<g transform="translate(-3.6,0) rotate(-20 10 9)"><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z"/><path d="M6.6,6.2 Q7.7,7.8 8.8,6.2 M11,6.2 Q12.2,7.8 13.4,6.2 M7.6,12.4 Q10.2,10.4 12.8,12.4"/></g><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z" fill="PAINT"/><path d="M6.6,7 Q7.7,5.4 8.8,7 M11,7 Q12.2,5.4 13.4,7"/><path d="M6.8,9.4 Q10.2,10.8 13.6,9.4 Q12.8,12.8 10,12.8 Q7.4,12.6 6.8,9.4 Z"/>',
    "theatre-l": '<g transform="translate(-3.6,1.6) rotate(-32 10 9)"><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z"/><path d="M6.6,6.2 Q7.7,7.8 8.8,6.2 M11,6.2 Q12.2,7.8 13.4,6.2 M7.6,12.4 Q10.2,10.4 12.8,12.4"/></g><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z" fill="PAINT"/><path d="M6.6,7 Q7.7,5.4 8.8,7 M11,7 Q12.2,5.4 13.4,7"/><path d="M6.8,9.4 Q10.2,10.8 13.6,9.4 Q12.8,12.8 10,12.8 Q7.4,12.6 6.8,9.4 Z"/>',
})
# simpler, bigger, bolder
MIMICS.update({"theatre-m": '<g transform="translate(-3.6,0) rotate(-20 10 9)"><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z"/></g><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z" fill="PAINT"/><path d="M6.8,7 Q7.8,5.6 8.8,7 M11,7 Q12,5.6 13,7 M7,10 Q10.2,13.4 13.4,10"/>', "theatre-n": '<g transform="translate(-3.6,0) rotate(-20 10 9)"><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z"/></g><path d="M5,3.2 C6.8,1.8 8.4,2.6 9.6,2.6 C11.4,2.6 13.6,1.8 15.2,3.4 C15.8,7.6 14.6,12 11.2,14.4 C9.6,15.4 7.6,15 6.6,13.4 C4.8,10.6 4.4,6.8 5,3.2 Z" fill="PAINT"/><path d="M6.8,7 Q7.8,5.6 8.8,7 M11,7 Q12,5.6 13,7 M7,10 Q10.2,13.4 13.4,10"/>'})
# one mask, even
MIMICS["mask-one"] = '<path d="M2.5,3 C5,1.4 11,1.4 13.5,3 C14.3,9 11.6,14.7 8,14.9 C4.4,14.7 1.7,9 2.5,3 Z"/><path d="M4.4,7.2 Q5.6,5.6 6.8,7.2 M9.2,7.2 Q10.4,5.6 11.6,7.2 M5,10.2 Q8,13.2 11,10.2"/>'
LOOK_ONE = {"mask-one": (15.0, 1.3)}
# no mask
MIMICS.update({
    "voice-bubble": '<path d="M2.5,2 H13.5 Q15,2 15,3.5 V10 Q15,11.5 13.5,11.5 H7 L3.6,14.6 V11.5 H2.5 Q1,11.5 1,10 V3.5 Q1,2 2.5,2 Z"/><path d="M3.4,6.8 Q4.6,4.2 5.8,6.8 Q7,9.4 8.2,6.8 L9.4,4.6 L10.6,9 L11.8,4.6 L12.8,6.8"/>',
    "voice-two": '<path d="M5.5,1.5 H13.6 Q15,1.5 15,2.9 V7.6 Q15,9 13.6,9 H12.6 V11.4 L10,9"/><path d="M2.4,5.5 H10.6 Q12,5.5 12,6.9 V11.6 Q12,13 10.6,13 H6 L3.4,15 V13 H2.4 Q1,13 1,11.6 V6.9 Q1,5.5 2.4,5.5 Z" fill="PAINT"/>',
    "voice-lips": '<path d="M1,8 Q3.5,3.6 6.2,4.2 Q7.3,4.5 8,5.4 Q8.7,4.5 9.8,4.2 Q12.5,3.6 15,8 Q11.8,12.6 8,12.6 Q4.2,12.6 1,8 Z"/><path d="M1,8 Q4.5,8.8 8,8.2 Q11.5,8.8 15,8"/>',
    "voice-head": '<path d="M9,15 V12.4 H7.2 Q6,12.4 6,11.2 V9.6 L4.6,9 L6,6.4 Q6,1.6 10.4,1.4 Q14.6,1.4 15,5.6 Q15.2,8.6 13,10.4 V15"/><path d="M3,6.6 Q2,8.2 3,9.8 M1,5.2 Q-0.6,8.2 1,11.2"/>',
})
VOICE = ['voice-bubble', 'voice-two', 'voice-lips', 'voice-head']
THEATRE_3 = ["theatre-m", "theatre-n"]
LOOK = {"theatre-m": (15.0, 1.3), "theatre-n": (17.0, 1.4)}  # (an icon's height, its line) where not SIZE's
LOOK.update(LOOK_ONE)
THEATRE_2 = ["theatre-k", "theatre-l"]
THEATRE = ["theatre", "theatre-one"]
FACES = ["face", "face-ribbons", "face-eyes", "face-solid"]
MASKS = ["mask-cat", "mask-stick", "mask-ribbons", "mask-solid"]
MIMIC_NAMES = {"mask-cat": "A · CAT-EYE", "mask-stick": "B · ON A STICK", "mask-ribbons": "C · RIBBONS", "mask-solid": "D · SOLID",
               "mimic-masks": "1 · THEATRE MASKS", "mimic-domino": "2 · MASQUERADE", "mimic-parrot": "3 · PARROT"}
MIMIC_NAMES.update({"voice-bubble": "P · BUBBLE", "voice-two": "Q · TWO BUBBLES", "voice-lips": "R · LIPS",
                    "voice-head": "S · HEAD"})
MIMIC_NAMES.update({"mask-one": "O · ONE MASK"})
MIMIC_NAMES.update({"theatre-m": "M · 15, LINE 1.3", "theatre-n": "N · 17, LINE 1.4"})
MIMIC_NAMES.update({"theatre-k": "K · TOP OUT", "theatre-l": "L · SIDE OUT"})
MIMIC_NAMES.update({"theatre": "I · TWO MASKS", "theatre-one": "J · ONE MASK"})
MIMIC_NAMES.update({"face": "E · FACE", "face-ribbons": "F · RIBBONS", "face-eyes": "G · EYES ALONE", "face-solid": "H · SOLID"})
NAMES = {"wavemaker": "WAVEMAKER", "ambience": "AMBIENCE", "denoise": "DENOISE", "on-air": "ON AIR", "mimic": "MIMIC"}
# (their paints as the code has them: face::fin)
PAINTS = {"wavemaker": "#3a3f46", "ambience": "#2c2540", "denoise": "#1a3340", "on-air": "#3d1a1c", "mimic": "#262446"}
INK = "#f3f4f5"                     # the name's
SIZE = 12.0                         # the icon's height: the name's capitals' and a little
FONT = ImageFont.truetype("/usr/share/fonts/noto/NotoSans-Bold.ttf", 140)


def name_width(name):
    """the name's width as ident_svg prints it (Noto Sans bold 14, letter-spacing 0.3)"""
    return FONT.getlength(name) / 10 + 0.3 * (len(name) - 1)


def icon(kind, x, y, size=SIZE, ink=INK, line=1.125):
    k = size / 16
    art = MIMICS[kind].replace("PAINT", PAINTS["mimic"]) if kind in MIMICS else ICONS[kind]
    return (f'<g transform="translate({x:.2f},{y:.2f}) scale({k:.4f})" fill="none" stroke="{ink}" color="{ink}" '
            f'stroke-width="{line / k:.2f}" stroke-linecap="round" stroke-linejoin="round">{art}</g>')


GAP = 6.0                           # C: between the icon and the name


def placed(kind, name, place):
    lx, _, lw, _ = d.LCD
    size, line = LOOK.get(kind, (SIZE, 1.125))
    y = 23 - 10.2 - (size - 10.2) / 2          # centred on the name's capitals (baseline 23)
    if place == "a":
        return icon(kind, lx + name_width(name) + 7, y, size, line=line)
    if place == "c":
        return icon(kind, lx, y, size, line=line)
    return icon(kind, lx + lw - size, y, size, line=line)


def with_icon(ident, lines, kind, name, place):
    """the ident with its icon; C moves the name after it"""
    s = ident(lines)
    if place == "c":
        s = s.replace('<text x="38.00" y="23.00"', f'<text x="{d.LCD[0] + LOOK.get(kind, (SIZE,))[0] + GAP:.2f}" y="23.00"', 1)
    return s + placed(kind, name, place)


def sheet(place, kinds=None, out=None, title=None):
    ident, black = d.ident_svg, d.BLACK
    rows = []
    for kind in kinds or NAMES:
        unit = "mimic" if kind in MIMICS else kind
        d.ident_svg = lambda lines, kind=kind, unit=unit: with_icon(ident, lines, kind, NAMES[unit], place)
        d.BLACK = PAINTS[unit]
        src = paint.render(unit, place)
        dst = os.path.join(HERE, f".{kind}.png")
        os.replace(src, dst)
        rows.append((dst, paint.png_size(dst)))
    d.ident_svg, d.BLACK = ident, black
    width, y, parts = 1600.0, 0.0, []
    for path, (w, h) in rows:
        hh = h * width / w
        parts.append(f'<image href="{path}" x="0" y="{y}" width="{width}" height="{hh:.1f}"/>')
        y += hh + 10
    title = title or {"a": "A · the icon after the name", "b": "B · the icon at the name row's right end",
                      "c": "C · the icon before the name"}[place]
    write(out or place, width, y + 40, f'<text x="8" y="28" font-family="Noto Sans" font-weight="bold" font-size="20" fill="#e6e7e8">{title}</text>'
          f'<g transform="translate(0,40)">{"".join(parts)}</g>')
    for path, _ in rows:
        os.remove(path)


def close_up():
    """the five icons large, each on its paint, its name under it"""
    parts = []
    for k, kind in enumerate(NAMES):
        x = 20 + k * 210
        parts.append(f'<rect x="{x}" y="20" width="190" height="200" rx="6" fill="{PAINTS[kind]}"/>')
        parts.append(icon(kind, x + 45, 40, 100))
        parts.append(f'<text x="{x + 95}" y="196" font-family="Noto Sans" font-weight="bold" font-size="18" '
                     f'letter-spacing="0.4" fill="{INK}" text-anchor="middle">{NAMES[kind]}</text>')
    write("icons", 1070, 240, "".join(parts))


def write(out, w, h, inner):
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h:.0f}" viewBox="0 0 {w} {h:.0f}">'
           f'<rect width="{w}" height="{h:.0f}" fill="#17181a"/>{inner}</svg>')
    p = os.path.join(HERE, f"{out}.svg")
    with open(p, "w") as fh:
        fh.write(svg)
    subprocess.run(["rsvg-convert", "-o", os.path.join(HERE, f"{out}.png"), p], check=True)
    os.remove(p)


def mimics(kinds, out):
    """MIMIC's icons `kinds`: large on its paint, then on its face (C), as `out`.png"""
    parts = []
    for k, kind in enumerate(kinds):
        x = 20 + k * 210
        parts.append(f'<rect x="{x}" y="20" width="190" height="200" rx="6" fill="{PAINTS["mimic"]}"/>')
        parts.append(icon(kind, x + 45, 40, 100))
        parts.append(f'<text x="{x + 95}" y="196" font-family="Noto Sans" font-weight="bold" font-size="16" '
                     f'letter-spacing="0.4" fill="{INK}" text-anchor="middle">{MIMIC_NAMES[kind]}</text>')
    write(".mimic-large", 20 + 210 * len(kinds), 240, "".join(parts))
    sheet("c", kinds, ".mimic-faces", "MIMIC on its face (C)")
    large, faces = os.path.join(HERE, ".mimic-large.png"), os.path.join(HERE, ".mimic-faces.png")
    (lw, lh), (fw, fh) = paint.png_size(large), paint.png_size(faces)
    write(out, fw, lh + fh, f'<image href="{large}" width="{lw}" height="{lh}"/>'
          f'<image href="{faces}" y="{lh}" width="{fw}" height="{fh}"/>')
    os.remove(large)
    os.remove(faces)


if __name__ == "__main__":
    close_up()
    sheet("a")
    sheet("b")
    sheet("c")
    mimics(["mimic-masks", "mimic-domino", "mimic-parrot"], "mimic")
    mimics(MASKS, "masks")
    mimics(FACES, "faces")
    mimics(THEATRE, "theatre")
    mimics(THEATRE_2, "theatre-2")
    mimics(THEATRE_3, "theatre-3")
    mimics(["mask-one"], "mask")
    mimics(VOICE, "voice")
