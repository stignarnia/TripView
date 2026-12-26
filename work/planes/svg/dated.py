"""Dated photos of planes on Wikimedia Commons, by tail number: python3 -I svg/dated.py out.json TAIL ..."""
import json,re,sys,time,urllib.parse,urllib.request
out={}
def ask(**q):
    q.update(format='json',action='query',prop='imageinfo',iiprop='extmetadata|size|url',iiextmetadatafilter='DateTimeOriginal|LicenseShortName|Artist'); r=urllib.request.Request('https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode(q),headers={'User-Agent':'AircraftReferenceSearch/1.0'})
    for n in range(3):
        try: return json.load(urllib.request.urlopen(r,timeout=40)).get('query',{}).get('pages',{}).values()
        except Exception as e: err=e; time.sleep(15*(n+1))
    print('failed',err); return []
for t in sys.argv[2:]:
    p=list(ask(generator='categorymembers',gcmtitle=f'Category:{t} (aircraft)',gcmtype='file',gcmlimit=60)); time.sleep(3)
    if not p: p=[x for x in ask(generator='search',gsrsearch=f'"{t}"',gsrnamespace=6,gsrlimit=30)]; time.sleep(3)
    L=[]
    for x in p:
        i=x['imageinfo'][0]; m=i['extmetadata']; g=lambda k:re.sub(r'<[^>]+>|\s+',' ',m.get(k,{}).get('value','')).strip(); d=re.search(r'(19|20)\d\d(-\d\d-\d\d)?',g('DateTimeOriginal')); L.append(dict(title=x['title'],date=d[0] if d else '',w=i['width'],h=i['height'],url=i['url'],by=g('Artist')[:60],lic=g('LicenseShortName')))
    out[t]=sorted(L,key=lambda v:v['date']); print(t,len(L),*[v['date'] for v in out[t]][:14])
json.dump(out,open(sys.argv[1],'w'),indent=1)
