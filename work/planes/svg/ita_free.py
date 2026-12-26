"""ITA Airways, blue, on the free A319 drawing. Measured on EI-IMX: its left side at Rome, and the pattern of the fin on its right side."""
from shapes import shape,H; import ita as I
from family import grad; from skyteam import skyteam
from fontTools.svgLib.path import parse_path; from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.svgPathPen import SVGPathPen; from fontTools.pens.boundsPen import BoundsPen
import numpy as np, potrace; from PIL import Image; from scipy import ndimage as N
WHITE,GREEN,RED='#e9edf2','#0b5f45','#c9232d'
def split(d):
    r=RecordingPen(); parse_path(d,r); cs,c=[],[]
    for op in r.value:
        c.append(op)
        if op[0] in('closePath','endPath'):
            b=BoundsPen(None); s=SVGPathPen(None); q=RecordingPen(); q.value=c; q.replay(b); q.replay(s); cs.append((b.bounds,s.getCommands())); c=[]
    return cs
M,R=split(I.MAIN),split(I.RED); box=lambda cs:(min(b[0] for b,_ in cs),min(b[1] for b,_ in cs),max(b[2] for b,_ in cs),max(b[3] for b,_ in cs)); mid=lambda b:(b[1]+b[3])/2
TI=[c for c in M if mid(c[0])<125]; TA=[c for c in M if mid(c[0])>=125]
def put(groups,x0,y0,x1,y1):
    b=box([c for g,_ in groups for c in g]); sx,sy=(x1-x0)/(b[2]-b[0]),(y1-y0)/(b[3]-b[1])
    return f'<g transform="translate({x0-b[0]*sx:.2f},{y0-b[1]*sy:.2f}) scale({sx:.4f},{sy:.4f})">'+''.join(f'<path d="{"".join(d for _,d in g)}" fill="{c}" fill-rule="evenodd"/>' for g,c in groups)+'</g>'
# Letters drawn as strokes, each as tall as the others: width and path in a height of 100.
AB={'E':(52,'M52,9H9V91H52M9,49H47'),'I':(18,'M9,0V100'),'-':(40,'M2,53H38'),'M':(84,'M9,100V0L42,62L75,0V100'),'X':(72,'M7,-6L65,106M65,-6L7,106'),'B':(62,'M9,9H34C58,9 58,48 34,48H9V91H36C62,91 62,48 34,48M9,9V91'),'D':(66,'M9,9H28C64,9 64,91 28,91H9z'),'T':(58,'M29,100V9M0,9H58'),'N':(72,'M9,100V0L63,100V0'),'S':(60,'M54,24C50,4 9,4 9,28C9,54 52,44 52,71C52,97 8,97 5,74'),'U':(66,'M9,0V66C9,99 57,99 57,66V0'),'V':(72,'M6,-6L36,100L66,-6'),'A':(74,'M4,106L37,-4L70,106M17,70H57'),'H':(68,'M9,0V100M59,0V100M9,50H59'),'L':(50,'M9,0V91H50'),'O':(70,'M9,50C9,-5 61,-5 61,50C61,105 9,105 9,50z'),'G':(68,'M60,27C54,2 9,-4 9,50C9,104 60,98 60,54H38'),'C':(62,'M57,29C52,0 9,-2 9,50C9,102 52,100 57,71'),'R':(66,'M9,100V9H34C60,9 60,52 34,52H9M34,52L60,106'),'Q':(72,'M9,50C9,-5 63,-5 63,50C63,105 9,105 9,50zM42,68L68,98'),'K':(70,'M9,0V100M66,-4L14,54M28,40L68,106'),'P':(62,'M9,100V9H34C60,9 60,56 34,56H9'),'Z':(62,'M3,9H53L8,91H60'),'F':(50,'M9,100V9H50M9,50H45'),'9':(64,'M52,34C52,-1 9,-1 9,34C9,68 52,68 52,34C52,70 40,91 14,91'),'Y':(72,'M3,-6L36,52L69,-6M36,48V100'),'J':(50,'M41,0V66C41,99 10,99 7,72'),'W':(108,'M6,-6L30,100L54,6L78,100L102,-6')}
AB.update({'0':(64,'M9,50C9,-5 55,-5 55,50C55,105 9,105 9,50z'),'1':(38,'M4,24L26,6V100'),'2':(62,'M8,30C8,2 54,1 54,29C54,52 9,66 9,91H57'),'3':(62,'M7,25C10,2 53,1 53,27C53,43 41,48 25,48C43,48 55,55 55,71C55,99 9,99 6,73'),'4':(68,'M47,100V8L8,69H66'),'5':(62,'M53,9H15L11,48C22,36 54,38 54,65C54,99 10,99 7,75'),'6':(64,'M54,24C49,3 9,0 9,56C9,101 55,100 55,66C55,34 13,34 9,60'),'7':(58,'M4,9H51C36,38 27,66 24,102'),'8':(62,'M31,48C5,48 5,9 31,9C57,9 57,48 31,48C2,48 2,91 31,91C60,91 60,48 31,48z')})
def letters(t,x,y,hh,id_='',end=None,colour='#eef2f6',wide=1,w=18):
    """All as tall and as wide as each other. end: where the last one ends, instead of x where the first begins."""
    k=hh/100*(.911 if len(t)<3 else 1.113)*wide
    if end: x=end-k*(sum(AB[c][0]+16 for c in t)-16)
    o,X='',0
    for c in t: o+=f'<path transform="translate({X},0)" d="{AB[c][1]}"/>'; X+=AB[c][0]+16
    return f'<clipPath id="k{len(t)}"><path d="M-9,0H{X+9}V100H-9z"/></clipPath><g{id_} transform="translate({x},{y}) scale({k:.4f},{hh/100})"><g clip-path="url(#k{len(t)})" fill="none" stroke="{colour}" stroke-width="{w}" stroke-miterlimit="8">{o}</g></g>'
def pattern():
    src=[(141.3,265.9),(249.4,279.7),(443.5,508),(215.2,580.2)]; dst=[(1299.8,-233),(1221.9,-229.2),(1059.6,-39.6),(1238.1,7.8)]; k=6
    A=[];B=[]
    for (u,v),(x,y) in zip(src,dst): X,Y=(x-1000)*k,(y+233)*k; A+=[[X,Y,1,0,0,0,-u*X,-u*Y],[0,0,0,X,Y,1,-v*X,-v*Y]]; B+=[u,v]
    q=np.linalg.solve(np.array(A,float),np.array(B,float)); i=Image.open(H.parent/'refs/photos/AZ-A319/Airbus_A319-111_EI-IMX_ITA_Airways.jpg').convert('RGB').transform((300*k,241*k),Image.PERSPECTIVE,tuple(q),Image.BICUBIC)
    g=np.asarray(i).astype(float)@[.35,.6,.05]; d=N.gaussian_filter(g,3)-N.gaussian_filter(g,30)
    yy,xx=np.mgrid[0:241*k,0:300*k]; X=xx/k+1000; Y=yy/k-233
    lead=1221.9+(Y+229.2)*(1059.6-1221.9)/(229.2-39.6); trail=1299.8+(Y+233)*(1238.1-1299.8)/240.8
    ok=(X>lead+17)&(X<trail-62)&(Y<-6)&(Y>-226); m=(d>np.percentile(d[ok],78))&ok; m=N.binary_opening(m,iterations=2)
    l,n=N.label(m); s=N.sum(m,l,range(1,n+1)); m=np.isin(l,[j+1 for j in range(n) if 60<s[j]<9000]); f=lambda p:f'{p.x/k+1000:.1f},{p.y/k-233:.1f}'; o=''
    for c in potrace.Bitmap(~m).trace(turdsize=30,alphamax=1.1,opttolerance=.5):
        o+='M'+f(c.start_point)
        for z in c.segments: o+=f'L{f(z.c)}L{f(z.end_point)}' if z.is_corner else f'C{f(z.c1)} {f(z.c2)} {f(z.end_point)}'
        o+='z'
    return o
PAT=pattern()
OFF=[-57.5,-38.9,-17,4],[-53.9,-37.3,-16.6,4]
BODY=[(10,(1185.8,1202.3,1223.6,1241.7)),(34,(1185.3,1203.4,1223,1241.7)),(50.7,(1182.7,1198.2,1217.4,1236)),(70,(1176.5,1193,1212.2,1229.3)),(86.5,(1167,1185.3,1200.8,1216.4)),(104,(1156,1175,1189,1203))]
GROUP=('EI-IMW',)   # The line of the Lufthansa Group, on its photo of the right side.
I.FONTS['heavy']=I._font('Liberation Sans:bold')
def fit(t,x,y,hh,w):
    f,g,c,u=I.FONTS['heavy']; k=hh/(f['OS/2'].sCapHeight or .7*u); n=sum(g[c[ord(q)]].width+60 for q in t)-60
    return I.text(t,x,y,hh,'#e9edf2',font='heavy',wide=w/(n*k))
NAMES={'EI-IMX':'NOVELLA CALLIGARIS','EI-IMB':'GINO BARTALI','EI-EIE':'GUSTAV THOENI'}
STAR=('EI-IMW',)   # On its photo; ITA Airways joined on 1 April 2026.
def star(x,y,r):
    import re
    t=(H.parent/'refs/logos/star_alliance.svg').read_text(); cs=[]
    for e in re.findall(r'<path[^>]*>',t,re.S):
        f=re.search(r'fill[:=]"?(#cdd0d3|#92959b|#5b5b63)',e)
        if f: cs+=[(b,d,{'#cdd0d3':'#ffffff','#92959b':'#cfd9ea','#5b5b63':'#a3b6d6'}[f[1]]) for b,d in split(re.search(r'\sd="([^"]+)"',e,re.S)[1])]
    assert len(cs)==15,len(cs); b=box([(c[0],0) for c in cs]); k=2*r/(b[2]-b[0])
    return f'<g transform="translate({x-(b[0]+b[2])/2*k:.2f},{y-(b[1]+b[3])/2*k:.2f}) scale({k:.4f})">'+''.join(f'<path d="{d}" fill="{c}"/>' for _,d,c in cs)+'</g>'
SKYTEAM=('EI-IMX','EI-IMB','EI-EIE')
KINDS={'EI-IMX':'A319','EI-IMB':'A319','EI-IMW':'A319','EI-DTN':'A320','EI-EIE':'A320'}
def draw(reg):
    s=shape(KINDS[reg]); o=[]; A=o.append; E,T,W=s.E,s.T,s.W
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,(0,'#2c6fe0'),(.16,'#3f82ee'),(.42,'#2262d6'),(.72,'#174aad'),(1,'#0f3179'))+grad('finb',-233,8,(0,'#4a8ae4'),(1,'#3a7ae0'))+grad('nac',118,207,*I.NACELLE)+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,66,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{s.d(s.body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath></defs>')
    A(f'<path d="{s.d(s.aerials)}" fill="#e8ecee"/><g clip-path="url(#f)"><g transform="translate({T:.1f},0)"><path d="M900,-245H1340V30H900z" fill="url(#finb)"/><path d="{PAT}" fill="#8fc6f2" opacity=".24"/><path d="M1059.6,-39.6L1221.9,-229.2" stroke="#d9dfe4" stroke-width="7"/>')
    for j,c in enumerate((GREEN,WHITE,RED)): A(f'<path d="M{1303.6+OFF[0][j]:.1f},-248L{1303.6+OFF[0][j+1]:.1f},-248L{1236.3+OFF[1][j+1]:.1f},15L{1236.3+OFF[1][j]:.1f},15z" fill="{c}"/>')
    A(letters(reg[-2:],1243,-227.8,6.7)+f'</g></g><g clip-path="url(#b)"><path d="M-20,-20H{W}V200H-20z" fill="url(#hull)"/><g transform="translate({T:.1f},0)">')
    for j,c in enumerate((GREEN,WHITE,RED)):
        l=[(x[j],y) for y,x in BODY]; r=[(x[j+1],y) for y,x in BODY][::-1]; l=[(l[0][0]+3,-5)]+l; r=r+[(r[-1][0]+3,-5)]
        A('<path d="M'+f'{l[0][0]},{l[0][1]}'+I.S.smooth(l,start=False)+f'L{r[0][0]},{r[0][1]}'+I.S.smooth(r,start=False)+f'z" fill="{c}"/>')
    A('</g></g>'+put([(TI,WHITE),(R,RED)],252.2,18.4,426.9,47.6)+put([(TA,WHITE)],268.2,68,417.9,88.5)+put([(M,WHITE),(R,RED)],222,26.4,237,33.5))
    if reg in SKYTEAM: A(skyteam(159.5,57,WHITE,1,True))
    if reg in STAR: A(star(159.5,57,13))
    if reg in NAMES: A(I.text(NAMES[reg],121,105,3.6,'#dfe6ef',font='plain',wide=.95))
    A(f'<g transform="translate({T:.1f},0)">')
    if reg in GROUP: A(fit('MEMBER OF',838,30,3.8,33)+fit('LUFTHANSA GROUP',838,41.6,7.4,100))
    A(letters(reg,0,68,11.6,' id="tail"',end=935.8)+'</g>')
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({}))
    A(f'<g transform="translate({E:.1f},0)"><path d="M465.6,150.1H479.2L458.2,185.9H443.1z" fill="{GREEN}"/><path d="M471.7,172H484.5L477.7,185.9H464.1z" fill="{RED}"/><g transform="translate(-54,12.5)"><circle cx="514" cy="180" r="2.2" fill="none" stroke="#b02822" stroke-width=".7"/><path d="M513,179L515,181M519.5,177V190" stroke="#b02822" stroke-width=".7"/><path d="M523,180h6M526,179v5M524,184h4" stroke="#b02822" stroke-width=".9"/></g></g>')
    d=s.door.copy(); d[527*2:547*2]=False
    A(f'<path d="{s.d(s.ink&d,0)}" fill="#e6ecf4" stroke="#e6ecf4" stroke-width=".9" fill-rule="evenodd"/><path d="{s.d(s.ink&~d,0)}" fill="#1d2f4d" fill-rule="evenodd"/></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    import sys
    for r in sys.argv[1:] or KINDS: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
