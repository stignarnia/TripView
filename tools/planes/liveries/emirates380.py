"""Emirates, 1999, on the A380: measured on A6-EEN, 6 June 2025, left side, laid flat, and 13 May 2022, left side (the grey sign of Expo 2020, gone on 12 June 2022). Word and sign after the airline's logo; the Arabic word traced from the photo of 16 August 2024."""
from a380 import *; from a380 import DEFS as D8; from svgpathtools import parse_path; from british787 import affine
import numpy as np
_F=affine([(2254.3,-42.6),(2719,-515.8),(2863,-526.9),(2668,47)],[(2214.7,-42.6),(2671,-515.8),(2864.5,-526.9),(2600.500,47)])
def now(x,y):
    """From the inches of the first survey to Airbus's own: by the doors on the hull, by its corners on the fin."""
    if y<0 and x>2150: return tuple(_F(x,y))
    return float(np.interp(x,[0,629,835,1609,1967,2144,2254,2668,2863],[0,626,825,1587,1937,2112,_F(2254,0)[0],_F(2668,0)[0],_F(2863,0)[0]])),y
g=lambda x:now(x,100)[0]
GOLD='#a97c42'; RED,GREEN,BLACK='#e01a22','#00683a','#15171c'
_S=[(q.d(),q.bbox()) for q in parse_path(re.search(r'<path d="([^"]+)"',L('emirates'),re.S)[1]).continuous_subpaths()]
SIGN=[d+'z' for d,b in _S if b[3]<127]; WORD=[d+'z' for d,b in _S if b[3]>=127]
_f=affine([(215,500),(1305,715),(285,850)],[(1064,127),(1314.5,127),(1064,171)])
_A=['198,285 240,285 266,468 428,506 407,325 446,325 471,515 462,540 442,551 218,505 236,482','248,205 278,200 292,250 266,252','295,210 322,207 337,267 311,264','437,203 479,203 549,555 500,558','558,352 601,352 634,605 626,642 600,662 566,656 545,607 584,616 591,600',
 '588,232 633,232 690,505 722,556 872,594 850,470 852,430 880,408 911,416 955,490 980,570 977,630 952,646 905,634 720,601 678,583 652,540','972,305 1013,305 1064,600 1093,606 1040,318 1085,318 1146,640 1141,674 1118,682 1035,661 1006,613 1026,606','1110,330 1155,330 1220,660 1214,690 1180,692 1170,655','1055,695 1088,690 1088,711 1071,722 1099,735 1096,758 1056,759 1052,737 1066,728 1050,712']
ARABIC='<path d="'+''.join('M'+'L'.join('%.1f,%.1f'%_f(*p) for p in pts(t))+'z' for t in _A)+'M'+'L'.join('%.1f,%.1f'%_f(*p) for p in pts('892,456 905,602 935,612 940,562'))+f'z" fill="{GOLD}" fill-rule="evenodd"/>'
E_=lambda *b:fit(SIGN,*b,GOLD)
def band(*r): return moved(through(*r),now)
R_=('1850,261 1892,232 1934,204 2011,154 2087,99.500 2130,73 2170,38 2217.600,1 2244.500,-22 2298,-66 2352,-111 2406,-157 2460,-201 2507,-239 2561,-283.600 2615,-322 2681,-364','2681,-364 2642,-308.500 2601.500,-257 2561,-204 2514,-150 2473.500,-106 2433,-65 2399.500,-32 2359,5 2332,26 2285,55 2231,86 2177,117 2142,135.600 2076.500,171.700 2000,202 1923,234 1850,261')
G_=('2681,-364 2729.500,-396 2776.700,-426.400 2810,-457 2837,-490 2861,-531','2861,-531 2960,-531','2960,-531 2960,-412','2960,-412 2847,-412','2847,-412 2822,-374 2803.600,-345.600 2776.700,-324 2736,-304 2689,-283.600 2642,-264.700 2601.500,-241 2561,-204','2561,-204 2601.500,-257 2642,-308.500 2681,-364')
K_=('2473.500,-106 2507,-123 2547.600,-145 2595,-161.700 2648.700,-178.500 2702.600,-197 2750,-221 2795,-264','2795,-264 2830,-250 2760,-135 2744,-137 2736,-123 2716,-104 2682,-84 2635,-69.400 2588,-59 2534,-42.400 2480,-21 2426,-2 2379,14 2332,26','2332,26 2359,5 2399.500,-32 2433,-65 2473.500,-106')
def expo(cx,cy,r):
    """The sign of Expo 2020, in the grey it had in 2022: rings within rings, words beside and below."""
    o=''
    for n,q,s in ((24,.90,.105),(24,.76,.095),(18,.62,.080),(18,.49,.065)): o+=''.join(f'<circle cx="{cx+r*q*math.cos(2*math.pi*(i+(q<.8)*.5)/n):.1f}" cy="{cy+r*q*math.sin(2*math.pi*(i+(q<.8)*.5)/n):.1f}" r="{r*s:.1f}"/>' for i in range(n))
    t=lambda s,y,w,c,k,x=353.500,h=11.400:text(s,x,y,h,c,k,width=w); return f'<g fill="none" stroke="#a4a7ab" stroke-width="1">{o}</g>'+t('EXPO',101.200,43,'#6d7176','SemiBold')+t('2020',112,41,'#5f6368','SemiBold')+t('DUBAI',122.800,47,'#a9adb1','Light')+t('UAE',134,32,'#a9adb1','Light')+t('OFFICIAL PREMIER PARTNER',155.600,103,'#b9bcc0','Regular',295,6.500)
def draw(reg='A6-EEN',plain=False,sign=True):
    s=A388.map(); s.marks=A388.marks; s.windows=without(s,712,737); r,u=A388.upper; s.upper=(r,[x for x in u if round(x) not in(712,887,913) and x<2010])
    red,gr,bl=band(*R_),band(*G_),band(*K_); fl=f'<path d="{gr}" fill="{GREEN}"/><path d="{bl}" fill="{BLACK}"/><path d="{red}" fill="url(#ek)"/>'
    hull=f'<path d="M768,334C800,325 850,322.500 900,322.500L1700,323C1750,324 1780,327 1802,336z" fill="#c4161f"/>'+fl
    top=fit(WORD,g(421),g(998.600),60,174,GOLD)+f'<g transform="translate({g(1189)-1189:.1f},0)">{ARABIC}</g>'+text('www.emirates.com',430,215.500,25,'#17191c','SemiBold',width=232)+f'<g transform="rotate(-3 86 201)">{text("AIRBUS A380-800",93,202.500,6.500,"#3a3e43","Bold",width=62)}<circle cx="88.500" cy="200" r="2.600" fill="none" stroke="#3a3e43"/></g>'
    if not plain: top+=letters(reg,g(2208),199,13,' id="tail"',colour='#22262b',wide=1.02,w=15)+(expo(316.700,114.500,30.500) if sign else '')
    cowl=E_(968,1035,265,351)+E_(1272,1339,217,303); return plane(s,tip=E_(1983,2009,109,143),hull=hull,tail=fl,top=top,defs=D8+'<linearGradient id="ek" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="-364" y2="261"><stop offset="0" stop-color="#d9161e"/><stop offset=".58" stop-color="#e01a22"/><stop offset="1" stop-color="#b30f16"/></linearGradient>',fin_colour='#f2f3f4',belly_line='#8a9299').replace('</svg>',cowl+'</svg>')
