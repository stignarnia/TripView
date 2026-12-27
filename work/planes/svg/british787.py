"""British Airways on the 787-9: measured on G-ZBKN, 17 June 2025 and 27 January 2026, left side. Letters, ribbon and arms after the airline's logo, as in british_free.py."""
from b787 import *; import numpy as np; import british_free as BA; from svgpathtools import parse_path
NAVY,RED='#1b2a63','#d8232f'; PLANES={'G-ZBKN':B789}
def affine(src,dst):
    M=np.linalg.lstsq(np.array([(x,y,1) for x,y in src],float),np.array(dst,float),rcond=None)[0].T; return lambda x,y:(M[0,0]*x+M[0,1]*y+M[0,2],M[1,0]*x+M[1,1]*y+M[1,2])
def flag(f):
    """The stripes of the fin; f takes the pixels of the enlarged photo of 17 June 2025 to the fin."""
    P=lambda t:[f(x,y) for x,y in pts(t)]; d=lambda a,b:smooth(P(a))+'L%.1f,%.1f'%P(b)[0]+smooth(P(b),False)+'z'
    return [d('1060,662 1130,600 1165,572 1220,540 1275,522 1350,517','1305,619 1230,612 1180,620 1130,640 1060,662'),d('1050,682 1100,682 1150,672 1200,660 1290,660','1255,756 1200,728 1160,712 1110,706 1080,700 1050,682'),d('955,762 1012,712 1060,740 1110,745 1150,758 1190,790 1225,797','1225,840 1160,818 1120,805 1080,795 1000,788 955,762')]
G=lambda i,*c:f'<linearGradient id="{i}" x1="0" x2="1">'+''.join(f'<stop offset="{a}" stop-color="{b}"/>' for a,b in c)+'</linearGradient>'
DEFS=G('r1',(0,'#ee8c90'),(.25,'#e23a43'),(.45,'#d3202c'),(.62,'#a81824'),(.8,'#d3202c'),(1,'#e4444c'))+G('r2',(0,'#f3b4b6'),(.22,'#dd2f39'),(.6,'#cf1f2b'),(1,'#e0343e'))+G('n1',(0,'#5b6795'),(.35,'#25346f'),(.7,'#1b2a63'),(1,'#3c4a86'))+G('nr',(0,'#7f8ab0'),(.35,'#2a3870'),(1,'#1b2a63'))
def sheen(i,colour,edge,at_,lean,span):
    """A colour with light bands across it: at_ holds a point in the middle of each and its half width and strength; lean is a vector along the bands."""
    l=math.hypot(*lean); n=(-lean[1]/l,lean[0]/l); n=n if n[0]>0 else (-n[0],-n[1]); o=span[0]; pr=lambda p:(p[0]-o[0])*n[0]+(p[1]-o[1])*n[1]; L_=pr(span[1]); S=[(0,edge),(.12,colour)]
    mix=lambda a,k:'#'+''.join(f'{round(int(a[j:j+2],16)*(1-k)+248*k):02x}' for j in(1,3,5))
    for (x,y),w,k in at_: c=pr((x,y)); S=[q for q in S if abs(q[0]*L_-c)>w or q[0]==0]+[((c-w)/L_,colour),(c/L_,mix(colour,k)),((c+w)/L_,colour)]
    S=sorted((max(0,min(1,a)),c) for a,c in S); return f'<linearGradient id="{i}" gradientUnits="userSpaceOnUse" x1="{o[0]:.1f}" y1="{o[1]:.1f}" x2="{o[0]+n[0]*L_:.1f}" y2="{o[1]+n[1]*L_:.1f}">'+''.join(f'<stop offset="{a:.3f}" stop-color="{c}"/>' for a,c in S)+'</linearGradient>'
def ribbon(x0,x1,y0,y1):
    """The logo's own, turned round for the left side."""
    a,b,c,e=box([BA.RIB_N,BA.RIB_R]); k,v=(x1-x0)/(b-a),(y1-y0)/(e-c); return f'<g transform="matrix({-k:.4f},0,0,{v:.4f},{x1+a*k:.2f},{y0-c*v:.2f})"><path d="{BA.RIB_N}" fill="url(#nr)"/><path d="{BA.RIB_R}" fill="{RED}"/></g>'
def mail(x,y,k=1.25):
    u=lambda t,a,w:text(t,a,8.200,5.200,'#fff','Bold',width=w); return f'<g transform="translate({x},{y}) scale({k})"><path d="M0,4h25v6.300h-25z" fill="#d5281f"/><path transform="translate(9,-3)" d="M0,5.500L-.7,1.300L1.600,3L3.300,0L5,3L7.300,1.300L6.600,5.500z" fill="#8d3b2c"/>{u("ROYAL",1.700,12)}{u("MAIL",14.800,8.500)}</g>'
fin=affine([(1245,478),(1355,472),(1225,790),(1110,612)],[(2317,-309),(2437,-336),(2287,44),(2190,-182)])
def bands():
    e=lambda x,y:fin(x,y); d=lambda a,b:(e(*b)[0]-e(*a)[0],e(*b)[1]-e(*a)[1]); v=d((1275,612),(1310,525))
    return sheen('s1','#d8222d','#ec8f93',[(e(1290,570),20,.72)],v,(e(1060,662),e(1345,560)))+sheen('s2','#1f2f7c','#7f89b4',[(e(1240,700),19,.72)],v,(e(1050,682),e(1262,700)))+sheen('s3','#d8222d','#e9767b',[(e(1012,745),16,.35)],v,(e(960,755),e(1225,810)))
def draw(reg,plain=False):
    s=PLANES[reg]; a,b,c=flag(fin); tail=f'<path d="{a}" fill="url(#s1)"/><path d="{b}" fill="url(#s2)"/><path d="{c}" fill="url(#s3)"/>'
    if not plain: x,y=fin(1265,474); tail+=letters(reg[-3:],x,y,13,colour='#30363b',w=13)
    hull=(f'<path d="{smooth(pts("-20,191 94,187 400,184.500 785,184 1465,181 1820,179 1932,181.500 2020,189 2100,202"))}L2130,260H-20z" fill="url(#navy)"/>'
      f'<path d="M2222,30C2252,46 2268,70 2276,95C2284,116 2310,132 2340,150H2480V20z" fill="url(#rc)"/>')
    top=ribbon(176,452,55,112)+fit([BA.WORD1+BA.WORD2],287,672,104,136.500,NAVY)+BA.arms(776,107,23,25)
    if not plain: top+=mail(1774,143)+letters(reg,1819,140.500,13,' id="tail"',colour='#2b3035',wide=.95,w=13)
    cowl='<path d="M876,167h17v26h-17z" fill="#eef0f4"/><path d="M879,176h11M879,183h11" stroke="#26418f" stroke-width="2"/>'
    d=lambda i,*c:grad(i,125,278,*c)
    return plane(s,hull=hull,tail=tail,top=top,cowl=cowl,dome=(784,858),blind=(2,5,6,9,13,14,15,56),parts={'cowl':'url(#v)','lip':'#c6cbd0','cone':'#59626a'},defs=DEFS+bands()+grad('navy',178,234,(0,'#26387c'),(.4,'#1b2a63'),(1,'#0b1233'))+grad('rc',40,150,(0,'#d9303b'),(1,'#a81824'))+d('v',(0,'#22357f'),(.22,'#3b52a8'),(.55,'#1d2d6d'),(1,'#0a1130')))
if __name__=='__main__': run(draw,PLANES)
