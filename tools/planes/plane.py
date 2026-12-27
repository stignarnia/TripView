"""Everything needed to draw a plane. README.md says how to work.

plane.py types                          the types there are, and where their shapes come from
plane.py photos <tail number>           fetches dated, free photos of it from Wikimedia Commons into photos/
plane.py level <photo> <type> <nose> <tail> <window> <window>
                                        sets a photo level, in inches of the drawing, with a grid. Each place is x,y in
                                        pixels: tip of the nose, end of the tail cone, middle of a window in front and at the back
plane.py draw <livery> <tail number>    draws it into out/, while working on a livery
plane.py compare <picture> <photo.level.png> [x0,y0,x1,y1]
                                        the drawing, the photo, and both on top of each other
plane.py finish <tail number> <day> <livery> <airline> <type> --painted "…" [--from day] [--until day] [--notes "…"]
                                        checks it, puts it into planes/ with its sources, and writes the index
plane.py check [picture …]              draws again what is in planes/ and says what differs
plane.py redraw <picture …>             the same, and puts it into planes/: after a correction"""
import argparse,concurrent.futures as F,importlib,io,json,os,pathlib,re,subprocess,sys,time,urllib.error,urllib.parse,urllib.request
os.environ.setdefault('OMP_NUM_THREADS','1'); os.environ.setdefault('OPENBLAS_NUM_THREADS','1')
H=pathlib.Path(__file__).resolve().parent; REPO=H.parents[1]; PLANES=REPO/'planes'; OUT=H/'out'; PHOTOS=H/'photos'
sys.path[:0]=[str(H/d) for d in ('lib','types','liveries')]; sys.dont_write_bytecode=True
LIST=H/'planes.json'
listed=lambda:json.loads(LIST.read_text()); types=lambda:json.loads((H/'types.json').read_text())

# ---- drawing
def nameless(m,reg):
    """For the oldest liveries, which know no plain: the same without tail number, names and signs."""
    old={k:getattr(m,k) for k in ('NAMES','SKYTEAM') if hasattr(m,k)}
    for k,v in old.items(): setattr(m,k,type(v)())
    try: s=m.draw(reg)
    finally:
        for k,v in old.items(): setattr(m,k,v)
    s=re.sub(r'<clipPath id="k\d"><path d="[^"]*"/></clipPath><g[^>]*><g clip-path="url\(#k\d\)"[^>]*>(?:<path [^>]*/>)*</g></g>','',s)
    s=re.sub(r'<clipPath id="[tu]"><path d="[^"]*"/></clipPath><path [^>]*/>','',s); assert 'id="tail"' not in s; return s
def drawn(e):
    m=importlib.import_module(e['livery']); reg=e['args'][0] if e['args'] else None; known=getattr(m,'PLANES',None)
    if e.get('call','draw')=='draw' and isinstance(known,dict) and reg not in known: raise SystemExit(f'{reg} is not in PLANES of liveries/{e["livery"]}.py: add what differs on it (type, name, …), as for {", ".join(map(str,known))}')
    return nameless(m,*e['args']) if e.get('nameless') else getattr(m,e.get('call','draw'))(*e['args'],**e.get('options',{}))
def described(s,name,about):
    """Name, source and licence, inside the picture."""
    d=f'{name}. {about["sources"][0]}. This picture is under {about["licence"]}.'.replace('&','&amp;').replace('<','&lt;'); i=s.index('<defs>'); return s[:i]+f'<desc>{d}</desc>'+s[i:]
def faults(s):
    import xml.dom.minidom as x
    w=[f'has {t}' for t in ('<image','<filter','<text','<foreignObject','data:') if t in s]
    try: x.parseString(s)
    except Exception as e: w.append(f'not valid: {e}')
    if len(s)>600_000: w.append(f'too large: {len(s)}')
    if re.search(r'\bnan\b|\binf\b',s): w.append('has a number that is none')
    return w
def png(svg,width,ground='white'):
    from PIL import Image
    r=subprocess.run(['rsvg-convert','--unlimited','-w',str(round(width)),'-b',ground],input=svg.encode(),capture_output=True,check=True); return Image.open(io.BytesIO(r.stdout)).convert('RGB')
def differs(a,b):
    """The share of pixels, in thousandths, that are clearly not the same, and where. Hairlines may move by a fraction of a pixel."""
    import numpy as np; from scipy import ndimage as N
    p,q=(np.asarray(png(s,1600,'#a9c8e6')).astype(int) for s in (a,b))
    if p.shape!=q.shape: return 1000,'another size'
    m=abs(p-q).max(2)>40; m=N.binary_opening(m,np.ones((2,2))); n=m.sum(); l,_=N.label(N.binary_dilation(m,iterations=8))
    return round(1000*n/m.size,3),[(o[1].start,o[0].start,o[1].stop,o[0].stop) for o in N.find_objects(l)][:6]
def one(name):
    try:
        e=listed()[name]; s=drawn(e); f=PLANES/f'{name}.svg'; about=json.loads((PLANES/f'about/{name}.json').read_text()); s=described(s,name,about)
        OUT.mkdir(exist_ok=True); (OUT/f'{name}.svg').write_text(s); return name,faults(s),*differs(f.read_text(),s)
    except Exception as x: return name,[f'{type(x).__name__}: {x}'],1000,''
def check(names,jobs):
    """Draws them again into out/. Those that differ by more than half a thousandth are named."""
    bad=[]; t=time.time()
    with F.ProcessPoolExecutor(min(jobs,len(names))) as X:
        for n,w,d,at in X.map(one,names):
            if w or d>.5: bad.append(n); print(n,*w,f'{d}‰',at,flush=True)
    print(f'{len(names)-len(bad)} of {len(names)} are the same, in {time.time()-t:.0f} s'); return bad

# ---- photos
UA={'User-Agent':'AircraftReferenceSearch/1.0'}
def get(u):
    for wait in (10,25,0):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=40).read()
        except urllib.error.HTTPError as e:
            if e.code!=429 or not wait: raise
            print(f'  asked to slow down, waiting {wait} s'); time.sleep(wait)
def ask(**q):
    q.update(format='json',action='query',prop='imageinfo',iiprop='extmetadata|size|url',iiurlwidth=3840,iiextmetadatafilter='DateTimeOriginal|LicenseShortName|Artist'); r=json.loads(get('https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode(q)))
    if 'error' in r: raise SystemExit('Commons: '+r['error']['info'])
    return list(r.get('query',{}).get('pages',{}).values())
def photos(tail,most):
    P=ask(generator='categorymembers',gcmtitle=f'Category:{tail} (aircraft)',gcmtype='file',gcmlimit=60); time.sleep(2)
    if not P: P=ask(generator='search',gsrsearch=f'"{tail}"',gsrnamespace=6,gsrlimit=30)
    clean=lambda s:re.sub(r'\s+',' ',re.sub('<[^>]+>','',s)).strip(); L=[]
    for p in P:
        i=p['imageinfo'][0]; m=i['extmetadata']; g=lambda k:clean(m.get(k,{}).get('value','')); d=re.search(r'(19|20)\d\d(-\d\d-\d\d)?',g('DateTimeOriginal'))
        if 1.2<i['width']/i['height']<3 and i['width']>=1000: L.append(dict(title=p['title'][5:],day=d[0] if d else '',by=g('Artist')[:60],licence=g('LicenseShortName'),url=i.get('thumburl') or i['url']))
    L.sort(key=lambda v:v['day']); F_=PHOTOS/tail; print(len(L),'photos'); F_.mkdir(parents=True,exist_ok=True)
    pick=L if len(L)<=most else [L[round(i*(len(L)-1)/(most-1))] for i in range(most)] if most>1 else L[-1:]
    for v in pick:
        f=F_/re.sub(r'[^\w.-]+','_',(v['day'] or 'undated')+'_'+v['title']); 
        if not f.exists(): time.sleep(4); f.write_bytes(get(v['url']))
        v['file']=f.name; print(' ',f.relative_to(H),'|',v['licence'],'|',v['by'])
    (F_/'list.json').write_text(json.dumps(L,indent=1,ensure_ascii=False))
SCALE=4   # Pixels to the inch in a photo that was set level.
def level(a):
    """The nose, the end of the tail and two windows, as pixels of the photo, tell place, size and slope."""
    import numpy as np; from PIL import Image,ImageDraw
    v=types()[a.type]; long,row=v['long'],v['row']; im=Image.open(a.photo).convert('RGB'); n,t,w1,w2=(np.array([float(v) for v in p.split(',')]) for p in (a.nose,a.tail,a.window,a.window2))
    ex=w2-w1; ex=ex/np.linalg.norm(ex); ex=ex if ex@(t-n)>0 else -ex; ey=np.array([-ex[1],ex[0]]); ey=ey if ey[1]>0 else -ey   # On the right side the nose is on the right: the photo is turned over.
    s=(t-n)@ex/long; y0=(n-w1)@ey/s+row; W,V=long+60,560; top=-300
    o=n+ex*s*-20+ey*s*(top-y0); A,B=ex*s/SCALE,ey*s/SCALE
    r=im.transform((round(W*SCALE),V*SCALE),Image.AFFINE,(A[0],B[0],o[0],A[1],B[1],o[1]),Image.BICUBIC)
    p=pathlib.Path(a.photo); r.save(p.with_suffix('.level.png')); g=r.copy(); d=ImageDraw.Draw(g)
    for x in range(0,int(W)-20,20): d.line([((x+20)*SCALE,0),((x+20)*SCALE,g.height)],fill=(255,60,60) if x%100==0 else (110,190,110)); d.text(((x+20)*SCALE+3,2),str(x),fill=(255,0,255),font_size=20)
    for y in range(top,260,20): d.line([(0,(y-top)*SCALE),(g.width,(y-top)*SCALE)],fill=(255,60,60) if y%100==0 else (110,190,110)); d.text((3,(y-top)*SCALE+2),str(y),fill=(255,0,255),font_size=20)
    g.save(p.with_suffix('.grid.png')); print(p.with_suffix('.level.png'),p.with_suffix('.grid.png'),f'nose at y={y0:.1f}, {s:.2f} pixels to the inch')
def compare(a):
    from PIL import Image
    f=next((p for p in (OUT/f'{a.picture}.svg',PLANES/f'{a.picture}.svg') if p.exists()),None) or sys.exit('no such picture in out/ or planes/'); s=f.read_text(); x,y,w,h=map(float,re.search(r'viewBox="([^"]+)"',s)[1].split())
    d=png(s,w*SCALE); q=Image.new('RGB',(d.width,d.height),'white'); p=Image.open(a.photo).convert('RGB'); q.paste(p,(round((-20-x)*SCALE),round((-300-y)*SCALE)))
    if a.box: b=[float(v) for v in a.box.split(',')]; c=tuple(round(v*SCALE) for v in (b[0]-x,b[1]-y,b[2]-x,b[3]-y)); d,q=d.crop(c),q.crop(c)
    k=1500/d.width; z=(1500,round(d.height*k)); d,q=d.resize(z),q.resize(z); o=Image.new('RGB',(1500,z[1]*3+20),'white')
    for i,j in enumerate((d,q,Image.blend(d,q,.5))): o.paste(j,(0,i*(z[1]+10)))
    OUT.mkdir(exist_ok=True); g=OUT/f'{a.picture}.compare.png'; o.save(g); print(g)

# ---- finishing
def index(): subprocess.run([sys.executable,'-I',str(PLANES/'index.py')],check=True)
def save(name,s): (PLANES/f'{name}.svg').write_text(s)
def finish(a):
    T=types(); T.get(a.type) or sys.exit(f'{a.type} is not in types.json')
    for d in (a.day,a.since,a.until):
        if d and not re.fullmatch(r'\d{4}-\d\d-\d\d',d): sys.exit(f'not a day: {d}')
    args=[a.tail]+([json.loads(v) for v in a.arg or []]); e={'livery':a.livery,'args':args}
    if a.plain: e['options']={'plain':True}; name=f'like-{a.airline}-{a.type}'
    else: name=f'{a.tail}-{a.day}'
    s=drawn(e); w=faults(s)
    if ('id="tail"' in s)==a.plain: w.append('a stand-in shows a tail number' if a.plain else 'no <g id="tail">: the tail number is not drawn')
    if w: sys.exit('\n'.join(w))
    v=[float(q) for q in re.search(r'viewBox="([^"]+)"',s)[1].split()]
    about={'airline':a.airline,'type':a.type,'size':v[2:],'from':a.since or a.day,'until':a.until or (None if a.plain else a.day),'for':a.plain,'licence':a.licence,'sources':[T[a.type]['shape'],'Livery: '+a.painted]+(a.source or []),'notes':a.notes}
    if not a.plain: about['near']=[{'tail':a.tail}]
    (PLANES/f'about/{name}.json').write_text(json.dumps(about,indent=1,ensure_ascii=False)); save(name,described(s,name,about))
    L=listed(); L[name]=e; LIST.write_text('{\n'+',\n'.join(f' {json.dumps(k)}: {json.dumps(L[k],ensure_ascii=False)}' for k in sorted(L))+'\n}\n'); index(); print(PLANES/f'{name}.svg')
def main():
    p=argparse.ArgumentParser(description=__doc__,formatter_class=argparse.RawDescriptionHelpFormatter); c=p.add_subparsers(dest='do',required=True)
    c.add_parser('types'); q=c.add_parser('photos'); q.add_argument('tail'); q.add_argument('--most',type=int,default=6)
    q=c.add_parser('level')
    for n in ('photo','type','nose','tail','window','window2'): q.add_argument(n)
    q=c.add_parser('draw'); q.add_argument('livery'); q.add_argument('tail'); q.add_argument('--plain',action='store_true')
    q=c.add_parser('compare'); q.add_argument('picture'); q.add_argument('photo'); q.add_argument('box',nargs='?')
    q=c.add_parser('finish')
    for n in ('tail','day','livery','airline','type'): q.add_argument(n)
    q.add_argument('--painted',required=True,help='which photos the livery was measured on, with day and side'); q.add_argument('--from',dest='since'); q.add_argument('--until'); q.add_argument('--notes',default='Landing gear and cargo doors left out.'); q.add_argument('--source',action='append',help='one more source, such as that of the letters'); q.add_argument('--licence',default='CC BY-SA 3.0'); q.add_argument('--plain',action='store_true',help='a stand-in for the airline and type'); q.add_argument('--arg',action='append',help='one more argument for draw, as JSON')
    for n in ('check','redraw'): q=c.add_parser(n); q.add_argument('pictures',nargs='*' if n=='check' else '+'); q.add_argument('--jobs',type=int,default=max(1,(os.cpu_count() or 2)*3//4))
    a=p.parse_args()
    if a.do=='types':
        for t,v in types().items(): print(f'{t:5} {v["file"]:22} {"own, from measures" if v["own"] else "after a free drawing"}')
    elif a.do=='photos': photos(a.tail,a.most)
    elif a.do=='level': level(a)
    elif a.do=='draw':
        s=drawn({'livery':a.livery,'args':[a.tail],'options':{'plain':True} if a.plain else {}}); OUT.mkdir(exist_ok=True); f=OUT/f'{a.tail}.svg'; f.write_text(s); png(s,1700).save(f.with_suffix('.png')); print(f,f.with_suffix('.png'),*faults(s))
    elif a.do=='compare': compare(a)
    elif a.do=='finish': finish(a)
    else:
        L=listed(); n=a.pictures or list(L); no=[x for x in n if x not in L]; no and sys.exit('not in planes.json: '+', '.join(no)); bad=check(n,a.jobs)
        if a.do=='check': sys.exit(bool(bad))
        for x in n: s=(OUT/f'{x}.svg').read_text(); faults(s) or save(x,s)
        index()
if __name__=='__main__': main()
