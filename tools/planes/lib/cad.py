"""Shapes out of the makers' own side views in types/*.svg. A type names the closed parts of its drawing, by a point inside each; their outlines come from the drawing, and nothing is set by eye.
`plane.py parts <type>` shows every closed part with its number and a point in it."""
import hashlib,json,os,pathlib,re,numpy as np
from PIL import Image,ImageDraw
from scipy import ndimage as N
import parts as _p
Z=6   # Steps to the inch.
class Cad(_p.Parts):
    def __init__(s,name,joins=(),near=2):
        """Lines that end less than near inches before another are led on to it. joins: ((x,y),(x,y)) for the few that end further off: from one end to the other."""
        t=(_p.H/f'types/{name}.svg').read_text(); s.L=[np.array([[float(v) for v in q.split(',')] for q in e.split('L')]) for e in re.search(r' d="M([^"]+)"',t)[1].split('M')]
        joins=[*joins,*s._near(t,near)]; x,y,w,h=map(float,re.search(r'viewBox="([^"]+)"',t)[1].split()); s.x0,s.y0=x,y; im=Image.new('1',(int(w*Z),int(h*Z))); d=ImageDraw.Draw(im); s.size=im.size
        for v in s.L+[np.array(j,float) for j in joins]: d.line([((a-x)*Z,(b-y)*Z) for a,b in v],fill=1,width=2)
        for v in s.L:   # A dot on every end, for cracks of less than half an inch.
            for a,b in (v[0],v[-1]): a,b=(a-x)*Z,(b-y)*Z; d.ellipse((a-1.6,b-1.6,a+1.6,b+1.6),fill=1)
        s.ink=np.asarray(im).copy(); s.lab,s.n=N.label(~s.ink); s.k=1/Z; s.nose,s.top=-x/4*Z,-y/4*Z   # What path() of Parts counts with.
        s.nose,s.top=-x*Z/_p.Z,-y*Z/_p.Z; s.out=s.lab[1,1]
    def _near(s,t,near):
        """The joins of a drawing, kept in out/, for they take long."""
        f=_p.H/'out'/f'joins-{hashlib.sha256((t+str(near)+pathlib.Path(__file__).read_text()).encode()).hexdigest()[:20]}.json'
        if not f.exists():
            f.parent.mkdir(exist_ok=True); g=f.with_suffix(f'.{os.getpid()}'); g.write_text(json.dumps([[list(map(float,e)),list(map(float,q))] for e,q,_ in s.ends(near)])); g.replace(f)
        return json.loads(f.read_text())
    def px(s,x,y): return int((y-s.y0)*Z),int((x-s.x0)*Z)
    def at(s,*P):
        k=[]
        for q in P:
            i,(y,x)=0,s.px(*q)
            for r in range(8):   # On a line: the part right beside it.
                w=s.lab[y-r:y+r+1,x-r:x+r+1]; w=w[w>0]
                if len(w): i=np.bincount(w).argmax(); break
            if i in (0,s.out): raise ValueError(f'{q} is on a line' if i==0 else f'{q} is outside: a line is open')
            k.append(i)
        return np.isin(s.lab,k,kind='table')
    def part(s,*P,fill=False,cut=None):
        """The outline of these parts as one. The lines between them are filled."""
        m=s.wider(s.at(*P),3 if len(P)>1 else 0)
        return s.path(m if cut is None else m&cut,fill=fill)
    def wider(s,m,close=0):
        """One step wider, over the line around it; first closed over the lines inside. Only where there is something, for the sheet is large."""
        q=N.find_objects(m.astype(np.uint8))[0]; q=tuple(slice(max(0,v.start-9),v.stop+9) for v in q); c=m[q]
        if close: c=N.binary_closing(c,np.ones((3,3)),iterations=close)
        o=np.zeros_like(m); o[q]=N.binary_dilation(c); return o
    def over(s,a,b):
        """What lies above the line from a to b, to part a shape in two where the paint or the material changes."""
        h,w=s.lab.shape; X=np.arange(w)/Z+s.x0; Y=np.arange(h)[:,None]/Z+s.y0; return Y<a[1]+(X-a[0])*(b[1]-a[1])/(b[0]-a[0])
    def behind(s,x): return np.broadcast_to(np.arange(s.lab.shape[1])/Z+s.x0>x,s.lab.shape)
    def rim(s,*P,wide):
        """The front edge of a part, that wide: the metal ring of an engine."""
        m=s.wider(s.at(*P)); k=int(wide*Z); b=np.zeros_like(m); b[:,k:]=m[:,:-k]; m&=~b; l,_=N.label(m); return s.path(l==1+N.sum(m,l,range(1,l.max()+1)).argmax())
    def path(s,m,grow=1,fill=False): return super().path(m,grow,fill)
    def hull(s,seeds,roof=(),belly=(),cut=None):
        """The hull without what stands before it. roof, belly: spans (x0,x1) where wing, engine or tail hide its edge: there it runs on from one side to the other."""
        m=s.wider(s.at(*seeds)); c=m.any(0); X=np.arange(m.shape[1]); t=m.argmax(0).astype(float); b=(m.shape[0]-1-m[::-1].argmax(0)).astype(float); a,z=X[c][0],X[c][-1]
        for e,S in ((t,roof),(b,belly)):
            g=c.copy()
            for u,v in S: g[int((u-s.x0)*Z):int((v-s.x0)*Z)]=False
            e[:]=np.interp(X,X[g],e[g])
        Y=np.arange(m.shape[0])[:,None]; m=(Y>=t)&(Y<=b)&(X>=a)&(X<=z); return s.path(m if cut is None else m&cut)
    def line(s,p,q):
        """The stretch from p to q of the line of the drawing that passes both, such as the front edge of a fin."""
        v=min(s.L,key=lambda v:_d(np.array(p,float),v)[0]+_d(np.array(q,float),v)[0]); i,j=(int(np.hypot(*(v-np.array(z)).T).argmin()) for z in (p,q)); v=v[min(i,j):max(i,j)+1]; return 'M'+'L'.join('%.1f,%.1f'%tuple(z) for z in v)
    def middles(s,y0,y1,x0=0,x1=9e9,small=30,large=260):
        """The windows: middle, width and height of every small part whose middle lies between these heights."""
        o=[]
        for i,q in enumerate(N.find_objects(s.lab),1):
            if q is None: continue
            (a,b),(c,d)=((q[0].start/Z+s.y0,q[0].stop/Z+s.y0),(q[1].start/Z+s.x0,q[1].stop/Z+s.x0))
            if y0<(a+b)/2<y1 and x0<(c+d)/2<x1 and small<(b-a)*(d-c)<large: o.append((round((c+d)/2,1),round((a+b)/2,1),round(d-c,1),round(b-a,1)))
        return sorted(o)
    def side(s,y,*P):
        """Where a part begins and ends at a height."""
        r=np.flatnonzero(s.at(*P)[int((y-s.y0)*Z)]); return round(r[0]/Z+s.x0,1),round(r[-1]/Z+s.x0,1)
    def box(s,x,y):
        q=N.find_objects((s.at((x,y))).astype(int))[0]; return tuple(round(v,1) for v in (q[1].start/Z+s.x0,q[0].start/Z+s.y0,q[1].stop/Z+s.x0,q[0].stop/Z+s.y0))
    def ends(s,far=6):
        """Ends of lines that touch no other: where the drawing is open. Each with the nearest place on another line."""
        a=np.concatenate([v[:-1] for v in s.L]); u=np.concatenate([v[1:]-v[:-1] for v in s.L]); own=np.concatenate([[i]*(len(v)-1) for i,v in enumerate(s.L)]); q=np.maximum((u*u).sum(1),1e-9); o=[]
        for i,v in enumerate(s.L):
            if np.hypot(*(v[0]-v[-1]))<.5: continue
            for e in (v[0],v[-1]):
                z=a+u*np.clip(((e-a)*u).sum(1)/q,0,1)[:,None]; r=np.hypot(*(z-e).T); r[own==i]=9e9; k=r.argmin()
                if .1<r[k]<far: o.append((tuple(e.tolist()),tuple(z[k].round(2).tolist()),round(float(r[k]),2)))
        return o
def _d(p,w):
    a,b=w[:-1],w[1:]; u=b-a; t=np.clip(((p-a)*u).sum(1)/np.maximum((u*u).sum(1),1e-9),0,1); q=a+u*t[:,None]; r=np.hypot(*(q-p).T); i=r.argmin(); return r[i],q[i]
def show(name,out,joins=(),box=None):
    """Every closed part in a colour of its own, with a point in it."""
    s=Cad(name,joins); g=np.random.default_rng(3); C=g.integers(120,255,(s.n+1,3)).astype(np.uint8); C[0]=0; C[s.out]=255; im=Image.fromarray(C[s.lab]); x0,y0,x1,y1=box or (s.x0,s.y0,s.x0+s.size[0]/Z,s.y0+s.size[1]/Z)
    im=im.crop([int(v) for v in ((x0-s.x0)*Z,(y0-s.y0)*Z,(x1-s.x0)*Z,(y1-s.y0)*Z)]); f=1900/im.width; im=im.resize((1900,int(im.height*f)),Image.BOX); d=ImageDraw.Draw(im); T=[]
    for i,q in enumerate(N.find_objects(s.lab),1):
        if i==s.out: continue
        m=s.lab[q]==i
        if m.sum()<40: continue
        e=N.distance_transform_edt(np.pad(m,1))[1:-1,1:-1]; a,b=np.unravel_index(e.argmax(),e.shape); y,x=(a+q[0].start)/Z+s.y0,(b+q[1].start)/Z+s.x0
        if x0<x<x1 and y0<y<y1: d.text(((x-x0)*Z*f-14,(y-y0)*Z*f-7),f'{x:.0f},{y:.0f}',fill=(0,0,0),font_size=13); T.append((round(x,1),round(y,1),int(m.sum()/Z/Z)))
    im.save(out); return s,T
