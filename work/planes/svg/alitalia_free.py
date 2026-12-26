"""Alitalia with the green band along the body and the tail of 2015, on the free A320. Measured on EI-DTN, 18 September 2019, left side."""
import re,sys; from shapes import shape,H; import numpy as np; import alitalia as L; from family import S,grad; from ita import text; from skyteam import skyteam; from ita_free import letters
PX=[6,135,169,189,459,504,915,969,1004,1276]; IN=[0,179.8,217,239.6,552.5,601.9,1075.8,1144.6,1181.7,1478]
def q(x,y):
    """From the enlarged photo to inches: along the body by nose, doors and windows, up and down by doors and windows."""
    t=(x-152)/(987-152); r=[a+(b-a)*t for a,b in ((225,233),(260,269),(294,304))]; s=[26.6,57,96.1]
    y=float(np.interp(y,r,s)) if r[0]<=y<=r[2] else (26.6+(y-r[0])*.87 if y<r[0] else 96.1+(y-r[2])*1.1)
    return round(float(np.interp(x,PX,IN)),1),round(y,1)
Q=lambda *p:[q(*a) for a in p]
GREEN,RED,WHITE='#0b5f43','#c4252b','#f3f4f2'
def line(p): return f'{p[0][0]},{p[0][1]}'+S.smooth(p,start=False)
UP=Q((200,273.5),(320,274.5),(520,276),(700,277.5),(860,278.5),(914,277),(941.5,269),(964,255),(990,232))+[(1182.5,0),(1190,-8)]
LOW=[(1252,-8),(1244,0)]+Q((1024.5,247.6),(1002,271),(969,289),(941.6,301),(914,306),(860,307),(700,306),(520,304),(320,301),(100,297.5))
RL=[(1272,-8),(1264.7,0)]+Q((1041,260),(1009,303)); RB=Q((1050,302.5),(1096,300),(1108,285)); RR=[(1318,40),(1325.9,1),(1328,-8)]
GL=[(1350,-8),(1347.8,5)]+Q((1143,248),(1132,293)); GR=Q((1152,291),(1174,276),(1187,250))+[(1396.8,7),(1399,-8)]
PLANES={'EI-DTN':'A320','EI-DTB':'A320','EI-DSU':'A320','EI-EIA':'A320'}; NAMES={'EI-EIA':'ELSA MORANTE'}
def draw(reg):
    s=shape(PLANES[reg]); o=[];A=o.append; E,T,W=s.E,s.T,s.W; f=T-146.9
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,(0,'#f1f2f1'),(.2,'#fbfbfa'),(.55,'#f1f2f1'),(.8,'#dcdedd'),(1,'#b4b8ba'))+grad('shade',0,165,(0,'#000','.06') if 0 else (0,GREEN),(1,'#084a34'))+grad('nac',118,207,*L.NACELLE)+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,66,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{s.d(s.body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath></defs>')
    t=[]; L.fin(t.append,reg); t=re.sub(r'<g transform="translate\(1377.*?</g>','',t[0].replace('\n','')).replace(L.RED,RED).replace(L.WHITE,WHITE)
    A(f'<path d="{s.d(s.aerials)}" fill="#e8ecee"/><g clip-path="url(#f)"><path d="M900,-245H{W}V30H900z" fill="{GREEN}"/><g transform="translate({f:.1f},0)">{t}</g><g transform="translate({T:.1f},0)">'+letters(reg[-2:],1229.6,-219,10.5,colour='#f3f5f4')+'</g></g>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H{W}V200H-20z" fill="url(#hull)"/><path d="M{LOW[-1][0]},{LOW[-1][1]}L{line(UP)}L{line(LOW)}z" fill="{GREEN}"/><path d="M{line(RL)}L{line(RB)}L{line(RR)}z" fill="{RED}"/><path d="M{line(GL)}L{line(GR)}z" fill="{GREEN}"/></g>')
    x0,x1=q(215,0)[0],q(397,0)[0]; A(L.logo(x0,14.2,x1-x0,30.8)); (x0,y0),(x1,y1)=q(177,229),q(195,234); A(L.logo(x0,y0,x1-x0,y1-y0))
    A(skyteam(157,57,'#8d949b',.56,True))
    if reg in NAMES: A(text(NAMES[reg],q(185,310)[0],110,3.6,'#6d7276',font='plain'))
    A(text('AIRBUS A320',q(829,316)[0],109,3.2,'#8a8f93',font='plain')+letters(reg,q(891,0)[0],101.5,10.2,' id="tail"',colour='#1f2428'))
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({'root':'#e9ebea'})+f'<g transform="translate({E-59:.1f},-2)">'); L.engine(A)
    A(f'</g><path d="{s.d(s.ink&s.door,0)}" fill="#8f979d" fill-rule="evenodd"/><path d="{s.d(s.ink&~s.door,0)}" fill="#39434b" fill-rule="evenodd"/></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in sys.argv[1:] or PLANES: f=H.parent/f'gen/{r}-band.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
