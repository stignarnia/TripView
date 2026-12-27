"""Malta Air on the 737 MAX 8-200: measured on 9H-VUA, 16 September 2025, left side, laid flat. The letters are drawn from the photo, for they are slimmer than those of the logo; the triangles of the fin stand in a lattice fitted to it, in the shades they have there (malta_trace.py)."""
from max8 import *; from ryanair_max import flags,tip_word; import json
RED,GOLD='#d0112b','#f5c400'; PLANES=['9H-VUA']; P_=lambda t:'M'+'L'.join(t.split())+'z'
def A_(o0,o1,i0,i1,t0,t1): m=(t0+t1)/2; return P_(f'{t0},17 {t1},17 {o1},85 {i1},85 {i1-4.3:.1f},72 {i0+4.3:.1f},72 {i0},85 {o0},85')+P_(f'{m+.8:.1f},32.500 {m-7.6:.1f},56 {m+9:.1f},56')
MALTA=[P_('235,17 256.500,17 279.700,52.500 297.500,17 319,17 319,85 299,85 299,53 286.500,80 270.500,80 256.500,58 256.500,85 235,85'),A_(329.600,412.500,353,389.500,358.400,381.300),P_('421,17 443,17 443,67 479,67 479,85 421,85'),P_('468.300,17 536,17 536,29.800 513.700,29.800 513.700,85 491.500,85 491.500,29.800 468.300,29.800'),A_(532.300,615,556,591.500,558.700,581.900)]
AIR=[A_(653.500,729,676,707,679,701.400),P_('735.500,17 757,17 757,85 735.500,85'),'M771,17H815C835,17 843.500,24 843.500,37C843.500,47 838,54 828,57L845,85H820L806,59.500H796V85H771zM796,28.500V44.500H812C818,44.500 821,41.500 821,36.500C821,31 818,28.500 812,28.500z']
F_=json.load(open(H.parent/'refs/logos/malta_fin.json')); BY_EYE={(-2,-1,1):(140,150,165),(-3,0,0):(196,200,203),(-3,0,1):(190,194,196),(-3,-1,1):(214,214,214),(-4,-1,1):(214,214,214)}   # In front of the fin the lattice cannot be fitted.
def fin():
    b,r,a=(32.200,.600),F_['row'],F_['at']; at=lambda i,j:(a[0]+b[0]*i+r[0]*j,a[1]+b[1]*i+r[1]*j); by={}
    for i,j,up,c in F_['shades']:
        c=BY_EYE.get((i,j,up),c if i>-4 or j>0 else (214,214,214))
        l=.3*c[0]+.59*c[1]+.11*c[2]; v=max(120,min(244,244-(216-l)*1.15)); v=round(v/6)*6; T=[(i+j/2,j),(i+1+j/2,j),(i+.5+j/2,j+1 if up else j-1)]
        by.setdefault(f'#{v-3:02x}{v:02x}{v+1:02x}',[]).append('M'+'L'.join('%.1f,%.1f'%at(*t) for t in T)+'z')
    k=''.join(f'<path d="{"".join(d)}" fill="{c}" stroke="{c}" stroke-width=".5"/>' for c,d in by.items())
    X='M1398.400,-108.100L1411.900,-131.500L1394.900,-155L1450.200,-131.300L1423.100,-185.200L1449.200,-169.500L1469.800,-183.300L1452,-131.300L1502.200,-150.800L1489.400,-127L1501.900,-103.600L1452,-127.500L1471.700,-70.100L1450.800,-87.500L1428.900,-72.400L1449,-127.500z'
    return k+f'<path d="{X}" fill="#f4f5f6" stroke="#f4f5f6" stroke-width="7.500" stroke-linejoin="miter"/><path d="{X}" fill="{RED}"/>'
EDGE=pts('50,142 74,138.500 120,136 200,133.500 300,130.500 420,129 528,128.600 700,129.500 900,130.800 997,130 1094,126 1172,120.700 1240,115.500 1303,107 1400,92')
def draw(reg,plain=False):
    up=[(x,y-6) for x,y in EDGE]; hull=f'<path d="{smooth(up)}V200H50z" fill="#a4abb0"/><path d="{smooth(EDGE)}V200H50z" fill="url(#rd)"/>'; w=lambda ds,a,b,c,d,k:fit(ds,a,b,c,d,k)
    top=f'<path d="{"".join(MALTA+AIR)}" fill="url(#lt)" fill-rule="evenodd"/>'
    if not plain: top+=flags(reg,1014.500,75.800,11.400,17)+letters(reg,1057,75.800,11.600,' id="tail"',colour='#2b3035',wide=.98,w=15)
    cowl='<path d="M530,154H670V200H530z" fill="#a4abb0"/><path d="M530,162.500H670V200H530z" fill="url(#rd2)"/>'+fit(MALTA+AIR,549,648,130,144,RED)
    return plane(MAX,hull=hull,tail=fin(),top=top,cowl=cowl,tip=f'<path d="M910,50.500H985V65H910z" fill="{GOLD}"/>'+tip_word(MALTA,'#eef0ea',943,38,46),fin_colour='#eef0f1',lead='#fbfcfc',parts={'fairing':'url(#rd)','tip':'url(#tp)','scimitar':GOLD,'cone':'#59626a'},
      defs=grad('rd',105,160,(0,'#d0112b'),(.5,'#b80e24'),(1,'#7c0817'))+grad('rd2',160,192,(0,'#c60f28'),(1,'#7c0817'))+grad('lt',17,85,(0,'#e02338'),(.6,'#d0112b'),(1,'#c00f26'))+grad('tp',-28,57,(0,'#b30d23'),(1,'#d0112b')))
if __name__=='__main__': run(draw,PLANES)
