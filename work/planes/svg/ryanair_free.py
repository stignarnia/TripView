"""Ryanair, white over navy with a gold line. Measured on SP-RSF, 16 October 2025, left side."""
import re,sys; from boeing import doors,B738,X,Y,K,LEVEL,H; import numpy as np; from family import S,grad; from ita_free import letters; from svgpathtools import parse_path
NAVY,GOLD='#0a1f5c','#f2b90f'; SL=-.0218
LOGO=(H.parent/'refs/logos/ryanair.svg').read_text(); P=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',LOGO)]; WORD=P[1:12]; HARP=[parse_path(re.search(r'fill="#F1C933" d="([^"]+)"',(H.parent/'refs/logos/ryanair_old.svg').read_text())[1]).d()]   # The planes wear the older harp.
PX=[15,237,590.7,624,640,1026.6,1089,1273]; IN=[0,241.7,674,703.2,726.4,1205,1268,1516]
wy=lambda x:((527-(x/K*2+31-395)*.0218)/2-205.5)*K
wl=lambda x:float(np.interp(x,[15,237,590.7,662,1026.6,1273],[278,286,298.2,300.6,315.4,326]))
def q(x,y): X_=float(np.interp(x,PX,IN)); return round(X_,1),round(wy(X_)+(y-wl(x))*1.16,1)
TOP=[(40,356),(62,348),(92,339.6),(120,335.4),(148,332.4),(176,330.2),(204,328.3),(232,326.7),(266,325.4),(344,324),(422,322.8),(540,322.6),(700,326.5),(893,332.2),(1011,332.2),(1050,331.4),(1089,330.2),(1128,327.4),(1168,324.2),(1220,318.5),(1273,310.5),(1300,306)]
line=lambda p:f'{p[0][0]},{p[0][1]}'+S.smooth(p,start=False)
box=lambda ds:[f(b[i] for b in [parse_path(d).bbox() for d in ds]) for i,f in ((0,min),(1,max),(2,min),(3,max))]
def put(ds,x0,x1,top,bot,fill):
    """Paths of the logo into a box on the hull that leans like the windows. top, bot: inches from the middle of the windows."""
    a,b,c,d=box(ds); k=(x1-x0)/(b-a); v=(bot-top)/(d-c)
    return f'<path transform="matrix({k:.4f},{SL*k:.5f},0,{v:.4f},{x0-a*k:.2f},{wy(x0)+top-c*v-SL*a*k:.2f})" d="{"".join(ds)}" fill="{fill}" fill-rule="evenodd"/>'
FLAG={'EI':('v','#169b62','#ffffff','#ff883e'),'9H':('v','#ffffff','#cf142b'),'SP':('h','#ffffff','#dc143c')}
DOUBLE={'EI-ENF','EI-DWW','EI-DHF','9H-QBF'}   # A second blade under the wing tip, measured on EI-ENF, 12 March 2025.
STRIPE={'EI-DPV'}   # A yellow stripe on the wing tip and no name, as on EI-DPV, 15 August 2022; it had the name in 2014.
PLANES='9H-QAD 9H-QAI 9H-QBF 9H-QCB 9H-QCR 9H-QDD 9H-QDI 9H-QDK 9H-QEI 9H-QES EI-DCO EI-DHF EI-DPV EI-DWM EI-DWW EI-DWY EI-EFG EI-ENF EI-ENG EI-FTH SP-RKI SP-RKL SP-RSF'.split()
_s=[]
def draw(reg,plain=False):
    if not _s: _s.append(B738())
    s=_s[0]; o=[];A=o.append; fin=s.d(s.fin)
    A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -270 1600 480"><defs>'+grad('hull',0,165,(0,'#eef0f1'),(.2,'#fcfdfd'),(.55,'#f2f4f5'),(.8,'#d9dde0'),(1,'#aeb6bc'))+grad('navy',60,170,(0,'#122a72'),(.45,'#0c2261'),(1,'#050f33'))+grad('cowl',118,207,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e')+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,82,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{s.d(s.body,0)}"/></clipPath><clipPath id="f"><path d="{fin}"/></clipPath><clipPath id="e"><path d="{s.d(s.at((894,654)))}"/></clipPath><clipPath id="w"><path d="{s.d(s.at((1435,481)))}"/></clipPath></defs><g transform="{LEVEL}">')
    A(f'<path d="{s.d(s.aerial)}" fill="#eceff1"/><g clip-path="url(#f)"><path d="M900,-280H1600V30H900z" fill="{NAVY}"/>')
    # The harp on the fin: five points of the fin, photo and drawing.
    a=np.array([(1267,38,1),(1316,40,1),(1184,143.6,1),(1288,143.6,1),(1256,284,1)],float); b=np.array([(X(x),Y(y)) for x,y in [(2270,20),(2374,20),(2127,182),(2336,182),(2285,395)]]); M=np.linalg.lstsq(a,b,rcond=None)[0].T
    h=box(HARP); F=np.array([[(1285.9-1178.3)/(h[1]-h[0]),0,1178.3-h[0]*(1285.9-1178.3)/(h[1]-h[0])],[0,(246.5-134.5)/(h[3]-h[2]),134.5-h[2]*(246.5-134.5)/(h[3]-h[2])],[0,0,1]]); m=M@F
    A(f'<path transform="matrix({m[0,0]:.4f},{m[1,0]:.4f},{m[0,1]:.4f},{m[1,1]:.4f},{m[0,2]:.2f},{m[1,2]:.2f})" d="{"".join(HARP)}" fill="{GOLD}"/><path d="M{X(2000):.1f},{Y(322):.1f}L{X(2272):.1f},{Y(18):.1f}" stroke="#dfe4e8" stroke-width="4.5"/></g>')
    top=[q(*p) for p in TOP]; low=[q(x,y+7) for x,y in TOP]
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H1600V200H-20z" fill="url(#hull)"/><path d="M{line(top)}V230H-20z" fill="{GOLD}"/><path d="M{line(low)}V230H-20z" fill="url(#navy)"/></g>')
    L=[(287.4,345,[0,7]),(349.8,410.6,[1]),(412.2,474.7,[2,9]),(481.1,540.3,[3]),(549.9,611.5,[4,10]),(620.4,638.8,[5]),(653.2,709.2,[6,8])]
    for x0,x1,ds in L: A(put([WORD[i] for i in ds],q(x0,0)[0],q(x1,0)[0],-34.6,21.6,NAVY))
    A(put(HARP,q(221.5,0)[0],q(275.5,0)[0],-32.5,29.5,NAVY))
    f=FLAG[reg.split('-')[0]]; x,_=q(954,0); t=wy(x)-22; w=22; n=len(f)-1
    if not plain: A(f'<g transform="matrix(1,{SL},0,1,{x},{t:.1f})">'+''.join(f'<rect x="{w/n*i:.2f}" width="{w/n+.05:.2f}" height="12" fill="{c}"/>' if f[0]=='v' else f'<rect y="{12/n*i:.2f}" width="{w}" height="{12/n+.05:.2f}" fill="{c}"/>' for i,c in enumerate(f[1:]))+f'<rect width="{w}" height="12" fill="none" stroke="#9aa3aa" stroke-width=".4"/>'
      +letters(reg,q(981.5,0)[0]-x,2,10.7,' id="tail"',colour='#30363b',wide=1.12,w=13)+'</g>')
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({'cowl':'url(#cowl)'}))
    A(f'<g clip-path="url(#e)"><path d="M{X(830)},{Y(657)}H{X(1040)}V{Y(730)}H{X(830)}z" fill="{GOLD}"/><path d="M{X(830)},{Y(668)}H{X(1040)}V{Y(730)}H{X(830)}z" fill="url(#navy)"/></g>')
    g=box(WORD); k=63/(g[1]-g[0]); A(f'<g clip-path="url(#w)"><path d="M{X(1372)},{Y(488)}L{X(1446)},{Y(516)}H{X(1500)}V{Y(340)}H{X(1372)}z" fill="{NAVY}"/>'+('<path d="M903,54C912,47 917,41 921,33L936,3L957,-36.5L962.5,-36.5L945.5,3L930,36C925.500,47 919,53 911,58z" fill="'+GOLD+'"/></g>' if reg in STRIPE else f'<g transform="translate({X(1435):.1f},{Y(484):.1f}) rotate(-70) scale({k:.4f}) translate({-g[0]:.2f},{-(g[2]+g[3])/2:.2f})"><path d="{"".join(WORD)}" fill="{GOLD}" fill-rule="evenodd"/></g></g>'))
    A(f'<path d="{doors()}" fill="#87919a" fill-rule="evenodd"/><path d="{s.d(s.ink&~s.door,0)}" fill="#3a444c" fill-rule="evenodd"/>')
    if reg in DOUBLE:
        c=lambda *p:' '.join(f'{X(x):.1f},{Y(y):.1f}' for x,y in p)
        A(f'<path d="M{c((1474,372))}L{c((1474,355.5))}C{c((1486,355),(1497,353),(1507,350))}C{c((1496,358),(1489,368),(1481.6,390))}L{c((1476,388))}z" fill="{NAVY}"/><path d="M{c((1474,355.5))}C{c((1486,355),(1497,353),(1507,350))}C{c((1496,358),(1489,368),(1481.6,390))}" fill="none" stroke="#3a444c" stroke-width=".9" stroke-linejoin="round"/><path d="M{c((1398,497))}C{c((1415,496),(1440,500),(1461,506))}C{c((1480,515),(1505,528),(1533,536))}C{c((1520,537),(1508,535),(1498,532))}C{c((1470,522),(1430,512),(1398,497))}z" fill="{GOLD}" stroke="#3a444c" stroke-width=".8"/><path d="M{c((1398,497))}C{c((1430,512),(1470,522),(1498,532))}C{c((1470,517),(1430,506),(1398,497))}z" fill="#e6eaed"/>')
    A('</g></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in sys.argv[1:] or PLANES: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
