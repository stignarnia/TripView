"""easyJet, orange and white, from 2015. A319 measured on OE-LQQ, 23 April 2018, left side; A320 on OE-ICD, 25 September 2023."""
import re,sys,math; from shapes import shape,H; import numpy as np, easyjet as J, nantes; from family import S,grad; from ita_free import letters
PX=[25,204,242,264,511,542,937,969,1005,1268]; IN=[0,179.8,216.9,240.2,500,531.1,950.6,997.9,1035,1332]
def q(x,y):
    t=(x-223)/(987-223); r=[a+(b-a)*t for a,b in ((217.5,271.5),(228,282),(263,313),(298,354))]
    v=float(np.interp(y,r,[0,26.6,57,96.1])) if y<=r[3] else 96.1+(y-r[3])*1.0
    if y<r[0]: v=(y-r[0])*1.2
    return round(float(np.interp(x,PX,IN)),1),round(v,1)
Q=lambda *p:[q(*a) for a in p]; line=lambda p:f'{p[0][0]},{p[0][1]}'+S.smooth(p,start=False)
UP=[(q(420,0)[0],-6)]+Q((432,235.5),(480,247.5),(530,265),(590,283),(650,311),(705,340),(760,362),(829,399)); LOW=Q((829,399),(779,382),(715,357),(640,335),(560,322),(452,303.5),(400,293.5),(350,282.5),(300,272),(245,253.5),(205,249),(150,244),(112,238))
_b=q(868,407); TAIL=[(1034+(1034-_b[0])*6/_b[1],-6),(1034-(1034-_b[0])*175/_b[1],175)]; END=Q((1165,372),(1182,331),(1188,300))+[(1262,-6)]
OE=('#ed2939','#ffffff','#ed2939')
PLANES={'OE-LQQ':'A3192w','OE-LQC':'A3192w','OE-LQL':'A3192w','OE-LKP':'A3192w','OE-IDD':'A320w','OE-ICD':'A320ws','OE-INE':'A320ws','OE-IVZ':'A320ws','OE-IZH':'A320ws','G-EZUR':'A320w','OE-IVK':'A320w'}
def draw(reg):
    s=shape(PLANES[reg]); o=[];A=o.append; E,T,W=s.E,s.T,s.W; a320=s.kind=='A320'
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,(0,'#eef0f1'),(.2,'#fafbfb'),(.55,'#f0f2f3'),(.8,'#d9dde0'),(1,'#aeb6bc'))+grad('or',0,165,(0,'#f2601f'),(.2,'#fb6a28'),(.6,'#ee5418'),(1,'#b83c0c'))+grad('cowl',118,207,*J.NACELLE)+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,66,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{s.d(s.body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath>')
    if a320:
        t=[]; J.front_paint(t.append); J.rear_paint(t.append); J.over_belly(t.append); paint=[re.search(r' d="([^"]+)"',x)[1] for x in t]; k=paint[1].index('L1075,166'); paint[1]='M1187,-5L1050,166'+paint[1][k:]
    else: paint=[f'M{line(UP)}L{line(LOW)}L-20,{LOW[-1][1]}V-10z',f'M{TAIL[0][0]:.1f},{TAIL[0][1]}L{TAIL[1][0]:.1f},{TAIL[1][1]}L{line(END)}z']
    P=''.join(f'<path d="{d}"/>' for d in paint); A(f'<clipPath id="p">{P}</clipPath></defs>')
    A(f'<path d="{s.d(s.aerials)}" fill="#eceff1"/><g clip-path="url(#f)"><path d="M900,-245H{W}V30H900z" fill="#ef571b"/><g transform="translate({T-146.9:.1f},0)"><path d="M1100,8L1181,1.6L1218,-48L1130,-12z" fill="#f1f3f4"/><g transform="translate(1335,-119) rotate(-50) scale(.61) translate(-211,-201)"><path d="{J.LOGO}" fill="#fff" fill-rule="evenodd"/></g><path d="M1206.5,-39.6L1368.8,-229.2" stroke="#d9dfe3" stroke-width="5"/></g></g>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H{W}V200H-20z" fill="url(#hull)"/><g fill="url(#or)">{P}</g></g>'+J.logo(240,15,'.505,.424')+(nantes.art()+nantes.nose() if reg=='OE-IVK' else ''))
    x=1019 if reg[:2]=='G-' else 1031 if reg=='OE-IVK' else 1040 if a320 else 877; A('' if reg[:2]=='G-' else f'<g transform="translate({x+7},21)">'+''.join(f'<rect y="{3*i}" width="16" height="3.05" fill="{c}"/>' for i,c in enumerate(OE))+'<rect x="19" width="16" height="9" fill="#039"/>'+''.join(f'<circle cx="{27+2.9*math.cos(math.pi*i/6):.2f}" cy="{4.5+2.9*math.sin(math.pi*i/6):.2f}" r=".45" fill="#fc0"/>' for i in range(12))+'</g>')
    A(letters(reg,x,32,9.6,' id="tail"',colour='#2b3035',wide=1.2,w=15))
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({'fence':'#ef571b','pod':'#ea5a22','cowl':'url(#cowl)','root':'#eceff1'})+f'<g transform="translate({E-59:.1f},-2)">'); J.engine(A)
    d=s.d(s.ink&s.door,0); A(f'</g><path d="{d}" fill="#87919a" fill-rule="evenodd"/><g clip-path="url(#p)"><path d="{d}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".9" fill-rule="evenodd"/></g><path d="{s.d(s.ink&~s.door,0)}" fill="#3a444c" fill-rule="evenodd"/></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in sys.argv[1:] or PLANES: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
