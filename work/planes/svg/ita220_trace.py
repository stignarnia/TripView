"""The pattern on the tail of ITA's A220, from the photo of EI-HLE of 24 October 2024: refs/logos/ita220.json, in inches of the A220-100."""
import json,glob,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N; from a220 import at; from skimage.draw import polygon
K=6; x0,y0,x1,y1=700,120,990,385; i=Image.open(glob.glob('refs/photos/EI-HLE/2024-10-24*')[0]).convert('RGB').crop((x0,y0,x1,y1)).resize(((x1-x0)*K,(y1-y0)*K),3); a=np.asarray(i).astype(float); g=a@[.35,.6,.05]
d=N.gaussian_filter(g,3)-N.gaussian_filter(g,26)
def region(p): m=np.zeros(g.shape,bool); r,c=polygon([(v-y0)*K for _,v in p],[(u-x0)*K for u,_ in p],g.shape); m[r,c]=True; return m
fin=region([(752,287),(783,281),(806,270),(824,252),(860,214),(900,168),(930,135),(944,133),(938,150),(915,215),(893,290),(850,290)]); hull=region([(705,350),(708,300),(712,290),(846,295),(846,308),(840,335),(862,342),(870,346),(866,352),(800,366),(720,372),(700,370)])&~region([(744,293),(778,293),(780,358),(742,358)])&~region([(706,306),(738,306),(738,326),(706,326)])&~region([(832,328),(852,328),(852,357),(822,362),(822,352)])
o={}
for n,R in (('fin',fin),('hull',hull)):
    s=N.sqrt(N.gaussian_filter(d*d*R,40)/np.maximum(N.gaussian_filter(R.astype(float),40),.05)) if hasattr(N,'sqrt') else np.sqrt(N.gaussian_filter(d*d*R,40)/np.maximum(N.gaussian_filter(R.astype(float),40),.05))
    m=(d>np.maximum(1.2,.75*s))&R; m=N.binary_opening(m,iterations=2); l,q=N.label(m); z=N.sum(m,l,range(q+1)); m=np.isin(l,[j for j in range(1,q+1) if z[j]>70]); t=''; f=lambda p:'%.1f,%.1f'%at(p.x/K+x0,p.y/K+y0)
    for c in potrace.Bitmap(~m).trace(turdsize=60,alphamax=1.1,opttolerance=1.0): t+='M'+f(c.start_point)+''.join(f'L{f(k.c)}L{f(k.end_point)}' if k.is_corner else f'C{f(k.c1)} {f(k.c2)} {f(k.end_point)}' for k in c.segments)+'z'
    o[n]=t
json.dump(o,open('refs/logos/ita220.json','w')); print({k:len(v) for k,v in o.items()})
