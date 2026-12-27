"""The AW139 helicopter, out of Agusta's own side view (a139.svg). Wheels are drawn in, as in flight."""
import numpy as np; from scipy import ndimage as N
from form import *; from cad import Cad,Z
c=Cad('a139'); q=c.part
def blade(a,b,room=6.5):
    """A blade of the main rotor, from a to b along its middle: the outermost lines the drawing has there."""
    X=np.arange(a[0],b[0],.25); T=[];U=[]
    for x in X:
        y=a[1]+(x-a[0])*(b[1]-a[1])/(b[0]-a[0]); i,j=c.px(x,y); k=int(room*Z); r=np.flatnonzero(c.ink[i-k:i+k,j]); T.append((r[0]-k)/Z if len(r) else np.nan); U.append((r[-1]-k)/Z if len(r) else np.nan)
    M=a[1]+(X-a[0])*(b[1]-a[1])/(b[0]-a[0])
    def soft(v): v=np.array(v); g=~np.isnan(v); v=np.interp(X,X[g],v[g]); return N.gaussian_filter1d(N.median_filter(v,81,mode='nearest'),30,mode='nearest')
    t,u=M+soft(T),M+soft(U); n=range(0,len(X),20); return 'M'+'L'.join(f'{X[i]:.1f},{t[i]:.1f}' for i in n)+'L'+'L'.join(f'{X[i]:.1f},{u[i]:.1f}' for i in reversed(n))+'z'
def tail_blade(*P):
    """A blade of the tail rotor. One of its edges is dashed in the drawing: what the corners span."""
    from skimage.morphology import convex_hull_image; m=c.wider(c.at(*P)); s=N.find_objects(m.astype(int))[0]; o=np.zeros_like(m); o[s]=convex_hull_image(m[s]); return c.path(o)
TAIL=((469,11),(492,11),(455,24),(494,-10),(506,-14),(505,-10),(512,-10),(519,-6),(502,-19),(512,-19),(516,0)); CROWN=((157,9),(209,6),(270,14)); HEAD=((502,-19),(512,-19),(494,-10),(506,-14),(505,-10),(512,-10),(519,-6))
_all=((23,90),(24,104),(44,86),(48,101),(55,76),(62,68),(67,57),(88,42),(98,48),(90,91),(87,70),(117,62),(220,61),(166,90),(151,65),(182,65),(254,89),(275,67),(191,26),(219,25),(276,22),(287,26),(297,30),(314,32),(340,58),(456,52),(438,36),*CROWN,*TAIL)
_floor=c.over((0,110.2),(600,110.2))   # Under it only the legs of the wheels.
_wide=c.wider(c.at(*_all),6)
AW139=Form(thin=.55,left=-112,W=686,sky=-98,deep=228,high=110,long=532.7,row=65,pane=(20,28),cowl=(14,42),
 body=c.path(_wide&_floor,fill=True),fin=q(*TAIL,fill=True),lead='',fin_lines=[],belly=None,aerials=[],
 lines=[q((23,90),(24,104)),q((24,104)),q((90,91),(87,70),fill=True),q((166,90),(151,65),(182,65),fill=True),q((275,67)),q((191,26)),q((219,25)),q((276,22),(287,26),(297,30),fill=True),q((254,89),(275,67),fill=True),q(*CROWN,fill=True),q((438,36),(455,24),(469,11)),q(*HEAD,fill=True),q((506,-14),(505,-10),(512,-10),fill=True)],
 glass=[q((67,57),(62,68),(55,76),fill=True),q((88,42)),q((87,70)),q((48,101)),q((117,62)),q((151,65)),q((182,65))],windows=[],doors=[],
 parts=[('<tailblade',tail_blade((495,-42),(491,-63),(492,-59),(499,-40),(500,-38),(501,-35)),'#e9ecee'),('<tailblade',tail_blade((539,-33)),'#e9ecee'),('<tailblade',tail_blade((479,-7)),'#e9ecee'),('<tailblade',tail_blade((521,15),(516,13),(517,15),(519,21),(520,23),(521,25)),'#e9ecee'),('<ventral',q((445,68)),'#dfe3e6'),
  ('<mast',q((173,-18),(177,-20),(178,-13),(169,-10),(166,-6),(168,-2),(174,-4),(178,-5),(182,-11),(185,-5),(190,-15),(195,-16),(157,-12),(159,-15),(152,-12),fill=True),'#4a5157'),
  ('sponson',q((195,107),(211,107),(249,104),fill=True,cut=_floor),'#e6e9eb'),('recess',q((297,30)),'#8f989f'),('exhaust',q((287,26)),'#2b3035'),('stab',q((456,52)),'#c3cad0'),
  ('blade',blade((-95.5,9.4),(158,-13.5)),'#565e65'),('blade',blade((192,-15.5),(443,-38.6)),'#565e65'),('cap',q((172,-24),(176,-24)),'#d5dade')])
if __name__=='__main__': print(plane(AW139))
