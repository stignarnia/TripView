"""EI-DTN, Airbus A320-216 (MSN 4143, CFM56, wingtip fences), on 13 May 2025.
Pure native SVG in inches: x from nose tip (0..1479.13), y down from cabin crown (0..163.0).
Rebuilt after inspection against Airbus A320 CAD (A320.pdf p.44) and EI-DTN-2025-05-13.jpg at 8 px/in.
"""
import re, sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import shape as S

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / 'done' / 'EI-DTN-2025-05-13.svg'

# Load exact ITA Airways vector paths from refs/logos/ita_airways.svg
_ita = (ROOT / 'refs' / 'logos' / 'ita_airways.svg').read_text()
ITA_MAIN_D = ' '.join(re.search(r'id="Shape"[^>]*d="([^"]+)"', _ita, re.S).group(1).split())
ITA_RED_D = ' '.join(re.search(r'id="Path"[^>]*d="([^"]+)"', _ita, re.S).group(1).split())

# Cabin windows verified on EI-DTN-2025-05-13.jpg
W = [252.0 + 20.85 * i for i in range(15)] + [575.5, 608.0] + [632.0 + 20.8 * i for i in range(23)]

def window(x, y=54.2):
    return f'<use href="#w" x="{S.f(x)}" y="{S.f(y)}"/>'

def exit_frame(cx, y=38.0, w=20.0, h=46.0):
    return (
        f'<rect x="{S.f(cx-w/2)}" y="{y}" width="{w}" height="{h}" rx="5" '
        f'fill="none" stroke="#d8dfe5" stroke-width="1.8"/>'
        f'<rect x="{S.f(cx-3)}" y="{S.f(y+32)}" width="6" height="2.2" rx="0.5" fill="#c8322b" opacity=".8"/>'
    )

# Registration EI-DTN (bold condensed sans-serif, evenodd) inside <g id="tail">
def reg_path():
    E = 'M0,0H9.5V2.6H3.2V6.6H8.6V9.2H3.2V13.4H9.7V16H0Z'
    I = 'M12.2,0H15.4V16H12.2Z'
    HY = 'M18.2,7.2H24.2V9.8H18.2Z'
    D = 'M27,0H33.2C36.8,0 38.8,2.4 38.8,8C38.8,13.6 36.8,16 33.2,16H27ZM30.2,2.6V13.4H32.8C34.8,13.4 35.6,12 35.6,8C35.6,4 34.8,2.6 32.8,2.6Z'
    T = 'M40.8,0H51.2V2.6H47.6V16H44.4V2.6H40.8Z'
    N = 'M53.4,0H56.6L61.2,10.2V0H64.2V16H61L56.4,5.8V16H53.4Z'
    return E + I + HY + D + T + N

def tail_tn():
    # White fleet letters "TN" inside green fin stripe
    T = 'M0,0H7.8V1.8H4.9V10.5H2.9V1.8H0Z'
    N = 'M9.8,0H11.9L15.2,6.7V0H17.2V10.5H15.1L11.8,3.8V10.5H9.8Z'
    return T + N

def ita_star_pattern():
    """Subtle tone-on-tone diagonal diamond/star pattern of the ITA Airways blue fin & rear fuselage."""
    out = []
    # Small 4-point star / diamond glyph paths repeated cleanly across fin + rear fuselage
    for row in range(0, 12):
        y = -218 + row * 26
        x_off = (row % 2) * 13
        for col in range(0, 11):
            x = 1130 + col * 24 + x_off
            if x > 1365:
                continue
            if (row + col) % 2 == 0:
                # small diamond ring
                out.append(f'M{x},{y-4.5}L{x+4.5},{y}L{x},{y+4.5}L{x-4.5},{y}ZM{x},{y-2.2}L{x+2.2},{y}L{x},{y+2.2}L{x-2.2},{y}Z')
            else:
                # small 4-point star
                out.append(f'M{x},{y-4.8}L{x+1.3},{y-1.3}L{x+4.8},{y}L{x+1.3},{y+1.3}L{x},{y+4.8}L{x-1.3},{y+1.3}L{x-4.8},{y}L{x-1.3},{y-1.3}Z')
    return ''.join(out)

# Single seamless tricolor geometry covering BOTH fin and tailcone (same colours, same edges, zero break!)
TRI_GREEN = 'M1354,-230L1379,-230L1324,18L1281,108L1256,112L1299,18Z'
TRI_WHITE = 'M1379,-230L1405,-230L1350,18L1308,102L1281,108L1324,18Z'
TRI_RED   = 'M1405,-230L1447,-230L1392,18L1342,95L1308,102L1350,18Z'

o = []
A = o.append
A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 1520 490">')
A(f'''<defs>
<linearGradient id="ita-blue" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#1959bc"/>
  <stop offset=".24" stop-color="#1f66cc"/>
  <stop offset=".52" stop-color="#1b59b6"/>
  <stop offset=".78" stop-color="#13428f"/>
  <stop offset="1" stop-color="#0b2d68"/>
</linearGradient>
<linearGradient id="ita-fin" x1="1200" y1="-230" x2="1446" y2="10" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#2c78df"/>
  <stop offset=".45" stop-color="#1f62c8"/>
  <stop offset=".85" stop-color="#174fa8"/>
  <stop offset="1" stop-color="#144494"/>
</linearGradient>
<linearGradient id="round" x1="0" y1="0" x2="0" y2="163" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#9cc2fa" stop-opacity=".10"/>
  <stop offset=".28" stop-color="#fff" stop-opacity=".07"/>
  <stop offset=".68" stop-color="#061633" stop-opacity=".08"/>
  <stop offset="1" stop-color="#041028" stop-opacity=".22"/>
</linearGradient>
<linearGradient id="belly" x1="0" y1="103" x2="0" y2="167" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#1d5fc4"/>
  <stop offset=".40" stop-color="#164da2"/>
  <stop offset=".80" stop-color="#0f387d"/>
  <stop offset="1" stop-color="#0a2759"/>
</linearGradient>
<linearGradient id="nac" x1="0" y1="118" x2="0" y2="207" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#cfd5da"/>
  <stop offset=".16" stop-color="#f2f5f7"/>
  <stop offset=".42" stop-color="#fbfcfc"/>
  <stop offset=".70" stop-color="#dce2e6"/>
  <stop offset=".90" stop-color="#adb6bd"/>
  <stop offset="1" stop-color="#808a92"/>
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
<clipPath id="ita-top"><rect x="0" y="0" width="480" height="122"/></clipPath>
<clipPath id="ita-bot"><rect x="0" y="130" width="480" height="75"/></clipPath>
<clipPath id="fin-pat"><path d="{S.FIN}"/></clipPath>
<clipPath id="rear-pat"><rect x="1125" y="0" width="160" height="115"/></clipPath>
</defs>''')

# --- Antennas (matching photo: aft belly antenna is dark blue!)
A('<path d="M236,1L246,-17L254,-16L253,1z M638,-1L644,-13L650,-13L651,-1z M1088,-1L1094,-15L1101,-14L1102,-1z" fill="#e6ebee" stroke="#9aa3aa" stroke-width=".6"/>')
A('<path d="M402,162L409,172L415,171L412,162z" fill="#aeb7be" stroke="#7d868d" stroke-width=".5"/>')
A('<path d="M1064,151L1072,160L1077,158L1074,149z" fill="#0f387d" stroke="#08204c" stroke-width=".5"/>')

# --- Static wicks on rudder trailing edge (touching trailing edge)
A('<path d="M1440,-206L1447,-206M1430,-160L1437,-160M1418,-105L1425,-105M1405,-46L1412,-46" stroke="#2c3238" stroke-width=".8"/>')

# --- Vertical fin + star/diamond pattern + seamless tricolor + true rudder hinge line
A(f'<path d="{S.FIN}" fill="url(#ita-fin)"/>')
A('<g clip-path="url(#fc)">')
A(f'<path d="{ita_star_pattern()}" fill="#5ea3f7" fill-rule="evenodd" opacity=".20"/>')
A(f'<path d="{TRI_GREEN}" fill="#007a45"/>')
A(f'<path d="{TRI_WHITE}" fill="#f2f4f6"/>')
A(f'<path d="{TRI_RED}" fill="#ce2b37"/>')
A('<path d="M1354,-230L1301,10" fill="none" stroke="#18222e" stroke-width=".85" opacity=".55"/>')
A('</g>')

# --- Fleet letters TN: WHITE, centered cleanly in the GREEN stripe
A(f'<g id="tail-short" transform="translate(1357,-218) scale(.70)"><path d="{tail_tn()}" fill="#f2f5f8" fill-rule="evenodd"/></g>')

# --- Fuselage body + soft shading + rear star/diamond pattern + seamless tricolor continuation
A(f'<path d="{S.BODY}" fill="url(#ita-blue)"/>')
A('<g clip-path="url(#b)">')
A(f'<g clip-path="url(#rear-pat)"><path d="{ita_star_pattern()}" fill="#5ea3f7" fill-rule="evenodd" opacity=".14"/></g>')
A(f'<path d="{TRI_GREEN}" fill="#007a45"/>')
A(f'<path d="{TRI_WHITE}" fill="#f2f4f6"/>')
A(f'<path d="{TRI_RED}" fill="#ce2b37"/>')
# Subtle radome seam
A('<path d="M56,60Q68,108 54,151" fill="none" stroke="#0c2d68" stroke-width=".6" opacity=".45"/>')
A(f'<path d="{S.BODY}" fill="url(#round)"/>')
A('</g>')

# --- Tapered metallic APU exhaust collar + lower drain lip
A(f'<path d="{S.APU_EXHAUST}" fill="url(#hot)" stroke="#24292e" stroke-width=".5"/>')
A(f'<path d="{S.APU_LIP}" fill="#454c54" stroke="#1f2428" stroke-width=".4"/>')

# --- Radome access hatch & pitot/AoA probe
A('<rect x="61" y="102" width="13" height="15" rx="2.5" fill="none" stroke="#85a2cf" stroke-width=".6" opacity=".7"/>')
A('<rect x="64" y="106" width="7" height="7" rx="1.2" fill="#e6ecf2" stroke="#50627a" stroke-width=".4"/>')
A('<path d="M111,130L117,132L115,134L110,132z" fill="#c8d2dc" stroke="#304056" stroke-width=".4"/>')

# --- Cabin windows & overwing exits
A(''.join(window(x) for x in W))
A(exit_frame(575.5) + exit_frame(608.0))

# --- Doors L1 & L4 with round peepholes, handles, scuff plates, safety stencils
A(f'<path d="{S.DOOR_L1}" fill="none" stroke="#e4eaef" stroke-width="2.2"/>')
A(S.door_details_svg(200.5, 46, is_aft=False))
A(f'<path d="{S.DOOR_L4}" fill="none" stroke="#e4eaef" stroke-width="2.2"/>')
A(S.door_details_svg(1167.0, 38, is_aft=True))

# --- Aft cargo hatch outline below EI-DTN
A('<rect x="1008" y="114" width="26" height="32" rx="4" fill="none" stroke="#0b285c" stroke-width=".7" opacity=".65"/>')

# --- Cockpit: 3 individually rounded panes with mullions & wipers
A(S.cockpit_svg())

# --- ITA Airways main titles: ITA at x=262 (y=11..45), AIRWAYS at x=270..395 (y=64..87)
A(f'<g transform="translate(262,11) scale(.31)">')
A(f'<g clip-path="url(#ita-top)"><path d="{ITA_MAIN_D}" fill="#edf2f6" fill-rule="evenodd"/><path d="{ITA_RED_D}" fill="#ce2b37" fill-rule="evenodd"/></g>')
A('</g>')
A(f'<g transform="translate(270,22) scale(.315)">')
A(f'<g clip-path="url(#ita-bot)"><path d="{ITA_MAIN_D}" fill="#edf2f6" fill-rule="evenodd"/></g>')
A('</g>')

# --- Small ITA Airways logo behind L1 door
A(f'<g transform="translate(230,24) scale(.046)">')
A(f'<path d="{ITA_MAIN_D}" fill="#edf2f6" fill-rule="evenodd"/>')
A(f'<path d="{ITA_RED_D}" fill="#ce2b37" fill-rule="evenodd"/>')
A('</g>')

# --- Registration EI-DTN inside <g id="tail"> (x=1030..1084, ~12 in tall)
A(f'<g id="tail" transform="translate(1030,75) scale(.78)"><path d="{reg_path()}" fill="#f1f4f7" fill-rule="evenodd"/></g>')

# --- Belly fairing
A(f'<path d="{S.BELLY_FAIRING}" fill="url(#belly)" stroke="#092454" stroke-width=".6"/>')

# --- Broad smooth wing + slat/flap lines + flap-track fairings ("canoes") + arrowhead wingtip fence
A(f'<path d="{S.FLAP_CANOES}" fill="#8b96a0" stroke="#4f5962" stroke-width=".6"/>')
A(f'<path d="{S.WING}" fill="url(#wing)" stroke="#4f5a64" stroke-width=".7"/>')
A(f'<path d="{S.WING_SLAT}" fill="none" stroke="#f4f7fa" stroke-width="1.3" opacity=".85"/>')
A(f'<path d="{S.WING_FLAP}" fill="none" stroke="#535f69" stroke-width=".7" opacity=".7"/>')
A(f'<path d="{S.WINGTIP_FENCE}" fill="#e6ebee" stroke="#4f5a64" stroke-width=".7"/>')

# --- Horizontal stabilizer: chamfered root fairing plate + red stencil + leading edge + elevator line
A(f'<path d="{S.STAB_ROOT}" fill="#c4ccd2" stroke="#5e6972" stroke-width=".7"/>')
A('<circle cx="1254" cy="31" r="0.8" fill="#5e6972"/><circle cx="1279" cy="30" r="0.8" fill="#5e6972"/><circle cx="1254" cy="49" r="0.8" fill="#5e6972"/><circle cx="1279" cy="51" r="0.8" fill="#5e6972"/>')
A('<rect x="1236" y="42" width="7" height="5" fill="none" stroke="#d44b45" stroke-width=".7"/>')
A(f'<path d="{S.STAB}" fill="url(#stab)" stroke="#4a555e" stroke-width=".7"/>')
A('<path d="M1260,41.5L1408,21.5L1448,22.0" fill="none" stroke="#f2f5f8" stroke-width="1.2" opacity=".75"/>')
A(f'<path d="{S.STAB_ELEV}" fill="none" stroke="#4a555e" stroke-width=".7" opacity=".7"/>')

# --- CFM56 Engine: pylon, exhaust collar/nozzle/plug, nacelle, intake lip, vent, latches, stencils
A(f'<path d="{S.PYLON}" fill="#b7c0c7" stroke="#58636c" stroke-width=".6"/>')
A(f'<path d="{S.EXHAUST_NOZZLE}" fill="url(#hot)" stroke="#2b3035" stroke-width=".6"/>')
A(f'<path d="{S.EXHAUST_PLUG}" fill="#50565c" stroke="#22262a" stroke-width=".5"/>')
A(f'<path d="{S.EXHAUST_COLLAR}" fill="#9fa8b0" stroke="#4f5860" stroke-width=".5"/>')
A(f'<path d="{S.NAC}" fill="url(#nac)" stroke="#626d75" stroke-width=".6"/>')
A('<g clip-path="url(#nc)">')
A('<path d="M456,118H471Q475,162 471,207L456,207z" fill="url(#lip)"/>')
A('<path d="M471,118Q475,162 471,207" fill="none" stroke="#626d75" stroke-width=".8"/>')
# Lower forward intake vent/grille & small circle port
A('<rect x="476" y="176" width="10" height="4.5" rx="0.8" fill="#3a4148" stroke="#6d767e" stroke-width=".4"/>')
A('<circle cx="478" cy="186" r="1.8" fill="#23282d" stroke="#7d868e" stroke-width=".4"/>')
# Curved cowl panel seams & latches
A('<path d="M518,119Q522,162 518,207M547,122Q551,162 547,203" fill="none" stroke="#7d8790" stroke-width=".6" opacity=".65"/>')
A('<path d="M515,198H522M544,196H550M508,162H513M543,154H548" stroke="#5a646c" stroke-width=".9"/>')
# Green slanted slash + red wedge
A('<path d="M509,136L523,136L541,168L527,168z" fill="#006e44"/>')
A('<path d="M497,153L510,153L518,168L505,168z" fill="#c2251b"/>')
# Red/black warning & hoist stencils below slashes
A('<circle cx="511" cy="175" r="2.2" fill="none" stroke="#b02822" stroke-width=".7"/>')
A('<path d="M510,174L512,176M517,172V181M520,175L527,175" stroke="#30363b" stroke-width=".6"/>')
A('<path d="M521,173L525,175L521,177z" fill="#b02822"/>')
A('</g>')

A('</svg>')
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text('\n'.join(o))
print('Wrote', OUT, OUT.stat().st_size, 'bytes')
