"""Compare A320 SVG against aligned mirrored photo at 8 px/in across all 7 required pieces.
Usage: mine/venv/bin/python svg/a320/compare.py [dtn|icd|all]
"""
import sys, subprocess, pathlib
from PIL import Image, ImageOps

ROOT = pathlib.Path(__file__).resolve().parents[2]
VX, VY, VW, VH = -20, -245, 1520, 490

SPECS = {
    'dtn': {
        'tag': 'dtn',
        'stem': 'EI-DTN-2025-05-13',
        'photo': ROOT / 'refs/photos/U2-A320/EI-DTN-2025-05-13.jpg',
        'mirror': True,
        'x0': 315.0,
        'yc0': 1002.8,
        'slope': 0.0958,
        's': 0.4441,
        'bg': '#6c8ab0',
    },
    'icd': {
        'tag': 'icd',
        'stem': 'OE-ICD-2023-09-25',
        'photo': ROOT / 'refs/photos/U2-A320/OE-ICD-2023-09-25.jpg',
        'mirror': True,
        'x0': 108.0,
        'yc0': 1062.4,
        'slope': 0.0201,
        's': 0.4155,
        'bg': '#8c96a4',
    },
}

PIECES = {
    '1_nose_cockpit': (-12, -10, 225, 175),
    '2_front_door_titles': (175, -5, 455, 125),
    '3_wing_tip': (450, 10, 915, 220),
    '4_engine': (445, 105, 710, 220),
    '5_rear_door_number': (990, -5, 1230, 165),
    '6_tailplane': (1225, 0, 1490, 125),
    '7_fin': (1120, -242, 1490, 55),
}

def align(spec, z):
    im = Image.open(spec['photo']).convert('RGB')
    if spec['mirror']:
        im = ImageOps.mirror(im)
    s = spec['s']
    x0, yc0, sl = spec['x0'], spec['yc0'], spec['slope']
    a = 1.0 / (z * s)
    c = x0 + VX / s
    d = sl / (z * s)
    e = 1.0 / (z * s)
    f = yc0 + VX * sl / s + VY / s
    c -= (VY - 110) * sl / s
    return im.transform((VW * z, VH * z), Image.AFFINE, (a, -d, c, d, e, f), Image.BICUBIC)

def stack(d, p, box, z):
    q = tuple(int(v) for v in ((box[0]-VX)*z, (box[1]-VY)*z, (box[2]-VX)*z, (box[3]-VY)*z))
    w, h = q[2]-q[0], q[3]-q[1]
    m = Image.new('RGB', (w, h*2 + 8), (220, 220, 220))
    m.paste(d.crop(q), (0, 0))
    m.paste(p.crop(q), (0, h + 8))
    return m

which = sys.argv[1] if len(sys.argv) > 1 else 'all'
keys = list(SPECS.keys()) if which == 'all' else [which]
for k in keys:
    spec = SPECS[k]
    out_dir = pathlib.Path(f'/tmp/cmp8_{spec["tag"]}')
    out_dir.mkdir(parents=True, exist_ok=True)
    svg = ROOT / 'done' / f'{spec["stem"]}.svg'

    # 8 px/in pieces
    draw8_png = out_dir / 'draw8.png'
    subprocess.run(['rsvg-convert', '-w', str(VW * 8), '-b', spec['bg'], str(svg), '-o', str(draw8_png)], check=True)
    d8 = Image.open(draw8_png).convert('RGB')
    p8 = align(spec, 8)
    for name, box in PIECES.items():
        stack(d8, p8, box, 8).save(out_dir / f'{name}.png')

    # 4 px/in whole -> check.png
    w_im = Image.new('RGB', (VW, VH*2 + 8), (220, 220, 220))
    w_im.paste(d8.resize((VW, VH), Image.LANCZOS), (0, 0))
    w_im.paste(p8.resize((VW, VH), Image.LANCZOS), (0, VH + 8))
    w_im.save(out_dir / '0_whole.png')
    w_im.save(ROOT / 'done' / f'{spec["stem"]}.check.png')
    print(f'Compared {spec["stem"]} at 8 px/in -> {out_dir}/ and done/{spec["stem"]}.check.png')
