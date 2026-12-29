"""All layouts of SeatGuru that the Internet Archive has, one question at a time. For each: its first and last copy, and where they differ the day it changed.
python3 -I tools/seats/crawl.py work/seatguru: all is kept in that folder, and started again it goes on where it was. It takes many hours, and only one may run: the Archive cuts off who asks faster."""
import sys,gzip,json,os,re,time,urllib.request,urllib.parse,urllib.error
H={'User-Agent':'Mozilla/5.0'}; os.chdir(sys.argv[1]); os.makedirs('cap2',exist_ok=True); os.makedirs('dump',exist_ok=True)
def say(*a): print(time.strftime('%H:%M:%S'),*a,flush=True)
slower=0
def get(u,wait=60,gap=3.2,tries=6):
    """What lies there, or nothing. Being refused for asking too much (429) is no answer: the same is asked again after a rest, for as long as it takes, and from then on more slowly."""
    global slower
    i=0
    while i<tries:
        try:
            with urllib.request.urlopen(urllib.request.Request(u,headers=H),timeout=wait) as r: b=r.read(); at=r.geturl()
            if b[:2]==b'\x1f\x8b': b=gzip.decompress(b)
            time.sleep(gap+slower); return at,b
        except urllib.error.HTTPError as e:
            if e.code in(404,403): time.sleep(gap); return None,None
            if e.code==429:
                rest=e.headers.get('Retry-After') or ''; rest=min(3600,max(600,int(rest) if rest.isdigit() else 0)); slower=min(5,slower+1)
                say('  refused, rests',rest,'s'); time.sleep(rest); continue
            if i>1: say('  waits',e.code)
        except Exception as e:
            if i>1: say('  waits',str(e)[:60])
        time.sleep(15*2**i); i+=1
    return None,None
CDX='https://web.archive.org/cdx/search/cdx?'
def lists():
    """SeatGuru's own list of airlines, and where drawings were saved."""
    cdn={'filter':'statuscode:200','collapse':'urlkey','limit':'30000','matchType':'prefix'}
    for f,u in(('all.html','https://web.archive.org/web/20250601id_/https://www.seatguru.com/browseairlines/browseairlines.php'),
        ('img.txt',CDX+urllib.parse.urlencode({**cdn,'url':'cdn.seatguru.com/','fl':'timestamp,original,mimetype,length'})),
        ('im2.txt',CDX+urllib.parse.urlencode({**cdn,'url':'cdn.seatguru.com/en_US/img/','filter':['statuscode:200','original:.*airlines_new/[S-Z].*(svg|jpg|png)$'],'fl':'timestamp,original'},doseq=True)),
        ('svg.txt',CDX+urllib.parse.urlencode({'url':'cdn.seatguru.com/en_US/img/20250801061157/seatguru/airlines_new/','matchType':'prefix','collapse':'urlkey','fl':'timestamp,original,statuscode,mimetype,length','limit':'5000'}))):
        if os.path.exists(f): continue
        at,b=get(u,170,6)
        if b is None: sys.exit(f'{f} cannot be had now: try again later')
        open(f,'wb').write(b); say(f,len(b))
lists()
PICS={}
for f in('img.txt','im2.txt','svg.txt'):
    for l in open(f):
        l=l.split(); m=len(l)>1 and re.search(r'airlines_new/([^/]+)/([^/?]+)\.(svg|jpg|png)$',l[1])
        if m and '403' not in l[2:3]: PICS.setdefault((m[1].lower(),m[2].lower()),set()).add((l[0],l[1]))
def drawings(n,p,u,a,z,alone):
    """Where a drawing of this name was saved, first those of the days the layout was seen."""
    out=[(z,u)]; m=re.search(r'airlines_new/([^/]+)/([^/?]+)\.',u); all_=PICS.get((m[1].lower(),m[2].lower()),()) if m else ()
    inside=[x for x in all_ if a<=x[0]<=z]; other=[x for x in all_ if x not in inside] if alone else []
    return out+sorted(inside,key=lambda x:(not x[1].endswith('svg'),x[0]))[:2]+sorted(other,key=lambda x:(not x[1].endswith('svg'),x[0]))[:2]
names=set(re.findall(r'/airlines/([A-Za-z0-9_\-]+)/',open('all.html',errors='ignore').read()))
# No longer on that list, but once there.
names|=set('''ATA_Airlines Adria_Airways Aerolineas Aeromexico AirAsia_Zest AirTran_Airways Air_Berlin Air_Europe Air_Jamaica Air_Pacific All_Nippon_Airways Aloha_Airlines America_West_Airlines Asiana_Airlines Atlasjet Avianca Avianca_Brasil BMI
California_Pacific Cambodia_Angkor_Air Cape_Air Cathay_Pacific Citilink CityJet Click_Mexicana Continental_Airlines Corsair Cubana_de_Aviacion Delta Emirates Ethiad_Airlines ExpressJet Flybe Germanwings Go_Airlines Hi_Fly Iberia_Airlines
Independence_Air Island_Air Jet_Airways Jetstar_Airways Jetstar_Asia Kingfisher_Airlines LAN_Airlines LATAM_Airlines LATAM_Brasil LEVEL MDLR_Airlines Maxjet Meridiana_Airlines Mexicana_Airlines Midwest_Airlines Monarch_Airlines Neos Nordwind
Northwest_Airlines Norwegian Olympic_Air OpenSkies Peach_Aviation Primera_Air Qantas SATA_International Saudia_Airlines Scoot Shenzhen_Airlines Singapore_Airlines SkyWork_Airlines Skybus_Airlines SmartWings Southwest Sri_Lankan_Airlines
Starlux_Airlines Sun_Country_Airlines Swiss Thomas_Cook_Airlines Tiger_Airways US_Airways Virgin_America WOW_Air bmi_regional bmibaby easyJet_Airlines etihad flyNIKI silk_air'''.split())
mine='Ryanair easyJet Alitalia SAS_ Vueling Wizz Air_France British_Airways Vietnam TAP Transavia Air_Europa Emirates Air_Berlin Finnair KLM Lufthansa Iberia Eurowings Avianca Uzbekistan Aegean Alaska JetBlue Delta Spirit Copa'.split()
rank=lambda n:next((i for i,m in enumerate(mine) if n.lower().startswith(m.lower())),99)
SEAT=re.compile(r'"(?:number|seats)":"(\d+) ?([A-Z])"')
def parse(b): return sorted({a+c for a,c in SEAT.findall(b.decode(errors='ignore'))})
def caps(n):
    f=f'cap2/{n}.txt'
    if not os.path.exists(f):
        at,b=get(CDX+urllib.parse.urlencode({'url':f'seatguru.com/airlines/{n}/*','fl':'timestamp,original,statuscode,length','limit':'60000'}),150,5)
        if b is None: say('no list',n); return {}
        open(f,'wb').write(b)
    d={}; low={}
    for l in open(f):
        l=l.split()
        if len(l)<4 or l[2]!='200': continue
        m=re.search(r'/airlines/[^/]+/([^/?]+)\.php$',l[1])
        if m and l[0]>='2013' and re.search(r'\d|[A-Z]',m[1]) and not re.fullmatch(r'[\d.\-]+',m[1]): d.setdefault(low.setdefault(m[1].lower(),m[1]),{})[l[0]]=(l[1],int(l[3]) if l[3].isdigit() else 0)
    return d
def layout(n,p,c):
    base=f'dump/{n}__{p}'
    if os.path.exists(base+'.json'): return
    ts=sorted(c); most=max(v[1] for v in c.values()); good=[t for t in ts if c[t][1]>most*0.55]; seen={}
    def look(t):
        if t in seen: return seen[t]
        if os.path.exists(f'{base}__{t}.html.gz'): seen[t]=parse(gzip.open(f'{base}__{t}.html.gz').read()); return seen[t]
        at,b=get(f'https://web.archive.org/web/{t}id_/{c[t][0]}')
        s=parse(b) if b else []
        if s: gzip.open(f'{base}__{t}.html.gz','wb').write(b)
        seen[t]=s; return s
    last=next((t for t in reversed(good[-4:]) if look(t)),None) or next((t for t in reversed(good[len(good)//2-1:len(good)//2+1]) if look(t)),None)
    if not last: json.dump({'none':len(good)},open(base+'.json','w')); say(n,p,'no seats in',len(good)); return
    first=next((t for t in good[:3] if look(t)),last)
    # Halves the time between two that differ until they are neighbours.
    probes=0; todo=[(first,last)]
    while todo and probes<9:
        a,z=todo.pop(); between=[t for t in good if a<t<z]
        if seen[a]==seen[z] or not between: continue
        m=between[len(between)//2]; probes+=1
        if not look(m): good.remove(m); todo.append((a,z)); continue
        todo+=[(a,m),(m,z)]
    runs=[]
    for t in sorted(t for t in seen if seen[t]):
        if runs and runs[-1]['seats']==seen[t]: runs[-1]['until']=t
        else: runs.append({'from':t,'until':t,'seats':seen[t]})
    for r in runs:
        h=gzip.open(f"{base}__{r['until']}.html.gz").read().decode(errors='ignore'); m=re.search(r'(?:https?:)?//[^"\' ]*airlines_new/[^"\' ]*?\.(?:svg|jpg|png)',h)
        if not m: continue
        u=m[0] if m[0][0]=='h' else 'https:'+m[0]
        for k,u in drawings(n,p,u,r['from'],r['until'],len(runs)==1):
            at,b=get(f'https://web.archive.org/web/{k}id_/{u}')
            if b and (b'<svg' in b[:1500] or b[:3]==b'\xff\xd8\xff' or b[:4]==b'\x89PNG'): r['picture']=f"{base}__{r['until']}.{u.rsplit('.',1)[1]}"; open(r['picture'],'wb').write(b); break
    json.dump({'runs':runs,'copies':len(ts)},open(base+'.json','w')); say(n,p,[(r['from'][:8],r['until'][:8],len(r['seats']),'picture' in r) for r in runs])
if __name__=='__main__':
    had=set()
    for n in sorted(names,key=lambda n:(rank(n),n)):
        if n.lower() in had: continue
        had.add(n.lower())
        c=caps(n); say('==',n,len(c))
        for p in sorted(c):
            try: layout(n,p,c[p])
            except Exception as e: say('  trouble',n,p,repr(e)[:120])
    say('done')
