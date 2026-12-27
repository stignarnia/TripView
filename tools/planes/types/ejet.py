"""The Embraer 175, 190 and 195, out of Embraer's own side views (e175.svg, e190.svg, e195.svg). Where the wheels stand before the outline of the belly, it runs straight on."""
from form import *; from cad import Cad; from a330 import _row,_rows,without
def _form(name,joins,W,long,cowl,p,spans,k=0,z=0,**more):
    """p: a point in each part. k, z: how far wing and tail stand from those of the E195."""
    c=Cad(name,joins=joins); q=c.part; b=[c.box(*v) for v in p['doors']]
    P=lambda n:[(x+(0 if x<420 else z if x>1050 else k),y) for x,y in p[n]]
    w=[v for v in _row(c,34,50) if v[2]>12 and v[3]>12]; h=[(round(c.box(*v)[0]+w[3][2]/2,1),w[3][1]) for v in P('half')]
    d=[(b[0][0],b[0][1],b[0][2],b[0][3],5,'door'),(b[1][0],b[2][1],b[1][2],b[1][3],6,'door')]+[(*c.box(*v),4,'exit') for v in P('exit')]
    s=Form(W=W,sky=-225,deep=420,high=132,long=long,row=round(w[3][1],1),rows=_rows(w),pane=(w[3][2],w[3][3]),soft=4.5,cowl=cowl,
     body=c.hull(P('hull')+P('doors2'),roof=spans[0],belly=spans[1]),fin=q(*P('fin')),lead=c.line(*P('lead')),fin_lines=[c.line(*P('rudder')),c.line(*P('cap'))],
     belly=c.hull(P('belly'),roof=spans[2],belly=spans[3]),lines=[c.line((24,75),(24,105))],aerials=[],glass=[q(v) for v in p['glass']],windows=sorted([v[0] for v in w]+[v[0] for v in h]),doors=d,
     parts=[(n,q(*P(n+m)),f) for n,m,f in (('wing','','#c3cad0'),('slat','','#e9edf0'),('flap','','#aab3ba'),('pod','4','#b3bcc3'),('pod','3','#b3bcc3'),('pod','2','#b3bcc3'),('pod','1','#b3bcc3'),('tip','','#dfe3e6'),('lamp','','#dfe6ea'),('nozzle','2','#4a5157'),('plug','','#6d757b'),('nozzle','','url(#hot)'),('cowl','','url(#cowl)'),('pylon','','#c9cfd4')) if n+m in p]
      +[('lip',c.rim(*P('cowl'),wide=9),'#b9c1c7'),('root',q(*P('root')),'#d5dade'),('tailplane',q(*P('tailplane')),'#c3cad0'),('elevator',q(*P('elevator')),'#aab3ba')])
    f=lambda y:c.side(y,*P('fin')); s.marks={'finlt':(f(-190)[0],-190),'fintt':(f(-199)[1],-199),'fintf':(f(5)[1],5),'kink':(f(-37)[0],-37)}; return s
_P=dict(doors=[(209,21),(1198,41),(1195,20)],hull=[(371,90),(1262,52),(12,100)],doors2=[(61,123),(99,127)],half=[(866,38)],fin=[(1359,-35),(1429,-17),(1462,-196),(1393,6)],lead=[(1330,-70),(1420,-175)],rudder=[(1400,-20),(1470,-170)],cap=[(1440,-192),(1470,-192)],belly=[(492,121),(871,114)],
 glass=[(86,41),(118,39)],wing=[(702,93)],slat=[(664,87),(708,82),(775,73),(816,66)],flap=[(687,120)],pod1=[(820,89)],pod2=[(765,100)],pod3=[(752,117)],pod4=[(778,127)],tip=[(870,55)],lamp=[(831,66)],
 nozzle2=[(644,138)],plug=[(658,140)],nozzle=[(627,141)],cowl=[(553,136)],pylon=[(615,107)],root=[(1372,24),(1373,52)],tailplane=[(1413,32)],elevator=[(1451,35)],exit=[(646,58)])
FR,RE=31.6,63.3
E195=_form('e195',(((139.22,130.55),(175.96,131.51)),((710.65,149.4),(744.5,149.4))),1570,1522.4,(103,174),_P,([(56,72),(868,935),(1446,1500)],[(140,178),(440,985)],[(600,880)],[(500,700)]))
E190=_form('e190',(((139.6,130.65),(176.12,131.59)),((677.73,149.59),(711.52,149.31)),((709.05,127.28),(711.71,124.15))),1470,1426.8,(103,174),{**_P,'doors2':[],'doors':[(209,21),(1102,42),(1094,20)]},([(56,72),(836,903),(1351,1405)],[(140,178),(408,953)],[(568,848)],[(468,668)]),k=-31.6,z=-94.9)
MID=180   # How much further forward the tail of the E175 stands than that of the E190.
E175=_form('e175',(((983.75,4.9),(997.88,4.91)),((334.66,124.92),(334.18,128.61)),((755.71,131.13),(740.24,131.55))),1290,1247.2,(103,174),dict(doors=[(219,22),(924,43),(916,20)],hull=[(300,90),(960,60),(14,100)],doors2=[(66,124),(103,127)],half=[],fin=[(1100,-60),(1151,-18),(1180,-196)],lead=[(1060,-80),(1130,-170)],rudder=[(1130,-60),(1180,-170)],cap=[(1165,-190),(1190,-190)],belly=[(380,112),(718,111)],
 glass=[(90,41),(124,38)],wing=[(571,90)],flap=[(577,113)],pod1=[(684,84)],pod2=[(641,96)],pod3=[(635,111)],pod4=[(694,75)],tip=[(737,45)],nozzle2=[(537,134)],plug=[(546,134)],nozzle=[(510,134)],cowl=[(439,132)],root=[(1092,24),(1092,53)],tailplane=[(1134,33),(1055,36)],elevator=[(1173,36)],exit=[]),([(58,76),(740,775),(1160,1225)],[(334,757)],[(500,720)],[(400,540)]))
