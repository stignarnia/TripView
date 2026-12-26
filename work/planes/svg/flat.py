"""Lays a photo flat into the inches of the drawing, by landmarks both have, so that a livery can be read off in inches.
flat.py <photo> <kind> <left|right> <x0,y0,x1,y1 in inches> [step] [out] < landmarks: lines "name x y" in pixels of the photo. With right, the photo is mirrored first, and x is still that of the photo as it is.
MARKS has the places of the landmarks for each kind. A line "@x,y px py" gives a place of its own."""
import sys,re; import numpy as np; from PIL import Image,ImageDraw; from scipy.interpolate import RBFInterpolator as R
A320={'nose':(0,109),'d1tl':(176,26),'d1tr':(217,26),'d1bl':(176,93),'d1br':(217,93),'e1tl':(551.6,42.3),'e1tr':(575,42.3),'e1bl':(551.6,80),'e1br':(575,80),'e2tl':(583.5,42.3),'e2tr':(607,42.3),'e2bl':(583.5,80),'e2br':(607,80),'d4tl':(1144.5,26),'d4tr':(1181.5,26),'d4bl':(1144.5,94.4),'d4br':(1181.5,94.4),'conet':(1478,22),'coneb':(1478,43),'finlt':(1368.8,-229.2),'fintt':(1446.7,-233),'fintf':(1385,7.8),'finl':(1206.5,-39.6)}
MARKS={'A320':A320}
def flatten(photo,kind,side,marks,box,k=4,smooth=.5):
    i=Image.open(photo).convert('RGB'); P=[];Q=[]
    T=(0,0,1,0)
    for l in marks:
        if l[0]=='=': T=tuple(map(float,l[1:].split())); continue   # "= x0 y0 scale down": what follows is read off an enlarged part.
        n,x,y=l.split()[:3]; x,y=T[0]+float(x)*T[2],T[1]+(float(y)-T[3])*T[2]; P.append((x,y)); Q.append(tuple(map(float,n[1:].split(','))) if n[0]=='@' else MARKS[kind][n])
    f=R(np.array(Q)/100,np.array(P),smoothing=smooth*1e-3,kernel='thin_plate_spline'); x0,y0,x1,y1=box; w,h=int((x1-x0)*k),int((y1-y0)*k)
    gx,gy=np.meshgrid(np.linspace(x0,x1,max(2,w//24)),np.linspace(y0,y1,max(2,h//24))); g=f(np.c_[gx.ravel(),gy.ravel()]/100).reshape(gx.shape+(2,))
    from scipy.ndimage import zoom,map_coordinates as M; m=[np.asarray(Image.fromarray(g[...,j].astype('f4')).resize((w,h),1)) for j in(0,1)]
    # Resizing samples the middles of cells: worked out anew, exactly.
    X=np.linspace(x0,x1,w); Y=np.linspace(y0,y1,h); from scipy.interpolate import RegularGridInterpolator as G; YY,XX=np.meshgrid(Y,X,indexing='ij'); m=[G((gy[:,0],gx[0]),g[...,j])((YY,XX)) for j in(0,1)]
    a=np.asarray(i).astype(float); o=np.stack([M(a[...,c],[m[1],m[0]],order=1,cval=0) for c in range(3)],-1); r=f(np.array(Q)/100)-np.array(P)
    return Image.fromarray(o.astype('uint8')),{l.split()[0]:tuple(round(float(v),1) for v in e) for l,e in zip([l for l in marks if l[0]!='='],r)}
def grid(i,box,k,st):
    d=ImageDraw.Draw(i); x0,y0,x1,y1=box
    for x in range(int(np.ceil(x0/st))*st,int(x1)+1,st):
        m=x%(5*st)==0; d.line([((x-x0)*k,0),((x-x0)*k,i.height)],fill=(255,0,0) if m else (0,190,70)); m and d.text(((x-x0)*k+2,1),str(x),fill=(255,0,0),font_size=17)
    for y in range(int(np.ceil(y0/st))*st,int(y1)+1,st):
        m=y%(5*st)==0; d.line([(0,(y-y0)*k),(i.width,(y-y0)*k)],fill=(255,0,0) if m else (0,190,70)); m and d.text((2,(y-y0)*k+1),str(y),fill=(255,0,0),font_size=17)
    return i
if __name__=='__main__':
    ph,kind,side,b,*r=sys.argv[1:]; st=int(r[0]) if r else 10; out=r[1] if len(r)>1 else '/tmp/planes/g.png'; box=tuple(map(float,b.split(','))); k=min(1400/(box[2]-box[0]),8)
    i,e=flatten(ph,kind,side,[l for l in sys.stdin.read().split('\n') if l.strip()],box,k); (grid(i,box,k,st) if st else i).save(out); print({n:v for n,v in e.items() if max(map(abs,v))>1.5},i.size)
