"""Airbus A320-200 (CFM56) exact side-view geometry in inches.
Rebuilt from Airbus Aircraft Characteristics CAD drawings (A320.pdf Rev 46, p.44 & p.46)
and verified at 8 px/in against EI-DTN-2025-05-13.jpg and OE-ICD-2023-09-25.jpg.
Coordinate system: x from nose tip (0..1479.13 in = 37.57 m), y down from cabin crown (0..163.0 in = 4.14 m).
"""

def f(v):
    return f'{v:.2f}'.rstrip('0').rstrip('.')

def poly(p):
    return 'M' + 'L'.join(f'{f(x)},{f(y)}' for x, y in p) + 'z'

def rounded_poly(p, r=1.8):
    """Closed polygon with gently rounded corners (quadratic Bézier fillets)."""
    n = len(p)
    parts = []
    for i in range(n):
        prev_p = p[(i - 1) % n]
        cur_p = p[i]
        next_p = p[(i + 1) % n]
        v1 = (prev_p[0] - cur_p[0], prev_p[1] - cur_p[1])
        v2 = (next_p[0] - cur_p[0], next_p[1] - cur_p[1])
        l1 = max(1e-6, (v1[0]**2 + v1[1]**2)**0.5)
        l2 = max(1e-6, (v2[0]**2 + v2[1]**2)**0.5)
        rr = min(r, l1 * 0.35, l2 * 0.35)
        a = (cur_p[0] + v1[0] / l1 * rr, cur_p[1] + v1[1] / l1 * rr)
        b = (cur_p[0] + v2[0] / l2 * rr, cur_p[1] + v2[1] / l2 * rr)
        if i == 0:
            parts.append(f'M{f(a[0])},{f(a[1])}')
        else:
            parts.append(f'L{f(a[0])},{f(a[1])}')
        parts.append(f'Q{f(cur_p[0])},{f(cur_p[1])} {f(b[0])},{f(b[1])}')
    return ''.join(parts) + 'z'

def smooth(p, start=True, t=6, fro=None, to=None):
    """Catmull-Rom smooth cubic spline through measured points."""
    q = [fro or p[0]] + list(p) + [to or p[-1]]
    s = ('M' if start else 'L') + f'{f(p[0][0])},{f(p[0][1])}'
    for i in range(1, len(q) - 2):
        a, b, c, d = q[i - 1:i + 3]
        s += 'C' + ' '.join(
            f'{f(x)},{f(y)}'
            for x, y in (
                (b[0] + (c[0] - a[0]) / t, b[1] + (c[1] - a[1]) / t),
                (c[0] - (d[0] - b[0]) / t, c[1] - (d[1] - b[1]) / t),
                c,
            )
        )
    return s

# --- Fuselage: ONE continuous smooth nose-to-cockpit-to-roof curve (zero corner at windscreen!)
BODY = (
    smooth([(0.5,108),(2.6,97.5),(8.5,87),(17.5,79),(29,72.6),(42,66.8),(54,61),(65.5,51.8),(78,40.6),(92,30.2),(108,20.6),(126,13.4),(150,7.6),(175,3.8),(200,1.4),(225,0.2),(250,-0.2)], fro=(0.5,118), to=(275.0,-0.2)) +
    'L1055.0,-1.3'
    'C1100.0,-1.7 1145.0,-1.7 1189.4,-1.3'
    'C1257.1,0.7 1329.0,4.9 1385.3,10.1'
    'C1441.4,15.3 1475.5,20.9 1479.0,25.6'
    'L1479.1,46.0'
    'C1470.0,50.5 1455.0,56.5 1439.5,61.5'
    'L1267.4,109.5L1112.4,143.5'
    'C1062.0,153.2 1012.0,158.8 940.2,161.8'
    'L808.7,162.0L461.3,162.5L170.7,163.0'
    'C140.0,161.6 104.0,157.6 73.5,151.8'
    'C58.0,148.8 45.0,144.8 33.6,140.0'
    'C23.0,135.4 15.0,131.0 9.0,125.2'
    'C3.4,119.6 0.5,113.8 0.5,108.0z'
)

# --- Vertical stabilizer (fin) + true rudder hinge line (parallel to trailing edge, near green stripe front)
FIN = (
    'M1129.4,-1.6'
    'C1158.0,-6.4 1184.0,-16.8 1216.5,-44.8'
    'L1364.7,-217.5'
    'C1371.5,-224.8 1381.0,-229.8 1392.7,-230.1'
    'L1446.3,-230.1'
    'L1393.2,10.7'
    'C1329.0,4.9 1257.1,0.7 1189.4,-1.3'
    'L1144.7,-1.6z'
)
RUDDER = 'M1376.0,-230.1L1322.5,8.0'

# --- Horizontal stabilizer (THS): root fairing plate + straight leading edge + elevator hinge line
STAB_ROOT = 'M1257,33L1290,26L1306,30L1318,50L1296,66L1257,57z'
STAB = (
    'M1258,41.5L1408,21.5L1448,22.0C1453,22.2 1454,23.6 1449,25.2'
    'L1399,47.5C1368,52.8 1335,55.2 1300,54.8L1270,48.5C1258,46.0 1253,43.0 1258,41.5z'
)
STAB_ELEV = 'M1320,53.6L1424,23.6'

# --- Belly fairing (clean smooth wing-to-body fairing from Airbus CAD p.44)
BELLY_FAIRING = (
    'M459,134C461,119 478,107 510,103L592,104'
    'C636,115 684,115 728,105L770,105'
    'C812,109 849,122 862,136C868,143 865,149 853,152'
    'C832,159 800,164 760,165.5L635,166.5L500,165.5'
    'C471,163.5 457,151 459,134z'
)

# --- Wing: broad, smooth A320 side-view wing from Airbus CAD p.44 (NO jagged bends!)
# Straight leading edge rising from root (480,119) to outer wingtip (840,60), broad chord with flap canoes
WING = (
    'M480,119L592,99L724,75L840,60L834,88'
    'L796,94L766,98L734,101L690,108L640,114L580,120L520,123z'
)
# Slat / flap / spoiler line across upper wing surface
WING_SLAT = 'M495,117L620,95L750,73L835,62'
WING_FLAP = 'M588,116L688,103L768,94L830,86'
# Flap track fairings ("canoes") protruding cleanly from under the trailing edge (per Airbus CAD)
FLAP_CANOES = (
    'M734,100L769,96L786,98C788,100 786,104 778,106L742,107C734,107 730,104 734,100z'
    'M678,101L718,98L732,100C733,103 729,106 720,107L686,107C677,106 675,103 678,101z'
    'M784,91L812,87L824,88C825,90 822,93 816,94L790,95C783,95 781,93 784,91z'
)

# --- Wingtip fence (classic A320ceo like EI-DTN) — thin arrowhead seamlessly joined to wingtip at (838,60..88)
WINGTIP_FENCE = (
    'M826,61L862,38L868,38L854,57L854,82L847,82'
    'C844,75 837,68 826,64z'
)

# --- Sharklet (A320ceo sharklet like OE-ICD) — seamlessly joined to wingtip at (832..842, 60..88)
SHARKLET = (
    'M816,67L884,-34C889,-40 897,-42 904,-40'
    'L850,62C845,72 840,81 834,88L816,67z'
)
SHARKLET_LE = 'M816,67L884,-34C886,-37 889,-39 892,-40L822,68z'

# --- CFM56 Engine: pylon, nacelle, metallic intake lip, exhaust collar, nozzle, centerbody plug
PYLON = 'M518,121L536,112L632,106C632,116 626,126 612,133L598,139L586,133L538,122z'
NAC = (
    'M459,130C461,123 472,119 485,119C506,118 525,119 544,122'
    'L587,133L586,192C585,195 581,197 574,199'
    'C554,204 532,207 510,207L492,207'
    'C478,206 468,202 463,197C460,185 458,158 459,130z'
)
EXHAUST_COLLAR = 'M586,136L596,139L596,187L586,189z'
EXHAUST_NOZZLE = 'M596,140L634,148L634,175C634,177 632,179 629,180L596,186z'
EXHAUST_PLUG = 'M634,155L645,161.5L634,168z'

# --- APU metallic exhaust collar + lower drain lip (from Airbus CAD & photo)
APU_EXHAUST = 'M1470,24L1479,25.6L1479,46L1471,49z'
APU_LIP = 'M1471,49L1479,46L1481,48L1477,50.5z'

# --- Doors (from Airbus CAD p.44)
DOOR_L1 = (
    'M188.2,21.3L215.9,21.2C218.4,21.9 219.7,23.6 219.9,25.3'
    'L218.9,48.1L218.9,70.8L219.8,93.5C219.5,95.3 218.8,96.8 217.6,98.0'
    'C216.1,98.8 213.2,99.3 213.2,99.3L189.2,99.3'
    'C186.2,98.9 184.8,98.2 183.6,97.1C182.8,95.8 182.2,93.5 182.2,93.5'
    'L180.6,71.2L180.3,48.9L181.6,26.5C182.0,25.0 182.7,23.6 183.9,22.5Z'
)
DOOR_L4 = (
    'M1150.5,14.9L1179.9,14.8C1182.5,15.3 1183.9,16.9 1184.1,19.0'
    'L1185.8,41.8L1186.5,64.7L1186.2,87.6C1185.5,90.1 1183.6,91.5 1181.4,91.6'
    'L1154.7,91.7C1152.1,91.4 1150.1,89.8 1149.7,87.6'
    'L1149.3,65.2L1148.2,42.8L1146.5,20.5C1146.6,17.9 1148.1,15.7 1150.5,14.9Z'
)

# --- Cockpit: 3 individually rounded panes separated by real fuselage mullions (matched to 8 px/in photo)
COCKPIT_PANES = [
    [(58.5, 62.0), (75.0, 43.8), (87.0, 42.4), (77.5, 60.6)],
    [(80.5, 60.8), (90.0, 42.2), (104.5, 41.6), (104.5, 61.4)],
    [(109.0, 41.6), (121.5, 41.6), (127.5, 47.0), (127.5, 61.2), (109.6, 61.6)],
]

def window_def():
    return (
        '<g id="w">'
        '<rect x="-4.4" y="-6.8" width="8.8" height="13.6" rx="4.0" fill="#c7cfd3"/>'
        '<rect x="-3.4" y="-5.6" width="6.8" height="11.2" rx="3.2" fill="url(#glass)"/>'
        '<path d="M-2.4,-1.2Q-2.6,-4.4 0,-4.4Q1.8,-4.4 2.2,-2.4z" fill="#8fa0ad" opacity=".48"/>'
        '</g>'
    )

def cockpit_svg():
    out = []
    for pane in COCKPIT_PANES:
        out.append(
            f'<path d="{rounded_poly(pane, r=2.0)}" fill="url(#glass)" '
            f'stroke="#b8c2c9" stroke-width="1.0" stroke-linejoin="round"/>'
        )
    # Subtle wiper arm on front windshield
    out.append('<path d="M72,62L62,55M96,65L85,57" stroke="#222a32" stroke-width="0.9" stroke-linecap="round"/>')
    return ''.join(out)

def door_details_svg(cx, cy_win, is_aft=False):
    """Round peephole, door handle, scuff plate/rain gutter, and small red safety stencil."""
    y_bot = 91.7 if is_aft else 99.3
    x_handle = cx + 7.0 if not is_aft else cx - 6.5
    return (
        f'<circle cx="{f(cx)}" cy="{f(cy_win)}" r="3.1" fill="#182028" stroke="#d5dde4" stroke-width="0.9"/>'
        f'<circle cx="{f(cx-0.8)}" cy="{f(cy_win-0.8)}" r="0.9" fill="#8fa0ad" opacity=".55"/>'
        f'<rect x="{f(x_handle)}" y="{f(cy_win+5)}" width="2.2" height="7.5" rx="0.8" fill="#c8d0d6" stroke="#454f58" stroke-width="0.4"/>'
        f'<rect x="{f(cx-12)}" y="{f(y_bot-1.4)}" width="24" height="2.2" rx="0.8" fill="#4a535c" opacity=".65"/>'
        f'<rect x="{f(cx-3.2)}" y="{f(cy_win-13)}" width="6.4" height="2.4" rx="0.5" fill="#c8322b" opacity=".85"/>'
    )

# --- Wing, fairing, flap fairings, fence and sharklet, read off Airbus's own side views (A320 AC, 2-2-0, sheets 1 and 3)
BELLY_FAIRING = 'M418,134C418,112 432,98.5 450,95C475,91.5 500,90 523,90C552,90 580,91.5 607,95L760,106C770,106.8 779,108.8 787,110C799,111.6 810,113.4 820,116L840,123.3L858,132.7C865,136.5 866,142.5 860.7,146C854,149.5 847,151.8 840,153.7L820,159.3C808,162.6 795,164.6 780,165L733,166L480,166C440,164 418,155 418,134z'
WING = 'M480.7,119.3C487,115.8 493,113.6 500,112.7L588,99.3L606.7,95.3L660,85L730,72.3L800,61L816.7,57L826.7,56.7L841.7,67L798,82.7L768,94.3L735,107L723,107C713,109.5 703,111.5 693,112.3C682,113.6 671,114.2 660,114C648,113.8 637,113.4 626.7,112C613,110 600,107.6 588,104.3L500,112.7z'
WING_ROOT = 'M481,119.3L500,112.7L588,104.3C600,107.6 613,110 626.7,112C637,113.4 648,113.8 660,114C671,114.2 682,113.6 693,112.3C703,111.5 713,109.5 723,107L735,107L705,130L693,137L677,144L633,147L586,138L586,128z'
INNER_FLAP = 'M703,131.5L716,120.7L743,120.7L743,130.6z'
WING_SLAT = 'M502,114L590,101.6L661,88L731,75.2L800,64L826,60'
WING_FLAP = 'M600,107.5L690,101L798,77.2'
FLAP_CANOES = ('M676.7,99.7C686,100.8 697,101.4 706.7,101.3L733,100.3C741,99.8 747,99.2 753,98C759,96.8 764,95.6 768,94.7L776.7,98.3L787,101V104L780,105.7C767,107 753,107.2 740,107C727,107 714,106.8 703,105.7C693,104.4 684,102.2 676.7,99.7z'
               'M732.7,87.7C746,87.6 760,87 773,86L795,83.7C801,82.9 807,82.8 813,83C818,83.2 823,84 826.7,85L835,88V91L766.7,94.3C760,94 755,93 750,91.7z'
               'M716,120.7C720,117.6 724,114.4 728,112C732,110.9 737,110.5 741.7,110.7C746,110.8 750,111.3 753,112.3L762,115V118C756,119.8 749,120.7 743,120.7z')
WINGTIP_FENCE = 'M826.7,59L850,49.7L867.7,38.7H874.7L859.3,55V78H854.3L850,71.7C848,69.5 845.5,68 842.3,66.7z'
SHARKLET_ROOT = 'M796.7,61C804,59 811,56.4 816.7,52.7C823,49.2 828,45 833,40L871,40C869.6,44 868.4,47.8 866.7,51.7C865,55.6 863,58.4 860.7,60.7L856.7,64L796.7,82.7z'
SHARKLET = 'M833,40L853,16.7L893,-31.7C895.6,-35 898,-36.8 901.7,-37.7C904,-38.2 907,-38.3 910,-38L891.7,-1.7L874,31.7L871,40z'
SHARKLET_LE = 'M833,40L853,16.7L893,-31.7C895.6,-35 898,-36.8 901.7,-37.7L861,17.5L843,40z'
PYLON = 'M481,119.3L500,112.7L540,109L586,128V138L560,134L520,122z'

STAB_ROOT = 'M1266.6,32L1295,26.5L1320,27.8L1330,50L1318,70.6L1295,71.4L1268.5,62.5z'
BELLY_FAIRING = 'M390,130C394,112 406,98 424,94.5C455,91 500,90 523,90' + BELLY_FAIRING.split('523,90',1)[1].split('L480,166',1)[0] + 'L480,163L400,163z'
def cockpit_svg():
    return ''.join('<path d="M' + 'L'.join(f'{x},{y}' for x, y in p) + 'z" fill="url(#glass)" stroke="#7b858d" stroke-width="1.5" stroke-linejoin="round"/>' for p in COCKPIT_PANES)
