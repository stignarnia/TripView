"""Lettering of N559AS off the photo of 27 April 2013, in 1400ths of its width: refs/logos/salmon_words.json."""
import json,sys,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N
i=Image.open('next4/as1.jpg').convert('RGB'); s=i.width/1400; a=np.asarray(i).astype(float); a=np.dstack([N.gaussian_filter(a[...,k],1.1) for k in range(3)]); r,b,g=a[...,0],a[...,2],a.mean(2)
def cut(box): x0,y0,x1,y1=box; return slice(int(y0*s),int(y1*s)),slice(int(x0*s),int(x1*s))
def trace(m,box,least):
    q,n=N.label(m,np.ones((3,3))); z=N.sum(m,q,range(n+1)); m=np.isin(q,[j for j in range(1,n+1) if z[j]>least]); m=~m; q,n=N.label(m); z=N.sum(m,q,range(n+1)); m=~np.isin(q,[j for j in range(1,n+1) if z[j]>14])
    big=N.gaussian_filter(N.zoom(m.astype(float),4,order=1),2.2)>.5; d=''; pt=lambda p:'%.2f,%.2f'%(p.x/4/s+box[0],p.y/4/s+box[1])
    for c in potrace.Bitmap(~big).trace(turdsize=120,alphamax=1.0,opttolerance=.6): d+='M'+pt(c.start_point)+''.join('L'+pt(k.c)+' '+pt(k.end_point) if k.is_corner else 'C'+' '.join(map(pt,(k.c1,k.c2,k.end_point))) for k in c.segments)+'z'
    return d
B=(410,428,642,502); c=cut(B); m=(r-b)[c]; red=m>-17
W=(698,426,962,470); c=cut(W); f=g[c]; low=N.gaussian_filter(N.percentile_filter(f[::3,::3],40,size=25),6); low=N.zoom(low,3,order=1)[:f.shape[0],:f.shape[1]]; low=np.pad(low,((0,f.shape[0]-low.shape[0]),(0,f.shape[1]-low.shape[1])),mode='edge'); at=np.linspace(W[0],W[2],f.shape[1]); wild=f>low+np.where(at>893,17,24); wild[int((467-W[1])*s):]=False; edge=np.interp(at,(698,725,745,770,800,850,900,962),(426,426,429,431.5,433.5,436,437.2,436.5)); yy=np.linspace(W[1],W[3],f.shape[0])[:,None]; wild&=yy>edge[None,:]
M=(1063,499,1102,515); c=cut(M); f=g[c]; sign=f<N.gaussian_filter(f,14)-9
out=dict(alaska=trace(red,B,260),wild=trace(wild,W,60),sign=trace(sign,M,14)); json.dump(out,open('refs/logos/salmon_words.json','w')); print({k:len(v) for k,v in out.items()})
