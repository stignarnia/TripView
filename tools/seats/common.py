"""The layouts of SeatGuru out of Common Crawl, a free archive of the web in packaged files: its index says in which file each copy of a page lies, and only that part is fetched.
python3 -I tools/seats/common.py work/seatguru: all is kept in that folder, as `crawl.py` keeps it, and started again it goes on where it was. For each layout it finds every day on which it changed.
Asking too fast is refused with 403: then it rests, and goes on more slowly."""
import sys,gzip,json,os,re,time,zlib,glob,threading,collections,urllib.request,urllib.error
from concurrent.futures import ThreadPoolExecutor
H={'User-Agent':'seat-map-collector/1.0 (automated; reads single records by range)'}; DATA='https://data.commoncrawl.org/'
def say(*a): print(time.strftime('%H:%M:%S'),*a,flush=True)
gate=threading.Lock(); gap=0.25; free=0.; total=[0,0]
def turn():
    """One after the other, however many wait."""
    global free
    with gate: at=max(time.time(),free); free=at+gap
    time.sleep(max(0,at-time.time()))
def get(u,a=None,z=None,head=False):
    global gap,free
    i=0
    while i<6:
        turn()
        try:
            r=urllib.request.Request(DATA+u,headers={**H,**({'Range':f'bytes={a}-{z}'} if a is not None else {})},method='HEAD' if head else 'GET')
            with urllib.request.urlopen(r,timeout=60) as r:
                if head: return int(r.headers['Content-Length'])
                b=r.read(); total[0]+=1; total[1]+=len(b); return b
        except urllib.error.HTTPError as e:
            if e.code==404: return None
            if e.code in(403,429,503):
                with gate:
                    if free<time.time()+60: gap=min(3,gap*1.5); free=time.time()+300; say('  refused',e.code,'rests 300 s, then one every',round(gap,2),'s')
                continue
        except Exception as e: say('  waits',str(e)[:60])
        i+=1; time.sleep(5*i)
    raise OSError('no answer: '+u)
def index(c,lo,hi):
    """The lines of the index of one crawl from lo to hi. It is sorted: halving finds the place."""
    u=f'cc-index/collections/{c}/indexes/'; n=get(u+'cluster.idx',head=True)
    if n is None: return []
    a,z=0,n
    while z-a>60000:
        m=(a+z)//2; l=get(u+'cluster.idx',m,min(n-1,m+3000)).split(b'\n')[1].decode()
        if l<lo: a=m
        else: z=m
    at=max(0,a-3000); blocks=[]; prev=None
    for l in get(u+'cluster.idx',at,min(n-1,z+150000)).split(b'\n')[(1 if at else 0):-1]:
        p=l.decode().split('\t')
        if p[0]<lo: prev=p
        elif p[0]<hi: blocks.append(p)
        else: break
    lines=[l for p in ([prev] if prev else [])+blocks for l in zlib.decompress(get(u+p[1],int(p[2]),int(p[2])+int(p[3])-1),31).decode(errors='ignore').splitlines()]
    return [l for l in lines if lo<=l<hi]
def record(j):
    """What was answered then, without the heads of the archive and of the server."""
    b=zlib.decompress(get(j['filename'],int(j['offset']),int(j['offset'])+int(j['length'])-1),31)
    for _ in range(2): b=b.split(b'\r\n\r\n',1)[-1]
    return b
SEAT=re.compile(r'"(?:number|seats)":"(\d+) ?([A-Z])"')
def parse(b): return sorted({a+c for a,c in SEAT.findall(b.decode(errors='ignore'))})
def copies():
    all_=collections.defaultdict(dict)
    for f in glob.glob('cc/CC-MAIN*.txt'):
        for l in open(f):
            t,j=l.split(' ',2)[1:]; j=json.loads(j); m=re.search(r'/airlines/([^/]+)/([^/?]+)\.php(?:\?.*)?$',j['url'])
            if j.get('status')=='200' and m and t>='2013' and re.search(r'\d|[A-Z]',m[2]) and not re.fullmatch(r'[\d.\-]+',m[2]): all_[(m[1].lower(),m[2].lower())][t]=(j,m[1],m[2])
    return all_
def layout(c,record=record,by='common crawl',few=False):
    """All days on which it changed. few: where each look is dear, only some copies are looked at."""
    last=c[max(c)]; base=f'dump/{last[1]}__{last[2]}'; ts=sorted(c); most=max(int(v[0]['length']) for v in c.values()); good=[t for t in ts if int(c[t][0]['length'])>most*0.55]; seen={}; pages={}
    def look(t):
        d=c[t][0]['digest']
        if d not in pages: pages[d]=(b:=record(c[t][0]),parse(b))
        seen[t]=pages[d][1]; return seen[t]
    ends=good[::-1] if not few else list(dict.fromkeys(good[:-4:-1]+[good[len(good)//2]]+good[:2]))
    z=next((t for t in ends if look(t)),None)
    if not z: json.dump({'none':len(good),'by':by},open(base+'.json','w')); say(last[1],last[2],'no seats in',len(good)); return
    a=next((t for t in (good[:3] if few else good) if t<=z and look(t)),z)
    # Halves the time between two that differ until they are neighbours, and looks once in the middle where they do not.
    todo=[(a,z,not few)]; looks=0
    while todo and not (few and looks>=9):
        a,z,once=todo.pop(); between=[t for t in good if a<t<z]
        if not between or seen[a]==seen[z] and not once: continue
        m=between[len(between)//2]; looks+=1
        if not look(m): good.remove(m); todo.append((a,z,once)); continue
        todo+=[(a,m,False),(m,z,False)]
    runs=[]
    for t in sorted(t for t in seen if seen[t]):
        if runs and runs[-1]['seats']==seen[t]: runs[-1]['until']=t
        else: runs.append({'from':t,'until':t,'seats':seen[t]})
    for r in runs: gzip.open(f"{base}__{r['until']}.html.gz",'wb').write(pages[c[r['until']][0]['digest']][0])
    json.dump({'runs':runs,'copies':len(ts),'by':by},open(base+'.json','w')); say(last[1],last[2],[(r['from'][:8],r['until'][:8],len(r['seats'])) for r in runs])
if __name__=='__main__':
    os.chdir(sys.argv[1]); os.makedirs('cc',exist_ok=True); os.makedirs('dump',exist_ok=True)
    if len(glob.glob('cc/CC-MAIN*.txt'))<100:
        for c in json.loads(urllib.request.urlopen(urllib.request.Request('https://index.commoncrawl.org/collinfo.json',headers=H),timeout=60).read()):
            f=f"cc/{c['id']}.txt"
            if not os.path.exists(f): l=index(c['id'],'com,seatguru)/airlines','com,seatguru)/airlinet'); open(f,'w').write('\n'.join(l)); say(c['id'],len(l))
    here={tuple(os.path.basename(f)[:-5].lower().split('__',1)) for f in glob.glob('dump/*.json') if 'none' not in (d:=json.load(open(f))) or d.get('by')}
    todo=[v for k,v in sorted(copies().items()) if k not in here]; say(len(todo),'layouts to fetch')
    done=[0]
    def one(c):
        try: layout(c)
        except Exception as e: say('  left for the next time',max(c),repr(e)[:90])
        done[0]+=1
        if done[0]%25==0: say(f'== {done[0]} of {len(todo)}, {total[0]} pages, {total[1]//10**6} MB')
    with ThreadPoolExecutor(3) as x: list(x.map(one,todo))
    say('done',done[0],'of',len(todo))
