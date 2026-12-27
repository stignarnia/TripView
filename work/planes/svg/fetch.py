"""fetch.py <folder> <address>…: files from upload.wikimedia.org, one every 20 seconds; after a refusal it waits as long as it is told, else longer each time."""
import sys,time,os,urllib.request,urllib.error,urllib.parse
D,*U=sys.argv[1:]; os.makedirs(D,exist_ok=True); w=45
for u in U:
    f=D+'/'+urllib.parse.unquote(u.split('?')[0].split('/')[-1])
    for go in range(12):
        if os.path.exists(f): break
        try: b=urllib.request.urlopen(urllib.request.Request(u.split('?')[0],headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=60).read(); open(f,'wb').write(b); print('got',f,len(b),flush=True); w=45
        except urllib.error.HTTPError as e: r=e.headers.get('Retry-After') or ''; t=float(r) if r.isdigit() else w; print(e.code,r,f.split('/')[-1],flush=True); time.sleep(min(600,t)); w=min(600,w*1.5); continue
        time.sleep(20)
print('done')
