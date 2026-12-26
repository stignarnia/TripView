"""Compare a B738 SVG drawing against a side-on photo at 4 px/in (and nose at 8 px/in).
Creates piece PNGs and a single composite .check.png for review.
"""
import math
import os
import subprocess
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageOps

Z = 4
VX, VY, VW, VH = -14, -316, 1582, 510


def compare_tail(svg_path, photo_path, p_nose, p_tail, mirror=False, out_dir='/tmp/b738_cmp', check_png=None):
    os.makedirs(out_dir, exist_ok=True)
    draw_png = os.path.join(out_dir, 'draw.png')
    subprocess.run(['rsvg-convert', '-w', str(VW * Z), '-b', '#8fb0cf', svg_path, '-o', draw_png], check=True)
    d = Image.open(draw_png).convert('RGB')

    ph = Image.open(photo_path).convert('RGB')
    if mirror:
        w = ph.width
        ph = ImageOps.mirror(ph)
        p_nose = (w - 1 - p_nose[0], p_nose[1])
        p_tail = (w - 1 - p_tail[0], p_tail[1])

    p1, p2 = np.array(p_nose, float), np.array(p_tail, float)
    q1, q2 = np.array([0.0, 100.0]), np.array([1496.5, 53.0])
    vp, vq = p2 - p1, q2 - q1
    s = np.linalg.norm(vp) / np.linalg.norm(vq)
    ang = math.atan2(vp[1], vp[0]) - math.atan2(vq[1], vq[0])
    ca, sa = math.cos(ang), math.sin(ang)
    A, B = s * ca / Z, -s * sa / Z
    C = p1[0] + s * (ca * (VX - q1[0]) - sa * (VY - q1[1]))
    D, E = s * sa / Z, s * ca / Z
    F = p1[1] + s * (sa * (VX - q1[0]) + ca * (VY - q1[1]))
    pa = ph.transform((VW * Z, VH * Z), Image.AFFINE, (A, B, C, D, E, F), Image.BICUBIC)

    pieces = {
        'nose': (-14, -10, 240, 175),
        'front': (165, -5, 540, 170),
        'titles': (210, 10, 800, 105),
        'engine': (490, 85, 740, 192),
        'middle': (580, -65, 1045, 175),
        'rear': (980, -10, 1510, 165),
        'fin': (1110, -315, 1570, 80),
    }
    saved = {}
    for name, (a, b, c, e) in pieces.items():
        q = (int((a - VX) * Z), int((b - VY) * Z), int((c - VX) * Z), int((e - VY) * Z))
        w, h = q[2] - q[0], q[3] - q[1]
        m = Image.new('RGB', (w, h * 2 + 10), (40, 40, 40))
        m.paste(d.crop(q), (0, 0))
        m.paste(pa.crop(q), (0, h + 10))
        op = os.path.join(out_dir, f'c-{name}.png')
        m.save(op)
        saved[name] = op

    # Whole comparison sheet for .check.png (scaled cleanly to readable width)
    dw_w = d.resize((1600, int(1600 * VH / VW)), Image.LANCZOS)
    pw_w = pa.resize((1600, int(1600 * VH / VW)), Image.LANCZOS)
    # Build composite sheet: whole draw over whole photo, then 2 rows of key zoomed pieces
    pad = 12
    row_imgs = []
    for k in ('nose', 'front', 'titles', 'engine', 'middle', 'rear', 'fin'):
        im = Image.open(saved[k])
        row_imgs.append((k, im))

    # Layout: top = whole draw/photo (1600 wide), bottom = compact labeled grid of pieces
    top_h = dw_w.height * 2 + 6
    cw = 1600
    # Row 1: nose + titles + fin (scaled to height 420)
    def fit_h(im, th):
        return im.resize((max(1, int(im.width * th / im.height)), th), Image.LANCZOS)

    r1 = [fit_h(im, 400) for k, im in row_imgs if k in ('nose', 'front', 'fin')]
    r2 = [fit_h(im, 320) for k, im in row_imgs if k in ('titles', 'engine')]
    r3 = [fit_h(im, 320) for k, im in row_imgs if k in ('middle', 'rear')]
    total_h = top_h + pad + 400 + pad + 320 + pad + 320 + pad
    sheet = Image.new('RGB', (cw, total_h), (28, 30, 34))
    sheet.paste(dw_w, (0, 0))
    sheet.paste(pw_w, (0, dw_w.height + 6))
    y = top_h + pad
    for row, rh in ((r1, 400), (r2, 320), (r3, 320)):
        x = 0
        for rim in row:
            sheet.paste(rim, (x, y))
            x += rim.width + pad
        y += rh + pad
    if check_png:
        os.makedirs(os.path.dirname(check_png), exist_ok=True)
        sheet.save(check_png)
    return saved
