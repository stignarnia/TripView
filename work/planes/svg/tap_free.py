"""TAP Air Portugal: measured on CS-TVB, 8 March 2020, left side."""
import math; from kit import *; import numpy as np
q=fin([(467,27),(350,33),(376,402),(98,328)]); LG,DG,R,DR='#a5cd39','#4aa62f','#cf1734','#8f1027'
PLANES={'CS-TVB':('A320ws','Agustina Bessa-Luís'),'CS-TNL':('A320w','Vitorino Nemésio'),'CS-TJO':('A321ws','Vieira da Silva')}   # CS-TNL, 4 June 2024: the title and the address differ.
# The sign on the body is the airline's own, wrapped around the hull. Measured on CS-TVB, 8 March 2020, in full size: its upright edges are upright, and heights go with the angle around the hull.
def U(u): return 178.9+(u-12)*.5389
def V(v):
    """From a height in the sign to one in the drawing, by the angle around the hull."""
    t=float(np.interp(v,(1880,1900,1978),(-1.33,-1.23,-.417))) if v<1978 else -.417+(v-1978)/134
    return 54+(332+262*math.sin(min(t,1.5))-252)/3.24
def shape_of(*p,close=True):
    """Corners in the sign; between them the edge follows the hull."""
    o=[]
    for (a,b),(c,d) in zip(p,p[1:]+p[:1]): n=1 if b==d else 14; o+=[(U(a+(c-a)*k/n),V(b+(d-b)*k/n)) for k in range(n)]
    return 'M'+'L'.join('%.2f,%.2f'%q for q in o)+'z'
arc=lambda u,v,r,a,b,n=36:[(u+r*math.cos(math.radians(a+(b-a)*k/n)),v+r*math.sin(math.radians(a+(b-a)*k/n))) for k in range(n+1)]
LIGHT=shape_of((12,1900),(262,1900),(262,2182),(248,2127),(161,2127),(146,2182),(69,2182),(69,1978),(12,1978))
SIGN=(f'<path d="{LIGHT}" fill="{LG}"/><path d="{shape_of((146,1900),(205,1900),(205,1978),(146,1978),(146,2182),(69,2182))}" fill="{DG}"/><path d="{shape_of((205,1978),(224.5,2047),(184.5,2047))}" fill="#fff"/>'
 f'<path d="{shape_of((262,1900),*arc(396,1998.5,98.5,-90,90),(340,2097),(340,2182),(262,2182))}" fill="{R}"/><path d="{shape_of((262,1900),(340,2175),(340,2182),(262,2182))}" fill="{DR}"/><path d="{shape_of((340,1978),*arc(397.5,1997.5,19.5,-90,90),(340,2017))}" fill="#fff"/>')
# The A321neo CS-TJO, 29 August 2023 and 17 April 2023, left side: the sign stands behind the door, all else further apart.
CABIN=dict(windows=[a+20.98*i for a,n in ((242.6,23),(793,12),(1105.9,13)) for i in range(n)],exits=(736.2,768.7),doors=(1057.3,))
q320,q321=q,fin([(467,27),(350,33),(376,402),(98,328)],'A321')
def draw(reg,plain=False):
    global q
    kind,name=PLANES[reg]; long=kind[:4]=='A321'; q=q321 if long else q320; back=281 if long else 0; mid=116 if long else 0
    tail=f'<path d="M1000,-245H1820V30H1000z" fill="{R}"/>'+''.join(f'<path d="{q(d)}" fill="{c}"/>' for d,c in (('M236,168L200,100L-60,300L-60,430L230,430z',LG),('M98,325L213,325L230,392L232,430L60,430z','#f2f4f5'),('M98,325L75,383L70,420L-80,420L-80,340z',DG),('M236,168L272,125L337,398L339,430L229,430L230,392z',DR),('M338,128L420,127C434,127 440,132 438,142L460,150L440,182L339,181z','#f2f4f5'),('M339,289L440,290L440,430L337,430z','#f2f4f5')))
    # Written upwards along the red.
    x,y=q.to(307,386); x2,y2=q.to(312,126); h=y-y2; tail+=f'<g transform="translate({x:.1f},{y:.1f}) rotate(-90)">'+text('AIR' if long else 'AiR',0,0,24.5,'#fff','SemiBold',width=h*.245)+text('PORTUGAL',h*.275,0,24.5,'#fff','Regular',width=h*.725)+'</g>'
    hull=f'<g transform="translate(66.6,0)">{SIGN}</g>' if long else SIGN
    neo='s' in kind[4:]
    if neo: top=text('PORTUGAL',461+mid,44,31,'#30343a','LightItalic',width=199)+text('fly',973+back,40,24,'#6fb52c','LightItalic',width=29 if long else None)+text('tap',999+back,40,24,'#cf1734','LightItalic')+text('.com',1033+back,40,24,'#6fb52c','LightItalic')
    else: top=text('AIR',443,44,37,'#2b2f35','SemiBold',width=62)+text('PORTUGAL',510,44,37,'#30343a','Light',width=222)+text('flytap.com',973,40,24,'#454a50','Regular',width=113)
    if not plain:
        top+=star(143,36,20)+letters(reg,990+back,91,11,' id="tail"',colour='#30363c',wide=1.0,w=13)+text(name.upper(),62,88,4.6,'#6b7278')
        top+=f'<g transform="translate({1063+back},91)"><rect width="16.500" height="11" fill="#d8171e"/><rect width="6.600" height="11" fill="#1a6b36"/><circle cx="6.600" cy="5.500" r="2.300" fill="#f6d318"/><circle cx="6.600" cy="5.500" r="1.200" fill="#d8171e"/></g>'
    return plane(kind,hull,tail,top,neo={} if neo else None,parts={'fence':'#aab0b5' if neo else '#e6e9eb','pod':'#c3c8cb'},strip='',white_doors='' if long else f'<path d="{LIGHT}"/>',cabin=CABIN if long else None)
if __name__=='__main__': run(draw,PLANES)
