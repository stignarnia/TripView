"""api.py <category>…: files of categories of Wikimedia Commons with their day and size, by its interface; waits as long as it is told."""
import json,sys,time,re,urllib.request,urllib.parse,urllib.error
clean=lambda s:re.sub(r'\s+',' ',re.sub('<[^>]+>','',s)).strip(); end=time.time()+110
for c in sys.argv[1:]:
    c=c if ' ' in c else c+' (aircraft)'; q=dict(action='query',generator='categorymembers',gcmtitle='Category:'+c,gcmtype='file',gcmlimit=60,prop='imageinfo',iiprop='size|extmetadata',iiextmetadatafilter='DateTimeOriginal',format='json')
    while time.time()<end:
        try: d=json.loads(urllib.request.urlopen(urllib.request.Request('https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode(q),headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=30).read()); break
        except urllib.error.HTTPError as e: time.sleep(min(60,float(e.headers.get('Retry-After') or 15)))
    else: print(c,'not answered'); continue
    P=(d.get('query') or {}).get('pages',{}).values(); print('##',c)
    for r in sorted((clean(p['imageinfo'][0]['extmetadata'].get('DateTimeOriginal',{}).get('value',''))[:10],p['imageinfo'][0]['width'],p['title'][5:]) for p in P if p.get('imageinfo')): print('  ',*r)
    time.sleep(4)
