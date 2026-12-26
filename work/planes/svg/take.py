"""take.py <folder> <title>…: photos from their pages on Wikimedia Commons, in full size, with day, licence and author (into <folder>/list.json), and one numbered sheet of them in /tmp/planes/n.png. Slowly, one after another. With "-" before the titles only what the pages say is written down."""
import json,sys,time,re,os,html,urllib.request,urllib.parse,urllib.error
from PIL import Image,ImageDraw
Image.MAX_IMAGE_PIXELS=None; D,*T=sys.argv[1:]; dry=T[0]=='-'; T=T[dry:]; os.makedirs(D,exist_ok=True); J=D+'/list.json'; L=json.load(open(J)) if os.path.exists(J) else {}; name=lambda t:re.sub(r'[^\w.-]+','_',t)
def get(u):
    for go in range(4):
        try: b=urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=60).read(); time.sleep(6); return b
        except urllib.error.HTTPError as e:
            ra=e.headers.get('Retry-After') or ''; print(e.code,u[-50:],flush=True)
            if e.code==404: return None
            time.sleep(float(ra) if ra.isdigit() else 25*(go+1))
        except Exception as e: print(repr(e)[:60],flush=True); time.sleep(15)
clean=lambda s:re.sub(r'\s+',' ',html.unescape(re.sub('<[^>]+>',' ',s))).strip()
for t in T:
    f=name(t)
    if f not in L:
        b=get('https://commons.wikimedia.org/wiki/File:'+urllib.parse.quote(t.replace(' ','_')))
        if not b: print('nothing',t); continue
        s=b.decode(); g=lambda k,n=60:clean((re.search(k,s,re.S) or ['',''])[1])[:n]
        u=re.search(r'class="fullImageLink".*?href="([^"]+)"',s,re.S) or re.search(r'href="(https://upload\.wikimedia\.org/wikipedia/commons/[0-9a-f]/[^"]+)"',s)
        L[f]={'title':t,'day':g(r'id="fileinfotpl_date".*?<td[^>]*>(.*?)</td>',40),'licence':g(r'class="licensetpl_short"[^>]*>(.*?)<'),'by':g(r'id="fileinfotpl_aut".*?<td[^>]*>(.*?)</td>'),'text':g(r'id="fileinfotpl_desc".*?<td[^>]*>(.*?)</td>',160),'url':html.unescape(u[1]) if u else ''}; json.dump(L,open(J,'w'),indent=1)
    if not dry and not os.path.exists(f'{D}/{f}') and L[f]['url']:
        u=L[f]['url']; b=get('https:'+u if u.startswith('//') else u)
        if b: open(f'{D}/{f}','wb').write(b)
F=[name(t) for t in T]; [print(n,L[f]['day'],L[f]['licence'],f[:70]) for n,f in enumerate(F) if f in L]
F=[(n,f) for n,f in enumerate(F) if os.path.exists(f'{D}/{f}')]
if F:
    o=Image.new('RGB',(1500,350*((len(F)+2)//3))); d=ImageDraw.Draw(o)
    for k,(n,f) in enumerate(F): p=Image.open(f'{D}/{f}').convert('RGB'); w=p.width; p.thumbnail((496,326)); o.paste(p,(k%3*500,k//3*350)); d.text((k%3*500+3,k//3*350+330),f'{n} {w} {f[:55]} {L[f]["day"][:16]}',fill='white')
    o.save('/tmp/planes/n.png')
