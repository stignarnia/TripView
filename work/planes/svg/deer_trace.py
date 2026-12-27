"""The marsh deer on the tail of CC-DIR, traced in a few flat tones from its photo of 1 July 2025, laid flat first: refs/logos/deer.json, in inches of the A320."""
import json,glob,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N; from scipy.cluster.vq import kmeans2; from skimage.draw import polygon; from skimage.color import rgb2lab,lab2rgb
from flat import flatten
K=5; BOX=(1165,-225,1435,130); M=[l for l in open('refs/photos/CC-DIR/m.txt').read().split('\n') if l.strip()]
i,_=flatten(glob.glob('refs/photos/CC-DIR/2025*.jpg')[0],'A320','left',M,BOX,K); a=np.asarray(i).astype(float)/255
def region(p): m=np.zeros(a.shape[:2],bool); r,c=polygon([(v-BOX[1])*K for _,v in p],[(u-BOX[0])*K for u,_ in p],m.shape); m[r,c]=True; return m
OUT=region([(1262,-92),(1284,-114),(1287,-133),(1298,-146),(1307,-143),(1313,-112),(1334,-83),(1360,-88),(1372,-108),(1382,-124),(1384,-160),(1392,-160),(1398,-140),(1401,-170),(1388,-212),(1395,-212),(1412,-180),(1412,-150),(1402,-122),(1385,-100),(1412,-98),(1409,-72),(1392,-53),(1370,-48),(1360,-15),(1345,20),(1344,22),(1320,29),(1296,33),(1262,40),(1261,68),(1285,76),(1317,79),(1296,87),(1240,99),(1181,113),(1186,96),(1189,70),(1184,45),(1178,26),(1215,18),(1250,18),(1270,8),(1300,-20),(1306,-52),(1285,-55),(1270,-72)])
L=rgb2lab(np.stack([N.gaussian_filter(a[...,c],1.6) for c in range(3)],-1)); sat=np.hypot(L[...,1],L[...,2]); warm=(L[...,2]>9)&(L[...,1]>-3)
deer=OUT&((warm&(sat>10))|(L[...,0]<62)); deer=N.binary_closing(deer,iterations=9)&OUT; deer=N.binary_fill_holes(deer); l,n=N.label(deer); z=N.sum(deer,l,range(n+1)); deer=np.isin(l,[j for j in range(1,n+1) if z[j]>900]); deer=N.binary_opening(deer,iterations=2)
# Rim: the colour of the edge comes from further in. Belly: the shadow of the hull is taken out, for the drawing has one of its own.
inner=N.binary_erosion(deer,iterations=4); full=deer|region([(1262,40),(1345,22),(1349,30),(1330,70),(1317,79),(1285,76),(1261,68)]); full=N.binary_closing(full,iterations=4); j=N.distance_transform_edt(~inner,return_distances=False,return_indices=True); L=L[j[0],j[1]]; deer=full; yy=np.arange(L.shape[0])/K+BOX[1]; L[...,0]+=np.interp(yy,[62,75,100,115],[0,14,30,34])[:,None]*(L[...,0]<60); L[...,1:]*=np.interp(yy,[62,80,115],[1,1.3,1.7])[:,None,None]
X=L[deer]; rng=np.random.default_rng(1); C,_=kmeans2(X[rng.choice(len(X),20000)],8,seed=3,minit='++'); lab=np.zeros(deer.shape,int)-1; lab[deer]=((X[:,None]-C[None])**2).sum(-1).argmin(1)
def path(m,turd):
    d=''; pt=lambda p:'%.1f,%.1f'%(p.x/K+BOX[0],p.y/K+BOX[1])
    for c in potrace.Bitmap(~m).trace(turdsize=turd,alphamax=1.2,opttolerance=2.5): d+='M'+pt(c.start_point)+''.join('L'+pt(k.c)+' '+pt(k.end_point) if k.is_corner else 'C'+' '.join(map(pt,(k.c1,k.c2,k.end_point))) for k in c.segments)+'z'
    return d
hx=lambda c:'#%02x%02x%02x'%tuple(int(v*255+.5) for v in np.clip(lab2rgb(c[None,None])[0,0],0,1)); order=np.argsort([-(lab==k).sum() for k in range(len(C))]); out=[[hx(C[order[0]]),path(deer,60)]]
for k in order[1:]:
    m=N.gaussian_filter((lab==k).astype(float),4.4)>.42; m=N.binary_dilation(m)&deer; out.append([hx(C[k]),path(m,420)])
out=[[c if c!=hx(min((c for c in C if c[0]>70),key=lambda c:np.hypot(c[1],c[2]))) else '#dfdcd7',d] for c,d in out]
json.dump(out,open('refs/logos/deer.json','w')); print([(c,len(d)) for c,d in out],sum(len(d) for _,d in out))
