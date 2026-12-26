"""Vueling's dots: finds them on the flattened photo of EC-NUO and fits their grid. Prints numbers for vueling_free.py."""
import sys; import numpy as np; from scipy import ndimage as N; from flat import flatten
from scipy.optimize import least_squares
k=6; M=[l for l in open('refs/photos/EC-NUO/m.txt').read().split('\n') if l.strip()]
def blobs(box,lo,hi,sg=14):
    i,_=flatten('refs/photos/EC-NUO/r.jpg','A320','left',M,box,k); g=np.asarray(i.convert('L')).astype(float); bg=N.percentile_filter(g[::3,::3],85,size=33); bg=np.kron(bg,np.ones((3,3)))[:g.shape[0],:g.shape[1]]; bg=np.pad(bg,((0,g.shape[0]-bg.shape[0]),(0,g.shape[1]-bg.shape[1])),mode='edge')
    m=g<bg*.72; l,n=N.label(m); O=[]
    for j,o in enumerate(N.find_objects(l),1):
        q=l[o]==j; a=q.sum()/k/k; h,w=q.shape
        if not lo<a<hi or q.sum()/(h*w)<.68 or w/h>3 or h/w>1.35: continue
        y,x=np.nonzero(q); O.append((box[0]+(o[1].start+x.mean())/k,box[1]+(o[0].start+y.mean())/k,w/2/k,h/2/k))
    return np.array(O)
if __name__=='__main__':
    F=blobs((1190,-215,1380,6),40,330); print(len(F),'on the fin'); a=np.array([17,13.]);b=np.array([-12.8,16.8]); o=np.array([1341,-136.])
    F=F[abs(F[:,2]-F[:,3])<1.3]
    def ij(p,o,a,b): return np.linalg.solve(np.stack([a,b],1),(p-o).T).T
    for _ in range(6):
        t=ij(F[:,:2],o,a,b); r=np.round(t); ok=abs(t-r).max(1)<.25; A=np.c_[np.ones(ok.sum()),r[ok]]; s=np.linalg.lstsq(A,F[ok,:2],rcond=None)[0]; o,a,b=s
    e=F[ok,:2]-A@s; print('o',o.round(2),'a',a.round(3),'b',b.round(3),'kept',ok.sum(),'of',len(F),'error',np.sqrt((e**2).mean()).round(2))
    R=(F[ok,2]+F[ok,3])/2; X=F[ok,0];Y=F[ok,1]; C=np.c_[np.ones(len(R)),X-1300,Y+100,((X-1300)/100)**2]; c=np.linalg.lstsq(C,R,rcond=None)[0]; print('radius',c.round(4),np.abs(C@c-R).max().round(2)); print(sorted((round(x),round(y),round(r,1)) for x,y,r in zip(X,Y,R))[::6])
    H=blobs((1040,4,1330,140),12,220); print(len(H),'on the hull'); np.save('/tmp/planes/hull.npy',H)
    print([tuple(h.round(1)) for h in H[np.argsort(H[:,0])]])
