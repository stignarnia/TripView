"""map.py <drawing> x0 y0 x1 y1 <out>: numbers every closed part of a drawing, in the coordinates the programs use (twice the pixel)."""
import sys; from PIL import Image,ImageDraw; import numpy as np; from scipy import ndimage as N
f,*b,out=sys.argv[1:]; b=tuple(map(int,b)); i=Image.open(f).convert('RGBA'); w=Image.new('RGB',i.size,'white'); w.paste(i,(0,0),i); print(i.size); g=w.convert('L').crop(b); g=g.resize((g.width*4,g.height*4),1); a=np.asarray(g)<150
l,n=N.label(~a); s=N.sum(~a,l,range(1,n+1)); p=np.random.default_rng(3).integers(110,240,(n+1,3)); p[0]=0; im=Image.fromarray(p[l].astype('uint8')); im=im.resize((im.width//2,im.height//2),1); d=ImageDraw.Draw(im); X=[]
for k,o in enumerate(N.find_objects(l),1):
    if s[k-1]>500:
        c=N.distance_transform_edt(np.pad(l[o]==k,1))[1:-1,1:-1]; y,x=np.unravel_index(c.argmax(),c.shape); q=((o[1].start+x)//2,(o[0].start+y)//2); X.append((q,int(s[k-1]),[v//2 for v in (o[1].start,o[0].start,o[1].stop,o[0].stop)])); d.text((q[0]-3,q[1]-6),str(len(X)-1),fill='black',font_size=15)
for j,e in enumerate(X): print(j,*e)
im.save(out)
