"""ITA Airways, blue, from 2021. Measured on EI-DTN, 13 May 2025."""
import re, random, pathlib
from family import S, grad
R = pathlib.Path(__file__).resolve().parents[2]
_src = (pathlib.Path(__file__).parent / 'draw_EI_DTN.py').read_text()
_ns = {}; exec(_src[:_src.index('# Single seamless')].replace('__file__', repr(str(pathlib.Path(__file__).parent / 'draw_EI_DTN.py'))), _ns)
MAIN, RED = _ns['ITA_MAIN_D'], _ns['ITA_RED_D']
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
import subprocess
def _font(name):
    f = TTFont(subprocess.run(['fc-match', '-f', '%{file}', name], capture_output=True, text=True).stdout); return f, f.getGlyphSet(), f.getBestCmap(), f['head'].unitsPerEm
FONTS = {'bold': _font('DIN:bold,Liberation Sans Narrow:bold'), 'plain': _font('Liberation Sans:regular')}
def text(t, x, y, h, colour, id_='', wide=1, font='bold'):
    _f, _g, _c, _u = FONTS[font]
    k = h / (_f['OS/2'].sCapHeight or .7 * _u); out = ''; at = 0
    for ch in t:
        n = _c[ord(ch)]; p = SVGPathPen(_g); _g[n].draw(p); out += f'<path transform="translate({S.f(at)},0)" d="{p.getCommands()}"/>'; at += _g[n].width + 60
    return f'<g{id_} transform="translate({x},{y}) scale({k*wide:.5f},{-k:.5f})" fill="{colour}" fill-rule="evenodd">{out}</g>'
LINE, DOOR, DOOR_W, NACELLE, BELLY = '#0c2d68', '#e4eaef', 2.2, ('#cfd5da', '#f2f5f7', '#fbfcfc', '#dce2e6', '#adb6bd', '#808a92'), ('#1a56b2', '#143f86', '#0f387d', '#0a2759')
def defs():
    return (grad('body', 0, 163, (0, '#1a56b8'), (.2, '#236cd0'), (.38, '#2b78da'), (.6, '#1a56b0'), (.8, '#113d86'), (1, '#0a2a62')) + grad('belly', 103, 167, *BELLY)
        + '<linearGradient id="fin" x1="1230" y1="-120" x2="1330" y2="-70" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#4a97e6"/><stop offset=".35" stop-color="#2a74d0"/><stop offset="1" stop-color="#1c55ac"/></linearGradient>'
        + '<linearGradient id="round" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#061633" stop-opacity=".10"/><stop offset=".3" stop-color="#fff" stop-opacity=".05"/><stop offset="1" stop-color="#041028" stop-opacity=".12"/></linearGradient>'
        + '<clipPath id="ti"><rect x="0" y="0" width="480" height="122"/></clipPath><clipPath id="ta"><rect x="0" y="130" width="480" height="75"/></clipPath>')
def _pattern(x0, x1, y0, y1):
    r = random.Random(7); out = ''; n = 0; y = y0
    while y < y1:
        x = x0 + (n % 2) * 8
        while x < x1:
            k = r.randrange(4); X, Y = x + r.uniform(-2, 2), y + r.uniform(-2, 2)
            out += [f'M{X-5:.1f},{Y:.1f}a5,5 0 1 0 10,0a5,5 0 1 0 -10,0M{X-3:.1f},{Y:.1f}a3,3 0 1 0 6,0a3,3 0 1 0 -6,0', f'M{X:.1f},{Y-5:.1f}l5,5l-5,5l-5,-5zm0,3l-2,2l2,2l2,-2z',
                    f'M{X:.1f},{Y:.1f}q-3,-3 0,-6q3,3 0,6q3,-3 6,0q-3,3 -6,0q3,3 0,6q-3,-3 0,-6q-3,3 -6,0q3,-3 6,0z', f'M{X-4:.1f},{Y-4:.1f}h8v8h-8zm2,2v4h4v-4z'][k]; x += 16
        y += 14; n += 1
    return out
EDGES = [[(1386.2, -232), (1342.8, 7), (1336, 30), (1326, 60), (1311, 102)], [(1407.3, -232), (1356.1, 7), (1350, 30), (1341, 60), (1324, 100)], [(1426.3, -232), (1373.8, 7), (1369, 30), (1361, 60), (1343, 96)], [(1448, -232), (1393.4, 7), (1390, 30), (1383, 60), (1364, 92)]]
def _band(a, b):
    curve = lambda e, start: S.smooth(e[1:], start=False) if start else S.smooth(e[1:][::-1], start=False)
    return f'M{a[0][0]},{a[0][1]}{curve(a, True)}{curve(b, False)}L{b[0][0]},{b[0][1]}z'
def _flag(A): [A(f'<path d="{_band(EDGES[i], EDGES[i + 1])}" fill="{c}"/>') for i, c in enumerate(('#00693c', '#eceff1', '#c8202f'))]
def fin(A, reg):
    A(f'<path d="{_pattern(1130, 1400, -232, 12)}" fill="#8cc0f5" fill-rule="evenodd" opacity=".09"/><path d="M1216.5,-44.8L1364.7,-217.5C1371.5,-224.8 1381,-229.8 1392.7,-230.1" fill="none" stroke="#dbe6f0" stroke-width="3.2"/>'); _flag(A); A(text(reg[-2:], 1387.5, -217, 6.6, '#f2f5f8'))
def rear_paint(A): A(f'<path d="{_pattern(1130, 1330, 6, 100)}" fill="#8cc0f5" fill-rule="evenodd" opacity=".06"/>'); _flag(A)
def front_paint(A): pass
NOSE = {'EI-IMX': 'NOVELLA CALLIGARIS'}   # Name and SkyTeam mark, only where a photo shows them.
def front(A, reg):
    if reg in NOSE:
        from skyteam import skyteam
        A(skyteam(150, 53, '#e3e7ea', 1, True) + text(NOSE[reg], 129, 106.5, 3.5, '#dfe4e8', wide=.93, font='plain'))
    for clip, x, y, sx, sy in (('ti', 260.5, 12.5, .358, .291), ('ta', 262, 14.8, .362, .345)): A(f'<g transform="translate({x},{y}) scale({sx},{sy})"><g clip-path="url(#{clip})"><path d="{MAIN}" fill="#d6dade" fill-rule="evenodd"/>' + (f'<path d="{RED}" fill="#c8202f" fill-rule="evenodd"/>' if clip == 'ti' else '') + '</g></g>')
    A(f'<g transform="translate(225,18) scale(.033)"><path d="{MAIN}" fill="#d6dade" fill-rule="evenodd"/><path d="{RED}" fill="#c8202f" fill-rule="evenodd"/></g>')
def rear(A, reg): A(text(reg, 1041, 79, 11.2, '#eef2f6', ' id="tail"'))
def engine(A):
    A('<g transform="translate(1040,0) scale(-1,1)"><path d="M503,134.5C510,133 517,134 521,140L542.5,171.5L528,171.5L509,142C507,139 505,137 503,134.5z" fill="#006e44"/><path d="M497.5,155.5C503,155 510,154.5 513.5,158.5L521.5,171L508,171C506,166 501,160 497.5,155.5z" fill="#c2202c"/></g>')
    A('<circle cx="514" cy="177" r="2.2" fill="none" stroke="#b02822" stroke-width=".7"/><path d="M513,176L515,178M519.5,174V184" stroke="#b02822" stroke-width=".7"/><path d="M523,176h6M526,176v5M524,181h4" stroke="#b02822" stroke-width=".9"/>')
