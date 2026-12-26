"""The A320 family from one set of parts: A319 is shorter ahead of and behind the wing, A321 longer. Inches.
A livery is drawn once: front(o, reg), rear(o, reg), fin(o, reg) and engine(o), each moved with its part of the plane."""
import re, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).parent))
import shape as S
PLUG = {'A319': (-63.0, -83.9), 'A320': (0.0, 0.0), 'A321': (168.1, 105.1)}   # 1.60 and 2.13 m less, 4.27 and 2.67 m more
def moved(d, a, b):
    """The outline with everything behind x = 460 moved by a, behind 900 by a + b."""
    return re.sub(r'(-?\d+(?:\.\d+)?),(-?\d+(?:\.\d+)?)', lambda m: f'{S.f(float(m[1]) + (a + b if float(m[1]) > 900 else a if float(m[1]) > 460 else 0))},{m[2]}', d)
def grad(i, y0, y1, *stops):
    n = len(stops) - 1
    return f'<linearGradient id="{i}" x1="0" y1="{y0}" x2="0" y2="{y1}" gradientUnits="userSpaceOnUse">' + ''.join(f'<stop offset="{(s[0] if isinstance(s, tuple) else S.f(k / n))}" stop-color="{(s[1] if isinstance(s, tuple) else s)}"/>' for k, s in enumerate(stops)) + '</linearGradient>'
def door(x, c, w):
    """A cabin door, its left edge at x: frame, sill, warning, handle and porthole."""
    return (f'<rect x="{S.f(x-3)}" y="90.4" width="43" height="3.8" rx="1.2" fill="#4a5056"/><path d="M{S.f(x+6)},16.6H{S.f(x+31)}Q{S.f(x+37)},16.6 {S.f(x+37)},22.6V84.5Q{S.f(x+37)},90.4 {S.f(x+31)},90.4H{S.f(x+6)}Q{S.f(x)},90.4 {S.f(x)},84.5V22.6Q{S.f(x)},16.6 {S.f(x+6)},16.6z" fill="none" stroke="{c}" stroke-width="{w}"/>'
        f'<rect x="{S.f(x+15)}" y="31.6" width="5" height="2.6" rx=".4" fill="#d2453f" opacity=".85"/><rect x="{S.f(x+16.2)}" y="44" width="1.8" height="8" rx=".9" fill="#1f2a3a"/><circle cx="{S.f(x+27)}" cy="46.5" r="3.4" fill="#cfd5da"/><circle cx="{S.f(x+27)}" cy="46.5" r="2.4" fill="#12181f"/><path d="M{S.f(x+24)},54.4h6M{S.f(x+24.6)},56.2h4.8M{S.f(x+25.2)},58h3.6" stroke="#d2453f" stroke-width=".7" opacity=".7"/>')
EXIT = lambda cx, c: f'<rect x="{S.f(cx-10)}" y="35.5" width="20" height="37" rx="4.5" fill="none" stroke="{c}" stroke-width="1.7"/><rect x="{S.f(cx-3)}" y="65.5" width="6" height="2" rx=".5" fill="#c8322b" opacity=".85"/>'
def draw(kind, L, reg, sharklet=False):
    a, b = PLUG[kind]; o = []; A = o.append
    W = 1479.1 + a + b; body = moved(S.BODY, a, b); line = L.LINE
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {S.f(W + 40.9)} 490"><defs>')
    A(L.defs() + grad('nac', 118, 207, *L.NACELLE) + grad('lip', 120, 200, '#8a949c', '#f5f8fa', '#aeb7be', '#e3e8eb', '#5d676f') + grad('hot', 138, 188, '#4e5459', '#9ca3a8', '#60666b', '#2f3438')
      + '<linearGradient id="wing" x1="690" y1="76" x2="698" y2="116" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#e6ebee"/><stop offset=".3" stop-color="#ccd3d9"/><stop offset=".72" stop-color="#a3adb6"/><stop offset="1" stop-color="#7f8a94"/></linearGradient>' + grad('root', 105, 147, '#8a949d', '#6d7780', '#4c555d') + '<linearGradient id="pod" x1="0" y1="0" x2="0" y2="1">' + ''.join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in zip((0, .3, .7, 1), getattr(L, 'POD', ('#d9dfe3', '#b9c2c9', '#8a959e', '#59646d')))) + '</linearGradient>' + grad('stab', 21, 55, '#e4e9ed', '#b4bec7', '#7c8791', '#55606a')
      + '<linearGradient id="glass" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3f4c59"/><stop offset=".5" stop-color="#19212a"/><stop offset="1" stop-color="#0d1218"/></linearGradient>' + S.window_def()
      + f'<clipPath id="b"><path d="{body}"/></clipPath><clipPath id="fc"><path d="{S.FIN}"/></clipPath><clipPath id="mb"><path d="{S.BODY}"/></clipPath><clipPath id="nc"><path d="{S.NAC}"/></clipPath></defs>')
    mid, rear = f'<g transform="translate({S.f(a)},0)">', f'<g transform="translate({S.f(a + b)},0)">'
    ant = 'fill="#e6ebee" stroke="#9aa3aa" stroke-width=".6"'
    A(f'<path d="M236,1L246,-17L254,-16L253,1z" {ant}/>{mid}<path d="M638,-1L644,-13L650,-13L651,-1z" {ant}/><path d="M402,162L409,172L415,171L412,162z" fill="#aeb7be" stroke="#7d868d" stroke-width=".5"/></g>')
    A(f'{rear}<path d="M1088,-1L1094,-15L1101,-14L1102,-1z" {ant}/><path d="M1064,151L1072,160L1077,158L1074,149z" fill="{L.BELLY[2]}" stroke="#20262c" stroke-width=".5"/>')
    A('<path d="M1440,-206L1447,-206M1430,-160L1437,-160M1418,-105L1425,-105M1405,-46L1412,-46" stroke="#2c3238" stroke-width=".8"/>')
    A(f'<path d="{S.FIN}" fill="url(#fin)"/><g clip-path="url(#fc)">'); L.fin(A, reg)
    A(f'<path d="{S.RUDDER}" fill="none" stroke="{line}" stroke-width=".8" opacity=".5"/></g></g>')
    A(f'<path d="{body}" fill="url(#body)"/><g clip-path="url(#b)">{rear}'); L.rear_paint(A); A('</g>'); L.front_paint(A)
    A(f'<path d="M38,68Q43,105 39,143" fill="none" stroke="{line}" stroke-width=".6" opacity=".45"/><path d="{body}" fill="url(#round)"/></g>')
    A(f'{rear}<path d="{S.APU_EXHAUST}" fill="url(#hot)" stroke="#24292e" stroke-width=".5"/><path d="{S.APU_LIP}" fill="#454c54" stroke="#1f2428" stroke-width=".4"/></g>')
    A(f'<rect x="61" y="96" width="13" height="15" rx="2.5" fill="none" stroke="{line}" stroke-width=".6" opacity=".6"/><rect x="64" y="100" width="7" height="7" rx="1.2" fill="#e6ecf2" stroke="#50627a" stroke-width=".4"/><path d="M111,118L118,119.4L116,121.6L110,120z" fill="#c8d2dc" stroke="#304056" stroke-width=".4"/>')
    A(f'<rect x="286" y="96" width="72" height="48" rx="4" fill="none" stroke="{line}" stroke-width=".7" opacity=".6"/><path d="M286,97.6H358" stroke="{line}" stroke-width="1.2" opacity=".6"/>')
    # Windows a frame apart, from behind the front door to before the rear one; none where a door of the A321 is.
    if kind == 'A321': doors = [470.0, 1010.0]; exits = []; xs = [246.5 + 21 * i for i in range(60)]
    else: doors = []; exits = [602.5 + a] if kind == 'A319' else [570.0, 602.5]; xs = [245.5 + 20.95 * i for i in range(15 + round(a / 21))] + ([570.0 + a] if kind == 'A319' else []) + exits + [624.5 + a + 21 * i for i in range(23 + getattr(L, 'MORE_WINDOWS', 0) + round(b / 21))]
    end = 1140 + a + b
    A(''.join(f'<use href="#w" x="{S.f(x)}" y="54.2"/>' for x in xs if x < end - 8 and all(abs(x - d) > 22 for d in doors)))
    A(''.join(EXIT(x, getattr(L, 'DOOR_REAR', L.DOOR)) for x in exits))
    A(door(183.5, L.DOOR, L.DOOR_W) + ''.join(f'<rect x="{S.f(d-15)}" y="21" width="30" height="74" rx="6" fill="none" stroke="{L.DOOR}" stroke-width="{L.DOOR_W}"/>' for d in doors) + rear + door(1143.5, getattr(L, 'DOOR_REAR', L.DOOR), L.DOOR_W)
      + f'<path d="M850,90.5H916" stroke="{line}" stroke-width="1.2" opacity=".6"/><rect x="850" y="89" width="66" height="48" rx="4" fill="none" stroke="{line}" stroke-width=".7" opacity=".6"/><rect x="1012" y="104" width="36" height="40" rx="4" fill="none" stroke="{line}" stroke-width=".7" opacity=".6"/></g>')
    A(S.cockpit_svg()); L.front(A, reg); A(rear); L.rear(A, reg); A('</g>')
    A(f'{mid}<path d="{S.BELLY_FAIRING}" fill="url(#belly)" stroke="{line}" stroke-width=".6" stroke-opacity=".7"/>'); getattr(L, 'over_belly', lambda A: None)(A)
    # Under the wing, so drawn before it: only their rear ends show behind its edge. First the shadow they and the wing throw on the body.
    A(f'<g clip-path="url(#mb)"><path d="{S.WING_ROOT}" transform="translate(7,9)" fill="#0b1420" opacity=".16"/><path d="{S.WING}" transform="translate(7,9)" fill="#0b1420" opacity=".16"/><path d="{S.FLAP_CANOES}" transform="translate(4,6)" fill="#0b1420" opacity=".22"/></g>')
    A(f'' + ''.join(f'<path d="{q}z" fill="url(#pod)" stroke="{getattr(L, "POD_LINE", "#59646d")}" stroke-width=".5"/>' for q in S.FLAP_CANOES.split('z') if q))
    A(f'<path d="{S.WING_ROOT}" fill="url(#root)" stroke="#59646d" stroke-width=".6"/><path d="{S.WING}" fill="url(#wing)" stroke="#4f5a64" stroke-width=".7"/><path d="{S.WING_SLAT}" fill="none" stroke="#5e6a74" stroke-width=".7" opacity=".7"/><path d="M500,111.9L588,98.6L660,84.3L800,60.4" fill="none" stroke="#fbfcfd" stroke-width="1.6" opacity=".9"/><path d="{S.WING_FLAP}" fill="none" stroke="#4a555e" stroke-width=".7" opacity=".6"/>')
    if sharklet: A(f'<path d="{S.SHARKLET_ROOT}" fill="url(#wing)"/><path d="M796.7,61C804,59 811,56.4 816.7,52.7C823,49.2 828,45 833,40M871,40C869.6,44 868.4,47.8 866.7,51.7C865,55.6 863,58.4 860.7,60.7L856.7,64L798,82.3" fill="none" stroke="#4f5a64" stroke-width=".7"/>'); L.sharklet(A)
    else: A(f'<path d="{S.WINGTIP_FENCE}" fill="#e6ebee" stroke="#4f5a64" stroke-width=".7"/>')
    A(f'</g>{rear}<path d="{S.STAB_ROOT}" fill="{getattr(L, "PLATE", "#c4ccd2")}" stroke="#8d969d" stroke-width=".7"/><rect x="1236" y="42" width="7" height="5" fill="none" stroke="{getattr(L, "STENCIL", "#d44b45")}" stroke-width=".7"/><path d="{S.STAB}" fill="url(#stab)" stroke="#4a555e" stroke-width=".7"/><path d="M1260,41.5L1408,21.5L1448,22.0" fill="none" stroke="#f2f5f8" stroke-width="1.2" opacity=".75"/><path d="{S.STAB_ELEV}" fill="none" stroke="#4a555e" stroke-width=".7" opacity=".7"/></g>')
    A(f'{mid}<path d="{S.PYLON}" fill="#b7c0c7" stroke="#58636c" stroke-width=".6"/><path d="{S.EXHAUST_NOZZLE}" fill="url(#hot)" stroke="#2b3035" stroke-width=".6"/><path d="{S.EXHAUST_PLUG}" fill="#50565c" stroke="#22262a" stroke-width=".5"/><path d="{S.EXHAUST_COLLAR}" fill="#9fa8b0" stroke="#4f5860" stroke-width=".5"/><path d="{S.NAC}" fill="url(#nac)" stroke="#626d75" stroke-width=".6"/><g clip-path="url(#nc)">')
    L.engine(A)
    A('<path d="M456,118H471Q475,162 471,207L456,207z" fill="url(#lip)"/><path d="M471,118Q475,162 471,207" fill="none" stroke="#626d75" stroke-width=".8"/><rect x="476" y="176" width="10" height="4.5" rx="0.8" fill="#3a4148"/><circle cx="478" cy="186" r="1.8" fill="#23282d"/><path d="M518,119Q522,162 518,207M547,122Q551,162 547,203" fill="none" stroke="#7d8790" stroke-width=".6" opacity=".65"/></g></g></svg>')
    return '\n'.join(o)
