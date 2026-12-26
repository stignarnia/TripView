"""Draws every plane of the table in one run. mine/venv/bin/python svg/gen.py"""
import sys, pathlib, time
H = pathlib.Path(__file__).parent; sys.path.insert(0, str(H / 'a320')); import family, ita, easyjet, alitalia
TABLE = [("A319", alitalia, "EI-IMG", "2018-05-22", False)] + [("A320", easyjet, "OE-ICD", "2023-09-25", True)] + [('A320', ita, 'EI-DTN', '2025-05-13', False)] + [('A319', ita, r, d, False) for r, d in (('EI-IMB', '2023'), ('EI-IMX', '2022-11-16'))]  # EI-IMW has the Lufthansa Group line behind; EI-IME, EI-IMG and EI-IMJ wear Alitalia's colours of 2015
out = H.parent / 'gen'; out.mkdir(exist_ok=True); t = time.time()
for kind, livery, reg, day, shark in TABLE: (out / f'{reg}-{day}.svg').write_text(family.draw(kind, livery, reg, shark))
print(len(TABLE), 'planes in', round(time.time() - t, 2), 's')
