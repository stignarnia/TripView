"""near.py <folder> <title>…: photos from Wikimedia Commons with their day, licence and author (into <folder>/list.json), and one numbered sheet of them."""
import json,sys,time,re,os,urllib.request,urllib.parse
from PIL import Image,ImageDraw
UA={'User-Agent':'AircraftReferenceSearch/1.0'}; D,*T=sys.argv[1:]; os.makedirs(D,exist_ok=True); L=json.load(open(D+'/list.json')) if os.path.exists(D+'/list.json') else {}
get=lambda u:urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=60).read(); clean=lambda s:re.sub(r'\s+',' ',re.sub('<[^>]+>','',s)).strip()
for t in T:
    f=re.sub(r'[^\w.-]+','_',t)
    for go in range(3):
        try:
            if not os.path.exists(f'{D}/{f}'):
                i=next(iter(json.loads(get('https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode(dict(action='query',titles='File:'+t,prop='imageinfo',iiprop='url|extmetadata',iiurlwidth=1920,format='json'))))['query']['pages'].values()))['imageinfo'][0]; m=i['extmetadata']; g=lambda k:clean(m.get(k,{}).get('value',''))
                time.sleep(3); b=get(i.get('thumburl') or i['url']); open(f'{D}/{f}','wb').write(b); L[f]={'title':t,'day':g('DateTimeOriginal')[:20],'licence':g('LicenseShortName'),'by':g('Artist')[:60]}; json.dump(L,open(D+'/list.json','w'),indent=1); time.sleep(4)
            break
        except Exception as e: print('again',t[:50],repr(e)[:70]); time.sleep(12)
F=[re.sub(r'[^\w.-]+','_',t) for t in T]; F=[f for f in F if os.path.exists(f'{D}/{f}')]; o=Image.new('RGB',(1500,350*((len(F)+2)//3))); d=ImageDraw.Draw(o)
for n,f in enumerate(F):
    p=Image.open(f'{D}/{f}').convert('RGB'); p.thumbnail((496,326)); o.paste(p,(n%3*500,n//3*350)); d.text((n%3*500+3,n//3*350+330),f'{n} {f[:52]} {L.get(f,{}).get("day","")[:10]}',fill='white'); print(n,f,L.get(f,{}).get('day'),L.get(f,{}).get('licence'))
o.save('/tmp/planes/n.png')
