"""The Boeing 717-200, out of Boeing's own side view (b712.svg)."""
from form import *; from cad import Cad; from a330 import _row,_rows,without
c=Cad('b712'); q=c.part; _w=_row(c,40,60); _w=[v for v in _w if 240<v[0]<936 and v[3]<20]
_d=lambda x,y,r,t:(*c.box(x,y),r,t)
B712=Form(W=1540,sky=-180,deep=350,high=140,long=1489,row=round(_w[5][1],1),rows=_rows(_w),pane=(10,14),cowl=(26,112),
 body=c.hull([(400,80),(15,101),(158,102),(1289,50)],roof=[],belly=[(700,860)]),fin=q((1228,-25),(1353,-68),(1325,-1),(1322,-140),(1424,-134),(1311,-116),(1385,-114),(1340,-127)),
 lead=c.line((1180,-40),(1262,-120)),fin_lines=[c.line((1250,5),(1400,-103))],belly=q((623,114)),lines=[],aerials=[],
 glass=[q((94,43)),q((109,43)),q((128,43)),q((118,28))],windows=[v[0] for v in _w],doors=[_d(170,35,5,'door'),_d(684,65,4,'exit'),_d(725,65,4,'exit')],
 parts=[('wing',q((748,110)),'#c3cad0'),('flap',q((901,96)),'#aab3ba'),('cowl',q((1016,69)),'url(#cowl)'),('lip',c.rim((1016,69),wide=8),'#c9d0d5'),('tailplane',q((1340,-127),(1447,-117)),'#d5dadd')])
_f=lambda y:c.side(y,(1228,-25),(1353,-68),(1325,-1)); B712.marks={'finl':(_f(-60)[0],-60),'finf':(_f(-6)[0],-6),'finlt':(_f(-155)[0],-155),'fintt':(_f(-155)[1],-155),'fintf':(_f(10)[1],10)}
# The housing of the tailplane's joint, over it and under it.
HOUSING=q((1322,-140),(1424,-134),(1311,-116),(1385,-114),(1340,-127),fill=True)
B712.fin_lines=B712.fin_lines+[HOUSING]
