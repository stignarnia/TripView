"""Uzbekistan Airways, white with blue roof and green belly: measured on UK32016, 31 May 2021, left side, and 28 May 2023, right side. Swan and letters after the airline's logo."""
from kit import *; from kit738 import fit
from svgpathtools import parse_path
P=re.findall(r'<path[^>]*?\sd="([^"]+)"',L('uzbekistan_airways')); SWAN=[parse_path(d).d() for d in P[2:4]]; TITLE=[parse_path(P[4]).d()]
BLUE,RED,GREEN,NAVY='#1487cc','#d0252b','#3a9a2c','#1a2342'
PLANES={'UK32016':'A320'}
def disc(x,y,r):
    """The swan in the sun: larger in it than in the logo, and the ring thinner."""
    b=[parse_path(d).bbox() for d in SWAN]; k=1.44*r/(max(v[1] for v in b)-min(v[0] for v in b)); h=k*(max(v[3] for v in b)-min(v[2] for v in b))
    return f'<circle cx="{x}" cy="{y}" r="{r-.9:.1f}" fill="#f0a714" stroke="{RED}" stroke-width="{r*.034:.2f}"/>'+fit(SWAN,x-.72*r-.01*r,x+.72*r-.01*r,y+.02*r-h/2,y+.02*r+h/2,'#0c7a41')
slant=lambda t,y,a=.2:f'<g transform="translate({y*a:.2f},0) skewX({-math.degrees(math.atan(a)):.1f})">{t}</g>'
ROOF='M214,-3C228,7 238,17 251,20.500C258,22 270,21.500 290,21.500H1180C1280,21 1370,17 1456,10'
KEEL='M94,162L107,149C120,136 132,124 146,117.500C156,113.500 166,113 180,113H1290'
def paint(W): return f'<path d="{ROOF}V-20H214z" fill="url(#sky)"/><path d="{KEEL}V175H94z" fill="url(#leaf)"/><path d="{ROOF}M94,162{KEEL[7:]}" fill="none" stroke="{RED}" stroke-width="1.700"/>'
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind); W=s.W
    tail=f'<path d="M900,-245H{W}V30H900z" fill="url(#fin)"/>'+disc(1341,-105,59)+f'<g><path d="M1420,-229H1450V-223H1418.500z" fill="#2f9fdc"/><path d="M1418.500,-223H1450V-217H1416.700z" fill="#f4f6f7"/><path d="M1416.700,-217H1450V-211H1415z" fill="#2c9a3a"/><path d="M1418.500,-223H1450M1416.700,-217H1450" stroke="{RED}" stroke-width=".5"/></g>'
    top=fit(TITLE,235,460,66,92,NAVY)+slant(text('AIRBUS A320',1008,78,9.600,NAVY,'ExtraBold',width=74),78)+f'<circle cx="1005" cy="74.500" r="3.200" fill="none" stroke="#7c858d" stroke-width="1.100"/>'
    if not plain: top+=slant(letters(reg,1199,71.500,11.400,' id="tail"',colour='#1f2530',wide=.98,w=14),83,.17)
    cowl=lambda x0,y0,x1,y1:disc(round(x0+.52*(x1-x0),1),round(y0+.47*(y1-y0),1),17.500)
    svg=plane(kind,paint(W),tail,top,cowl=cowl,parts={'cowl':'url(#cw)','fence':'#f1f4f5','pod':'#dfe4e7'},
      defs=grad('sky',0,30,(0,'#1a8fd4'),(.5,'#2a9fe0'),(1,'#1487cc'))+grad('leaf',110,168,(0,'#43a532'),(.5,'#35902a'),(1,'#1b5517'))+grad('fin',-233,20,(0,'#0f78bd'),(1,'#1689cd'))+grad('cw',118,207,(0,'#1580c2'),(.25,'#2a9fe0'),(.6,'#1686ca'),(1,'#0b4a75')))
    # The small wing tip: blue above, green below.
    m=s.at((1350,470)); ys,xs=np.nonzero(m); K=1.2985/4; a,b=ys.min()*K-191.5*1.2985,ys.max()*K-191.5*1.2985; h=b-a; l=xs.min()*K-(51.5+s.n/2)*1.2985
    return svg.replace('</svg>',f'<clipPath id="wt"><path d="{s.d(m,0)}"/></clipPath><g clip-path="url(#wt)"><path d="M{l-2:.1f},{a-2:.1f}h60v{.44*h:.1f}h-60z" fill="{BLUE}"/><path d="M{l-2:.1f},{a+.42*h:.1f}h60" stroke="{RED}" stroke-width="1"/><path d="M{l-2:.1f},{b-.3*h:.1f}h60v{.4*h:.1f}h-60z" fill="{GREEN}"/></g></svg>')
import math
if __name__=='__main__': run(draw,PLANES)
