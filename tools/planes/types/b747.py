"""The Boeing 747-400, out of Boeing's own side view (b744.svg). Boeing draws it with the engine of General Electric and nowhere shows that of Rolls-Royce: the outline of the RB211 is traced from a photo of British Airways's G-CIVW, 20 March 2019, held against one of G-CIVK, 4 September 1999, and stands where Boeing's engines do."""
from form import *; from cad import Cad; from a330 import _row,_rows,without
def rb211(x,y):
    """The long cowl of the RB211-524: x its lip, y the top of the lip."""
    q=lambda d:moved(d,lambda a,b:(a+x,b+y))
    return [('nozzle',q('M205,9L250,18L249,80L205,92z'),'url(#hot)'),('cowl_',q('M0,4C10,0 25,-1.500 45,-2C95,-3 150,1 206,8L205,94C160,101 100,105 50,104.500C28,104 12,102 3,99C1,70 0,35 0,4z'),f'url(#cw{x})'),
      ('lip',q('M0,4C5,2 10,.700 16,-.300C12,30 13,75 19,102.500C12,101.500 7,100.300 3,99C1,70 0,35 0,4z'),'#cdd2d6')]
c=Cad('b744'); q=c.part; _b=[c.box(*p) for p in ((369,194),(735,194),(1200,152),(1592,146),(2166,194),(600,48))]; _y=_b[0]
_low=[(1442,193),(1400,216),(1523,237)]; _wing=[(1943,112),(908,241),(855,257),(1217,203)]
B744=Form(W=2850,sky=-383,deep=745,high=302,long=2782,row=172,pane=(11,14),cowl=(198,302),
 body=c.hull([(1082,93),(22,187),(54,222),(116,108),(334,270),(402,266),(505,265),(2336,62),(2361,151),(2088,230),(1640,256),(1755,256)],belly=[(650,1750)]),
 fin=q((2426,-66),(2586,-30)),lead=c.line((2270,-60),(2600,-340)),fin_lines=[c.line((2510,-10),(2700,-315))],
 belly=c.hull([(854,196),(768,222),(735,266),(893,304),(1249,293),(1582,271)],roof=[(1000,1600)],belly=[(925,1240)]),lines=[],aerials=[],
 glass=[q((198,58)),q((219,61)),q((238,62))],windows=[],upper=(66,[]),
 doors=[(*_b[0],7,'door'),(*_b[1],7,'door'),(_b[2][0],_y[1],_b[2][2],_y[3],7,'door'),(_b[3][0],_y[1],_b[3][2],_y[3],7,'door'),(*_b[4],7,'door'),(*_b[5],7,'')],
 parts=[('flap',q(*_low),'#aab3ba'),('wing',q(*_wing),'#c3cad0'),('tip',q(*_wing,cut=c.behind(1868)),'#dfe3e6'),('pylon',q((1186,257)),'#eef1f2')]+rb211(933,249)+rb211(1276,210)+[('tailplane',q((2573,83),(2679,50)),'#c3cad0')])
_f=lambda y:c.side(y,(2426,-66),(2586,-30)); B744.marks={'finl':(_f(-62.4)[0],-62.4),'finlt':(_f(-355)[0],-355),'fintt':(_f(-355)[1],-355),'fintf':(_f(17)[1],17),'cone':(2702,63)}
B744.roof=lambda x:34 if x>1160 else 0
DEFS=''.join(grad(f'cw{x}',y,y+104,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e') for x,y in ((933,249),(1276,210)))   # White engines, for a plane without livery.
