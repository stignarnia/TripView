"""Signature and face of N778AS, from its photo of 22 December 2014, laid flat first: refs/logos/alaska_old.json, in inches of the 737-400."""
import json,glob,sys,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N; from skimage.restoration import inpaint_biharmonic as fill; from flat import flatten,MARKS,of_form; from classic import B734; from skimage.draw import polygon
MARKS['b']=of_form(B734); K=6; M=[l for l in open('refs/photos/N778AS/m.txt').read().split('\n') if l.strip()]; P=glob.glob('refs/photos/N778AS/2014-12-22_16289*')[0]; out={}
def path(m,box,turd,opt=.6):
    d=''; pt=lambda p:'%.1f,%.1f'%(p.x/K+box[0],p.y/K+box[1])
    for c in potrace.Bitmap(~m).trace(turdsize=turd,alphamax=.9,opttolerance=opt): d+='M'+pt(c.start_point)+''.join('L'+pt(k.c)+' '+pt(k.end_point) if k.is_corner else 'C'+' '.join(map(pt,(k.c1,k.c2,k.end_point))) for k in c.segments)+'z'
    return d
box=(130,14,560,140); i,_=flatten(P,'b','left',M,box,K); a=np.asarray(i).astype(float); g=a@[.5,.4,.1]
w=np.zeros(g.shape,bool)
for x in B734.windows:
    if box[0]<x<box[2]: w[int((55.5-box[1]-9.5)*K):int((55.5-box[1]+9.5)*K),int((x-box[0]-7.5)*K):int((x-box[0]+7.5)*K)]=True
s=3; g3=g[::s,::s]/255; f=fill(g3,w[::s,::s]); f=np.asarray(Image.fromarray((np.clip(f,0,1)*255).astype('uint8')).resize((g.shape[1],g.shape[0]),3)).astype(float); g=np.where(w,f,g); g=N.gaussian_filter(g,2)
lit=N.maximum_filter(N.gaussian_filter(g,6),size=90); lit=N.gaussian_filter(lit,20); m=g<lit*.66
def region(p,box): r_=np.zeros(m_shape,bool); r,c=polygon([(y-box[1])*K for _,y in p],[(x-box[0])*K for x,_ in p],m_shape); r_[r,c]=True; return r_
m_shape=m.shape; KEEP=region([(136,104),(138,92),(170,76),(230,68),(300,22),(362,22),(362,60),(385,60),(405,22),(452,22),(452,60),(500,62),(489,96),(486,109),(470,109),(466,126),(354,127),(338,133.500),(334,133.500),(331,127),(160,129),(140,134)],box)
q=lambda *p:[(130+x/3.0233,14+y/3.0233) for x,y in p]
KEEP&=~region(q((0,264),(154,264),(92,330),(0,330)),box)   # The stripes that end at the first letter.
door=np.zeros(m_shape,bool); door[:,int((163-130)*K):int((206-130)*K)]=True; c=N.binary_closing(m,structure=np.ones((3,27)),iterations=1); m|=c&door&KEEP
for b in (q((446,84),(343,163),(392,164),(482,106)),q((519,98),(478,150),(509,162),(553,104)),q((590,100),(551,124),(590,142),(615,108)),q((893,88),(872,118),(884,160),(905,126)),q((998,268),(1024,250),(1052,256),(1072,276),(1040,290))): m|=region(b,box)   # Across the windows, and the last foot, which the engine hides here.
m&=KEEP; l,n=N.label(m); z=N.sum(m,l,range(n+1)); m=np.isin(l,[j for j in range(1,n+1) if z[j]>K*K*25]); out['word']=path(m,box,200)
box=(1230,-225,1375,5); i2,_=flatten(P,'b','left',M,box,K); a=np.asarray(i2).astype(float); g=N.gaussian_filter(a.mean(2),2.2); m=g>150; m_shape=m.shape
face=m&region([(1268,-187),(1278,-187),(1285,-160),(1350,-160),(1362,-148),(1352,-100),(1345,-30),(1290,-15),(1268,-40)],box); l,n=N.label(face); z=N.sum(face,l,range(n+1)); face=np.isin(l,[j for j in range(1,n+1) if z[j]>70]); out['face']=path(face,box,40)
json.dump(out,open('refs/logos/alaska_old.json','w')); print({k:len(v) for k,v in out.items()})
open('/tmp/planes/w.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="130 14 430 126"><rect x="0" y="0" width="900" height="300" fill="#eee"/><path d="{out["word"]}" fill="#1d3350" fill-rule="evenodd"/></svg>'); open('/tmp/planes/w2.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="1230 -225 145 230"><rect x="1230" y="-225" width="900" height="300" fill="#1d3350"/><path d="{out["face"]}" fill="#eee" fill-rule="evenodd"/></svg>')
i.save('/tmp/planes/w0.png'); i2.save('/tmp/planes/w20.png')
