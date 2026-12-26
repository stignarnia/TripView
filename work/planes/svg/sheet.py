"""sheet.py <tag> [day prefix[,…]] [how many]: photos that feed.py listed, 1024 wide, into refs/photos/<tag>/<day>_<number>.jpg, and one numbered sheet in /tmp/planes/n.png."""
import sys,json,glob,os,time,urllib.request; from PIL import Image,ImageDraw
t=sys.argv[1]; ys=(sys.argv[2] if len(sys.argv)>2 else '').split(','); n=int(sys.argv[3]) if len(sys.argv)>3 else 9; A={}
for f in sorted(glob.glob('refs/photos/feed*.json')): A.update(json.load(open(f)))
D='refs/photos/'+t.replace(',','_'); os.makedirs(D,exist_ok=True); P=[x for x in A[t] if any(x[0].startswith(y) for y in ys)][:n]; F=[]
for day,ti,u in P:
    f=f'{D}/{day}_{u.split("/")[-1].split("_")[0]}.jpg'
    if not os.path.exists(f):
        try: open(f,'wb').write(urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=30).read()); time.sleep(1)
        except Exception as e: print(u,repr(e)[:60]); continue
    F.append((f,ti))
o=Image.new('RGB',(1500,350*((len(F)+2)//3))); d=ImageDraw.Draw(o)
for k,(f,ti) in enumerate(F): p=Image.open(f).convert('RGB'); s=p.size; p.thumbnail((496,326)); o.paste(p,(k%3*500,k//3*350)); d.text((k%3*500+3,k//3*350+332),f'{k} {s} {f.split("/")[-1]} {ti[:30]}'.encode('ascii','ignore').decode(),fill='white'); print(k,f,ti)
o.save('/tmp/planes/n.png')
