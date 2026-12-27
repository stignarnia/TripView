"""Takes the side view out of a maker's own drawing (DXF, or a page of a PDF) into types/<name>.svg: lines only, in inches from the nose (x) and from the roof (y, downwards).
DWG becomes DXF with `dwg2dxf` of LibreDWG. Nothing is redrawn: lines are only cut out, turned level and scaled."""
import math,pathlib,numpy as np
H=pathlib.Path(__file__).resolve().parents[1]
def dxf(f):
    from ezdxf import recover,disassemble,path,readfile
    try: d=readfile(f)
    except Exception: d,_=recover.readfile(f)
    for e in disassemble.recursive_decompose(d.modelspace()):
        if e.dxftype() in ('POINT','TEXT','MTEXT','SOLID','HATCH'): continue
        try: p=path.make_path(e)
        except Exception: continue
        if len(p): yield np.array([(q.x,-q.y) for q in p.flattening(.05)])
def pdf(f,page,skip=()):
    """skip: numbers of what is paint in the drawing, not shape."""
    import pymupdf
    for n,g in enumerate(pymupdf.open(f)[page].get_drawings()):
        if n in skip: continue
        o=[]
        def out():
            if len(o)>1: yield np.array(o)
        for i in g['items']:
            if i[0]=='l': q=[i[1],i[2]]
            elif i[0]=='c': a,b,c,d=i[1:5]; q=[a*(1-t)**3+b*3*t*(1-t)**2+c*3*t*t*(1-t)+d*t**3 for t in np.linspace(0,1,9)]
            elif i[0]=='re': r=i[1]; q=[r.tl,r.tr,r.br,r.bl,r.tl]
            else: r=i[1]; q=[r.ul,r.ur,r.lr,r.ll,r.ul]
            q=[(p.x,p.y) for p in q]
            if o and math.dist(o[-1],q[0])<.01: o+=q[1:]
            else: yield from out(); o=q
        yield from out()
def scan(f,page,box,dark=215,step=8,soft=9):
    """A drawing that is a picture in a PDF: the middle of each of its lines, in its own pixels, found to a fraction of one. box: which piece of the picture. dark: what counts as line. soft: how far the steps of the pixels are smoothed away; ends and junctions stay."""
    import io,pymupdf; from PIL import Image; from scipy import ndimage as N; from skimage.morphology import skeletonize
    d=pymupdf.open(f); im=Image.open(io.BytesIO(d.extract_image(max(d[page].get_images(),key=lambda i:i[2]*i[3])[0])['image'])).convert('L').crop(box)
    a=N.gaussian_filter(np.asarray(im.resize((im.width*step,im.height*step),Image.BICUBIC)).astype(float),2.5); k=skeletonize(a<dark); near=[(-1,0),(0,-1),(0,1),(1,0),(-1,-1),(-1,1),(1,-1),(1,1)]
    S=set(zip(*map(lambda v:v.tolist(),np.nonzero(k)))); next_=lambda q:[(q[0]+y,q[1]+x) for y,x in near if (q[0]+y,q[1]+x) in S]
    node={q for q in S if len(next_(q))!=2}; seen=set()
    def walk(a_,b):
        o=[a_,b]; seen.add((a_,b))
        while b not in node:
            c=[q for q in next_(b) if q!=o[-2] and q not in o[-4:]]
            if not c: break
            b=c[0]; o.append(b)
        seen.add((o[-1],o[-2])); return o
    W=[walk(q,r) for q in node for r in next_(q) if (q,r) not in seen]; used={q for w in W for q in w}
    for q in S-used-node:   # Rings, which have no end.
        if q in used: continue
        w=[q]; used.add(q)
        while (c:=[r for r in next_(w[-1]) if r not in used]): w.append(c[0]); used.add(c[0])
        W.append(w+[q])
    for w in W:
        v=np.array(w,float)[:,::-1]
        if len(v)>4:
            u=2*v[0]-v[::-1],2*v[-1]-v[::-1]; q=np.concatenate([u[0][:-1],v,u[1][1:]]); q=N.gaussian_filter1d(q,min(soft,len(v)/6),axis=0)[len(v)-1:2*len(v)-1]; q[0],q[-1]=v[0],v[-1]; v=q[np.unique(np.r_[0:len(q):3,len(q)-1])]
        yield (v+.5)/step+(box[0],box[1])
def take(lines,name,box,nose,roof,inch,source,turn=0,without=(),flip=False,tall=1):
    """box: x0,y0,x1,y1 in the file, y downwards. nose, roof: where they are in the file; nose None: what lies furthest in front. inch: how much of the file an inch is. tall: what heights are multiplied by, where the maker's figure is squashed. turn: degrees that set it level. without: boxes in inches of what is left out (wheels, cargo doors, dimensions); a line goes if it lies wholly in one."""
    x0,y0,x1,y1=box; lines=list(lines)
    if nose is None: nose=min(v[:,0].min() for v in lines if ((v[:,0]>=x0)&(v[:,0]<=x1)&(v[:,1]>=y0)&(v[:,1]<=y1)).all())
    a=math.radians(turn); c,s=math.cos(a),math.sin(a); d=[]; n=0
    for v in lines:
        if not ((v[:,0]>=x0)&(v[:,0]<=x1)&(v[:,1]>=y0)&(v[:,1]<=y1)).all(): continue
        p=(v-(nose,roof))/inch
        if flip: p=p*(-1,1)
        p=p@np.array([[c,s],[-s,c]])*(1,tall)
        if any(((p[:,0]>=b[0])&(p[:,1]>=b[1])&(p[:,0]<=b[2])&(p[:,1]<=b[3])).all() for b in without): continue
        q=[p[0]]
        for z in p[1:]:
            if np.hypot(*(z-q[-1]))>.02: q.append(z)
        if len(q)>1: d.append('M'+'L'.join('%.2f,%.2f'%tuple(z) for z in q)); n+=1
    W=np.concatenate([np.array([[float(t) for t in z.split(',')] for z in e[1:].split('L')]) for e in d]); lo,hi=W.min(0)-10,W.max(0)+10
    (H/f'types/{name}.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{lo[0]:.0f} {lo[1]:.0f} {hi[0]-lo[0]:.0f} {hi[1]-lo[1]:.0f}">\n<title>{name}</title>\n<desc>Side view, lines only, in inches from the nose (x) and from the roof (y). Taken from: {source}</desc>\n<path fill="none" stroke="#000" stroke-width=".4" d="{"".join(d)}"/>\n</svg>\n')
    print(name,n,'lines',lo.round(),hi.round())
