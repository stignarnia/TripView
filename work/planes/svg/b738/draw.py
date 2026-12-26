"""Ryanair Group Boeing 737-8AS (B738) native SVG generator.
Supports EI-* (Irish flag), 9H-* (Maltese flag), and SP-* (Polish flag),
and both split-scimitar and blended winglets as seen on each real airframe.
"""
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, 'svg', 'b738'))
import shape  # noqa: E402

f = shape.f

# Ryanair brand colors (balanced daylight values matching sunlit photos + logo)
RYR_BLUE = '#073590'       # fuselage titles, harp
RYR_FIN_BLUE = '#0d2e72'   # tailfin, belly, winglet (slightly deeper blue like photos)
RYR_YELLOW = '#f1c933'     # harp on fin, fuselage stripe, winglet titles & strake

# --- Load official Ryanair wordmark + harp vector from refs/logos/ryanair_old.svg
def _load_ryanair_logo():
    p = os.path.join(ROOT, 'refs', 'logos', 'ryanair_old.svg')
    tree = ET.parse(p)
    paths = list(tree.getroot().iter('{http://www.w3.org/2000/svg}path'))
    # paths[0] = RYANAIR letters (blue), paths[1] = harp (yellow)
    return paths[0].attrib['d'], paths[1].attrib['d']

RYR_LETTERS_D, RYR_HARP_D = _load_ryanair_logo()

# --- Registration font: clean Helvetica-like stroked vector glyphs inside <g id="tail">
# Each glyph is drawn on a 0..10 (height, -10..0) box with uniform advance width.
GLYPHS = {
    '0': (7.4, ['M1.4,-2.5V-7.5Q1.4,-9.5 3.7,-9.5Q6.0,-9.5 6.0,-7.5V-2.5Q6.0,-0.5 3.7,-0.5Q1.4,-0.5 1.4,-2.5z']),
    '1': (5.0, ['M1.2,-7.6L3.2,-9.5V-0.5']),
    '2': (7.2, ['M1.3,-7.4Q1.4,-9.5 3.6,-9.5Q5.9,-9.5 5.9,-7.4Q5.9,-5.8 4.4,-4.4L1.2,-0.5H6.2']),
    '3': (7.2, ['M1.3,-7.6Q1.4,-9.5 3.6,-9.5Q5.8,-9.5 5.8,-7.4Q5.8,-5.4 3.4,-5.2Q5.9,-5.0 5.9,-2.7Q5.9,-0.5 3.6,-0.5Q1.3,-0.5 1.2,-2.5']),
    '4': (7.4, ['M5.2,-0.5V-9.5L1.0,-3.2H6.4']),
    '5': (7.2, ['M5.8,-9.5H1.7L1.4,-5.2Q2.3,-6.0 3.7,-6.0Q6.0,-6.0 6.0,-3.2Q6.0,-0.5 3.6,-0.5Q1.4,-0.5 1.2,-2.5']),
    '6': (7.2, ['M5.8,-7.7Q5.5,-9.5 3.7,-9.5Q1.3,-9.5 1.3,-5.0V-2.8Q1.3,-0.5 3.7,-0.5Q6.0,-0.5 6.0,-3.0Q6.0,-5.4 3.7,-5.4Q2.0,-5.4 1.3,-4.2']),
    '7': (7.0, ['M1.1,-9.5H6.0L2.6,-0.5']),
    '8': (7.2, ['M3.6,-5.3Q1.4,-5.3 1.4,-7.4Q1.4,-9.5 3.6,-9.5Q5.8,-9.5 5.8,-7.4Q5.8,-5.3 3.6,-5.3Q1.2,-5.3 1.2,-2.9Q1.2,-0.5 3.6,-0.5Q6.0,-0.5 6.0,-2.9Q6.0,-5.3 3.6,-5.3']),
    '9': (7.2, ['M1.4,-2.3Q1.7,-0.5 3.5,-0.5Q5.9,-0.5 5.9,-5.0V-7.2Q5.9,-9.5 3.5,-9.5Q1.2,-9.5 1.2,-7.0Q1.2,-4.6 3.5,-4.6Q5.2,-4.6 5.9,-5.8']),
    '-': (4.6, ['M0.8,-4.1H3.8']),
    'A': (7.8, ['M0.7,-0.5L3.9,-9.5L7.1,-0.5M1.9,-3.3H5.9']),
    'B': (7.6, ['M1.3,-0.5V-9.5H4.4Q6.3,-9.5 6.3,-7.3Q6.3,-5.4 4.3,-5.2H1.3M4.3,-5.2Q6.6,-5.0 6.6,-2.8Q6.6,-0.5 4.5,-0.5H1.3']),
    'C': (7.4, ['M6.3,-7.2Q5.9,-9.5 3.8,-9.5Q1.3,-9.5 1.3,-5.0Q1.3,-0.5 3.8,-0.5Q5.9,-0.5 6.3,-2.8']),
    'D': (7.8, ['M1.3,-0.5V-9.5H3.9Q6.5,-9.5 6.5,-5.0Q6.5,-0.5 3.9,-0.5z']),
    'E': (7.0, ['M5.9,-9.5H1.4V-0.5H6.0M1.4,-5.1H5.3']),
    'F': (6.6, ['M5.7,-9.5H1.4V-0.5M1.4,-5.1H5.1']),
    'G': (7.8, ['M6.5,-7.2Q6.1,-9.5 3.9,-9.5Q1.3,-9.5 1.3,-5.0Q1.3,-0.5 3.9,-0.5Q6.4,-0.5 6.5,-3.0V-4.6H4.1']),
    'H': (7.8, ['M1.4,-9.5V-0.5M6.4,-9.5V-0.5M1.4,-5.1H6.4']),
    'I': (3.4, ['M1.7,-9.5V-0.5']),
    'K': (7.6, ['M1.4,-9.5V-0.5M6.4,-9.5L1.4,-4.4M3.1,-6.1L6.6,-0.5']),
    'L': (6.6, ['M1.4,-9.5V-0.5H6.0']),
    'M': (9.2, ['M1.4,-0.5V-9.5L4.6,-2.2L7.8,-9.5V-0.5']),
    'N': (7.8, ['M1.4,-0.5V-9.5L6.4,-0.5V-9.5']),
    'O': (8.0, ['M1.3,-5.0Q1.3,-9.5 4.0,-9.5Q6.7,-9.5 6.7,-5.0Q6.7,-0.5 4.0,-0.5Q1.3,-0.5 1.3,-5.0z']),
    'P': (7.4, ['M1.4,-0.5V-9.5H4.4Q6.4,-9.5 6.4,-7.0Q6.4,-4.5 4.4,-4.5H1.4']),
    'Q': (8.0, ['M1.3,-5.0Q1.3,-9.5 4.0,-9.5Q6.7,-9.5 6.7,-5.0Q6.7,-0.5 4.0,-0.5Q1.3,-0.5 1.3,-5.0zM4.7,-2.2L6.9,0.2']),
    'R': (7.6, ['M1.4,-0.5V-9.5H4.4Q6.4,-9.5 6.4,-7.1Q6.4,-4.8 4.4,-4.8H1.4M4.1,-4.8L6.5,-0.5']),
    'S': (7.2, ['M6.0,-7.6Q5.8,-9.5 3.6,-9.5Q1.4,-9.5 1.4,-7.5Q1.4,-5.8 3.6,-5.2Q6.1,-4.6 6.1,-2.6Q6.1,-0.5 3.6,-0.5Q1.3,-0.5 1.1,-2.5']),
    'T': (7.2, ['M0.7,-9.5H6.5M3.6,-9.5V-0.5']),
    'U': (7.8, ['M1.4,-9.5V-3.2Q1.4,-0.5 3.9,-0.5Q6.4,-0.5 6.4,-3.2V-9.5']),
    'V': (7.8, ['M0.8,-9.5L3.9,-0.5L7.0,-9.5']),
    'W': (10.4, ['M0.8,-9.5L2.7,-0.5L5.2,-8.0L7.7,-0.5L9.6,-9.5']),
    'X': (7.4, ['M1.0,-9.5L6.4,-0.5M6.4,-9.5L1.0,-0.5']),
    'Y': (7.6, ['M0.8,-9.5L3.8,-4.6L6.8,-9.5M3.8,-4.6V-0.5']),
    'Z': (7.0, ['M1.0,-9.5H6.0L1.0,-0.5H6.0']),
}


def reg_svg(text, x, y, scale=1.28, color='#1b212a', sw=1.45):
    cx = 0.0
    parts = []
    for ch in text:
        adv, segs = GLYPHS[ch]
        for s in segs:
            parts.append(f'<g transform="translate({f(cx)},0)"><path d="{s}"/></g>')
        cx += adv + 0.5
    return (
        f'<g transform="translate({f(x)},{f(y)}) scale({f(scale)})" '
        f'fill="none" stroke="{color}" stroke-width="{sw}" '
        f'stroke-linecap="square" stroke-linejoin="miter">{"".join(parts)}</g>'
    )


def flag_svg(code, x, y, w=20.0, h=12.4):
    """Draw the small national flag left of the registration."""
    if code == 'IE':
        t = w / 3.0
        return (
            f'<g transform="translate({f(x)},{f(y)})">'
            f'<rect x="0" y="0" width="{f(t)}" height="{f(h)}" fill="#169b62"/>'
            f'<rect x="{f(t)}" y="0" width="{f(t)}" height="{f(h)}" fill="#f8f8f6"/>'
            f'<rect x="{f(2*t)}" y="0" width="{f(t)}" height="{f(h)}" fill="#ff883e"/>'
            f'<rect x="0" y="0" width="{f(w)}" height="{f(h)}" fill="none" stroke="#9aa0a6" stroke-width="0.35"/>'
            f'</g>'
        )
    elif code == 'MT':
        hw = w / 2.0
        return (
            f'<g transform="translate({f(x)},{f(y)})">'
            f'<rect x="0" y="0" width="{f(hw)}" height="{f(h)}" fill="#f8f8f6"/>'
            f'<rect x="{f(hw)}" y="0" width="{f(hw)}" height="{f(h)}" fill="#cf142b"/>'
            f'<path d="M2.6,1.6H4.0V2.6H5.0V4.0H4.0V5.0H2.6V4.0H1.6V2.6H2.6z" fill="#c2c6ca" stroke="#cf142b" stroke-width="0.3"/>'
            f'<rect x="0" y="0" width="{f(w)}" height="{f(h)}" fill="none" stroke="#9aa0a6" stroke-width="0.35"/>'
            f'</g>'
        )
    elif code == 'PL':
        hh = h / 2.0
        return (
            f'<g transform="translate({f(x)},{f(y)})">'
            f'<rect x="0" y="0" width="{f(w)}" height="{f(hh)}" fill="#f8f8f6"/>'
            f'<rect x="0" y="{f(hh)}" width="{f(w)}" height="{f(hh)}" fill="#dc143c"/>'
            f'<rect x="0" y="0" width="{f(w)}" height="{f(h)}" fill="none" stroke="#9aa0a6" stroke-width="0.35"/>'
            f'</g>'
        )
    return ''


def draw_b738(
    tail: str,
    flag: str = 'IE',
    winglet: str = 'scimitar',
    out_path: str = None,
    livery: str = 'modern',
):
    """Generate SVG for a Ryanair Group Boeing 737-8AS."""
    body = shape.BODY
    fin = shape.FIN
    hstab = shape.H_STAB
    wing = shape.WING
    nac = shape.NAC

    # Cheatline (bottom royal blue belly + golden yellow upper stripe)
    # Measured from EI-ENF 2025-03-12:
    # Yellow stripe sits cleanly across the lower door edge, curves up smoothly
    # under the radome, and sweeps gently aft to meet the APU exhaust corner.
    BLUE_BELLY = (
        'M3,118C20,115.5 44,110 77,104.5C114,99.5 150,95.5 188,94.0'
        'L1220,94.0C1275,94.0 1335,89 1390,77L1498,46L1504,165L-6,165z'
    )
    YELLOW_STRIPE = (
        'M5,114.2C22,111.5 46,106.0 79,100.5C116,95.2 152,91.0 188,89.5'
        'L1220,89.5C1275,89.5 1335,84.5 1390,72.5L1498,41.5'
        'L1498,48.5L1390,79.5C1335,91.2 1275,96.0 1220,96.0'
        'L188,96.0C152,97.5 116,101.6 79,106.8C46,112.2 22,117.2 5,119.5z'
    )

    # Window positions (x centers, y center ~ 56.0)
    # Standard Ryanair 737-8AS (189 seats): calibrated to EI-ENF photo
    w_fwd = [245.5 + 20.0 * i for i in range(19)]
    w_ovw = [658.1, 700.5]
    w_aft = [742.0 + 20.0 * i for i in range(21)]
    windows = w_fwd + w_ovw + w_aft
    win_y = 56.0

    # Wordmark placement (calibrated to EI-ENF 2025-03-12):
    # Blue harp sits just right of FWD door (x ~ 226..288), RYANAIR letters from x ~ 300..770
    title_x = 222.0
    title_y = 25.5
    title_sx = 2.55
    title_sy = 2.04

    # Split-scimitar ventral strake (yellow downward fin below winglet)
    scimitar_strake = ''
    if winglet == 'scimitar':
        scimitar_strake = (
            '<path d="M976,-12L992,-12L1038,4L1036,8L982,-5z" '
            f'fill="{RYR_YELLOW}" stroke="#8a7218" stroke-width="0.5"/>'
        )

    # Subtle fuselage highlight/shadow gradients (same language as svg/md80)
    o = []
    A = o.append
    A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-14 -316 1582 510">')
    A(f'''<defs>
<linearGradient id="round" x1="0" y1="0" x2="0" y2="158" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#4e5d6c" stop-opacity=".22"/>
  <stop offset=".08" stop-color="#8b98a3" stop-opacity=".06"/>
  <stop offset=".22" stop-color="#fff" stop-opacity=".16"/>
  <stop offset=".38" stop-color="#fff" stop-opacity=".04"/>
  <stop offset=".58" stop-color="#1e2934" stop-opacity=".06"/>
  <stop offset=".78" stop-color="#121c28" stop-opacity=".20"/>
  <stop offset=".92" stop-color="#0a121d" stop-opacity=".38"/>
  <stop offset="1" stop-color="#060c14" stop-opacity=".55"/>
</linearGradient>
<linearGradient id="finshade" x1="1280" y1="-220" x2="1490" y2="-40" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#ffffff" stop-opacity=".10"/>
  <stop offset=".35" stop-color="#0b1f4e" stop-opacity=".02"/>
  <stop offset=".85" stop-color="#06122f" stop-opacity=".18"/>
  <stop offset="1" stop-color="#030a1b" stop-opacity=".28"/>
</linearGradient>
<linearGradient id="nac" x1="0" y1="102" x2="0" y2="180" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#f8f9fa"/>
  <stop offset=".45" stop-color="#eef1f3"/>
  <stop offset=".85" stop-color="#c9d1d6"/>
  <stop offset="1" stop-color="#a5afb6"/>
</linearGradient>
<linearGradient id="lip" x1="0" y1="102" x2="0" y2="178" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#7c8791"/>
  <stop offset=".18" stop-color="#f5f8fa"/>
  <stop offset=".38" stop-color="#9aa5ae"/>
  <stop offset=".62" stop-color="#e3e8ec"/>
  <stop offset="1" stop-color="#4e5861"/>
</linearGradient>
<linearGradient id="hot" x1="0" y1="116" x2="0" y2="168" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#555b60"/>
  <stop offset=".28" stop-color="#a5aaad"/>
  <stop offset=".62" stop-color="#696e72"/>
  <stop offset="1" stop-color="#313538"/>
</linearGradient>
<linearGradient id="wing" x1="650" y1="70" x2="960" y2="40" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#d2d8dc"/>
  <stop offset=".35" stop-color="#a8b2ba"/>
  <stop offset=".75" stop-color="#7c8791"/>
  <stop offset="1" stop-color="#5d6872"/>
</linearGradient>
<linearGradient id="stab" x1="1380" y1="-10" x2="1520" y2="30" gradientUnits="userSpaceOnUse">
  <stop offset="0" stop-color="#e8ecef"/>
  <stop offset=".45" stop-color="#b4bec6"/>
  <stop offset="1" stop-color="#76818b"/>
</linearGradient>
<linearGradient id="glass" x1="0" y1="0" x2="0" y2="1">
  <stop offset="0" stop-color="#465462"/>
  <stop offset=".5" stop-color="#192129"/>
  <stop offset="1" stop-color="#0d1217"/>
</linearGradient>
<g id="w">
  <rect x="-6.0" y="-7.2" width="12.0" height="14.4" rx="4.2" fill="#c9d1d4"/>
  <rect x="-4.7" y="-5.9" width="9.4" height="11.8" rx="3.4" fill="url(#glass)"/>
  <path d="M-3.3,-1.2Q-3.5,-4.4 0,-4.4Q2.6,-4.4 3.2,-2.4z" fill="#92a4b2" opacity=".46"/>
</g>
<clipPath id="bc"><path d="{body}"/></clipPath>
<clipPath id="fc"><path d="{fin}"/></clipPath>
<clipPath id="wc"><path d="{wing}"/></clipPath>
<clipPath id="nc"><path d="{nac}"/></clipPath>
</defs>''')

    # Antennas (crown VHF blade + aft satcom? No, B738 Ryanair has VHF blades)
    A('<path d="M510,1L518,-17L524,-17L524,1z" fill="#f3f5f6" stroke="#9aa3aa" stroke-width=".5"/>'
      '<path d="M350,157.5L356,166.5L365,166.5L363,157.5z" fill="#0b2256" stroke="#06122f" stroke-width=".4"/>'
      '<path d="M980,157.2L987,169L994,168L991,157.2z" fill="#0b2256" stroke="#06122f" stroke-width=".4"/>')

    # Vertical tail fin (all dark royal blue + large golden yellow harp)
    A(f'<path d="{fin}" fill="{RYR_FIN_BLUE}"/>')
    A('<g clip-path="url(#fc)">')
    # Place harp vector (orig box x~0..29, y~0..28) cleanly inside blue fin matching photo
    A(f'<g transform="translate(1370,-168) scale(4.25)" fill="{RYR_YELLOW}">'
      f'<path d="{RYR_HARP_D}"/></g>')
    # Subtle leading-edge metallic anti-ice strip on fin
    A('<path d="M1281,-56.5Q1294,-61.5 1303,-74L1459,-286.5Q1471,-302.5 1487,-303.2L1492,-303.2L1464,-283L1308,-72L1286,-53z" fill="#cfd6dc" opacity=".28"/>')
    A(f'<path d="{fin}" fill="url(#finshade)"/>')
    A('</g>')
    # Rudder hinge line
    A(f'<path d="{shape.RUDDER_HINGE}" fill="none" stroke="#2c4478" stroke-width=".8"/>')

    # Fuselage base white + livery clipped to body
    A(f'<path d="{body}" fill="#f8f9fa"/><g clip-path="url(#bc)">')
    A(f'<path d="{BLUE_BELLY}" fill="{RYR_FIN_BLUE}"/>')
    A(f'<path d="{YELLOW_STRIPE}" fill="{RYR_YELLOW}"/>')

    # Subtle radome panel ring seam
    A('<path d="M35,64Q44,98 36,134" fill="none" stroke="#adb5bc" stroke-width=".7" opacity=".7"/>')

    # Ryanair fuselage wordmark (harp + RYANAIR in blue) — with fill-rule="evenodd" so letter counters are OPEN!
    A(f'<g transform="translate({f(title_x)},{f(title_y)}) scale({f(title_sx)},{f(title_sy)})">'
      f'<path d="{RYR_LETTERS_D}" fill="{RYR_BLUE}" fill-rule="evenodd"/>'
      f'<path d="{RYR_HARP_D}" fill="{RYR_BLUE}"/>'
      f'</g>')

    # Cabin windows (drawn over lettering so window frames clearly break across RYANAIR just like the real plane)
    A(''.join(f'<use href="#w" x="{f(x)}" y="{win_y}"/>' for x in windows))

    # Overwing emergency exit outlines
    for ex, ey, ew, eh, er in shape.EXITS:
        A(f'<rect x="{f(ex)}" y="{f(ey)}" width="{f(ew)}" height="{f(eh)}" rx="{f(er)}" '
          f'fill="none" stroke="#6d7882" stroke-width="1.3"/>')
        A(f'<rect x="{f(ex+0.7)}" y="{f(ey+0.7)}" width="{f(ew-1.4)}" height="{f(eh-1.4)}" rx="{f(er-0.4)}" '
          f'fill="none" stroke="#e4e8eb" stroke-width="0.9"/>')

    # Forward and aft main entry doors
    for dx, dy, dw, dh, dr in (shape.FWD_DOOR, shape.AFT_DOOR):
        A(f'<rect x="{f(dx)}" y="{f(dy)}" width="{f(dw)}" height="{f(dh)}" rx="{f(dr)}" '
          f'fill="none" stroke="#6c757d" stroke-width="1.8"/>')
        A(f'<rect x="{f(dx)}" y="{f(dy)}" width="{f(dw)}" height="{f(dh)}" rx="{f(dr)}" '
          f'fill="none" stroke="#e9ecef" stroke-width="1.1"/>')
        # Small door window
        A(f'<rect x="{f(dx+dw/2-3.4)}" y="{f(dy+17)}" width="6.8" height="9.2" rx="2.6" '
          f'fill="#1c252e" stroke="#cfd6d8" stroke-width="0.7"/>')
        # Door handle recess
        A(f'<path d="M{f(dx+dw-9)},{f(dy+42)}L{f(dx+dw-4)},{f(dy+40.8)}" '
          f'stroke="#adb5bd" stroke-width="1.0"/>')

    # Flag + registration ABOVE the aft cabin windows (inside <g id="tail"> as required by check.py!)
    A(flag_svg(flag, 1110.0, 29.0, w=19.0, h=11.8))
    A(f'<g id="tail">{reg_svg(tail, 1136.0, 40.2, scale=1.22, color="#1a2028", sw=1.45)}</g>')

    # Subtle pitot / static dot on nose
    A('<circle cx="96" cy="94" r="1.2" fill="#8e969d" opacity=".7"/>')

    # Cylindrical fuselage shading on top of livery
    A(f'<path d="{body}" fill="url(#round)"/>')
    A('</g>')

    # Cockpit windows (3 panes, crisp grey frames)
    for pane in shape.COCKPIT:
        A(f'<path d="{shape.poly(pane)}" fill="url(#glass)" stroke="#c7cfd3" stroke-width="1.2" stroke-linejoin="round"/>')

    # Wing-to-body fairing (dark royal blue blending into belly)
    A(f'<path d="{shape.WING_TO_BODY}" fill="{RYR_FIN_BLUE}" stroke="#061436" stroke-width=".6"/>')

    # Flap track fairings (underneath wing trailing edge)
    for fp in shape.FLAP_FAIRINGS:
        A(f'<path d="{fp}" fill="#8b959e" stroke="#5b656e" stroke-width=".6"/>')

    # Main wing + blended winglet (painted blue winglet with yellow RYANAIR!)
    A(f'<path d="{wing}" fill="url(#wing)" stroke="#5c6670" stroke-width=".6"/>')
    A('<g clip-path="url(#wc)">')
    # Bright wing leading edge highlight
    A('<path d="M592,101.5C612,101.5 650,99.5 696,91.5L782,78.5L856,66.5Q886,58 914,34Q944,8 978,-31L998,-50" '
      'fill="none" stroke="#f1f4f6" stroke-width="2.4"/>')
    # Blue blended winglet upper face
    A(f'<path d="M902,38L992,-54L1022,-54L960,55L926,48z" fill="{RYR_FIN_BLUE}"/>')
    # Yellow RYANAIR text along the winglet (vector paths, rotated to match winglet sweep)
    A(f'<g transform="translate(961,-8) rotate(-52) scale(0.185)" fill="{RYR_YELLOW}">'
      f'<path d="{RYR_LETTERS_D}" fill-rule="evenodd"/>'
      f'</g>')
    A('</g>')
    if scimitar_strake:
        A(scimitar_strake)

    # CFM56-7B Engine (core cowl + plug behind fan cowl)
    A(f'<path d="{shape.EXHAUST_PLUG}" fill="#585d61" stroke="#2c3033" stroke-width=".5"/>')
    A(f'<path d="{shape.CORE_COWL}" fill="url(#hot)" stroke="#383d41" stroke-width=".6"/>')
    A(f'<path d="{nac}" fill="url(#nac)" stroke="#5f6a73" stroke-width=".6"/>')
    A('<g clip-path="url(#nc)">')
    # Blue lower fan cowl cleanly below yellow stripe (no gradient bleed)
    A(f'<path d="M524,135L654,142L654,185H524z" fill="{RYR_FIN_BLUE}"/>')
    # Engine yellow stripe cleanly between white upper cowl and royal blue lower cowl
    A(f'<path d="M524,131L654,138L654,145L524,138z" fill="{RYR_YELLOW}"/>')
    # Metallic inlet lip drawn ON TOP so it cleanly bounds the stripes
    A('<path d="M510,100H526Q530,140 526,182H510z" fill="url(#lip)"/>')
    A('<path d="M526,100Q530,140 526,182" fill="none" stroke="#6c7780" stroke-width=".7"/>')
    A('</g>')

    # Horizontal stabilizer (in front of tailcone)
    A(f'<path d="{hstab}" fill="url(#stab)" stroke="#5e6972" stroke-width=".6"/>')
    A('<path d="M1352,20Q1385,11 1474,-4.5L1548,-6.2" fill="none" stroke="#f2f4f5" stroke-width="1.4"/>')

    # Nose anti-collision red beacon (crown + belly)
    A('<circle cx="556" cy="1.8" r="1.6" fill="#d9382c" opacity=".8"/>')
    A('</svg>')

    svg = '\n'.join(o)
    if out_path:
        os.makedirs(os.path.dirname(out_path), exist_ok=True)
        with open(out_path, 'w') as fh:
            fh.write(svg)
    return svg


if __name__ == '__main__':
    tail = sys.argv[1] if len(sys.argv) > 1 else 'EI-ENF'
    flag = sys.argv[2] if len(sys.argv) > 2 else 'IE'
    winglet = sys.argv[3] if len(sys.argv) > 3 else 'scimitar'
    out = sys.argv[4] if len(sys.argv) > 4 else f'/tmp/{tail}.svg'
    draw_b738(tail, flag=flag, winglet=winglet, out_path=out)
    print('wrote', out, os.path.getsize(out), 'bytes')
