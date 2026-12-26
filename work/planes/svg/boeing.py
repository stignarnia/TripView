"""The 737-800 out of the free drawing. Coordinates here: twice the pixel of the side view. Inches from the nose for what is drawn on it: x=(c/2-15.5)*K, y=(c/2-205.5)*K. The drawing stands nose down by 1.15 degrees: LEVEL sets it right."""
import math,pathlib,sys; H=pathlib.Path(__file__).parent; sys.path[:0]=[str(H),str(H/'a320')]
import numpy as np; from scipy import ndimage as N; from PIL import Image,ImageDraw; from parts import Parts,Z
K=1.328; LEVEL='rotate(1.15 780 80)'
X=lambda c:(c/2-15.5)*K; Y=lambda c:(c/2-205.5)*K
FRONT=[395,426,457,489,520,551,584,615,646,678,709,742,773,804,836,866,897,949,979,1010,1125,1156,1187,1218,1249,1280]; REAR=[1471,1502,1533,1565,1596,1627,1658,1689,1721,1752,1783,1815,1846]
at0=lambda P,pts:np.isin(P.lab,[P.lab[int(y*2),int(x*2)] for x,y in pts])
class B738:
    def __init__(s):
        h=lambda *v:tuple(a/2 for a in v)
        P=s.P=Parts(H.parent/'refs/free/Boeing_737-800_v1.0.png',(30,40,1240,406),K,15.5,205.5,drop=[h(*d) for d in [(280,460,350,482),(1895,428,1978,442),(2116,425,2138,484),(1364,490,1426,514)]])
        edge=N.binary_dilation(at0(P,[(232,232),(1113,699)]),iterations=9)
        wipe=lambda *p,keep=None:s.wipe(p,keep)
        for x in range(180,286,4): wipe((x,670+(x-187)*.13),(x+4,670+(x+4-187)*.13),(x+4,732),(x,732))
        wipe((264,512),(288,512),(288,556),(264,556)); wipe((278,456),(352,456),(352,475.5),(278,475.5),keep=edge); wipe((2112,424),(2142,424),(2142,488),(2112,488),keep=edge|N.binary_dilation(at0(P,[(2233,433)]),iterations=7)); wipe((1894,478),(1915,478),(1915,520),(1894,520))
        wipe((316,590),(842,578),(842,589),(316,601)); wipe((505,590),(586,588),(586,673),(505,673))
        wipe((1382,566),(1845,556),(1845,568),(1382,578)); wipe((1645,560),(1746,558),(1746,650),(1645,664),keep=edge)
        near=edge|N.binary_dilation(at0(P,[(1249,596),(1283,578),(1350,559),(1083,616),(1052,657)]),iterations=9); wipe((1090,625),(1240,590),(1352,600),(1354,650),(1300,656),(1205,664),(1090,668),keep=near); wipe((1136,670),(1212,669),(1212,732),(1136,732)); P.bridge(*h(1137,1206,660,672))
        P.lab,_=N.label(~P.ink); at=s.at
        s.fin=at((2126,318),(2252,361)); s.aerial=at((1121,419)); s.body=~N.binary_dilation(at((232,232)),iterations=3)&~N.binary_dilation(s.fin|s.aerial,iterations=3)
        s.win=at(*[(x,round(527-(x-395)*.0218)) for x in FRONT],*[(x,round(504-(x-1471)*.0218)) for x in REAR],*s.half(),(1046,513),(1090,512)); s.glass=at((185,526),(155,531),(139,523))
        s.door=np.zeros_like(P.ink)
        for x0,y0,x1,y1 in [(284,476,338,592),(1914,440,1968,557),(1030,493,1062,554),(1074,492,1107,553)]: s.door[y0*2:y1*2,x0*2:x1*2]=True
        s.ink=N.binary_erosion(P.ink,iterations=2)
    def half(s):
        """Windows partly behind the wing."""
        r=[]; n=N.sum(np.ones_like(s.P.lab),s.P.lab,range(s.P.lab.max()+1))
        for x in range(1296,1462):
            for y in range(492,516,2):
                k=s.P.lab[y*2,x*2]
                if k and 90<n[k]<900 and k not in [s.P.lab[b*2,a*2] for a,b in r]: r.append((x,y))
        print('behind the wing:',r); return r
    def wipe(s,p,keep=None):
        m=Image.new('1',s.P.ink.shape[::-1]); ImageDraw.Draw(m).polygon([(x*2,y*2) for x,y in p],fill=1); m=np.asarray(m); s.P.ink[m if keep is None else m&~keep]=False
    def at(s,*p): return s.P.at(*[(x/2,y/2) for x,y in p])
    def d(s,m,g=4): return s.P.path(m,g)
    def parts(s,c):
        g=c.get
        L=[((900,583),g('root','#e9ecee')),((952,585),'#c9cfd4'),((1435,481),'#bcc4ca'),((1083,616),'#8f989f'),((1054,587),'#e6eaed'),((1404,519),'#aeb6bc'),((1315,547),'#aeb6bc'),((1350,559),g('pod','#a4adb4')),((1283,578),g('pod','#a4adb4')),((1249,596),g('pod','#a4adb4')),((894,654),g('cowl','#e9ecee')),((828,618),'#b9c1c7'),((1052,657),'url(#hot)'),((2233,433),'#c3cad0'),((2293,435),'#aab3ba'),((2292,486),'#59626a')]
        return ''.join(f'<path d="{s.d(s.at(p))}" fill="{k}"/>\n' for p,k in L)
def _ring(x0,y0,x1,y1,r,w,t=-1.15):
    """A rounded frame, w wide, upright once the drawing is set level."""
    a=math.radians(t); cx,cy=(x0+x1)/2,(y0+y1)/2; q=lambda x,y:'%.2f,%.2f'%(cx+(x-cx)*math.cos(a)-(y-cy)*math.sin(a),cy+(x-cx)*math.sin(a)+(y-cy)*math.cos(a)); d=''
    for g in (0,w):
        l,u,o,b=x0+g,y0+g,x1-g,y1-g; k=max(r-g,.1); A=f'A{k:.2f},{k:.2f} 0 0 1 '
        d+=f'M{q(l+k,u)}L{q(o-k,u)}{A}{q(o,u+k)}L{q(o,b-k)}{A}{q(o-k,b)}L{q(l+k,b)}{A}{q(l,b-k)}L{q(l,u+k)}{A}{q(l+k,u)}z'
    return d
def doors():
    """The four doors, built from exact shapes: frame, porthole and handle; the front one with the plate at its sill."""
    B=lambda a,b,c,d,r,w:_ring(X(a),Y(b),X(c),Y(d),r,w); o=''
    for a,b,c,d,h in ((287.5,477,336,589.5,(312.8,525.3,316.3,539.5)),(1916,442.5,1965.5,554.5,(1942,490.3,1945.5,504.3))):
        o+=B(a,b,c,d,4.6,1.05); x,y=X(h[0]),Y(h[1]); o+=_ring(x-2.9,y-2.9,x+2.9,y+2.9,2.9,.95); x,y=X(h[2]),Y(h[3]); o+=_ring(x-8,y-2,x+8,y+2,2,.8)
    for a,b,c,d in ((1032,495,1061,552),(1076.5,494.5,1105.5,551.5)): o+=B(a,b,c,d,4,1)
    x0,x1,y=X(287.5),X(336),Y(589.5); return o+f'M{x0-2.2:.2f},{y-1.6:.2f}L{x0-.6:.2f},{y-1.6:.2f}Q{x0+.4:.2f},{y+1.6:.2f} {x0+3.6:.2f},{y+1.7:.2f}L{x1-3.6:.2f},{y+1.7:.2f}Q{x1-.4:.2f},{y+1.6:.2f} {x1+.6:.2f},{y-1.6:.2f}L{x1+2.2:.2f},{y-1.6:.2f}Q{x1+1.4:.2f},{y+3.6:.2f} {x1-3.6:.2f},{y+3.7:.2f}L{x0+3.6:.2f},{y+3.7:.2f}Q{x0-1.4:.2f},{y+3.6:.2f} {x0-2.2:.2f},{y-1.6:.2f}z'
