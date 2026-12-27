"""Lifts every closed part out of a line drawing in types/ (after Julien Scavini, Wikimedia Commons, CC BY-SA 3.0) as native outlines.
The drawing is in inches. To find what a line encloses it is laid on a fine raster, Z to the inch over k; what is found is traced again. Nothing of the raster reaches the picture."""
import hashlib,io,pathlib,re,subprocess
from PIL import Image
import numpy as np, potrace
from scipy import ndimage as N
Z=4; H=pathlib.Path(__file__).resolve().parents[1]; CACHE=H/'.cache'
class Parts:
    def __init__(s,drawing,inch,nose,top):
        """drawing: name in types/. inch: how many inches four steps of the raster are. nose, top: where nose and roof stand, in fours of steps."""
        t=(H/f'types/{drawing}.svg').read_text(); w,h=(round(float(v)/inch*Z) for v in re.search(r'viewBox="([^"]+)"',t)[1].split()[2:])
        i=subprocess.run(['rsvg-convert','-w',str(w),'-h',str(h),'-b','white'],input=t.encode(),capture_output=True,check=True).stdout
        s.ink=np.asarray(Image.open(io.BytesIO(i)).convert('L'))<128; s.k=inch/Z; s.nose,s.top=nose,top; s.lab,_=N.label(~s.ink)
    def at(s,*pts):
        for x,y in pts:   # A part that has run into its surroundings is a mistake, never a picture.
            m=(s.lab==s.lab[int(y*Z),int(x*Z)]).sum(); assert s.lab[int(y*Z),int(x*Z)] and (m<400000 or len(pts)<3),(x,y,int(m))
        return np.isin(s.lab,[s.lab[int(y*Z),int(x*Z)] for x,y in pts])
    def path(s,m,grow=4,fill=False):
        """The outline of a part, kept in .cache, for tracing is slow."""
        f=CACHE/hashlib.sha1(np.packbits(m).tobytes()+repr((m.shape,grow,fill,s.k,s.nose,s.top)).encode()).hexdigest()
        if not f.exists(): CACHE.mkdir(exist_ok=True); q=f.with_suffix(f'.{id(m)}'); q.write_text(s._path(m,grow,fill)); q.rename(f)
        return f.read_text()
    def _path(s,m,grow,fill):
        if grow: m=N.binary_dilation(m,iterations=grow)
        if fill: m=N.binary_fill_holes(m)
        X=lambda p:f'{p.x*s.k-s.nose*Z*s.k:.1f},{p.y*s.k-s.top*Z*s.k:.1f}'; d=''
        for c in potrace.Bitmap(~m).trace(turdsize=12,alphamax=1.0,opttolerance=.4):
            d+='M'+X(c.start_point)
            for q in c.segments: d+=f'L{X(q.c)}L{X(q.end_point)}' if q.is_corner else f'C{X(q.c1)} {X(q.c2)} {X(q.end_point)}'
            d+='z'
        return d
