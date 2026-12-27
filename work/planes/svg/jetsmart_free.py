"""JetSMART: measured on CC-DIR, 1 July 2025, left side, with the marsh deer on its tail (deer_trace.py). Letters after the airline's logo, wound around the hull as on the plane."""
from kit import *; import json; from kit738 import fit
from svgpathtools import parse_path,Line
import math
R,B='#c8202c','#113f7a'; PLANES={'CC-DIR':'A320wsw'}
P=[parse_path(d) for d in re.findall(r'\sd="([^"]+)"',L('jetsmart'),re.S)]; JET=[p for p in P if p.bbox()[2]<10]; SMART=[p for p in P if p.bbox()[2]>10]
def wound(ps,x,y,k,c):
    """Letters k times as large, from x on and standing on y: heights go with the angle around the hull."""
    t0=math.asin((82.5-y)/82.5); f=lambda z:(x+z.real*k,82.5-82.5*math.sin(min(1.57,t0+(53.2-z.imag)*k/82.5))); o=''
    for p in ps:
        for s in p.continuous_subpaths():
            Q=[]
            for g in s: n=max(1,round(abs(g.end.imag-g.start.imag)*k/9)) if isinstance(g,Line) else max(3,round(g.length(error=1e-2)*k/4.2)); Q+=[f(g.point(i/n)) for i in range(n)]
            o+='M'+'L'.join('%.1f,%.1f'%a for a in Q)+'z'
    return f'<path d="{o}" fill="{c}" fill-rule="evenodd"/>'
def draw(reg,plain=False):
    kind='A320ws'; s=shape(kind); W=s.W; deer='' if plain else ''.join(f'<path d="{d}" fill="{c}" fill-rule="evenodd"/>' for c,d in json.load(open(H.parent/'refs/logos/deer.json')))
    use='<use href="#deer"/>' if deer else ''
    tail=f'<path d="M900,-245H{W}V30H900z" fill="#f3f5f6"/>'+use
    top=wound(JET,220,95,1.94,R)+wound(SMART,220,95,1.94,B)+fit([p.d() for p in JET],935,969,13,34.300,R)+fit([p.d() for p in SMART],967,1043,21,37,B)+text('.com',1044,36.500,24,R,'SemiBold',width=54)
    if not plain: top+=letters(reg,1049,80,11.800,' id="tail"',colour='#22262b',wide=1.02,w=15)+text('Ciervo de los pantanos',106,95,6.500,'#3a4048','SemiBold',width=60)
    # Behind the lip the cowl is red, then white, then blue.
    over=f'<path d="M985,170h39q-7,95 3,200h-42q-8,-100 0,-200z" fill="{R}"/><path d="M1024,170h22q-7,95 3,200h-22q-10,-105 -3,-200z" fill="#f3f5f6"/>'
    cw='<linearGradient id="jb" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#14508f"/><stop offset=".25" stop-color="#1c68b4"/><stop offset=".6" stop-color="#124c8c"/><stop offset="1" stop-color="#07264a"/></linearGradient>'
    return plane(kind,use,tail,top,neo={'fan':'url(#jb)','rev':'url(#jb)','strake':'#0d3a6e','fin':'#0f4480','lip':'#cfd5d9'},pratt=True,over=over,mask=True,parts={'fence':R,'pod':'#b9c0c5'},strip='#e6e9ea',defs=cw+(f'<g id="deer">{deer}</g>' if deer else ''))
if __name__=='__main__': run(draw,PLANES)
