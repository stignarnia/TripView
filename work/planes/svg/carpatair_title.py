"""The title of Carpatair out of the Hannover photo, straightened by its own stems and base line, into inches: refs/logos/carpatair_title.txt"""
import numpy as np; from PIL import Image; from skimage import measure; from scipy import ndimage as N
a=np.asarray(Image.open('next4/fullH.jpg').convert('RGB').crop((3560,1290,4520,1620))).astype(float)
g=N.gaussian_filter(np.clip((a[...,1]-a[...,0]-10)/160,0,1),.8); l,n=N.label(g>.5); keep=[i for i in range(1,n+1) if (l==i).sum()>250]; g=np.where(N.binary_dilation(np.isin(l,keep),iterations=3),g,0)
import potrace
# The lean at which the stems stand upright: there the columns are fullest and emptiest.
yy,xx=np.nonzero(g>.5); bb=190+.043*(xx-216)
def full(k): h=np.histogram(xx+k*(yy-bb),bins=np.arange(-50,1050,2))[0].astype(float); return np.abs(np.diff(h)**2).sum()
LEAN=max(np.arange(.2,.8,.005),key=full); print('lean',LEAN)
Z=6; big=N.zoom(g,Z,order=3)>.5; P=[]
def at(p): x,y=p.x/Z,p.y/Z; b=190+.043*(x-216); return x+LEAN*(y-b),y-b
for c in potrace.Bitmap(~big).trace(turdsize=200,alphamax=1.0,opttolerance=.6):
    P.append([('M',[at(c.start_point)])]+[('L',[at(k.c),at(k.end_point)]) if k.is_corner else ('C',[at(k.c1),at(k.c2),at(k.end_point)]) for k in c.segments])
A=[p for c in P for _,k in c for p in k]; x0,x1,top=min(a[0] for a in A),max(a[0] for a in A),min(a[1] for a in A); kx=(468-241)/(x1-x0); ky=(43.3-15.2)/-top
out=''.join(''.join(o+' '.join('%.2f,%.2f'%(241+(x-x0)*kx,43.3+y*ky) for x,y in k) for o,k in c)+'z' for c in P)
open('refs/logos/carpatair_title.txt','w').write(out); print(len(P),len(out))
