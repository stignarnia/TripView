"""Air France, 2009, on the 777-300ER: measured on F-GSQS, 31 August 2019, right side, and 13 January 2020, left side. Letters, sign and seahorse after the airline's logo, as in airfrance.py."""
from b777 import *; from british787 import affine
B,R='#101f52','#ee2a24'; P_=re.findall(r'd="([^"]+)"',L('air_france')); HORSE=re.findall(r'<path\s[^>]*?\bd="([^"]+)"',L('air_france_seahorse')); PLANES={'F-GSQS':1}
f=affine([(1170,478),(1252,485),(1117,828),(893,745)],[(2800,-382),(2884,-383.5),(2722,36),(2475,-64)])   # From the enlarged photo of the right side, turned round.
def st(*runs):
    o=''
    for i,r in enumerate(runs): Q=[f(x,y) for x,y in pts(r)]; o+=(smooth(Q) if not i else 'L%.1f,%.1f'%Q[0]+smooth(Q,False))
    return o+'z'
SHAPES=[(st('1210,470 1258,470','1258,479 960,772','960,772 945,785 915,791 876,790','876,790 905,783 925,764','925,764 1210,470'),B),(st('1246,511 980,775','980,775 968,787 948,791','948,791 975,790 990,784 1004,771','1004,771 1235,540'),B),(st('1220,577 1022,777','1022,777 1008,789 988,793','988,793 1010,793 1024,785','1024,785 1216,590'),B),(st('1199,630 1062,768','1062,768 1042,787 1014,795','1014,795 1060,798 1086,797 1112,783 1152,742','1152,742 1170,705 1205,632'),R)]
def draw(reg,plain=False):
    s=B77W.map(); s.marks=B77W.marks; s.windows=without(s,615,764,1310); tail=''.join(f'<path d="{d}" fill="{c}"/>' for d,c in SHAPES); x,y=f(1186,522); tail+=''.join(f'<circle cx="{x+10*math.cos(math.pi*i/6):.1f}" cy="{y+10*math.sin(math.pi*i/6):.1f}" r="1.500" fill="#f7c600"/>' for i in range(12))
    top=fit([P_[1]],322,832,33,73,B)+fit([P_[0]],846,894,35,73,R)+text('AIRFRANCE KLM',150,145,7,'#4a5f8c','SemiBold',width=64)
    y=143.500; top+=f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{text("BOEING 777-300ER",310,y,6.500,"#2a3140","ExtraBold",width=74)}</g><g transform="translate(177,93) scale(1)">{sky(0,0)}</g>'
    if not plain: top+=letters(reg,2225,64,15.500,' id="tail"',colour='#2a3140',wide=1.02,w=14)
    cowl=f'<g transform="translate(1083,194) scale(.064)"><circle cx="249" cy="252" r="236" fill="#fff"/><g fill="#1b2d63">'+''.join(f'<path d="{d}"/>' for d in HORSE[1:])+'</g></g>'
    return plane(s,tail=tail,top=top,cowl=cowl)
