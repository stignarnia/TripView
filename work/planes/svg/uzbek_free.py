"""Uzbekistan Airways, from 1993 on: measured on UK32102, 7 July 2023, left side, turned level, and 7 March 2022, left side, before it was delivered. Word and bird after the airline's logo."""
from kit import *; from svgpathtools import parse_path
S=re.findall(r'<path[^>]*? d="([^"]+)"',(H.parent/'refs/logos/uzbekistan_airways.svg').read_text()); BIRD=''.join(S[2:4]); WORD=S[4]
even=lambda a,n:[a+20.98*i for i in range(n)]
BLUE,RED,GREEN='#0c7cc6','#d5202c','#2f9a34'; PLANES={'UK32102':dict(windows=even(263.6,22)+[768.7]+even(793,12)+even(1105.9,11),exits=(736.2,),doors=(1057.3,))}
q=fin([(1200,226),(1030,222),(1075,778),(668,669)],'A321')
def sign(x,y,r): return f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r-.014*r:.2f}" fill="#fbb615" stroke="{RED}" stroke-width="{.028*r:.2f}"/><path transform="translate({x:.2f},{y:.2f}) scale({r/252.3:.5f}) translate(-270.6,-255.8)" d="{BIRD}" fill="#14843f" fill-rule="evenodd"/>'
def draw(reg):
    x,y=q.to(982,506); fl=lambda a,b,c:f'<path d="{q(f"M1138,{a}L1210,{a}L1210,{b}L1140,{b}z")}" fill="{c}"/>'
    tail=f'<path d="M900,-245H1900V30H900z" fill="url(#ub)"/><path d="{q("M700,628L1010,240")}" stroke="#cfd3d3" stroke-width="4.500" fill="none"/>'+sign(x,y,57.3)+fl(243,260,'#f3f5f5')+fl(260,263,RED)+fl(263,276,GREEN)
    up='M228,-6C232,1 238,9 245,14.500C251,19 256,21.500 264,21.500H1420C1510,21.700 1600,23 1700,26.500'; low='M105,168C111,158 118,146 128,136C142,122 154,119 176,119H1800'
    hull=f'<path d="{up}V-10H228z" fill="url(#ur)"/><path d="{low}V180H105z" fill="url(#ug)"/><path d="{up}{low}" fill="none" stroke="{RED}" stroke-width="2.200"/>'
    a,b,c,d=parse_path(WORD).bbox(); sx,sy=(463.2-236.3)/(b-a),27.8/(d-c)
    top=f'<path transform="translate(236.3,67.8) scale({sx:.5f},{sy:.5f}) translate({-a:.2f},{-c:.2f})" d="{WORD}" fill="#1c2a5e"/>'
    top+=f'<g transform="translate(15.800,0) skewX(-11.200)">{text("AIRBUS A321",1267.7,79.700,11.6,"#27304a","SemiBold",width=80)}{text("neo",1348,79.700,8,"#27304a","SemiBold",width=16)}</g><g id="tail">{text(reg,1469.6,88,16.800,"#2b3036","SemiBold",width=60.800)}</g>'
    x=1046; y=1356; over=sign(x,y,29)
    g=lambda i,*c:f'<linearGradient id="{i}" x1="0" x2="0" y1="0" y2="1">'+''.join(f'<stop offset="{a}" stop-color="{b}"/>' for a,b in c)+'</linearGradient>'
    return plane('A321ws',hull,tail,top,neo={'nose':'url(#un)','fan':'url(#un)','rev':'url(#un)','strake':'#0a69a9','fin':'#0a69a9'},over=over,cabin=PLANES[reg],parts={'fence':'url(#uw)','pod':'#c0c6ca'},strip='#dfe2e3',
      defs=grad('ub',-233,10,(0,'#0a74bc'),(1,'#0d7fca'))+grad('ur',0,24,(0,'#1583cf'),(1,'#0d78c2'))+grad('ug',118,166,(0,'#33a037'),(.5,'#2b9130'),(1,'#1a5f1f'))+g('un',(0,'#0f80cb'),(.25,'#2191da'),(.6,'#0c78c1'),(1,'#07497a'))+g('uw',(0,'#0f6cb4'),(.3,'#0f6cb4'),(.3,'#f2f4f5'),(.6,'#f2f4f5'),(.6,'#2f9a34'),(.9,'#2f9a34'),(.9,'#eef1f2'),(1,'#eef1f2')))
if __name__=='__main__': run(draw,PLANES)
