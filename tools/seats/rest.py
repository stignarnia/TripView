"""The layouts of SeatGuru that only the Internet Archive has: what `common.py` did not find, and nothing else.
python3 -I tools/seats/rest.py work/seatguru, after common.py. One question at a time, and it says what it is. The Archive refuses who asks too much (429): then it stops, and is not started again the same day. While the Archive is offline it waits."""
import collections,glob,gzip,json,os,re,sys,time,urllib.error,urllib.parse,urllib.request
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import common
from common import say
H={'User-Agent':'seat-map-collector/1.0 (automated; one request at a time)'}; GAP=6; asked=[0]
def ask(u,wait=60):
    for i in range(200):
        time.sleep(GAP); asked[0]+=1
        try:
            with urllib.request.urlopen(urllib.request.Request(u,headers=H),timeout=wait) as r: b=r.read()
            return gzip.decompress(b) if b[:2]==b'\x1f\x8b' else b
        except urllib.error.HTTPError as e:
            s=e.read().decode(errors='ignore')
            if e.code==429: say('refused, stops:',re.sub(r'\s+',' ',re.sub('<[^>]+>',' ',s))[:300]); sys.exit(1)
            if e.code in(403,404): return b''
            off='Offline' in s; say('  offline, waits' if off else f'  waits {e.code}'); time.sleep(300 if off else 60)
        except Exception as e: say('  waits',str(e)[:60]); time.sleep(60)
    sys.exit('no answer')
P=re.compile(r'/airlines/([^/]+)/([^/?]+)\.php(?:\?.*)?$')
# The Archive holds much that is no plane: link2, dessert, and addresses that were cut off.
PLANE=re.compile(r'(?i)_(airbus|boeing|embraer|canadair|bombardier|atr|avro|dash|crj|erj|md)[-_ ]?[a-z]*[-_]?\d')
def record(j): return ask(f"https://web.archive.org/web/{j['at']}id_/{j['url']}")
if __name__=='__main__':
    os.chdir(sys.argv[1]); os.makedirs('cap3',exist_ok=True); f='cap3/versions.txt'
    # Every version of every page, in one question.
    if not os.path.exists(f):
        b=ask('https://web.archive.org/cdx/search/cdx?'+urllib.parse.urlencode({'url':'seatguru.com/airlines/','matchType':'prefix','filter':'statuscode:200','from':'2013','collapse':'digest','fl':'timestamp,original,length,digest','limit':'1000000'}),280)
        open(f,'wb').write(b); say('list',b.count(b'\n'))
    have=set(common.copies())|{tuple(os.path.basename(g)[:-5].lower().split('__',1)) for g in glob.glob('dump/*.json')}
    rest=collections.defaultdict(dict)
    for l in open(f):
        l=l.split(); m=len(l)>3 and P.search(l[1])
        if m and PLANE.search(m[2]) and (k:=(m[1].lower(),m[2].lower())) not in have:
            rest[k][l[0]]=({'at':l[0],'url':l[1],'length':l[2] if l[2].isdigit() else '0','digest':l[3]},m[1],m[2])
    say(len(rest),'only there')
    for i,(k,c) in enumerate(sorted(rest.items())):
        common.layout(c,record,'internet archive',True)
        if i%10==9: say(f'== {i+1} of {len(rest)}, {asked[0]} questions')
    say('done')
