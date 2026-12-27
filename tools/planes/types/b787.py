"""The Boeing 787-8 and -9, out of Boeing's own side views (b788.svg, b789.svg). Three short stretches of the outline that the landing gear hides there run straight on."""
from form import *; from cad import Cad; from a330 import _row,_rows,without
def _form(name,joins,k,z,long,W):
    """k: how far wing and engine, z: how far the tail stands behind those of the -8."""
    c=Cad(name,joins=joins); q=c.part; w=_row(c,78,94); K=lambda *P:[(x+k,y) for x,y in P]; T=lambda *P:[(x+z,y) for x,y in P]; b=[c.box(248,78),c.box(603+k,78),c.box(1286+k,126),c.box(1715+z,78)]
    s=Form(W=W,sky=-400,deep=695,high=234,long=long,row=round(w[5][1],1),rows=_rows(w),pane=(13.5,24),cowl=(120,280),
     body=c.hull([(300,150),(25,166),*T((1941,70),(1943,115),(2160,90),(1550,163),(2068,52))],belly=[(630+k,1350+k)]),
     fin=q(*T((1916,-47),(2023,-6))),lead=c.line(*T((1850,-90),(2020,-260))),fin_lines=[c.line(*T((1960,10),(2130,-330)))],
     belly=c.hull(K((671,198),(1271,192),(973,162),(1183,148)),roof=[(720+k,1230+k)],belly=[(700+k,930+k)]),lines=[],aerials=[],
     glass=[q((81,89)),q((116,88))],windows=[v[0] for v in w],doors=[(*b[0],7,'door'),(*b[1],7,'door'),(b[2][0],b[1][1],b[2][2],b[1][3],7,'door'),(*b[3],7,'door')],
     parts=[('pylon',q(*K((973,162))),'#e4e8ea'),('flap',q(*K((1210,129))),'#aab3ba'),('wing',q(*K((1120,114))),'#c3cad0'),('pod',q(*K((1390,74))),'#b3bcc3'),('pod',q(*K((1342,89))),'#b3bcc3'),('pod',q(*K((1265,112))),'#b3bcc3'),('pod',q(*K((1184,124))),'#b3bcc3'),('pod',q(*K((1168,132))),'#b3bcc3'),('pod',q(*K((1183,148))),'#b3bcc3'),
      ('plug',q(*K((962,209))),'#6d757b'),('nozzle',q(*K((936,198))),'url(#hot)'),('nozzle',q(*K((919,218))),'#4a5157'),('cowl',q(*K((784,205))),'url(#cowl)'),('lip',c.rim(*K((784,205)),wide=14),'#c0c7cc'),('cone',q(*T((2160,90))),'url(#cone)'),('tailplane',q(*T((2099,72))),'#c3cad0')])
    f=lambda y:c.side(y,*T((1916,-47),(2023,-6))); s.marks={'finl':(f(-233)[0],-233),'finlt':(f(-309)[0],-309),'fintt':(f(-336)[1],-336),'fintf':(f(40)[1],40),'etl':(c.box(*K((784,205))[0])[0],136),'ebl':(c.box(*K((784,205))[0])[0]+6,266)}; return s
B788=_form('b788',(((168,225.9),(218.5,230.2)),((1052,197.3),(1045.7,190.7)),((1078.7,241.4),(1138.4,241.6))),0,0,2233,2280)
B789=_form('b789',(((168,225.9),(218.5,230.2)),((1172.7,197.4),(1166.4,190.7)),((1199.4,241.4),(1259.1,241.6))),120,240,2472,2520)
