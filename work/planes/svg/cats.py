"""cats.py <out.json> <category>…: the photos in a category of Wikimedia Commons, from its page, one page every 6 seconds as their robots.txt asks. A tail number stands for the category of that aircraft."""
import json,sys,time,re,os,html,urllib.request,urllib.parse,urllib.error
O,*T=sys.argv[1:]; R=json.load(open(O)) if os.path.exists(O) else {}; wait=6
def page(t):
    global wait
    for go in range(4):
        try: s=urllib.request.urlopen(urllib.request.Request('https://commons.wikimedia.org/wiki/'+urllib.parse.quote(t.replace(' ','_')),headers={'User-Agent':'AircraftReferenceSearch/1.0'}),timeout=40).read().decode(); time.sleep(wait); return s
        except urllib.error.HTTPError as e:
            time.sleep(wait)
            if e.code==404: return ''
            ra=e.headers.get('Retry-After') or ''; time.sleep(float(ra) if ra.isdigit() else 30*(go+1)); print(t,e.code,flush=True)
        except Exception as e: print(t,repr(e)[:60],flush=True); time.sleep(20)
    return None
for t in T:
    if t in R: continue
    c=f'Category:{t} (aircraft)' if re.fullmatch(r'[A-Z0-9]+-?[A-Z0-9]+',t) else 'Category:'+t; s=page(c)
    if s is None: print(t,'refused',flush=True); continue
    F=sorted({html.unescape(urllib.parse.unquote(f)).replace('_',' ') for f in re.findall(r'href="/wiki/File:([^"]+)"',s)}); C=sorted({html.unescape(c) for c in re.findall(r'href="/wiki/Category:[^"]+" title="Category:([^"]+)"',s.split('id="mw-subcategories"')[1].split('id="mw-pages"')[0])}) if 'id="mw-subcategories"' in s else []
    R[t]={'files':F,'sub':C}; json.dump(R,open(O,'w'),indent=0); print(t,len(F),'files',len(C),'sub',flush=True)
print('done')
