"""The A319 and A320 out of the free drawings: same nose, wing and tail, further apart. n and t: how far nose and tail stand from those of the A319, in half pixels."""
import pathlib,sys; H=pathlib.Path(__file__).parent; sys.path[:0]=[str(H),str(H/'a320')]
import numpy as np; from scipy import ndimage as N; from parts import Parts
h=lambda *v:tuple(a/2 for a in v)
KIND={
 'A319':dict(n=0,t=0,x1=1210,rear=[1374,1406,1439,1471,1503,1535],mid=[920,956,988,1020,1052,1084,1117,1149,1181,1213,1245],front=[473,505,537,569,602,634,666,698,731,763,795,827,873],exits=[(903,939)],
   erase=[(1279,539,1412,564),(1280,573.5,1298,631),(1295,611,1336,620.2),(1358,600,1412,620.2),(1347,618.6,1360,620.2),(1354,613,1360,620.2)],drop=[(530,530,655,625),(1268,522,1412,632)],bridge=[(1276,1302,554,584),(1276,1302,624,646)]),
 'A320':dict(n=-75,t=150,x1=1320,rear=[1395,1427,1460,1492,1524,1556,1589,1621,1653,1685],mid=[977,1009,1041,1073,1105,1138,1170,1202,1234],front=[397,429,461,494,526,558,590,623,655,687,719,751,783,816,848,891,942],exits=[(876,908),(926,958)],
   erase=[(1316,533,1442,575),(1319,593,1334,619),(1358,575,1442,620.2),(1347,618.6,1360,620.2),(1354,613,1360,620.2)],drop=[(455,530,575,625),(1316,522,1445,632)],bridge=[(1316,1336,564,602),(1316,1332,617,643)])}
class Shape:
    def __init__(s,name):
        long=name[:4]=='A321'; name='A320'+name[4:] if long else name; kind=name[:4]; more=name[4:]; k=dict(KIND[kind]); s.plugs=(); n,t=k['n'],k['t']; s.kind=kind; s.n,s.t=n,t; s.E=-n/2*1.2985; s.T=(t-n)/2*1.2985; s.W=round(1373+s.T)
        P=s.P=Parts(H.parent/f'refs/free/Airbus_{kind}_v1.0.png',(40,40,k['x1'],412),1.2985,51.5+n/2,191.5,
          erase=[h(*e) for e in [(0,712,2560,744),(330+n,624.5,412+n,744),(1044,643,1190,744),(1106,601,1190,744),(1042,618,1190,636.5),(365+n,406,476+n,421.5),(1630+t,403,1718+t,421.5),(1701+t,403,1720+t,424.5)]+k['erase']],drop=[h(*d) for d in k['drop']],lines=[h(1036,637,1242,640)])
        for b in k['bridge']: P.bridge(*h(*b))
        def again(x0,y0,x1,y1,dx):   # The same part once more, dx further on.
            a=P.ink[y0*2:y1*2,x0*2:x1*2].copy(); P.ink[y0*2:y1*2,(x0+dx)*2:(x1+dx)*2]|=a
        if '2' in more: again(903,446,939,508,-47); k['exits']=k['exits']+[(856,892)]
        if 'w' in more: x=k['rear'][-1]; again(x-16,455,x+16,487,32); k['rear']=k['rear']+[x+32]
        s.tall='s' in more
        if s.tall: s.sharklet(P,again)
        P.lab,_=N.label(~P.ink); s.door=np.zeros_like(P.ink)
        for x0,y0,x1,y1 in [(370+n,419,446+n,545),(1630+t,419,1706+t,545)]+[(a,446,b,508) for a,b in k['exits']]: s.door[y0*2:y1*2,x0*2:x1*2]=True
        at=s.at; s.fin=at((1887+t,239),(2009+t,243)); s.aerials=at((441+n,372),(1362,372))
        s.body=~N.binary_dilation(at((1185,310),(700,700)),iterations=3)&~N.binary_dilation(s.fin|s.aerials,iterations=3)
        tips=[(1367,466),(1267,463)] if s.tall else [(1277,464),(1309,464)] if kind=='A319' else [(1267,463.5),(1299,462.5),(1369,474)]
        s.win=at(*[(x,471) for x in k['front']+k['mid']+k['rear']]+tips); s.glass=at((213+n,468),(254+n,469),(297+n,468)); s.ink=N.binary_erosion(P.ink,iterations=2)
        if long: s.lengthen()
    def lengthen(s):
        """The A321 is the A320 with two rings of even hull more: 4.27 metres before the wing and 2.67 behind it (Airbus, A321 Aircraft Characteristics). Its windows and exits differ from plane to plane: the livery names them, see cabin in kit.py."""
        k=1.2985; s.kind='A321'; s.plugs=((320,168.1),(960,105.1)); s.front=168.1; s.E+=168.1; s.T+=273.2; s.W=round(1373+s.T)
        s.ink=s.ink&~N.binary_dilation(s.win&(np.arange(s.ink.shape[0])[:,None]<258*4),iterations=9)
        exits=np.zeros_like(s.door)
        for a,b in KIND['A320']['exits']: exits[446*2:508*2,a*2:b*2]=True
        s.ink&=~exits; s.door&=~exits
        at=s.P.at; s.short=lambda *p:at(*[h(*q) for q in p])
        for n in ('ink','door','fin','aerials','body','glass'): setattr(s,n,s.grow(getattr(s,n)))
        s.win=np.zeros_like(s.ink); s.at=lambda *p:s.grow(s.short(*p))
    def grow(s,m):
        for x,more in s.plugs[::-1]: c=int((x/1.2985+51.5+s.n/2)*4); m=np.concatenate([m[:,:c],np.repeat(m[:,c:c+1],round(more/1.2985*4),axis=1),m[:,c:]],axis=1)
        return m
    def sharklet(s,P,again):
        """The tall wing tip, out of the maker's drawing (Airbus, A320 Airplane Characteristics), in place of the small one."""
        import shape as O; from svgpathtools import parse_path; from PIL import Image,ImageDraw
        P.ink[434*2:458*2,1316*2:1390*2]=False; P.ink[458*2:500*2,1316*2:1384*2]=False; again(1384,458,1411,487,-32)
        for d in (O.SHARKLET_ROOT,O.SHARKLET):
            x=[((z.real/1.2985+51.5+s.n/2)*4,(z.imag/1.2985+191.5)*4) for z in (parse_path(d).point(i/600) for i in range(600))]
            m=Image.new('1',P.ink.shape[::-1]); ImageDraw.Draw(m).polygon(x,fill=1); m=np.asarray(m); P.ink[m]=False; root=m if d is O.SHARKLET_ROOT else root; P.ink|=N.binary_dilation(m,iterations=3)&~N.binary_erosion(m,iterations=3)
        # Where the old tip was joined, slivers and thick lines are left: they become one piece of wing with a thin outline.
        X=lambda v:int((v/1.2985+51.5+s.n/2)*4); Y=lambda v:int((v/1.2985+191.5)*4); box=np.s_[Y(66):Y(92),X(790):X(838)]
        ink=P.ink[box].copy(); lab,n=N.label(~ink); size=np.bincount(lab.ravel()); edge=set(np.concatenate([lab[0],lab[-1],lab[:,0],lab[:,-1]]))
        for i in range(1,n+1):
            if i not in edge and size[i]<450: ink|=lab==i
        thick=np.zeros_like(P.ink); thick[box]=N.binary_opening(ink,iterations=5)
        lab,_=N.label(~P.ink); wing=lab==lab[int(248*4),int(624.5*4)]; assert 1000<wing.sum()<200000,wing.sum()
        U=N.binary_closing(root|thick|N.binary_dilation(wing,iterations=3),iterations=5); U=N.binary_opening(U,iterations=4); P.ink=(P.ink&~U)|(U&~N.binary_erosion(U,iterations=6))
        s.edge=O.SHARKLET_LE
    def at(s,*p): return s.P.at(*[h(*q) for q in p])
    def d(s,m,g=4): return s.P.path(m,g)
    def parts(s,c):
        """Wing, engine and tailplane. c: colours of what a livery may change."""
        t=s.t; L=[(((987,581),),'#8d969e'),(((1034,551),(1147,531),(1249,496)),'#c3cad0'),(((1210,544),) if s.tall else ((1297,494),(1210,544)),'#aab3ba'),(((995,533),(1069,519),(1144,504),(1218,489)),'#e9edf0'),(((1238,526),(1152,556),(1161,593)),c.get('pod','#b3bcc3')),(((1310,485),) if s.tall else ((1350,470),),'#c3cad0' if s.tall else c.get('fence','#eef1f3')),(((1383,383),) if s.tall else ((1350,470),),c.get('fence','#eef1f3')),(((826,640),),c.get('cowl','url(#nac)')),(((724,638),),'#aeb7be'),(((975,638),),'url(#hot)'),(((1934+t,447),),'#c3cad0'),(((2035+t,443),),'#aab3ba'),(((1890+t,489),),c.get('root','#d5dade')),(((2151+t,432),),'#59626a')]
        if c.get('engine')==0: L=[l for l in L if l[0][0] not in((826,640),(724,638),(975,638))]   # Drawn by the livery: another kind of engine.
        return ''.join(f'<path d="{s.d(s.at(*p))}" fill="{k}"/>\n' for p,k in L)+((f'<path transform="translate({s.front},0)"' if s.plugs else '<path')+f' d="{s.edge}" fill="#cfd6db"/>' if s.tall else '')
_c={}
def shape(kind):
    if kind not in _c: _c[kind]=Shape(kind)
    return _c[kind]
