"""The README's screenshots, drawn without a window on the showcase graph (tools/showcase.py) by
the same renderer as Patchcord, so taking them again gives the same pictures. Needs Pillow and
what the tests need. Run from the repository's root:
python3 -I tools/screenshots.py → docs/screenshots/*.png"""
import os, subprocess, sys
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
OUT = os.path.join(ROOT, 'docs', 'screenshots')
PPM = os.path.join(ROOT, 'target', 'screenshot.ppm')

# a window 1600 × 1000, drawn at a scale of 2
SIZE, SCALE = '3200x2000', '2'

SHOTS = {
    'engine': {},
    'inspector': {'PICTURE_SELECT': 'node:40', 'PICTURE_INSPECT': 'info'},
    'under-the-hood': {'PICTURE_UTH': 'objects'},
}

os.makedirs(OUT, exist_ok=True)
for name, env in SHOTS.items():
    run_env = dict(os.environ, PICTURE_GRAPH='showcase', PICTURE_SIZE=SIZE, PICTURE_SCALE=SCALE,
                   PICTURE_OUT=PPM, **env)
    done = subprocess.run(['cargo', 'test', '-q', '--release', '--test', 'ui_engine_picture', '--', '--ignored'],
                          cwd=ROOT, env=run_env, capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f'{name}: {done.stdout}{done.stderr}')
    Image.open(PPM).save(os.path.join(OUT, f'{name}.png'), optimize=True)
    os.remove(PPM)
    print(f'docs/screenshots/{name}.png')
