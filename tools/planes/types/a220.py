"""The Airbus A220-100 and -300, out of Airbus's own side views (a221.svg, a223.svg). Those show no windows but those in the exits. The rest: for the -100 measured on a photo of EI-HLE, 24 October 2024, and the same to two inches in Airbus's cabin plan (figure 5 of its handbook); for the -300 out of that plan, whose 17, 2 and 21 windows are those counted on photos of EI-HHS, 29 March and 14 June 2026. The rear door of the -300 stands where Airbus's table puts it, 96 ft 8 in from the nose (figure 11): the side view has it 40 inches too far in front, though the table is right for all else."""
from form import *; from cad import Cad; import numpy as np
S=1.381; ROW=48.5
def at(x,y):
    """From a pixel of the photo of EI-HLE to inches, set level by the line of the windows. The liveries count so."""
    w=float(np.interp(x,(10,200,353,600,729,1010),(299.5,304.5,308,316,321,332))); return round((x-10.5+.030*(y-w))*S,1),round((y-w)*S+ROW,1)
def P(n,t):
    """Points read off the enlarged parts of that photo: 1 the front, 2 the middle, 3 the tail."""
    k,a,b={1:(.24,0,250),2:(.24,340,220),3:(.22933,680,110)}[n]; return [at(a+x*k,b+y*k) for x,y in pts(t)]
poly=lambda n,t:'M'+'L'.join('%.1f,%.1f'%q for q in P(n,t))+'z'
FR,RE=84.4,63   # How much longer the -300 is before the wing and behind it.
def _form(name,far,windows,exits,joins):
    c=Cad(name,joins=joins); q=lambda *p,**k:c.part(*[(far(x),y) for x,y in p],**k); box=lambda x,y:c.box(far(x),y); rear=c.box(1032,34) if name=='a221' else (1160,15.3,1196.8,92)
    h=dict(seeds=[(150,100),(916,73),(125,19),(184,145),(1149,104),(1301,66),(1204,4)],roof=[(far(835),far(880))],belly=[(far(330),far(915))]); long=far(1377)
    pylon=[(560,105),(573,132),(628,134),(591,99)]; core=[(544,154),(561,146),(570,150),(563,140)]; low=[(627,150),(645,130),(751,127)]
    return Form(W=long+75,sky=-262,deep=470,high=146,long=long,row=ROW,pane=(10.4,14.4),cowl=(98,192),aerials=[],lines=[],
     body=c.hull([(far(x),y) for x,y in h.pop('seeds')],**h),fin=q((1171,-43),(1248,-24)),lead=c.line((far(1110),-50),(far(1255),-215)),fin_lines=[c.line((far(1202),4),(far(1319),-232))],
     belly=q((470,85),*pylon,*core,*low,*([] if name=='a221' else [(705,155)]),(676,110),(702,91),(617,87),(544,87)),glass=[c.part((76,50)),c.part((105,50))],windows=windows,
     doors=[(*c.box(209,32),6,'door'),(*rear,6,'door')]+[(*box(x,65),5,'exit') for x in exits],
     parts=[('wing',q((617,87)),'#c3cad0'),('slat',q((544,87)),'#eef1f3'),('pylon',q(*pylon),'#eef1f2'),('pod',q((676,110)),'#b3bcc3'),('pod',q((702,91)),'#b3bcc3'),('pod',q((746,77)),'#b3bcc3'),
      ('plug',q((570,150)),'#2c3035'),('nozzle',q((561,146),(563,140)),'#3a3f45'),('nozzle',q((544,154)),'#6b7277'),('cowl',q((454,144)),'url(#cowl)'),('lip',c.rim((far(454),144),wide=9),'#b9c1c7'),
      ('tip',q((834,30)),'#dfe3e6'),('plate',q((1183,29)),'#eef1f2'),('tailplane',q((1236,38)),'#c3cad0'),('elevator',q((1275,40)),'#aab3ba'),('elevator',q((1304,19),(1329,18)),'#c3cad0'),('cone',q((1373,47),(1374,34)),'url(#cone)')])
_w=[at(x,308)[0] for x in (200,215.4,230.8,246.200,261.600,276.900,292.200,307.500,322.800,338.200,353.400,368.700,395.700,423.300)]+[at(449.500+15.527*i,316)[0] for i in range(19)]
_far=lambda x:x+(FR-1.4 if x>345 else 0)+(RE+1 if x>990 else 0)
_w3=[240.1,261.4,282.7,303.9,325.1,346.5,367.8,389,410.3,431.6,452.9,474.1,495.4,516.7,537.9,559.2,581.5,None,None,693.4,715.7,738,760.2,782,803.3,824.5,845.8,867.2,888.4,909.7,931,952.2,973.5,994.8,1016,1037.3,1058.6,1079.8,1101.6,1123.8]
A221=_form('a221',lambda x:x,_w,[526],(((533.6,116.4),(532.6,118)),))
A223=_form('a223',_far,[round(x*.992,1) for x in _w3 if x]+[613.5,650.2],[533,564],(((616.8,116.4),(615.8,118)),))
