"""Crane and word of Lufthansa, from logos/LH.png of the app: refs/logos/lufthansa.json."""
import json,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N
i=Image.open('../../logos/LH.png').convert('RGBA'); b=Image.new('RGBA',i.size,'white'); b.alpha_composite(i); K=8; b=b.convert('L').resize((i.width*K,i.height*K),3); m=N.gaussian_filter(np.asarray(b).astype(float),3)<128; r=np.flatnonzero(m.any(0)); w=m.shape[1]
gaps=[(r[k],r[k+1]) for k in np.flatnonzero(np.diff(r)>1)]; cut=max(gaps,key=lambda g:g[1]-g[0]); o={}
for n,a,z in (('sign',0,cut[1]-2),('word',cut[1]-2,w)):
    q=np.zeros_like(m); q[:,a:z]=m[:,a:z]; f=lambda p:f'{p.x/K:.2f},{p.y/K:.2f}'; o[n]=[]
    for c in potrace.Bitmap(~q).trace(turdsize=30,alphamax=1.0,opttolerance=.4): o[n].append('M'+f(c.start_point)+''.join(f'L{f(k.c)}L{f(k.end_point)}' if k.is_corner else f'C{f(k.c1)} {f(k.c2)} {f(k.end_point)}' for k in c.segments)+'z')
json.dump(o,open('refs/logos/lufthansa.json','w')); print(i.size,{k:len(v) for k,v in o.items()})
