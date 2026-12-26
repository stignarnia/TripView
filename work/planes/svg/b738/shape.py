"""Boeing 737-800W (with blended winglets and CFM56-7B engines) exact side-view shape.
Coordinates in inches: x from nose tip (0), y down from fuselage crown (0).
Measured from Boeing D6-58325-7 REV C (October 2025), 737NG Airplane Characteristics
for Airport Planning, Section 2.2.6 (p. 2-14) and 2.7.3 (p. 2-35).
"""


def f(v):
    return f'{v:.2f}'.rstrip('0').rstrip('.')


def smooth(p, start=True, t=6, fro=None, to=None):
    """A Catmull-Rom cubic Bezier curve through measured points."""
    q = [fro or p[0]] + list(p) + [to or p[-1]]
    s = ('M' if start else 'L') + f'{f(p[0][0])},{f(p[0][1])}'
    for i in range(1, len(q) - 2):
        a, b, c, d = q[i - 1:i + 3]
        c1 = (b[0] + (c[0] - a[0]) / t, b[1] + (c[1] - a[1]) / t)
        c2 = (c[0] - (d[0] - b[0]) / t, c[1] - (d[1] - b[1]) / t)
        s += 'C' + ' '.join(f'{f(x)},{f(y)}' for x, y in (c1, c2, c))
    return s


def poly(p):
    return 'M' + 'L'.join(f'{f(x)},{f(y)}' for x, y in p) + 'z'


# --- Fuselage outline (constant section: x=330..1000, crown y=0, belly y=158.0)
# Single continuous curve from chin around nose tip up to forehead and crown:
NOSE_CHIN_TO_CROWN = [
    (160, 158.0), (130, 157.8), (110, 156.0), (88, 151.8), (68, 146.2),
    (48, 138.8), (33, 132.4), (20, 125.6), (10, 119.5), (4.5, 114.2),
    (1.2, 108.4), (0.0, 100.0), (1.4, 91.6), (5.0, 85.4), (11.0, 79.6),
    (22, 72.8), (35, 65.4), (48, 58.2), (60, 48.0), (72, 40.2),
    (85, 32.5), (100, 26.0), (120, 19.6), (145, 14.5), (175, 10.6),
    (210, 7.0), (250, 3.6), (295, 1.0), (340, 0.0),
]

AFT_TOP_AND_TAIL = [
    (1450, 0.0), (1466, 1.5), (1477, 10.0), (1483, 25.0),
    (1491, 40.0), (1496.5, 50.0), (1496.5, 54.0), (1488, 58.5),
]

AFT_BELLY = [
    (1480, 61.5), (1440, 75.8), (1400, 88.8), (1360, 100.8),
    (1320, 111.5), (1280, 121.4), (1240, 129.8), (1200, 137.4),
    (1160, 143.6), (1120, 148.8), (1080, 153.1), (1040, 156.2),
    (1000, 157.6), (960, 158.0),
]

BODY = (
    smooth(NOSE_CHIN_TO_CROWN, start=True, fro=(200, 158.0), to=(400, 0.0))
    + 'L1450,0'
    + 'L1494,30L1496.5,52.5L1494,56.5'
    + smooth(AFT_BELLY, start=False, fro=(1494, 56.5), to=(900, 158.0))
    + 'L160,158.0z'
)

# --- Vertical fin + dorsal fin fillet
FIN_LE = [
    (1120.7, 0.0), (1160.8, -10.5), (1205, -26.5), (1250, -43.5),
    (1284, -57.5), (1297, -66.5), (1312, -85.5), (1358.9, -150.0),
    (1432.1, -250.0), (1454.0, -280.0), (1465.0, -293.0),
    (1476.0, -301.0), (1490.0, -303.2),
]
FIN = (
    'M1120.7,0.5'
    + 'L1281,-56.5Q1294,-61.5 1303,-74'
    + 'L1459,-286.5Q1471,-302.5 1487,-303.2'
    + 'L1519.2,-303.2L1462,-12L1468,0.5z'
)
# Rudder hinge line (from top tip down to bottom of fin)
RUDDER_HINGE = 'M1501,-303.2L1443,-12'

# --- Horizontal stabilizer (side profile, mounted on tailcone)
H_STAB = (
    'M1350.5,21.5C1350.5,14 1368,10 1398,7.2L1474,-4.5'
    'Q1506,-10.2 1536,-8.6L1551.8,-6.2L1538,1.5L1478,24.5'
    'Q1434,33.8 1392,33.2Q1356,31 1350.5,21.5z'
)

# --- Wing & blended winglet (near side, seen slightly from below in side view)
WING_TO_BODY = (
    'M520,158.0C520,136 534,116 565,108L660,104L780,100'
    'L920,102C954,104 974,120 976,142C976,152 968,158 952,158z'
)
# Main wing + blended winglet silhouette from Boeing p. 2-14
WING = (
    'M592,101.5C612,101.5 650,99.5 696,91.5L782,78.5L856,66.5'
    'Q886,58 914,34Q944,8 978,-31L994,-47.5Q998,-51.5 1002,-51.5'
    'L1017,-51.5L958.4,52.2Q934,76 882,88L776,102'
    'C726,108 666,112 612,110Q592,107 592,101.5z'
)
# Flap track fairings (3 visible canoe fairings below trailing edge)
FLAP_FAIRINGS = [
    'M664,109L682,110L744,126Q756,129 754,132.5Q750,135.5 738,133.5L672,118Q660,114 664,109z',
    'M738,108L756,109L828,125Q840,128 837,131.5Q833,134.5 820,132.5L746,117Q734,113 738,108z',
    'M794,100L816,100L874,112Q884,114 882,117.5Q879,120 868,118.5L802,108Q791,105 794,100z',
]

# --- CFM56-7B Engine nacelle (inlet x~512, fan cowl to x~649, core cowl to x~680, plug to x~714)
NAC = (
    'M511.5,140C511.5,118 514,106 525,104.2C544,102 568,101.5 594,102.6'
    'C618,103.6 638,107.5 648,115.5L642,169.5C624,176.5 602,180.0 578,180.2'
    'C552,180.4 530,175.5 518,167.5C513,162 511.5,152 511.5,140z'
)
CORE_COWL = 'M647.5,117.5L677,126.5L673,157.5L642,167.5z'
EXHAUST_PLUG = 'M676,133.5L714,142.5L674,151.5z'

# --- Doors (x, y, w, h, rx)
FWD_DOOR = (181.9, 27.0, 33.9, 71.9, 5.5)
AFT_DOOR = (1236.3, 27.0, 33.8, 71.9, 5.5)
EXITS = [(649.1, 44.0, 18.1, 35.9, 4.0), (691.6, 44.0, 17.9, 35.9, 4.0)]

# --- Cockpit side windows (no eyebrow windows on Ryanair B738s)
COCKPIT = [
    [(49.6, 60.4), (71.0, 43.7), (76.4, 46.3), (67.2, 62.5)],
    [(68.2, 62.5), (77.1, 46.8), (91.0, 49.4), (85.6, 68.2)],
    [(86.7, 68.2), (91.9, 49.4), (108.4, 47.3), (116.1, 54.5)],
]

# --- Standard passenger window stations (calibrated directly on photo EI-ENF)
# Forward of overwing exits + overwing + aft cabin; tuned in draw.py against photo
def cabin_windows():
    # Roughly 20.0 in pitch: 18 forward + 2 overwing + 14 aft? Exact pitch refined on EI-ENF photo
    fwd = [243.5 + 20.0 * i for i in range(20)]
    ovw = [658.1, 700.5]
    aft = [740.0 + 20.0 * i for i in range(22)]
    return fwd + ovw + aft
