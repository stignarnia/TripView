"""Alitalia, pearl white, from 2015. Measured on EI-IMG at Heathrow, 22 May 2018."""
import os; import re, pathlib
from fontTools.svgLib.path import parse_path
from fontTools.pens.boundsPen import BoundsPen
from family import S, grad
from ita import text
_s = (pathlib.Path(__file__).resolve().parents[2] / 'refs/logos/alitalia_2015.svg').read_text()
LINE, DOOR, DOOR_W, NACELLE, BELLY = '#8f9398', '#9aa1a7', 1.8, ('#f7f6f3', '#ffffff', '#f1efea', '#dcdad5', '#a9abac', '#83888c'), ('#f1efea', '#dedcd7', '#b6b7b6', '#888d91')
GREEN, WHITE, RED = '#0b6238', '#f5f3ee', '#b31420'
def defs(): return grad('body', 0, 163, '#f0ede7', '#f0ede7') + grad('belly', 103, 167, *BELLY) + '<linearGradient id="fin" x1="1230" y1="-120" x2="1330" y2="-70" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#128049"/><stop offset=".5" stop-color="#0b6238"/><stop offset="1" stop-color="#0a5a33"/></linearGradient><linearGradient id="round" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#5d6b78" stop-opacity=".10"/><stop offset=".24" stop-color="#fff" stop-opacity=".10"/><stop offset=".68" stop-color="#222e3a" stop-opacity=".07"/><stop offset="1" stop-color="#17222c" stop-opacity=".28"/></linearGradient>'
def area(l, r, c):
    """Between two edges, each from top to bottom."""
    return f'<path d="M{l[0][0]},{l[0][1]}{S.smooth(l, start=False)}L{r[-1][0]},{r[-1][1]}{S.smooth(r[::-1], start=False)}z" fill="{c}"/>'
G1 = [(1188, -8), (1182.5, 0), (1148, 32), (1124, 62.5), (1093, 101), (1056, 154), (1050, 163)]
W1 = [(1252, -8), (1244, 0), (1227, 11.5), (1200.6, 42), (1159, 93), (1122, 142), (1108, 162)]
R1 = [(1272, -8), (1264.7, 0), (1242, 19.6), (1212, 54), (1183.6, 95), (1153, 137), (1137, 160)]
R2 = [(1328, -8), (1325.9, 1), (1318, 70.6), (1312.7, 95), (1306, 125)]
G2 = [(1350, -8), (1347.8, 5), (1340, 62), (1335.7, 89), (1330, 120)]
G3 = [(1399, -8), (1396.8, 7), (1394, 70), (1392, 90)]
LIGHT = [(1016, -6), (1005.3, 4.6), (963.8, 43.8), (918, 101), (906, 129.6), (897, 151), (891, 166)]
STRIPES = [([(1021, -6), (1010.6, 4.6), (970, 43.8), (924, 101), (912, 129.6), (903, 151), (897, 166)], [(1041, -6), (1030, 4.6), (990.3, 43.8), (942, 101), (932, 129.6), (921, 151), (914, 166)]), ([(1055, -6), (1044, 4.6), (1007, 43.8), (952.4, 101), (941.8, 129.6), (931, 151), (925, 166)], [(1069, -6), (1058, 4.6), (1024.7, 43.8), (971.8, 101), (955, 129.6), (943.6, 151), (937, 166)]), ([(1087, -6), (1076.7, 4.6), (1038.8, 43.8), (987.7, 101), (973.5, 129.6), (964, 151), (957, 166)], [(1097, -6), (1086.4, 4.6), (1053, 43.8), (1003.5, 101), (985, 129.6), (974.4, 151), (967, 166)]), ([(1120, -6), (1109.3, 4.6), (1072.3, 43.8), (1021, 101), (1005, 129.6), (997, 151), (990, 166)], [(1126, -6), (1115.5, 4.6), (1081, 43.8), (1031, 101), (1013, 129.6), (1005, 151), (997, 166)]), ([(1155, -6), (1144.6, 4.6), (1102, 43.8), (1053, 101), (1035, 129.6), (1027, 151), (1020, 166)], [(1158.5, -6), (1148, 4.6), (1107.6, 43.8), (1058, 101), (1040.6, 129.6), (1031.7, 151), (1024, 166)])]
def rear_paint(A):
    A(area(LIGHT, G1, '#fbfaf7'))
    for l, r in STRIPES: A(area(l, r, '#e3ddd3'))
    A(area(G1, W1, GREEN) + area(R1, R2, RED) + area(G2, G3, GREEN))
def fin(A, reg):
    A(f'<path d="M1100,8L1176,8L1182.5,0C1195,-14.6 1214,-62 1232,-83.3L1190,-41L1090,-10z" fill="{WHITE}"/><path d="M1238,6L1244,0C1256,-10 1266,-24 1276,-36.5L1313.8,-81.6L1388.5,-168L1347.8,0L1346,8z" fill="{WHITE}"/><path d="M1259,6L1264.7,0C1272,-7 1278,-13 1283.6,-19.5L1353.8,-108.6L1325.9,0L1324,8z" fill="{RED}"/>')
    A(text(reg[-2:], 1377, -208.5, 11, '#f2f5f3'))
_d = re.findall(r'<(?:path|polygon)[^>]*>', _s, re.S)
def _shape(p):
    m = re.search(r'\sd="([^"]+)"', p, re.S)
    if m: return m[1]
    n = re.findall(r'-?[\d.]+', re.search(r'points="([^"]+)"', p, re.S)[1]); return 'M' + 'L'.join(f'{a},{b}' for a, b in zip(n[::2], n[1::2])) + 'z'
PATHS = [(_shape(p), (re.search(r'fill[=:]"?(#[0-9a-fA-F]+)', p) or [0, GREEN])[1]) for p in _d]
_p = BoundsPen(None); [parse_path(d, _p) for d, _ in PATHS]; X0, Y0, X1, Y1 = _p.bounds
def logo(x, y, w, h): return f'<g transform="translate({x},{y}) scale({w/(X1-X0):.5f},{h/(Y1-Y0):.5f}) translate({-X0:.2f},{-Y0:.2f})">' + ''.join(f'<path d="{d}" fill="{c}" fill-rule="evenodd"/>' for d, c in PATHS) + '</g>'
_o = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../refs/logos/alitalia_old.svg')).read()
OLD = [(re.search(r'\sd="([^"]+)"', p)[1], '#b3202c' if 'be210c' in p else GREEN) for p in re.findall(r'<path[^>]*>', _o, re.S)]
_q = BoundsPen(None); [parse_path(d, _q) for d, _ in OLD]; O0, P0, O1, P1 = _q.bounds
def old(x, y, w): k = w/(O1-O0); return f'<g transform="translate({x},{y}) scale({k:.5f}) translate({-O0:.2f},{-P0:.2f})">' + ''.join(f'<path d="{d}" fill="{c}" fill-rule="evenodd"/>' for d, c in OLD) + '</g>'
def front_paint(A): pass
PLATE = '#efece6'
NAMES = {'EI-IMG': 'ISOLA DI PANTELLERIA', 'EI-IMJ': 'ISOLA DI CAPRERA'}   # Only where a photo shows it.
def front(A, reg):
    if reg == 'EI-IMJ':   # The shield of the Italian team, on the photo of 27 September 2021.
        A('<g transform="translate(-1,-4.7)"><path d="M235.5,38H244.5V44Q244.5,47.6 240,49Q235.5,47.6 235.5,44z" fill="#f5f3ee"/><path d="M235.5,41H238.5V48.3Q235.5,47 235.5,44z" fill="#0b7a45"/><path d="M244.5,41H241.5V48.3Q244.5,47 244.5,44z" fill="#c21f2b"/><path d="M235.5,38H244.5V41H235.5z" fill="#1d3a6e"/></g>')
    A(old(241.6, 67.5, 129.6))   # The lettering from before 2015, on the photo of EI-IMG, 22 May 2018.
    if reg in NAMES: A(old(233, 25.5, 23))
    from skyteam import skyteam
    A(skyteam(154.5, 56.7, '#8d949b', .56, True))
    if reg in NAMES: A(text(NAMES[reg], 105, 108.5, 3.9, '#6d7276', font='plain'))
LAST = {'G': 'M1069.6,94.6Q1068.6,92.7 1066,92.7Q1062.6,92.7 1062.6,97.6Q1062.6,102.5 1066,102.5Q1069.6,102.5 1069.6,98.4H1066.4', 'E': 'M1070,92.7H1063.4V102.5H1070M1063.4,97.4H1069', 'J': 'M1068.8,91.7V99.3Q1068.8,102.5 1065.8,102.5Q1062.9,102.5 1062.9,99.3'}
def rear(A, reg): A(text('AIRBUS A319', 967, 98.8, 3.2, '#8a8f93', font='plain') + '<clipPath id="u"><path d="M1015,91.7H1080V103.5H1015z"/></clipPath><path id="tail" clip-path="url(#u)" d="M1030,92.7H1023.4V102.5H1030M1023.4,97.4H1029M1033.8,91.7V103.5M1037.5,98H1044.5M1047.5,91.7V103.5M1051.7,103.5V92.7L1056,99.5L1060.3,92.7V103.5'+LAST[reg[-1]]+'" fill="none" stroke="#1f2428" stroke-width="2" stroke-miterlimit="8"/>')
def engine(A): A('<circle cx="514" cy="180" r="2.2" fill="none" stroke="#b02822" stroke-width=".7"/><path d="M513,179L515,181M519.5,177V192" stroke="#b02822" stroke-width=".7"/><path d="M523,180h6M526,179v5M524,184h4" stroke="#b02822" stroke-width=".9"/>')
