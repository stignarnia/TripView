"""feed.py <out.json> <tags>…: photos by tag from Flickr's public feed, with the day they were taken. Several tags with a comma: all of them."""
import json,sys,time,os,urllib.request,urllib.parse
O,*T=sys.argv[1:]; R=json.load(open(O)) if os.path.exists(O) else {}
for t in T:
    if t in R: continue
    try:
        d=json.loads(urllib.request.urlopen(urllib.request.Request('https://api.flickr.com/services/feeds/photos_public.gne?'+urllib.parse.urlencode(dict(tags=t.replace('-','').lower(),tagmode='all',format='json',nojsoncallback=1)),headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=30).read())
        R[t]=sorted([i['date_taken'][:10],i['title'][:90],i['media']['m'].replace('_m.','_b.')] for i in d['items']); print(t,len(R[t]),' '.join(sorted({i[0][:7] for i in R[t]})),flush=True); json.dump(R,open(O,'w'),indent=0)
    except Exception as e: print(t,repr(e)[:80],flush=True); time.sleep(10)
    time.sleep(2)
