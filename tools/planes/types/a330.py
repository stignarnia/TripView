"""The Airbus A330-200 and -300 and the A340-300, out of Airbus's own side views (a332.svg, a333.svg, a343.svg), and the nacelle of the PW4000 out of its handbook (pw4000.svg). Airbus draws the -200 with the CF6, the -300 with the Trent; the -300 here has the PW4000, on the wing of the -200, which is the same."""
from form import *; from cad import Cad; import numpy as np
def _row(c,y0,y1):
    """The windows: middles, and how the row climbs. Ring and pane count as one."""
    o=[]
    for x,y,w,h in sorted(c.middles(y0,y1,150,2400,40,400)):
        if o and x-o[-1][0]<9:
            if w>o[-1][2]: o[-1]=(x,y,w,h)
        else: o.append((x,y,w,h))
    return o
def _rows(w): X=[v[0] for v in w]; Y=[v[1] for v in w]; return lambda x:round(float(np.interp(x,X,Y)),1)
def without(s,*xs):
    """The windows without those nearest to these places."""
    o=list(s.windows)
    for x in xs: o.remove(min(o,key=lambda v:abs(v-x)))
    return o
_h=lambda c,k,z:dict(seeds=[(300,150),(1894+z,78)]+([] if k else [(160,197)]),belly=[(228,304),(670+k,1430+k)])
def old(x,y):
    """From the inches of the first survey, on the older and taller fin, to those of today: three liveries were measured on it."""
    x/=.9966
    if y<-71: t=(-71-y)/293; x+=t*(-18.5+(x-2198.5)/126.3*11.5) if y>-354 else 0; x+=0 if y>-354 else -7-(2324.8-x)*.091; y=-71-(-71-y)*.9335
    return x,y
def _marks(c,z,ys):
    """Corners of the fin, by which the liveries place what they paint there."""
    f=lambda y:c.side(y,*([(2047,-85),(2171,-64)] if not z else [(2240,-74)])); a,b,t,u=ys; return {'finl':(f(a)[0],a),'finlt':(f(b)[0],b),'fintt':(f(t)[1],t),'fintf':(f(u)[1],u)}
def _doors(c,k,z): a,b,d=c.box(229,94),c.box(571+k,60),c.box(1794+z,51); m=c.box(1275+k,53); return [(*a,7,'door'),(*b,7,'door'),(m[0],m[1],m[2],b[3],6,'door'),(*d,7,'door')]
c=Cad('a332'); q=c.part; _w=_row(c,60,92)
_tail=lambda c,z:dict(fin=c.part(*([(2047,-85),(2171,-64)] if not z else [(2240,-74)])))
_wing=[('slat',q((794,142)),'#e9edf0'),('wing',q((1136,114)),'#c3cad0'),('pod',q((1223,126)),'#b3bcc3'),('pod',q((1330,110)),'#b3bcc3'),('pod',q((1119,148),(1173,140)),'#b3bcc3'),('pod',q((1198,157)),'#b3bcc3'),('tip',q((1496,34),(1522,2)),'#eceff1'),('pod',q((1427,59)),'#c3cad0'),('pylon',q((934,156)),'#e4e8ea')]
_belly=c.hull([(685,200),(1326,188),(1045,184),(1090,173),(1084,214)],belly=[(695,985),(1075,1275)])
_ge=[('plug',q((964,214)),'#4a5157'),('nozzle',q((912,213)),'url(#hot)'),('cowl',q((793,213),(720,168)),'url(#cowl)'),('lip',q((720,168)),'#c6ccd1')]
_end=lambda c,z:[('tailplane',c.part((2175+z,32)),'#c3cad0')]
A332=Form(W=2390,sky=-357,deep=655,high=224,long=2315,row=round(_w[5][1],1),rows=_rows(_w),pane=(10.5,15),cowl=(160,284),body=c.hull(**_h(c,0,0)),**_tail(c,0),lead=c.line((1960,-95),(2160,-300)),fin_lines=[c.line((2080,-18),(2210,-320))],belly=_belly,lines=[],aerials=[],
 glass=[q((69,74)),q((92,71)),q((117,72))],windows=[v[0] for v in _w],doors=_doors(c,0,0),parts=_wing+_ge+_end(c,0)+[('cone',q((2252,35)),'url(#cone)')])
_e=Cad('pw4000'); _at=lambda d,x:moved(d,lambda a,b:(a+x,b+223.8))
_lip=[(3,-53),(2,-46),(8,9),(11,54),(14,56)]
_PW=[('nozzle',_e.part((186,-4),(223,-13)),'url(#hot)'),('band',_e.part((170,0)),'#d9d3c8'),('cowl',_e.part(*_lip,(23,-26),(28,44),(58,31),(136,-35),(92,17),(31,-61),(18,57),fill=True),'url(#cowl)'),('lip',_e.part(*_lip,fill=True),'#c6ccd1')]
_pw=lambda parts,x:[p for p in parts if p[0] not in('plug','nozzle','cowl','lip')]+[(n,_at(d,x),k) for n,d,k in _PW]
A332P=A332.map(parts=_pw(_wing,718.5)+_end(c,0)+[A332.parts[-1]])
_k=lambda d:moved(d,lambda x,y:(x+126,y))
def _long(c,parts,belly,cone,**more):
    w=_row(c,60,92)
    return Form(W=2590,sky=-338,deep=636,high=224,long=2506,row=round(w[5][1],1),rows=_rows(w),pane=(10.5,15),cowl=(160,284),body=c.hull(**_h(c,126,210)),**_tail(c,210),lead=c.line((2130,-60),(2350,-285)),fin_lines=[c.line((2290,-20),(2440,-280))],belly=belly,lines=[],aerials=[],
     glass=[c.part((69,74)),c.part((92,71)),c.part((117,72))],windows=[v[0] for v in w],doors=_doors(c,126,210),parts=parts+_end(c,209)+[('cone',cone,'url(#cone)')],**more)
_d=Cad('a333',joins=(((51.55,82.21),(52.41,81.8)),((251.9,214.5),(266.1,216)),((1220.5,239),(1262.6,238.3)))); A333=_long(_d,_pw([(n,_k(d),k) for n,d,k in _wing],844.5),_k(_belly),_d.hull(**_h(_d,126,210),cut=_d.behind(2466)))
_d=Cad('a343',joins=(((251.87,214.16),(265.75,215.69)),((1220.54,238.67),(1262.59,237.96)))); q=_d.part
A343=_long(_d,[('slat',q((921,140)),'#e9edf0'),('pylon',q((1063,141)),'#e4e8ea'),('wing',q((1123,133)),'#c3cad0'),('pod',q((1451,128)),'#b3bcc3'),('pod',q((1473,118)),'#b3bcc3'),('pod',q((1479,100)),'#b3bcc3'),('pod',q((1369,141)),'#b3bcc3'),('pod',q((1372,155)),'#b3bcc3'),('tip',q((1622,34),(1646,2)),'#eceff1'),('pod',q((1554,58)),'#c3cad0'),
  ('nozzle',q((1105,202)),'#4a5157'),('cowl',q((938,209),(884,179)),'url(#cowl)'),('lip',q((884,179)),'#c6ccd1'),('pylon',q((1314,100)),'#e4e8ea'),('cowl2',q((1197,163),(1143,129)),'url(#cowl)'),('lip',q((1143,129)),'#c6ccd1')],_d.hull([(837,192),(1452,188),(1128,216),(1251,220),(1370,180)],belly=[(845,1110),(1200,1400)]),_d.hull(**_h(_d,126,210),cut=_d.behind(2466)))
A332.marks=A332P.marks=_marks(c,0,(-71,-335.5,-345,-6)); A333.marks=A343.marks=_marks(_d,210,(-71.7,-318,-326,-6))
