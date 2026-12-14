"""GitHub's social preview, drawn from Patchcord as it is: the name on the left, the showcase
graph (tools/showcase.py) at 1:1 on the right, drawn without a window by the same renderer as
Patchcord. Needs Pillow and what the tests need. Run from the repository's root:
python3 -I tools/social_preview.py → docs/social-preview.png
It is uploaded by hand: the repository's Settings, General, Social preview."""
import os, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
OUT = os.path.join(ROOT, 'docs', 'social-preview.png')
PPM = os.path.join(ROOT, 'target', 'social-preview.ppm')
# the tests' fonts, which the picture beside it is drawn in too
FONTS = os.path.join(ROOT, 'tests', 'fonts')
ICON = os.path.join(ROOT, 'design', 'integration', 'desktop', 'icon.png')

# spec/tokens.md: background, text, text-dim, area-line
BACKGROUND, TEXT, TEXT_DIM, AREA_LINE = '#1d1f23', '#e3e5e8', '#8b9098', '#3a3e46'

# drawn at a scale of 2, then made GitHub's 1280 × 640
W, H = 2560, 1280
TOOLBAR = 50            # the toolbar and its line at a scale of 2, cut off the top
SPLIT = 1000            # where the graph begins
NAME, TAGLINE = 'Patchcord', 'A PipeWire patchbay for Linux'
NAME_SIZE, TAGLINE_SIZE, ICON_SIZE = 150, 58, 210
LEFT, BASELINE = 120, 600

env = dict(os.environ, PICTURE_GRAPH='showcase', PICTURE_SIZE=f'{W}x{H + 64}', PICTURE_SCALE='2',
           PICTURE_ZOOM='1', PICTURE_OUT=PPM)
done = subprocess.run(['cargo', 'test', '-q', '--release', '--test', 'ui_engine_picture', '--', '--ignored'],
                      cwd=ROOT, env=env, capture_output=True, text=True)
if done.returncode != 0:
    sys.exit(f'{done.stdout}{done.stderr}')
graph = Image.open(PPM).convert('RGB').crop((0, TOOLBAR, W - SPLIT, TOOLBAR + H))
os.remove(PPM)

picture = Image.new('RGB', (W, H), BACKGROUND)
picture.paste(graph, (SPLIT, 0))
draw = ImageDraw.Draw(picture)
draw.line([(SPLIT, 0), (SPLIT, H)], fill=AREA_LINE, width=2)

icon = Image.open(ICON).convert('RGBA').resize((ICON_SIZE, ICON_SIZE), Image.LANCZOS)
picture.paste(icon, (LEFT, int(BASELINE - NAME_SIZE * 1.7)), icon)
draw.text((LEFT, BASELINE), NAME, fill=TEXT,
          font=ImageFont.truetype(os.path.join(FONTS, 'Inter-SemiBold.ttf'), NAME_SIZE))
draw.text((LEFT, BASELINE + NAME_SIZE * 1.25), TAGLINE, fill=TEXT_DIM,
          font=ImageFont.truetype(os.path.join(FONTS, 'Inter-Regular.ttf'), TAGLINE_SIZE))

picture.resize((W // 2, H // 2), Image.LANCZOS).save(OUT, optimize=True)
print('docs/social-preview.png')
