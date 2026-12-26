"""Lifts every closed part out of a free line drawing (Julien Scavini, Wikimedia Commons, CC BY-SA 3.0) as native outlines."""
from PIL import Image
import numpy as np, potrace
from scipy import ndimage as N
Z=4
class Parts:
    def __init__(s, file, box, inch, nose, top, erase=(), drop=(), lines=()):
        """box: the side view in the file. inch: per pixel. nose, top: pixel of the nose and the roof. erase, drop, lines: in pixels of the box."""
        i=Image.open(file).convert('RGBA'); b=Image.new('RGB',i.size,'white'); b.paste(i,(0,0),i); g=b.convert('L').crop(box)
        s.ink=np.asarray(g.resize((g.width*Z,g.height*Z),Image.LANCZOS))<150; s.k=inch/Z; s.nose,s.top,s.done=nose,top,{}
        for x0,y0,x1,y1 in erase: s.ink[int(y0*Z):int(y1*Z),int(x0*Z):int(x1*Z)]=False
        for x0,y0,x1,y1 in lines: s.ink[int(y0*Z):int(y1*Z),int(x0*Z):int(x1*Z)]=True
        l,n=N.label(s.ink)
        for k,o in enumerate(N.find_objects(l),1):
            if any(o[1].start>=x0*Z and o[1].stop<=x1*Z and o[0].start>=y0*Z and o[0].stop<=y1*Z for x0,y0,x1,y1 in drop): s.ink[l==k]=False
        s.lab,_=N.label(~s.ink)
    def bridge(s,x0,x1,y0,y1):
        """Takes away what crosses a line between two places, and joins the line again."""
        x0,x1,y0,y1=(int(v*Z) for v in (x0,x1,y0,y1)); a,b=(np.flatnonzero(s.ink[y0:y1,x])+y0 for x in (x0,x1)); s.ink[y0:y1,x0+1:x1]=False
        for x in range(x0+1,x1):
            t=(x-x0)/(x1-x0); s.ink[round(a[0]+(b[0]-a[0])*t):round(a[-1]+(b[-1]-a[-1])*t)+1,x]=True
        s.lab,_=N.label(~s.ink)
    def at(s,*pts):
        for x,y in pts:   # A part that has run into its surroundings is a mistake, never a picture.
            m=(s.lab==s.lab[int(y*Z),int(x*Z)]).sum(); assert s.lab[int(y*Z),int(x*Z)] and (m<400000 or len(pts)<3),(x,y,int(m))
        return np.isin(s.lab,[s.lab[int(y*Z),int(x*Z)] for x,y in pts])
    def path(s,m,grow=4,fill=False):
        k=(hash(np.packbits(m).tobytes()),grow,fill)
        if k not in s.done: s.done[k]=s._path(m,grow,fill)
        return s.done[k]
    def _path(s,m,grow,fill):
        if grow: m=N.binary_dilation(m,iterations=grow)
        if fill: m=N.binary_fill_holes(m)
        X=lambda p:f'{p.x*s.k-s.nose*Z*s.k:.1f},{p.y*s.k-s.top*Z*s.k:.1f}'; d=''
        for c in potrace.Bitmap(~m).trace(turdsize=12,alphamax=1.0,opttolerance=.4):
            d+='M'+X(c.start_point)
            for q in c.segments: d+=f'L{X(q.c)}L{X(q.end_point)}' if q.is_corner else f'C{X(q.c1)} {X(q.c2)} {X(q.end_point)}'
            d+='z'
        return d
