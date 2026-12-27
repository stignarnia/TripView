"""easyJet, orange and white, from 2015. Measured on OE-ICD, 25 September 2023."""
import re, math, pathlib
from family import S, grad
from ita_signs import text
_ej = (pathlib.Path(__file__).resolve().parents[1] / 'logos/easyjet.svg').read_text()
LOGO = ' '.join(' '.join(p.split()) for p in re.findall(r'<path[^>]*d="([^"]+)"', _ej, re.S))
O = '#f0551c'; LINE, DOOR, DOOR_W, NACELLE, BELLY = '#7c868e', 'url(#door)', 1.8, ('#fa7236', '#f25a20', '#d44513', '#9c300b'), ('#f4f6f7', '#dfe4e8', '#b2bbc2', '#858f97')
MORE_WINDOWS, STENCIL, POD, POD_LINE = 1, '#f0c21e', ('#f77a45', '#ee5a22', '#c43f10', '#83280a'), '#6e2308'
DOOR_REAR = '#f1f3f4'
def defs(): return '<linearGradient id="door" x1="0" y1="45" x2="0" y2="49" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#f1f3f4"/><stop offset="1" stop-color="#8b959c"/></linearGradient>' + grad('body', 0, 163, '#f6f7f8', '#f6f7f8') + grad('or', 0, 163, '#f7642a', '#f0551c', '#d24614', '#a8340d') + grad('fin', -230, 10, O, O) + grad('belly', 103, 167, *BELLY) + '<linearGradient id="round" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#5d6b78" stop-opacity=".10"/><stop offset=".24" stop-color="#fff" stop-opacity=".08"/><stop offset=".68" stop-color="#222e3a" stop-opacity=".08"/><stop offset="1" stop-color="#17222c" stop-opacity=".26"/></linearGradient>'
def logo(x, y, k, turn=0): return f'<g transform="translate({x},{y}) rotate({turn}) scale({k}) translate(-1.9,-159.7)"><path d="{LOGO}" fill="#fff" fill-rule="evenodd"/></g>'
def fin(A, reg): A('<path d="M1100,8L1181,1.6L1218,-48L1130,-12z" fill="#f1f3f4"/><g transform="translate(1335,-119) rotate(-50) scale(.61) translate(-211,-201)"><path d="' + LOGO + '" fill="#fff" fill-rule="evenodd"/></g><path d="M1218,-47L1364.7,-217.5C1371.5,-224.8 1381,-229.8 1392.7,-230.1" fill="none" stroke="#8f999f" stroke-width="2.4"/>')
def rear_paint(A): A('<path d="M1187,-5C1180,2 1173,8 1165,15.4C1158,22 1152,27 1145,33.6C1134,44 1124,56 1114,68C1101,82 1089,95 1077.6,108C1069,119 1063,132 1057.5,145L1050,166L1075,166L1366,92C1376,75 1388,50 1391,30L1395,-5z" fill="url(#or)"/>')
SPEAR = 'C810,102 910,126 1005,146C900,134 800,126 708,114'
def over_belly(A): A(f'<path d="M716,80{SPEAR}z" fill="url(#or)"/>')
def front_paint(A): A('<path d="M40,44L70,10L130,-10L405,-2C500,22 600,52 716,80' + SPEAR + 'C590,98 495,84 395,69C290,55 180,42 62,42Z" fill="url(#or)"/>')
def front(A, reg): A(logo(242.5, 15, '.524,.424'))
FLAG = {'OE': ('#ed2939', '#fff', '#ed2939'), 'G': None, 'HB': None}
def rear(A, reg):
    f = FLAG[reg.split('-')[0]]
    if f:
        A('<rect x="1048" y="16" width="17" height="10" fill="#039"/>' + ''.join(f'<circle cx="{1056.5+3.07*math.cos(math.pi*i/6):.2f}" cy="{21+3.07*math.sin(math.pi*i/6):.2f}" r=".48" fill="#fc0"/>' for i in range(12)))
        A(''.join(f'<rect x="1068" y="{16+3.33*i:.1f}" width="17" height="3.34" fill="{c}"/>' for i, c in enumerate(f)))
    A(text(reg, 1040, 41, 9.6, '#30363b', ' id="tail"', font='plain'))
def engine(A): A('<circle cx="511" cy="175" r="2.2" fill="none" stroke="#f4f6f8" stroke-width=".6"/><path d="M492,180h6v3h-6zM520,180h5v3h-5zM528,180h8v3h-8z" fill="#f1f3f4"/><path d="M500,192h3.5v5h-3.5zM514,192h3.5v5h-3.5zM530,191h3.5v5h-3.5z" fill="#f1f3f4" opacity=".85"/>')
def sharklet(A): A(f'<path d="{S.SHARKLET}" fill="{O}" stroke="#9a320d" stroke-width=".7"/><path d="{S.SHARKLET_LE}" fill="#dce2e6" stroke="#7c868e" stroke-width=".5"/>')
