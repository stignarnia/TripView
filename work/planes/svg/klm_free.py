"""KLM, 2002, with the straight line: measured on PH-BXN, 19 July 2013, left side, and PH-BXZ, 14 July 2012, right side. Crown and letters after the airline's logo."""
from kit738 import *; import kit738
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',L('klm') if 'L' in globals() else open(H.parent/'refs/logos/klm.svg').read())]
NAVY,KB='#0b1f5c','#1d62ad'; PLANES={'PH-BXN':1}
LINE=[(-30,95),(60,94.5),(180,93),(320,92),(700,92),(1100,92.5),(1240,93),(1301,92),(1346,89.5),(1389,86),(1433,82),(1480,76),(1540,66)]
def path(dy):
    P=[(x,y+dy) for x,y in LINE]; o=f'{P[0][0]},{P[0][1]:.1f}'
    for i in range(len(P)-1): a,b,c,e=P[max(i-1,0)],P[i],P[i+1],P[min(i+2,len(P)-1)]; o+=f'C{b[0]+(c[0]-a[0])/6:.1f},{b[1]+(c[1]-a[1])/6:.1f} {c[0]-(e[0]-b[0])/6:.1f},{c[1]-(e[1]-b[1])/6:.1f} {c[0]},{c[1]:.1f}'
    return o
def draw(reg,plain=False):
    if not kit738._s: kit738._s.append(B738())
    m=kit738._s[0].at((894,654)); ys,xs=np.nonzero(m); px=lambda c:X(c/2); py=lambda c:Y(c/2); x0,x1,y0,y1=px(xs.min()),px(xs.max()),py(ys.min()),py(ys.max())
    hull=f'<path d="M{path(0)}L1620,50V-60H-30z" fill="url(#kb)"/><path d="M{path(-5.200)}" fill="none" stroke="{NAVY}" stroke-width="0"/><path d="M{path(-2.600)}" fill="none" stroke="{NAVY}" stroke-width="5.200"/>'
    tail=level(sized(D,1436,-97,74.500,128,KB))
    top=fit(D,279,366,W-49,W-10.500,'#f3f5f7')+text('Royal Dutch Airlines',274,W+42,8.800,NAVY,'Bold',width=86)+text('AIRFRANCE KLM',76,W+42,4.600,'#6d7682','SemiBold',width=42)+sky(136,W-2,'#dfe7f0')
    top+=text('The Flying Dutchman',1113,W+45,7,NAVY,'SemiBold',width=70)
    y=W-12.500; top+=f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{text("BOEING 737-800",1299,y,6.200,NAVY,"ExtraBold",width=61)}</g>'
    if not plain: top+=letters(reg,1129,W-22,10.800,' id="tail"',colour='#eef1f4',wide=1.0,w=14)+f'<g transform="translate(1200,{W-22})"><path d="M0,0h15v3.500h-15z" fill="#c8202c"/><path d="M0,3.500h15v3.500h-15z" fill="#f3f4f6"/><path d="M0,7h15v3.500h-15z" fill="#21468b"/><path d="M20,0h15v10.500h-15z" fill="#24327e"/></g>'
    cx=x0+.36*(x1-x0); cowl=sized(D,cx,y0+.52*(y1-y0),17,30,KB)
    tip=f'<path d="M{X(1372)},{Y(488)}L{X(1446)},{Y(516)}H{X(1500)}V{Y(330)}H{X(1372)}z" fill="#dfe3e6"/>'+sized(D,X(1451),Y(441),18,24,KB)
    return plane(hull=hull,tail=tail,top=top,tip=tip,cowl=cowl,gone=(13,15),fin_colour='#eceff1',white_doors=f'<path d="M{path(0)}L1620,50V-60H-30z"/>',
      defs=grad('kb',0,95,(0,'#3f83cf'),(.18,'#4f97e0'),(.5,'#2f74c4'),(1,'#1f5aa6')))
if __name__=='__main__': run(draw,PLANES)
