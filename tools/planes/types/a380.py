"""The Airbus A380-800, out of Airbus's own side view (a388.svg). Airbus draws the engines there without what comes out behind; nozzle and cone are those of the GP7200 in its handbook (gp7200.svg), which fits the engine of the side view line on line."""
from form import *; from cad import Cad; from a330 import _row,_rows,without
c=Cad('a388',joins=(((1251.8,178.4),(1282.8,183.8)),)); q=c.part; _w=_row(c,165,195); _u=_row(c,60,84); _b=c.box
_e=Cad('gp7200'); _at=lambda x,y:lambda d:moved(d,lambda a,b:(a+x,b+y)); _o,_i=_at(875.2,303),_at(1179.2,254.5)
_ring=_e.part((250,-40),(244,-34),(248,-28),(254,-25),(257,-21)); _noz=_e.part((261,-32),(260,-28),(261,-24),(260,-22),(267,-13),(269,6),(265,25),(278,-29),(278,-26),(279,-25),fill=True); _plug=_e.part((280,-15),(285,-16),(292,-4),(287,8),(322,-3),fill=True)
def _doors():
    n=[_b(250,198),_b(649,165),_b(2111,165)]; y=n[1][3]; m=_b(1775,213); u=[_b(824,58),_b(1586,58),_b(1936,58)]; z=u[0][3]
    return [(*n[0],7,'door'),(*n[1],7,'door'),(1261.6,n[1][1],1311.2,y,7,'door'),(m[0],n[1][1],m[2],m[3],7,'door'),(*n[2],7,'door'),*((a[0],a[1],a[2],z,7,'door') for a in u)]
_h=dict(seeds=[(300,174),(26,235)],belly=[(690,1950)])
A388=Form(W=2990,sky=-545,deep=930,high=330,long=2863,row=round(_w[5][1],1),rows=_rows(_w),pane=(11.5,17),cowl=(226,378),
 body=c.hull(**_h),fin=q((2386,-71),(2557,-20)),lead=c.line((2290,-75),(2690,-480)),fin_lines=[c.line((2530,30),(2800,-500))],
 belly=c.hull([(682,285),(1150,289),(1646,288),(1846,301)],roof=[(850,1650)],belly=[(860,1130),(1140,1560)]),lines=[],aerials=[],
 glass=[q((89,146)),q((112,149)),q((137,143))],windows=[v[0] for v in _w],upper=(round(_u[5][1],1),[v[0] for v in _u]),doors=_doors(),
 parts=[('pylon',q((1150,289)),'#e4e8ea'),('pylon',q((1453,213)),'#e4e8ea'),('wing',q((834,272)),'#c3cad0'),('pod',q((1745,152)),'#c3cad0'),('pod',q((1698,176)),'#b3bcc3'),('pod',q((1654,204)),'#b3bcc3'),('pod',q((1624,220)),'#b3bcc3'),('pod',q((1579,241)),'#b3bcc3'),('pod',q((1441,276),(1458,301)),'#b3bcc3'),
  *((n,f(d),k) for f in (_o,_i) for n,d,k in (('plug',_plug,'#4a5157'),('nozzle',_noz,'url(#hot)'),('band',_ring,'#9aa3aa'))),
  ('cowl1',q((956,302)),'url(#cowl1)'),('lip',c.rim((956,302),wide=8),'#c6ccd1'),('cowl2',q((1256,254)),'url(#cowl2)'),('lip',c.rim((1256,254),wide=8),'#c6ccd1'),
  ('tip',q((1988,121)),'#eceff1'),('tailplane',q((2628,98),(2714,73)),'#c3cad0')])
_f=lambda y:c.side(y,(2386,-71),(2557,-20)); A388.marks={'finl':(_f(-42.6)[0],-42.6),'finlt':(_f(-500)[0],-500),'fintt':(_f(-515)[1],-515),'fintf':(_f(35)[1],35),**{f'u{i+1}':(x,72.2) for i,x in enumerate(A388.upper[1])}}
DEFS=grad('cowl1',226,378,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e')+grad('cowl2',178,331,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e')
