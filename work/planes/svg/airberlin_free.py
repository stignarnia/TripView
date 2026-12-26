"""airberlin, 2008: measured on D-ABNF, 24 July 2016, left side, and compared with its right side, 8 September 2016. Letters and sign after the airline's logo; the sign stands in the fin as on the photo."""
from kit import *; from svgpathtools import parse_path
RED='#e2231a'; PLANES={'D-ABNF':'A320'}
def _paths():
    d=re.search(r'\sd="([^"]+)"',L('air_berlin'),re.S)[1]; o=[]
    for p in parse_path(d).continuous_subpaths(): o.append((p.d(),p.bbox()))
    return o
SUB=_paths(); LET=[(d,b) for d,b in SUB if b[0]>100]; SIGN=[d for d,b in SUB if b[0]<100]
def word(x0,x1,y0,y1,c):
    """x0, x1: from the a to the n. y0, y1: top of the b and l, and foot."""
    a,b=min(q[1][0] for q in LET),max(q[1][1] for q in LET); t,u=min(q[1][2] for q in LET),max(q[1][3] for q in LET); k,v=(x1-x0)/(b-a),(y1-y0)/(u-t)
    return f'<path transform="translate({x0-a*k:.2f},{y0-t*v:.2f}) scale({k:.4f},{v:.4f})" d="{"".join(d for d,_ in LET)}" fill="{c}" fill-rule="evenodd"/>'
def affine(src,dst):
    M=np.linalg.lstsq(np.array([(x,y,1) for x,y in src],float),np.array(dst,float),rcond=None)[0].T; return f'matrix({M[0,0]:.4f},{M[1,0]:.4f},{M[0,1]:.4f},{M[1,1]:.4f},{M[0,2]:.2f},{M[1,2]:.2f})'
EDGE='M480,139H728C756,136 782,129 810,120C860,107 910,91 950,79L1036,54L1100,32L1140,21C1156,14 1168,9 1175,3L1184,-8L1240,-60'
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind); W=s.W
    # The sign: its lower left, upper left, upper right and the point at the right, in the logo and in the fin.
    m=affine([(0,112),(56,0),(114,37),(100,102),(38,145),(18,54)],[(1293,-75),(1363,-187),(1399.5,-164),(1383,-95),(1325,-50),(1309,-148)])
    halo='M1277,-52C1276,-74 1285,-102 1297,-146L1320,-190C1340,-196 1362,-199 1386,-197C1404,-195 1420,-190 1440,-177V-60C1420,-40 1396,-32 1370,-23C1350,-16 1330,-14 1312,-17C1291,-21 1278,-33 1277,-52z'
    tail=f'<path d="M900,-245H{W}V40H900z" fill="#f4f5f6"/><path d="M1100,60L1140,21C1156,14 1168,9 1175,4C1181,-3 1186,-12 1190,-26L1200,-60V-245H{W}V60z" fill="url(#rf)"/><path d="{halo}" fill="#f5f6f7"/><path transform="{m}" d="{"".join(SIGN)}" fill="{RED}" fill-rule="evenodd"/><path d="M1206.5,-39.6L1368.8,-229.2" stroke="#5a6672" stroke-width="2.600"/>'
    hull=f'<path d="M-20,175L60,137C100,136 200,133 330,135L480,139H740V175z" fill="url(#rb)"/><path d="{EDGE}H{W}V175H480z" fill="url(#rb)"/><path d="M728,139C756,136 782,129{EDGE.split('782,129')[1]}" fill="none" stroke="#a9aeb3" stroke-width="2"/>'
    top=word(247,619,14.500,83.500,RED)
    if not plain: top+=letters(reg,1019,81,10.400,' id="tail"',colour='#f6f7f8',wide=1.08,w=17)+'<g transform="translate(1086,82)"><path d="M0,0h21.500v10.500h-21.500z" fill="#1c1c1e"/><path d="M0,3.500h21.500v7h-21.500z" fill="#d2222d"/><path d="M0,7h21.500v3.500h-21.500z" fill="#f6c213"/></g>'
    def cowl(x0,y0,x1,y1): w=x1-x0; y=y0+.50*(y1-y0); return word(x0+.11*w,x0+.67*w,y,y+14,'#eef0f2')+text('.com',x0+.675*w,y+13.700,17,'#eef0f2','Light',width=.27*w)
    svg=plane(kind,hull,tail,top,cowl=cowl,parts={'cowl':'url(#rc)','fence':RED,'pod':'#d3d8db'},white_doors=f'<path d="{EDGE}H{W}V175H500z"/>',
      defs=grad('rb',0,168,(0,'#e2231a'),(.35,'#ea2a20'),(.7,'#c91a13'),(1,'#7a0d0a'))+grad('rf',-233,20,(0,'#dd2018'),(1,'#e5261c'))+grad('rc',118,207,(0,'#d21e16'),(.25,'#ec3026'),(.6,'#d81f17'),(1,'#7c0e0a')))
    return svg.replace('</svg>',f'<g transform="translate(848,58) rotate(-31)">{word(0,23,-4.300,0,"#f6f7f8")}</g></svg>')
if __name__=='__main__': run(draw,PLANES)
