"""Lays a level photo onto the drawing's inches. X: pairs (pixel, inch) along the hull; Y: rows of (pixel x, [pixel y of roof, window centre, belly])."""
import numpy as np; from scipy import ndimage as N; from PIL import Image,ImageDraw
def warp(img,X,Y,box,k,inch=(0,57,164)):
    a=np.asarray(img.convert('RGB')).astype(float); x0,y0,x1,y1=box; gx=np.arange(x0,x1,1/k); gy=np.arange(y0,y1,1/k)
    px=np.interp(gx,[i for _,i in X],[p for p,_ in X]); rows=[np.interp(px,[r[0] for r in Y],[r[1][j] for r in Y]) for j in range(3)]
    s=(rows[2]-rows[0])/(inch[2]-inch[0]); out=np.zeros((len(gy),len(gx),3)); PY=np.empty((len(gy),len(gx)))
    for i,y in enumerate(gy): PY[i]=rows[0]+(y-inch[0])*s if y<inch[0] else rows[0]+(rows[1]-rows[0])*(y-inch[0])/(inch[1]-inch[0]) if y<inch[1] else rows[1]+(rows[2]-rows[1])*(y-inch[1])/(inch[2]-inch[1])
    for c in range(3): out[...,c]=N.map_coordinates(a[...,c],[PY,np.broadcast_to(px,PY.shape)],order=1)
    im=Image.fromarray(out.astype('uint8')); d=ImageDraw.Draw(im)
    for v in range(-(-x0//50)*50,x1,50): d.line([((v-x0)*k,0),((v-x0)*k,im.height)],fill=(0,170,0) if v%100 else (230,0,200)); d.text(((v-x0)*k+2,1),str(v),fill=(200,0,0))
    for v in range(-(-y0//50)*50,y1,50): d.line([(0,(v-y0)*k),(im.width,(v-y0)*k)],fill=(0,170,0) if v%100 else (230,0,200)); d.text((1,(v-y0)*k+1),str(v),fill=(200,0,0))
    return im
def sheet(n,S='/tmp/planes/'):
    r=Image.open(S+n+'.png'); W,H=r.size; f=W*.96/1300; return r.transform((2600,int(.44*H/f*2)),Image.AFFINE,(f/2,0,W*.02,0,f/2,H*.22),Image.BICUBIC)   # two pixels to one of the sheet
