"""python3 -I app/licences.py: the licences of every library built into the app, on Linux, on Android and in the browser, into app/src/licences.json.gz. To be run again whenever Cargo.lock changes: a test tells.
{"texts": [...], "libraries": [[name, version, licence, where, [numbers of its texts]], ...], "left": [name and version of what Cargo.lock has besides, which only builds or is for other systems]}"""
import gzip,json,pathlib,re,subprocess
R=pathlib.Path(__file__).resolve().parent.parent; TARGETS=('x86_64-unknown-linux-gnu','aarch64-linux-android','wasm32-unknown-unknown'); P={}; USED=set()
for t in TARGETS:
    m=json.loads(subprocess.run(['cargo','metadata','--locked','--format-version','1','--filter-platform',t],cwd=R,check=True,capture_output=True).stdout)
    P.update({p['id']:p for p in m['packages']}); N={n['id']:n for n in m['resolve']['nodes']}
    todo=[i for i,p in P.items() if p['name']=='tripview']; seen=set()
    while todo:
        i=todo.pop()
        if i in seen: continue
        seen.add(i)
        # A macro runs while the app is built, and what it needs does not get in.
        if any('proc-macro' in x['kind'] for x in P[i]['targets']): continue
        todo+=[d['pkg'] for d in N[i]['deps'] if any(k['kind'] is None for k in d['dep_kinds'])]
    USED|=seen
KIND=re.compile(r'^(licen[cs]e|copying|notice|copyright|unlicen[cs]e|attribution)',re.I); T=[]
def text(s):
    s='\n'.join(l.rstrip() for l in s.replace('\r\n','\n').strip('\n').split('\n'))
    if s not in T: T.append(s)
    return T.index(s)
def files(p):
    d=pathlib.Path(p['manifest_path']).parent; f=[x for x in d.iterdir() if x.is_file() and KIND.match(x.name) and x.suffix.lower() not in('.html','.rs','.py')]
    for k in ('LICENSES','licenses','license'): f+=[x for x in (d/k).glob('*') if x.is_file()] if (d/k).is_dir() else []
    if p.get('license_file') and (d/p['license_file']).is_file(): f.append(d/p['license_file'])
    f=sorted({x.resolve() for x in f if x.stat().st_size>100})   # Some packages have the name of a file elsewhere in its place.
    # Where one may choose, the shortest: MIT. What else is said, such as a NOTICE, stays. GPUI Mobile is taken under Apache-2.0.
    free=re.split(r'\s+OR\s+|/',p['license'] or '')
    if 'MIT' in [x.strip() for x in free] and ' AND ' not in p['license']:
        mit=[x for x in f if 'mit' in x.name.lower()]
        if mit: f=mit+[x for x in f if re.match(r'(?i)notice|copyright|attribution',x.name)]
    if p['name']=='gpui-mobile': f=[x for x in f if 'GPL' not in x.name]
    return f
MIT=(R/'LICENSE').read_text(); STANDARD={}
def standard(n):
    """The words of a licence, out of a library that brings them."""
    if n not in STANDARD:
        for p in P.values():
            if (p['license'] or '')==n and n!='MIT':
                f=files(p)
                if f: STANDARD[n]=f[0].read_text(errors='replace'); break
    return STANDARD.get(n)
L=[]; without=[]
for i in sorted(USED,key=lambda i:(P[i]['name'].lower(),P[i]['version'])):
    p=P[i]
    if p['name'] in ('tripview','tripview-core'): continue
    x=[text(f.read_text(errors='replace')) for f in files(p)]; lic=p['license'] or 'see its text'
    if not x:
        who=', '.join(re.sub(r'\s*<[^>]*>','',a) for a in p['authors']) or f"the authors of {p['name']}"
        names=[n.strip(' ()') for n in re.split(r'\s+OR\s+|\s+AND\s+|/',lic)]
        if 'MIT' in names: x=[text(MIT.replace(re.search(r'Copyright .*',MIT)[0],'Copyright (c) '+who))]
        else:
            x=[text(standard(n)) for n in names if standard(n)][:1]
            if not x: without.append((p['name'],lic))
    L.append([p['name'],p['version'],lic,p['repository'] or p['homepage'] or f"https://crates.io/crates/{p['name']}",sorted(set(x))])
have={(l[0],l[1]) for l in L}; lock=re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"',(R/'Cargo.lock').read_text())
left=sorted(f'{n} {v}' for n,v in lock if (n,v) not in have and n not in('tripview','tripview-core'))
o=json.dumps({'texts':T,'libraries':L,'left':left},ensure_ascii=False,separators=(',',':')).encode(); f=R/'app/src/licences.json.gz'; f.write_bytes(gzip.compress(o,9,mtime=0))
print(len(L),'libraries',len(T),'texts',len(o),'bytes',f.stat().st_size,'packed; without a text:',without)
