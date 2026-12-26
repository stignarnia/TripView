"""OE-ICD, Airbus A320-214 (MSN 7104, CFM56, sharklets), on 25 September 2023.
Pure native SVG in inches: x from nose tip (0..1479.13), y down from cabin crown (0..163.0).
Rebuilt using shared Airbus A320 CAD shape.py and verified at 8 px/in against OE-ICD-2023-09-25.jpg.
"""
import re, sys, math, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import shape as S

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / 'done' / 'OE-ICD-2023-09-25.svg'

# Load exact easyJet vector paths from refs/logos/easyjet.svg
_ej = (ROOT / 'refs' / 'logos' / 'easyjet.svg').read_text()
EASYJET_D = ' '.join(' '.join(p.split()) for p in re.findall(r'<path[^>]*d="([^"]+)"', _ej, re.S))

# Cabin windows verified on OE-ICD-2023-09-25.jpg
W = [252.0 + 20.85 * i for i in range(15)] + [575.5, 608.0] + [632.0 + 20.8 * i for i in range(23)]

def window(x, y=54.2):
    return f'<use href="#w" x="{S.f(x)}" y="{S.f(y)}"/>'

def exit_frame(cx, y=38.0, w=20.0, h=46.0):
    return (
        f'<rect x="{S.f(cx-w/2)}" y="{y}" width="{w}" height="{h}" rx="5" '
        f'fill="none" stroke="#e4eaef" stroke-width="1.8"/>'
        f'<rect x="{S.f(cx-3)}" y="{S.f(y+32)}" width="6" height="2.2" rx="0.5" fill="#c8322b" opacity=".8"/>'
    )

# Registration OE-ICD (condensed dark charcoal sans-serif, evenodd) inside <g id="tail">
def reg_path():
    O = (
        'M6.0,0C2.1,0 0,3.2 0,8C0,12.8 2.1,16 6.0,16C9.9,16 12.0,12.8 12.0,8C12.0,3.2 9.9,0 6.0,0Z'
        'M6.0,2.5C8.0,2.5 8.9,4.6 8.9,8C8.9,11.4 8.0,13.5 6.0,13.5C4.0,13.5 3.1,11.4 3.1,8C3.1,4.6 4.0,2.5 6.0,2.5Z'
    )
    E = 'M14.5,0H23.0V2.5H17.5V6.6H22.2V9.1H17.5V13.5H23.2V16H14.5Z'
    HY = 'M25.6,7.2H31.0V9.7H25.6Z'
    I = 'M33.6,0H36.6V16H33.6Z'
    C = (
        'M45.4,2.5C47.0,2.5 48.0,3.4 48.4,5.1L51.3,4.5C50.7,1.5 48.4,0 45.4,0'
        'C41.5,0 39.2,3.2 39.2,8C39.2,12.8 41.5,16 45.4,16C48.5,16 50.8,14.2 51.4,11.2'
        'L48.4,10.6C48.0,12.5 47.0,13.5 45.4,13.5C43.2,13.5 42.2,11.4 42.2,8C42.2,4.6 43.2,2.5 45.4,2.5Z'
    )
    D = (
        'M54.0,0H59.6C63.0,0 65.0,2.4 65.0,8C65.0,13.6 63.0,16 59.6,16H54.0Z'
        'M57.0,2.5V13.5H59.2C61.1,13.5 62.0,12.0 62.0,8C62.0,4.0 61.1,2.5 59.2,2.5Z'
    )
    return O + E + HY + I + C + D

def eu_flag(x, y, w=14, h=9.3):
    s = f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#003399"/>'
    cx, cy, r = x + w/2, y + h/2, h * 0.33
    dots = ''.join(
        f'<circle cx="{S.f(cx + r*math.cos(2*math.pi*i/12))}" cy="{S.f(cy + r*math.sin(2*math.pi*i/12))}" r="0.48" fill="#ffcc00"/>'
        for i in range(12)
    )
    return s + dots

def at_flag(x, y, w=14, h=9.3):
    return (
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#ed2939"/>'
        f'<rect x="{x}" y="{S.f(y+h/3)}" width="{w}" height="{S.f(h/3)}" fill="#ffffff"/>'
    )

ORANGE = '#f0551c'

o = []
A = o.append
A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 1520 490">')
A(f'''<defs>
<linearGradient id="ej-orange" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#f7642a"/>
  <stop offset=".45" stop-color="#f0551c"/>
  <stop offset=".85" stop-color="#d24614"/>
  <stop offset="1" stop-color="#a8340d"/>
</linearGradient>
<linearGradient id="round" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#5d6b78" stop-opacity=".10"/>
  <stop offset=".24" stop-color="#fff" stop-opacity=".08"/>
  <stop offset=".68" stop-color="#222e3a" stop-opacity=".08"/>
  <stop offset="1" stop-color="#17222c" stop-opacity=".26"/>
</linearGradient>
<linearGradient id="belly" x1="0" y1="103" x2="0" y2="167" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#f4f6f7"/>
  <stop offset=".42" stop-color="#dfe4e8"/>
  <stop offset=".82" stop-color="#b2bbc2"/>
  <stop offset="1" stop-color="#858f97"/>
</linearGradient>
<linearGradient id="nac" x1="0" y1="118" x2="0" y2="207" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#fa7236"/>
  <stop offset=".28" stop-color="#f25a20"/>
  <stop offset=".68" stop-color="#d44513"/>
  <stop offset="1" stop-color="#9c300b"/>
</linearGradient>
<linearGradient id="lip" x1="0" y1="120" x2="0" y2="200" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#8a949c"/>
  <stop offset=".22" stop-color="#f5f8fa"/>
  <stop offset=".48" stop-color="#aeb7be"/>
  <stop offset=".75" stop-color="#e3e8eb"/>
  <stop offset="1" stop-color="#5d676f"/>
</linearGradient>
<linearGradient id="hot" x1="0" y1="138" x2="0" y2="188" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#4e5459"/>
  <stop offset=".32" stop-color="#9ca3a8"/>
  <stop offset=".68" stop-color="#60666b"/>
  <stop offset="1" stop-color="#2f3438"/>
</linearGradient>
<linearGradient id="wing" x1="0" y1="60" x2="0" y2="123" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#eef2f5"/>
  <stop offset=".38" stop-color="#cfd6dc"/>
  <stop offset=".72" stop-color="#98a3ad"/>
  <stop offset="1" stop-color="#636f79"/>
</linearGradient>
<linearGradient id="stab" x1="0" y1="21" x2="0" y2="55" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#e4e9ed"/>
  <stop offset=".42" stop-color="#b4bec7"/>
  <stop offset=".76" stop-color="#7c8791"/>
  <stop offset="1" stop-color="#55606a"/>
</linearGradient>
<linearGradient id="glass" x1="0" y1="0" x2="0" y2="1">
  <stop offset="0" stop-color="#3f4c59"/>
  <stop offset=".5" stop-color="#19212a"/>
  <stop offset="1" stop-color="#0d1218"/>
</linearGradient>
{S.window_def()}
<clipPath id="b"><path d="{S.BODY}"/></clipPath>
<clipPath id="fc"><path d="{S.FIN}"/></clipPath>
<clipPath id="nc"><path d="{S.NAC}"/></clipPath>
</defs>''')

# --- Antennas
A('<path d="M236,1L246,-17L254,-16L253,1z M638,-1L644,-13L650,-13L651,-1z M1088,-1L1094,-15L1101,-14L1102,-1z" fill="#f0f3f5" stroke="#9aa3aa" stroke-width=".6"/>')

# --- Static wicks on rudder trailing edge
A('<path d="M1440,-206L1447,-206M1430,-160L1437,-160M1418,-105L1425,-105M1405,-46L1412,-46" stroke="#2c3238" stroke-width=".8"/>')

# --- Vertical fin (all orange with full-height uphill white easyJet logo at -59 deg)
A(f'<path d="{S.FIN}" fill="{ORANGE}"/>')
A('<g clip-path="url(#fc)">')
A(f'<g transform="translate(1258,-24) rotate(-59) scale(.56) translate(-1.9,-159.7)"><path d="{EASYJET_D}" fill="#ffffff" fill-rule="evenodd"/></g>')
A(f'<path d="{S.RUDDER}" fill="none" stroke="#8a2c0c" stroke-width=".85" opacity=".45"/>')
A('</g>')

# --- Fuselage body (white base + easyJet orange forward band + lower curved spear + rear orange cone)
A(f'<path d="{S.BODY}" fill="#f6f7f8"/>')
A('<g clip-path="url(#b)">')
# Forward orange band: wraps smoothly over cockpit brow, covers upper L1 & lower half of forward windows, flows down into wing root (NO vertical cliff!)
A('<path d="M62,48C95,22 145,2 215,-2L405,-2C490,20 578,48 708,89L708,118C590,94 495,82 395,69C290,56 180,46 62,48Z" fill="url(#ej-orange)"/>')
# Broad graceful curved orange spear emerging from wing-to-body fairing (x=750..1010)
A('<path d="M750,122C825,126 915,137 1012,150C925,152 835,155 750,162Z" fill="url(#ej-orange)"/>')
# Rear orange fuselage section (starts diagonally ahead of L4, smooth curved white APU tailcone boundary)
A('<path d="M1182,-2L1395,-2C1394,35 1388,68 1376,92L1068,165L1032,165L1142,60Z" fill="url(#ej-orange)"/>')
# Subtle radome seam
A('<path d="M56,60Q68,108 54,151" fill="none" stroke="#b0b8bf" stroke-width=".6" opacity=".55"/>')
A(f'<path d="{S.BODY}" fill="url(#round)"/>')
A('</g>')

# --- Tapered metallic APU exhaust collar + lower drain lip
A(f'<path d="{S.APU_EXHAUST}" fill="url(#hot)" stroke="#24292e" stroke-width=".5"/>')
A(f'<path d="{S.APU_LIP}" fill="#454c54" stroke="#1f2428" stroke-width=".4"/>')

# --- Radome access hatch & pitot/AoA probe
A('<rect x="61" y="102" width="13" height="15" rx="2.5" fill="none" stroke="#9aa3aa" stroke-width=".6" opacity=".7"/>')
A('<rect x="64" y="106" width="7" height="7" rx="1.2" fill="#e6ecf2" stroke="#606b74" stroke-width=".4"/>')
A('<path d="M111,130L117,132L115,134L110,132z" fill="#c8d2dc" stroke="#505a62" stroke-width=".4"/>')

# --- Cabin windows & overwing exits
A(''.join(window(x) for x in W))
A(exit_frame(575.5) + exit_frame(608.0))

# --- Doors L1 & L4 with round peepholes, handles, scuff plates, safety stencils
A(f'<path d="{S.DOOR_L1}" fill="none" stroke="#858f96" stroke-width="2.0"/>')
A(S.door_details_svg(200.5, 46, is_aft=False))
A(f'<path d="{S.DOOR_L4}" fill="none" stroke="#eef2f5" stroke-width="2.2"/>')
A(S.door_details_svg(1167.0, 38, is_aft=True))

# --- Forward & aft cargo hatch outlines + white aft belly beacon/drain
A('<rect x="296" y="114" width="68" height="34" rx="4" fill="none" stroke="#9aa3aa" stroke-width=".7" opacity=".7"/>')
A('<rect x="1008" y="114" width="26" height="32" rx="4" fill="none" stroke="#8a949c" stroke-width=".7" opacity=".7"/>')
A('<path d="M1180,145L1192,143L1190,149L1179,150z" fill="#f0f4f7" stroke="#8a949c" stroke-width=".4"/>')

# --- Cockpit: 3 individually rounded panes with mullions & wipers
A(S.cockpit_svg())

# --- Forward easyJet logo: x=242..418 (~176 in wide), y=14..50 (descender of 'y' drops between windows #5 and #6)
A(f'<g transform="translate(242,14) scale(.443) translate(-1.9,-159.7)"><path d="{EASYJET_D}" fill="#ffffff" fill-rule="evenodd"/></g>')

# --- EU flag + Austrian flag (14 in wide each) + condensed OE-ICD (~42 in wide) inside <g id="tail">
A(eu_flag(1058, 16, 14, 9.3))
A(at_flag(1075, 16, 14, 9.3))
A(f'<g id="tail" transform="translate(1053,30) scale(.64)"><path d="{reg_path()}" fill="#24292e" fill-rule="evenodd"/></g>')

# --- Belly fairing
A(f'<path d="{S.BELLY_FAIRING}" fill="url(#belly)" stroke="#7c868e" stroke-width=".6"/>')

# --- Broad smooth wing + slat/flap lines + orange flap-track canoes + connected sharklet with metallic LE
A(f'<path d="{S.FLAP_CANOES}" fill="{ORANGE}" stroke="#9a320d" stroke-width=".6"/>')
A(f'<path d="{S.WING}" fill="url(#wing)" stroke="#4f5a64" stroke-width=".7"/>')
A(f'<path d="{S.WING_SLAT}" fill="none" stroke="#f4f7fa" stroke-width="1.3" opacity=".85"/>')
A(f'<path d="{S.WING_FLAP}" fill="none" stroke="#535f69" stroke-width=".7" opacity=".7"/>')
A(f'<path d="{S.SHARKLET}" fill="{ORANGE}" stroke="#9a320d" stroke-width=".7"/>')
A(f'<path d="{S.SHARKLET_LE}" fill="#dce2e6" stroke="#7c868e" stroke-width=".5"/>')

# --- Horizontal stabilizer: chamfered root fairing plate + yellow stencil + leading edge + elevator line
A(f'<path d="{S.STAB_ROOT}" fill="#c4ccd2" stroke="#5e6972" stroke-width=".7"/>')
A('<circle cx="1254" cy="31" r="0.8" fill="#5e6972"/><circle cx="1279" cy="30" r="0.8" fill="#5e6972"/><circle cx="1254" cy="49" r="0.8" fill="#5e6972"/><circle cx="1279" cy="51" r="0.8" fill="#5e6972"/>')
A('<rect x="1236" y="42" width="7" height="4" fill="#f0c830" stroke="#9c7e14" stroke-width=".4"/>')
A(f'<path d="{S.STAB}" fill="url(#stab)" stroke="#4a555e" stroke-width=".7"/>')
A('<path d="M1260,41.5L1408,21.5L1448,22.0" fill="none" stroke="#f2f5f8" stroke-width="1.2" opacity=".75"/>')
A(f'<path d="{S.STAB_ELEV}" fill="none" stroke="#4a555e" stroke-width=".7" opacity=".7"/>')

# --- CFM56 Engine: pylon, exhaust collar/nozzle/plug, orange nacelle, intake lip, seams, latches, stencils
A(f'<path d="{S.PYLON}" fill="#b7c0c7" stroke="#58636c" stroke-width=".6"/>')
A(f'<path d="{S.EXHAUST_NOZZLE}" fill="url(#hot)" stroke="#2b3035" stroke-width=".6"/>')
A(f'<path d="{S.EXHAUST_PLUG}" fill="#50565c" stroke="#22262a" stroke-width=".5"/>')
A(f'<path d="{S.EXHAUST_COLLAR}" fill="#9fa8b0" stroke="#4f5860" stroke-width=".5"/>')
A(f'<path d="{S.NAC}" fill="url(#nac)" stroke="#9a320d" stroke-width=".6"/>')
A('<g clip-path="url(#nc)">')
A('<path d="M456,118H471Q475,162 471,207L456,207z" fill="url(#lip)"/>')
A('<path d="M471,118Q475,162 471,207" fill="none" stroke="#6d7880" stroke-width=".8"/>')
A('<path d="M518,119Q522,162 518,207M547,122Q551,162 547,203" fill="none" stroke="#852b0b" stroke-width=".6" opacity=".5"/>')
A('<path d="M515,198H522M544,196H550M508,162H513M543,154H548" stroke="#6e2309" stroke-width=".9"/>')
# Lower orange cowl warning/hoist stencils
A('<rect x="476" y="176" width="10" height="4.5" rx="0.8" fill="#3a2016" stroke="#c85c30" stroke-width=".4"/>')
A('<circle cx="511" cy="175" r="2.2" fill="none" stroke="#f4f6f8" stroke-width=".6"/>')
A('<path d="M517,172V181M520,175L527,175" stroke="#f4f6f8" stroke-width=".55"/>')
A('</g>')

A('</svg>')
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text('\n'.join(o))
print('Wrote', OUT, OUT.stat().st_size, 'bytes')
