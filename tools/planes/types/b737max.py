"""The Boeing 737 MAX 8 and 8-200, out of Boeing's own side view of the 737-8 (b38m.svg). The middle door, which only the 8-200 has: its place from D6-38A004 rev. K, 2.7.1 (82 ft 8 in), its size off the drawing in 2.3.2. From the photos of 9H-VUA, 24 March 2022: the two aerials, how wide the ring of the engine is, where the bare tail cone begins, and that the winglet is parted in two at the wing."""
from form import *; from cad import Cad
c=Cad('b38m',joins=(((914.9,55.9),(916.17,55.21)),((916.17,55.21),(916.98,60.46),(917.04,62.58)),((617,104.71),(616.75,105.87)),((663.93,112.27),(663.91,116.72)),((663.93,112.27),(655,113)),((661.74,123.84),(661.69,123.17)),((879.42,88.7),(879.22,89.29))))
q=c.part; _w=[w[0] for w in c.middles(50,66)]
def _doors(*k): return [(*c.box(x,y),5,t) for x,y,t in k]
_h=dict(seeds=[(134,105),(28,98),(1320,60)],roof=[(950,1010),(1462,1520)],belly=[(508,910)]); _split=c.over((916,54.5),(972,58.5))
def _form(mid):
    return Form(W=1600,sky=-295,deep=505,high=157,long=1540,row=60.2,pane=(10.2,13.5),soft=3.6,cowl=(98,192),
     body=c.hull(**_h),fin=q((1408,-69)),lead=c.line((1258,-37),(1476,-271)),fin_lines=[],belly='',lines=[],aerials=['M690,1L700,1L713,-14L706,-14z','M1062,1L1071,1L1079,-9L1073,-9z'],
     glass=[q((74,53)),q((91,57)),q((111,55))],windows=[x for x in _w if not (mid and 970<x<1005)],
     doors=_doors((198,71,'door'),(1255,69,'door'))+([(978.5,46.5,1005.5,97.8,5,'port')] if mid else [])+_doors((656.2,75.8,'exit'),(694.2,75.8,'exit')),
     parts=[('fairing',q((885.5,135.5)),'#e6eaed'),('skid',q((1358,104)),'#dfe3e6'),('under',q((694,126)),'#8f989f'),("wing",q((750,95),(908,59)),'#bcc4ca'),('root',q((644,95)),'#e9ecee'),
      ('flap',q((923.7,72.5),(915.7,76.3)),'#aeb6bc'),('pod',q((788,124)),'#a4adb4'),('pod',q((806,111)),'#a4adb4'),('pod',q((863,99)),'#a4adb4'),
      ('plug',q((690.5,150)),'#2c3035'),('nozzle',q((677.3,141)),'#3a3f45'),('nozzle',q((665.8,164.5),(656.3,177.2),(655.3,183.5)),'#454a50'),('cowl',q((561,144)),'url(#cowl)'),('lip',c.rim((561,144),wide=10),'#b4bac0'),
      ('scimitar',q((949.8,52.3),(982.5,85.3),cut=~_split),'#c3cad0'),('tip',q((949.8,52.3),cut=_split),'#eceff1'),('cone',c.hull(**_h,cut=c.behind(1517)),'url(#cone)'),
      ('tailplane',q((1484,20)),'#c3cad0'),('elevator',q((1534,0)),'#aab3ba')])
MAX=_form(True); MAX8=_form(False)
