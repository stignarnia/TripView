"""Wingo, on a plane that was Copa's: measured on HP-1523CMP, 23 October 2021 and 24 March 2026, left side. The word after the airline's logo, the bird on the fin traced corner by corner."""
from kit738 import *
PLANES={'HP-1523CMP':1}; V='#312e7d'; INKY='#2b2870'; q=fin([(1240,171),(1290,171),(1236,412),(1159,274.6)])
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',open(H.parent/'logos/wingo.svg').read())]
BIRD='M1100,278L1145,293L1166,344L1184,287C1187,279 1192,273 1203,272.5L1226,271.5C1231,271 1234,274 1233,276.5C1222,279 1219,285 1216,297C1214,303 1213,307 1216,312L1232,341L1253,287C1256,276 1262,271 1270,269L1330,260L1330,398L1239,398.5C1232,399 1227,398 1224,393L1198.500,348.500C1195,360 1192,374 1189,384C1186,392 1182,402 1170,402L1165,402C1160,402 1156,400 1153,392L1121,323L1080,323z'
def flag(x,y,w,h): return f'<g transform="translate({x:.2f},{y:.2f})"><path d="M0,0h{w}v{h/2}h-{w}z" fill="#f6c21a"/><path d="M0,{h/2}h{w}v{h/4}h-{w}z" fill="#1c3f94"/><path d="M0,{h*.75}h{w}v{h/4}h-{w}z" fill="#c8202c"/><ellipse cx="{w/2}" cy="{h/2}" rx="{h*.15:.2f}" ry="{h*.19:.2f}" fill="#f4f6f7" stroke="#a5202c" stroke-width=".5"/></g>'
def com(x,y,h,s,c):
    """.com in round letters of even strokes: x where the point begins, y the line, h the height of the small letters."""
    r=(h-s)/2; k=y-h/2; a=r*math.cos(.75); b=r*math.sin(.75); x+=s*1.3+r+.8; o=f'<path d="M{x+a:.2f},{k-b:.2f}A{r:.2f},{r:.2f} 0 1 0 {x+a:.2f},{k+b:.2f}" />'; d=f'<circle cx="{x-r-s*1.05-.8:.2f}" cy="{y-s*.65:.2f}" r="{s*.65:.2f}" fill="{c}"/>'
    x+=2*r+s*1.1; o+=f'<circle cx="{x:.2f}" cy="{k:.2f}" r="{r:.2f}"/>'; x+=r+s*1.6; e=r*.72
    o+=f'<path d="M{x:.2f},{y}V{k-r+e:.2f}A{e:.2f},{e:.2f} 0 0 1 {x+2*e:.2f},{k-r+e:.2f}V{y}M{x+2*e:.2f},{k-r+e:.2f}A{e:.2f},{e:.2f} 0 0 1 {x+4*e:.2f},{k-r+e:.2f}V{y}"/>'
    return f'<g fill="none" stroke="{c}" stroke-width="{s}">{o}</g>'+d
def address(x,y,wide,c):
    """wingo.com, wide inches of it, standing on y."""
    w=wide*.585; h=w*117/595; return fit(D,x,x+w,y-h,y+h*41.5/117,c)+com(x+w+.5,y,h,h*.17,c)
A='A{0},{0} 0 0 1 '.format
ROUND={'w':(1.6,'M0,-1H.05C.17,-1 .2,-.93 .23,-.84L.46,-.06H.54L.8,-.82C.84,-.94 .9,-1 1,-1M.84,-.88L1.1,-.06H1.18L1.42,-.82C1.46,-.95 1.5,-1 1.6,-1'),'i':(0,'M0,0V-1'),'n':(.8,'M0,0V-.6'+A(.4)+'.8,-.6V0'),'g':(1,'M1,-1V.02C1,.27 .8,.42 .5,.42C.3,.42 .18,.38 .06,.28M1,-.5A.5,.5 0 1 1 1,-.501'),'o':(1,'M1,-.5A.5,.5 0 1 1 1,-.501'),'.':(0,'M0,-.02V.02'),'c':(.86,'M.86,-.85A.5,.5 0 1 0 .86,-.15'),'m':(1.36,'M0,0V-.66'+A(.34)+'.68,-.66V0M.68,-.66'+A(.34)+'1.36,-.66V0'),
 'H':(.72,'M0,0V-1M.72,0V-1M0,-.5H.72'),'P':(.62,'M0,0V-1H.32A.3,.3 0 0 1 .32,-.4H0'),'-':(.34,'M0,-.4H.34'),'1':(.2,'M0,-.84L.2,-1V0'),'5':(.58,'M.54,-1H.1L.06,-.58C.2,-.66 .58,-.68 .58,-.32C.58,.06 .1,.08 0,-.16'),'2':(.56,'M.02,-.76C.06,-1.08 .54,-1.08 .54,-.72C.54,-.5 .2,-.24 0,0H.58'),'3':(.56,'M.02,-.84C.12,-1.06 .52,-1.04 .52,-.76C.52,-.56 .34,-.53 .2,-.53C.36,-.53 .56,-.48 .56,-.27C.56,.06 .1,.08 0,-.17'),'C':(.82,'M.82,-.86A.5,.5 0 1 0 .82,-.14'),'M':(.92,'M0,0V-.76A.23,.24 0 0 1 .46,-.76V-.12M.46,-.76A.23,.24 0 0 1 .92,-.76V0')}
def rounded_letters(t,x,y,wide,h,s,c,gap=.3):
    """A line of round letters of even strokes: h tall and wide from edge to edge, standing on y."""
    k=h-s; full=sum(ROUND[a][0] for a in t)+gap*(len(t)-1); kx=(wide-s)/full; o=''; X=x+s/2
    from svgpathtools import parse_path
    for a in t:
        d=parse_path(ROUND[a][1]); n=[]
        for part in d.continuous_subpaths():
            z=[part.point(i/40) for i in range(41)] if len(part)>1 or 'A' in ROUND[a][1] or 'C' in ROUND[a][1] else [part.point(0),part.point(1)]
            n.append('M'+'L'.join(f'{X+p.real*kx:.2f},{y-s/2+p.imag*k:.2f}' for p in z))
        o+=''.join(n); X+=(ROUND[a][0]+gap)*kx
    return f'<path d="{o}" fill="none" stroke="{c}" stroke-width="{s}" stroke-linecap="round" stroke-linejoin="round"/>'
def draw(reg,plain=False):
    tail=f'<path d="{q("M1121,323L996,475L996,520L1400,520L1400,120L1121,120z")}" fill="{V}"/><path d="{q(BIRD)}" fill="#f2f3f4"/>'
    x,y=q.M@np.array([1238.5,180,1]); x2,y2=q.M@np.array([1258,190.5,1]); tail+=flag(x,y,x2-x,y2-y)
    edge=[(1290,-105),(1256,-67),(1217,-18),(1202,5.7),(1172,26),(1108,55.6),(1047,76),(1000,92),(960,107)]
    p='M'+'L'.join(f'{a},{W+b:.1f}' for a,b in edge[:2]); P=[(a,W+b) for a,b in edge]
    for i in range(1,len(P)-1): a,b,c,d=P[i-1],P[i],P[i+1],P[min(i+2,len(P)-1)]; p+=f'C{b[0]+(c[0]-a[0])/6:.1f},{b[1]+(c[1]-a[1])/6:.1f} {c[0]-(d[0]-b[0])/6:.1f},{c[1]-(d[1]-b[1])/6:.1f} {c[0]},{c[1]:.1f}'
    p+='L960,220H1620V-40H1308z'; hull=f'<path d="{p}" fill="url(#violet)"/>'
    top=fit(D,277,522,W-23,W+42.3,V)+rounded_letters('wingo.com',1128.5,W-14.6,87.5,10,1.7,INKY,.34)+flag(90,W+19.5,21,11.6)
    top+=f'<path d="M204.500,{W-26}h19v29.500h-19z" fill="{V}"/><circle cx="214" cy="{W-16.5}" r="4.600" fill="none" stroke="#e9eaf2" stroke-width="1.300"/><path d="M208,{W-4}h12M209.500,{W-.5}h9" stroke="#b9b8d8" stroke-width="1.100"/>'
    if not plain: top+='<g id="tail">'+rounded_letters(reg,998,W+32,110,11.6,2.5,'#999aa3',.26)+'</g>'
    top+=f'<g transform="translate(1113,{W+20})"><path d="M0,0h19v11h-19z" fill="#fff"/><path d="M9.500,0h9.500v5.500h-9.500z" fill="#c8202c"/><path d="M0,5.500h9.500v5.500h-9.500z" fill="#1d3a86"/><circle cx="4.700" cy="2.800" r="1.200" fill="#1d3a86"/><circle cx="14.200" cy="8.200" r="1.200" fill="#c8202c"/></g>'
    if not plain: top+=text('481',1296,W-27,6,'#eceef4','ExtraBold',width=11)
    cowl=f'<path d="M554,90H700V230H554z" fill="url(#violet2)"/>'+f'<g transform="translate(0,0)">{address(562,160,75,"#f2f3f6")}</g>'
    tip=f'<path d="M{X(1372)},{Y(488)}L{X(1446)},{Y(516)}H{X(1500)}V{Y(330)}H{X(1372)}z" fill="{V}"/>'
    s=plane(hull=hull,tail=tail,top=top,tip=tip,cowl=cowl,fin_colour='#f2f4f5',white_doors='<path d="M1230,-20H1330V200H1230z"/>',gone=(15,),
      defs=grad('violet',6,168,(0,'#4b4896'),(.25,'#3a3788'),(.55,'#2f2c78'),(1,'#1a1850'))+grad('violet2',118,207,(0,'#403d8c'),(.4,'#312e7d'),(1,'#1b1952')))
    # The blade below the wing tip, that this plane was given later.
    u=lambda a,b:f'{(a-1004)/.82+970:.1f},{(b-377)/.82-33.4:.1f}'
    blade=f'<path d="M{u(932,464)}L{u(938,470)}C{u(955,483)} {u(965,492)} {u(972,496)}C{u(980,500)} {u(990,501)} {u(995.5,500.5)}C{u(985,497)} {u(982,492)} {u(976,484)}C{u(970,476)} {u(965,468)} {u(961,463)}z" fill="#e3e6e7" stroke="#3a444c" stroke-width=".9" stroke-linejoin="round"/>'
    return s.replace('</svg>',blade+'</svg>')
