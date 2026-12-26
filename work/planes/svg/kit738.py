"""What all 737-800s share. A livery is written in level inches from the nose: the drawing stands nose down, and is set right here. The middle of the windows is at W, the roof at 10."""
import re,math,sys; import numpy as np; from scipy import ndimage as N; from boeing import B738,doors,X,Y,K,LEVEL,H,FRONT,REAR; from family import grad; from ita_free import letters
from sas_free import text,STAR; from kit import star,sky,run
from svgpathtools import parse_path
WHITE=((0,'#eef0f1'),(.2,'#fcfdfd'),(.55,'#f2f4f5'),(.8,'#d9dde0'),(1,'#aeb6bc')); W=((527-(780/K*2+31-395)*.0218)/2-205.5)*K
level=lambda t:f'<g transform="rotate(-1.15 780 80)">{t}</g>'
box=lambda ds:[f(b[i] for b in [parse_path(d).bbox() for d in ds]) for i,f in ((0,min),(1,max),(2,min),(3,max))]
def fit(ds,x0,x1,y0,y1,fill,skew=0):
    """Shapes of a logo into a box."""
    a,b,c,d=box(ds); k,v=(x1-x0)/(b-a),(y1-y0)/(d-c); return f'<path transform="translate({x0:.2f},{y0:.2f}) scale({k:.4f},{v:.4f}) translate({-a:.2f},{-c:.2f})" d="{"".join(ds)}" fill="{fill}" fill-rule="evenodd"/>'
def sized(ds,cx,cy,high,wide,fill):
    """Shapes of a logo in their own proportions, about a middle, no higher and no wider than told."""
    a,b,c,d=box(ds); k=min(high/(d-c),wide/(b-a)); return fit(ds,cx-k*(b-a)/2,cx+k*(b-a)/2,cy-k*(d-c)/2,cy+k*(d-c)/2,fill)
def fin(photo):
    """From a photo to the fin. Its corners lead-top, trail-top, trail-foot, and the front edge where 43 hundredths of the height are gone. Gives a matrix for SVG, too."""
    dst=[(X(x),Y(y)) for x,y in ((2270,20),(2374,20),(2285,395),(2127,182))]; a=np.array([(x,y,1) for x,y in photo],float); M=np.linalg.lstsq(a,np.array(dst),rcond=None)[0].T
    q=lambda d:re.sub(r'(-?[\d.]+),(-?[\d.]+)',lambda m:'%.2f,%.2f'%tuple(M@np.array([float(m[1]),float(m[2]),1])),d); q.M=M; q.matrix=f'matrix({M[0,0]:.4f},{M[1,0]:.4f},{M[0,1]:.4f},{M[1,1]:.4f},{M[0,2]:.2f},{M[1,2]:.2f})'; return q
_s=[]
def plane(hull='',tail='',top='',defs='',colours=WHITE,parts={},cowl='',tip='',dome=None,lead='#dfe4e8',door='#87919a',ink='#3a444c',white_doors='',fin_colour='#f2f4f5',blind=(),gone=()):
    """hull, top: level. tail: on the fin, through fin(). cowl: on the engine. tip: on the winglet, both in the drawing's own inches. blind: numbers of windows that are closed, those behind the wing counted on. gone: numbers of windows this plane was built without."""
    if not _s: _s.append(B738())
    s=_s[0]; o=[];A=o.append; win=s.win
    if blind: win=win&~s.at(*[(c,round(527-(c-395)*.0218)) for c in (list(FRONT+REAR)[i] for i in blind)])
    ink_=s.ink if not gone else s.ink&~N.binary_dilation(s.at(*[(c,round(527-(c-395)*.0218)) for c in (list(FRONT+REAR)[i] for i in gone)]),iterations=12); win=win if not gone else win&~s.at(*[(c,round(527-(c-395)*.0218)) for c in (list(FRONT+REAR)[i] for i in gone)])
    A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -270 1600 480"><defs>'+grad('hull',6,168,*colours)+grad('cowl',118,207,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e')+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,66,'#46535f','#141b22')+defs
      +f'<clipPath id="b"><path d="{s.d(s.body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath><clipPath id="e"><path d="{s.d(s.at((894,654)))}"/></clipPath><clipPath id="w"><path d="{s.d(s.at((1435,481)))}"/></clipPath>'+(f'<clipPath id="p">{white_doors}</clipPath>' if white_doors else '')+f'</defs><g transform="{LEVEL}">')
    A(f'<path d="{s.d(s.aerial)}" fill="#eceff1"/>')
    if dome: a,b=dome; A(level(f'<path d="M{a},10C{a+.18*(b-a):.1f},2 {a+.28*(b-a):.1f},-3 {(a+b)/2},-3C{b-.28*(b-a):.1f},-3 {b-.18*(b-a):.1f},2 {b},10V17H{a}z" fill="#eceff1" stroke="{ink}" stroke-width=".9"/>'))
    A(f'<g clip-path="url(#f)"><path d="M900,-290H1620V30H900z" fill="{fin_colour}"/>{tail}<path d="M{X(2000):.1f},{Y(322):.1f}L{X(2272):.1f},{Y(18):.1f}" stroke="{lead}" stroke-width="4.5"/></g>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H1620V200H-20z" fill="url(#hull)"/>{level(hull)}</g>{level(top)}')
    A(f'<path d="{s.d(win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({'cowl':'url(#cowl)',**parts})+(f'<g clip-path="url(#e)">{cowl}</g>' if cowl else '')+(f'<g clip-path="url(#w)">{tip}</g>' if tip else ''))
    d=doors(); A(f'<path d="{d}" fill="{door}" fill-rule="evenodd"/>'+(f'<g clip-path="url(#p)"><path d="{d}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".9" fill-rule="evenodd"/></g>' if white_doors else '')+f'<path d="{s.d(ink_&~s.door,0)}" fill="{ink}" fill-rule="evenodd"/></g></svg>')
    return '\n'.join(o)
