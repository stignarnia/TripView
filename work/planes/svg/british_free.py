"""British Airways, Chatham Dockyard flag. Measured on G-EUUF, 26 February 2012, left side; engines (IAE V2500) from the same photo."""
import re,sys,math; from shapes import shape,H; import numpy as np; from scipy import ndimage as N; from family import S,grad; from ita_free import letters,AB
L=(H.parent/'refs/logos/british_airways.svg').read_text(); WORD1,WORD2,RIB_N,RIB_R=re.findall(r' d="([^"]+)"',L)[-4:]
NAVY,RED,INK='#1b2a63','#d8232f','#3a444c'
PLANES={'G-EUUF':'A320w','G-EUOC':'A319w','G-EUPJ':'A319w'}
ARMS={'G-EUPJ'}   # The arms in grey behind the title: there on 1 September 2017, not on G-EUOC, 23 June 2018.
def arms(x,y,w,h):
    """The outlines of the arms as one path, traced from the drawing of them."""
    import subprocess,io,potrace; from PIL import Image
    i=Image.open(io.BytesIO(subprocess.run(['rsvg-convert','-h','420','-b','white',str(H.parent/'refs/logos/british_airways_arms.svg')],capture_output=True,check=True).stdout)).convert('L'); a=np.asarray(i).astype(float); m=(N.gaussian_filter(a,5)-N.gaussian_filter(a,1))>16; r=np.flatnonzero(m.any(1)); c=np.flatnonzero(m.any(0)); m=m[r[0]:r[-1]+1,c[0]:c[-1]+1]; m=np.pad(m,2)
    P=lambda p:f'{x+p.x/m.shape[1]*w:.2f},{y+p.y/m.shape[0]*h:.2f}'; d=''
    for q in potrace.Bitmap(~m).trace(turdsize=40,alphamax=1.1,opttolerance=.8): d+='M'+P(q.start_point)+''.join(f'L{P(e.c)}L{P(e.end_point)}' if e.is_corner else f'C{P(e.c1)} {P(e.c2)} {P(e.end_point)}' for e in q.segments)+'z'
    return f'<path d="{d}" fill="#8b9196" fill-rule="evenodd"/>'
line=lambda p:f'{p[0][0]:.1f},{p[0][1]:.1f}'+S.smooth(p,start=False)
def F(*pts):
    o=[]
    for px,py in pts:
        v=(py-1094)/326; y=-230+v*234; le=1015-(py-1092)*.891; te=1107-(py-1097)*.2477; u=(px-le)/(te-le); a=1366.3-(y+228)*.8485; b=1443.6-(y+228)*.2555; o.append((round(a+(b-a)*u,1),round(y,1)))
    return o
def draw(reg,plain=False):
    s=shape(PLANES[reg]); o=[];A=o.append; dx=s.T-146.08; W=s.W; k=1.2985/4; col=lambda x:int((x/1.2985+51.5+s.n/2)*4); row=lambda y:int((y/1.2985+191.5)*4)
    eng=N.binary_dilation(s.at((826,640),(724,638),(975,638)),iterations=9); low=eng.copy(); low[:row(163)]=False; body=s.body&~low; ink=s.ink&~eng; win=s.win.copy(); w0=slice(col(230.5),col(249))   # The first window is blanked.
    for m in (win,ink): m[row(44):row(70),w0]=False
    g=lambda i,*c:f'<linearGradient id="{i}" x1="0" x2="1">'+''.join(f'<stop offset="{a}" stop-color="{b}"/>' for a,b in c)+'</linearGradient>'
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,(0,'#eef0f1'),(.2,'#fcfcfb'),(.55,'#f3f4f4'),(1,'#dfe2e4'))+grad('navy',112,166,(0,'#26387c'),(.4,'#1b2a63'),(1,'#0b1233'))+grad('v',118,206,(0,'#22357f'),(.22,'#3b52a8'),(.55,'#1d2d6d'),(1,'#0a1130'))+grad('noz',140,197,(0,'#6d757b'),(.4,'#b4bbc0'),(1,'#4a5157'))+grad('glass',42,66,'#46535f','#141b22')
      +g('r1',(0,'#ee8c90'),(.25,'#e23a43'),(.45,'#d3202c'),(.62,'#a81824'),(.8,'#d3202c'),(1,'#e4444c'))+g('r2',(0,'#f3b4b6'),(.22,'#dd2f39'),(.6,'#cf1f2b'),(1,'#e0343e'))+g('n1',(0,'#5b6795'),(.35,'#25346f'),(.7,'#1b2a63'),(1,'#3c4a86'))+g('nr',(0,'#7f8ab0'),(.35,'#2a3870'),(1,'#1b2a63'))+g('cone',(0,'#c81e2a'),(.5,'#e2343f'),(1,'#d02530'))
      +f'<clipPath id="b"><path d="{s.d(body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath><clipPath id="t"><path d="{s.d(s.at((1350,470)))}"/></clipPath></defs>')
    A(f'<path d="{s.d(s.aerials)}" fill="#eceff1"/><g clip-path="url(#f)"><path d="M900,-245H{W}V30H900z" fill="#f4f5f5"/><g transform="translate({dx:.1f},0)">')
    red1=line(F((905,1212),(925,1197),(960,1188),(1000,1165),(1040,1147),(1112,1139)))+'L'+line(F((1090,1230),(1030,1228),(985,1240),(935,1268),(893,1277),(840,1281)))
    blue=line(F((845,1308),(900,1302),(950,1283),(1000,1271),(1080,1272)))+'L'+line(F((1056,1378),(1037,1368),(1010,1350),(975,1333),(930,1326),(885,1321),(845,1308)))
    red2=line(F((795,1334),(830,1349),(880,1351),(920,1362),(965,1388),(1000,1402),(1045,1407)))+'L'+line(F((1045,1450),(890,1445),(855,1422),(815,1402),(770,1372)))
    A(f'<path d="M{red1}z" fill="url(#r1)"/><path d="M{blue}z" fill="url(#n1)"/><path d="M{red2}z" fill="url(#r2)"/>')
    if not plain: x,y=F((1040,1102))[0]; A(letters(reg[-2:],x,y,6.5,colour='#30363b',w=13))
    A('</g></g>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H{W}V212H-20z" fill="url(#hull)"/><path d="M-20,123C40,121 100,118.500 170,118L640,115.500L1060,117L1320,115V212H-20z" fill="url(#navy)"/><g transform="translate({dx:.1f},0)"><path d="M1240,-20L{line([(1258,3),(1290,9),(1322,18),(1352,28),(1376,42),(1388,58),(1402,76)])}L1420,120H1560V-20z" fill="url(#cone)"/></g></g>')
    # Ribbon by the door: the logo's own, turned round for the left side.
    A(f'<g transform="matrix(-1.793,0,0,1.673,{153+241.8*1.793:.2f},29.5)"><path d="{RIB_N}" fill="url(#nr)"/><path d="{RIB_R}" fill="{RED}"/></g>')
    x0,x1=(235,494) if s.kind=='A320' else (230,484); K=(x1-x0)/(193.1-.4); A(f'<path transform="matrix({K:.4f},0,0,{21.5/16.9:.4f},{x0-.4*K:.2f},{68-20.6*21.5/16.9:.2f})" d="{WORD1}{WORD2}" fill="{NAVY}" fill-rule="evenodd"/><circle cx="226" cy="57" r="4.4" fill="#4a5aa8"/><path d="M222.5,57.200H229.500" stroke="#dfe4f2" stroke-width="1"/>')
    if reg in ARMS and not plain: A(arms(495.7,68,22,21.5))
    if not plain:
        u=sum(AB[c][0]+16 for c in reg)-16; A(letters(reg,1031+dx,85.2,12,' id="tail"',colour='#2b3035',wide=65/(u*.12*1.113),w=13))
    x=997+dx; A(f'<path d="M{x:.1f},92.700h24.600v6.300h-24.600z" fill="#d5281f"/><path transform="translate({x+9:.1f},86)" d="M0,5.500L-.7,1.300L1.600,3L3.300,0L5,3L7.300,1.300L6.600,5.500z" fill="#8d3b2c"/>')
    fit=lambda t,x,w:letters(t,x,94,3.7,colour='#ffffff',wide=w/((sum(AB[c][0]+16 for c in t)-16)*.037*1.113),w=13)
    A(fit('ROYAL',x+1.7,11.4).replace('k5','m1')+fit('MAIL',x+14.6,8.4).replace('k4','m2'))
    A(f'<path d="{s.d(win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({'fence':'#f1f3f4','pod':'#aab2b9','root':'#eceff1','engine':0})+f'<path clip-path="url(#t)" d="M800,64H960V80H800z" fill="{RED}"/>')
    for p in ((1238,526),(1152,556),(1161,593)):
        m=s.at(p).copy(); c=np.flatnonzero(m.any(0)); m[:,:c[-1]-14]=False; A(f'<path d="{s.d(m,2)}" fill="{RED}"/>')
    A(f'<path d="{s.d(ink&s.door,0)}" fill="#87919a" fill-rule="evenodd"/><path d="{s.d(ink&~s.door,0)}" fill="{INK}" fill-rule="evenodd"/>')
    e=f'stroke="{INK}" stroke-width=".9" stroke-linejoin="round"'
    A(f'<g transform="translate({s.E-48.7:.1f},0)"><path d="M560,122L700,112L716,128L668,152L640,146z" fill="#8d969e" {e}/><path d="M632,142L664,155V193L632,196z" fill="url(#noz)" {e}/><path d="M609,131L632,142V196L609,198z" fill="#14181c" {e}/><path d="M456,121C480,119.500 505,120 530,121.500C565,123.500 590,126.500 609,131V198C580,203 540,205.500 505,205C485,204.700 470,203.500 456,201.500z" fill="url(#v)" {e}/><path d="M456,121C451,123 448,126 447.700,130C446.500,150 446.500,175 447.700,193C448,197.500 451,200 456,201.500C453.500,180 453.500,142 456,121z" fill="#b9c1c7" {e}/><path d="M540,122V204.500" stroke="#0f1a45" stroke-width=".7" fill="none"/><path d="M477,149v14" stroke="{RED}" stroke-width="1"/><path d="M480,148h4v4h-4zM486,148h6v4h-6z" fill="#e9ecef"/></g></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in sys.argv[1:] or PLANES: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
