"""Turns one saved page of SeatGuru, and its drawing, into a layout as seats/README.md describes.
Only facts are taken: which seats there are and where, which have more room or no window, the classes, and where doors, toilets and galleys are."""
import gzip,html,io,json,re,subprocess
from collections import Counter
import numpy as np
from PIL import Image
AREA=re.compile(r"<area[^>]*?coords=\"([\d, ]+)\"[^>]*?title='(.*?)'\s*(?:/|>|[a-z]+=)",re.S)
CLASS={'FIRST':'first','BUSINESS':'business','PREMIUM_ECONOMY':'premium','PREMIUM ECONOMY':'premium','ECONOMY':'economy','F':'first','B':'business','P':'premium','E':'economy','PREMIUM':'premium','Y':'economy','J':'business','C':'business','W':'premium'}
def seats(page):
    """[(row, letter, x, y, width, height, class, more room, no window, at an emergency exit)]"""
    out={}
    for c,x in AREA.findall(page):
        x=html.unescape(x); n=re.search(r'"(?:number|seats)":"(\d+) ?([A-Z])"',x); c=[int(v) for v in re.findall(r'\d+',c)]
        if not n or len(c)!=4: continue
        said=(re.search(r'"description":"(.*?)"[,}]',x) or ['',''])[1]
        k=re.search(r'"category":"([^"]+)"',x) or re.search(r'"type":"([A-Z])"',x); name=(re.search(r'"seatingSections":\{"name":"([^"]*)"',x) or re.search(r'^Seat \S+(?: [A-Z])? is an? (?:standard )?(.{0,60}?) (?:seat|recliner|suite|flat)',said) or ['',''])[1]
        kind=CLASS.get(k[1].upper() if k else '',None)
        for r,k in((r'club (?:world|europe)|business|executive','business'),(r'^(?:\w+ )?first(?: class| suite)?$','first'),(r'premium (?:economy|select|voyageur)|economy premium|sas plus|traveller plus','premium'),(r'euro traveller|uk domestic|economy class','economy')):
            if re.search(r,name,re.I): kind=k; break
        more=bool(re.search(r'\b(?:extra|more|additional|generous|ample|unlimited) (?:\w+ ){0,2}leg ?room',said,re.I)) and not re.search(r'(?:no|not|without|limited|reduced|less) (?:\w+ ){0,3}(?:extra|more) leg ?room',said,re.I)
        dark=bool(re.search(r'(?:no|missing(?: a| the)?|without(?: a)?|lacks?(?: a)?|does not have a|not have a) windows?\b(?!-? ?side)',said,re.I)) and not re.search(r'windows? (?:is|are) misaligned|misaligned window',said,re.I)
        out[n[1]+n[2]]=(int(n[1]),n[2],c[0],c[1],c[2]-c[0],c[3]-c[1],kind,more,dark,'EXIT_ROW' in x or bool(re.search(r'exit row seat',said,re.I)))
    return list(out.values())
def picture(path):
    if path.endswith('.svg'): b=subprocess.run(['rsvg-convert','--unlimited','-b','white',path],capture_output=True).stdout
    else: b=open(path,'rb').read()
    return np.asarray(Image.open(io.BytesIO(b)).convert('RGB')).astype(int)
def spots(mask,least):
    """Boxes (x0,y0,x1,y1,pixels) of what hangs together, corners too."""
    left=set(zip(*(v.tolist() for v in np.nonzero(mask)))); out=[]
    while left:
        todo=[left.pop()]; all_=[]
        while todo:
            y,x=todo.pop(); all_.append((y,x))
            for q in((y+1,x),(y-1,x),(y,x+1),(y,x-1),(y+1,x+1),(y-1,x-1),(y+1,x-1),(y-1,x+1)):
                if q in left: left.remove(q); todo.append(q)
        if len(all_)>=least: ys,xs=zip(*all_); out.append((min(xs),min(ys),max(xs)+1,max(ys)+1,len(all_)))
    return sorted(out,key=lambda b:(b[1],b[0]))
def wider(m):
    """Two pixels more on each side."""
    o=np.zeros((m.shape[0]+4,m.shape[1]+4),bool)
    for a in range(5):
        for b in range(5): o[a:a+m.shape[0],b:b+m.shape[1]]|=m
    return o[2:-2,2:-2]
def rooms(p):
    """Toilets and galleys: a coloured box with a white sign in it. What the sign is not sure to be is left out."""
    r,g,b=p[...,0],p[...,1],p[...,2]
    out=[]
    # The newer drawings and the older ones.
    for mask in ((abs(r-46)<22)&(abs(g-179)<22)&(abs(b-211)<22),(abs(r-139)<16)&(abs(g-169)<16)&(abs(b-201)<16)):
        for x0,y0,x1,y1,k in spots(mask,250):
            if x1-x0<14 or y1-y0<12: continue
            inside=p[y0:y1,x0:x1].min(axis=2)>215
            # Only what is shut in by the box: not the corners around it.
            free=~mask[y0:y1,x0:x1]; shut=np.zeros_like(free)
            for a,c,d,e,n in spots(free,1):
                if a>0 and c>0 and d<x1-x0 and e<y1-y0: shut[c:e,a:d]|=inside[c:e,a:d]
            s=[(d-a,e-c,n) for a,c,d,e,n in spots(wider(shut),30)]
            out.append((x0,y0,x1,y1,s))
    return out
def doors(p,left,right):
    """The heights of the double arrows at the sides."""
    r,g,b=p[...,0],p[...,1],p[...,2]; h=[]
    new=(abs(r-189)<10)&(abs(g-189)<10)&(abs(b-189)<10); old=(r>185)&(g<130)&(b<120)&(r-g>80)
    for mask in(new,old):
        side=[]
        for a,z in((left-30,left+24),(right-24,right+30)):
            a,z=max(0,int(a)),int(z)
            side.append([((y0+y1)/2) for x0,y0,x1,y1,k in spots(mask[:,a:z],25) if 13<=y1-y0<=24 and x1-x0>=7])
        for y in side[0]:
            if any(abs(y-v)<14 for v in side[1]): h.append(y)
    h.sort(); return [y for i,y in enumerate(h) if i==0 or y-h[i-1]>12]
def sign(marks,old):
    """What the sign in a room says, if it is sure."""
    marks=[m for m in marks if m[2]>=60]
    if not marks: return None
    w,h=max(m[0] for m in marks),max(m[1] for m in marks)
    if old: return 'wc' if h>=21 and w<=h else 'galley' if len(marks)==1 and 12<=h<=19 and 1.35<=w/h<=1.8 else None
    # Two people, sometimes with a wheelchair below them.
    if all(15<=m[1]<=18 and 7<=m[0]<=22 or 30<=m[1]<=40 and m[0]<=22 for m in marks): return 'wc'
    return 'galley' if len(marks)==1 and 10<=h<=13 and 11<=w<=16 else None
def wings(p,left,right,ys):
    """The rows beside which there is a wing."""
    out=[]
    for n,y in ys:
        near=lambda x:p[int(y)-3:int(y)+4,int(x)-4:int(x)+5].mean() if 5<=x<p.shape[1]-5 else 255
        if all(near(x)<237 for x in(left-26,right+26)): out.append(n)
    runs=[]
    for n in [n for n,_ in ys]:
        if n in out: (runs[-1].append(n) if runs and runs[-1] and runs[-1][-1] is not None else runs.append([n]))
        elif runs and runs[-1] and runs[-1][-1] is not None: runs[-1].append(None)
    runs=[[n for n in r if n is not None] for r in runs]; r=max(runs,key=len,default=[])
    return (r[0],r[-1]) if len(r)>1 else None
def cabin(s,p,old,ways):
    """The lines of one deck, from nose to tail."""
    rows={}
    for x in s: rows.setdefault(x[0],[]).append(x)
    for r in rows.values(): r.sort(key=lambda x:x[2])
    # In a class that has fewer seats side by side the aisles lie elsewhere, so each class is looked at by itself.
    parts=ways+1; same={}
    for n,r in rows.items(): same.setdefault(Counter(x[6] for x in r).most_common(1)[0][0],[]).append(r)
    def gaps(r): return sorted(((b[2]-a[2]-a[4],(a[2]+a[4]+b[2])/2) for a,b in zip(r,r[1:])),reverse=True)[:ways]
    def aisles_of(some):
        most=max(map(len,some)); at=[sorted(m for w,m in gaps(r)) for r in some if len(r)>=max(most-1,parts) and len(gaps(r))==ways and gaps(r)[-1][0]>=6]
        # The usual place, not the middle: a row with a seat missing has its widest gap there.
        if not at: return None
        near=lambda a:sum(all(abs(x-y)<6 for x,y in zip(a,b)) for b in at)
        return max(at,key=near)
    every=aisles_of(list(rows.values())); lines=[]
    left,right=min(x[2] for x in s),max(x[2]+x[4] for x in s); middle=(left+right)/2
    if every is None:
        # One aisle where others have two, as upstairs in a 747: nothing is in the middle.
        one=[max((b[2]-a[2]-a[4],(a[2]+a[4]+b[2])/2) for a,b in zip(r,r[1:])) for r in rows.values() if len(r)>1]
        if not one or max(one)[0]<10: raise ValueError('aisles')
        every=[np.median([m for w,m in one])]*ways
    of={k:aisles_of(some) or every for k,some in same.items()}
    where=lambda x,a:sum(v<x for v in a)
    for k,some in same.items():
        aisles=of[k]; cut=[]
        for r in some:
            blocks=[[] for _ in range(parts)]
            for x in r: blocks[where(x[2]+x[4]/2,aisles)].append(x)
            cut.append(blocks)
        names=[(Counter(''.join(x[1] for x in b[i]) for b in cut if b[i] and len(b[i])==max(len(c[i]) for c in cut)).most_common(1) or [('',0)])[0][0] for i in range(parts)]
        width=np.median([x[4] for r in some for x in r])
        for r,blocks in zip(some,cut):
            text=[]
            for i,b in enumerate(blocks):
                l=''.join(x[1] for x in b)
                if l and set(l)<=set(names[i]) and np.median([x[4] for x in b])<width*1.25: l=''.join(c if c in l else '-' for c in names[i])
                text.append(l or '-')
            y=np.median([x[3]+x[5]/2 for x in r]); high=np.median([x[5] for x in r]); all_=''.join(x[1] for x in r)
            marks=''
            for word,c in(('more',7),('dark',8),('exit',9)):
                m=''.join(x[1] for x in r if x[c]); marks+=f' {word}' if m==all_ else f' {word}:{m}' if m else ''
            lines.append({'y':y,'h':high,'n':r[0][0],'blocks':text,'marks':marks,'class':k})
    unsure=0
    if p is not None:
        found=[]
        for x0,y0,x1,y1,marks in rooms(p):
            if x1<left-14 or x0>right+14: continue
            k=sign(marks,old)
            if not k: unsure+=1; continue
            c=(x0+x1)/2; mine=[i for i in range(parts) if x1-x0>0.62*(right-left)] or [where(c,every)]
            found.append(((y0+y1)/2,mine,k))
        for y,mine,k in sorted(found,key=lambda f:f[0]):
            # Beside a row that has nothing there.
            row=next((l for l in lines if 'n' in l and abs(l['y']-y)<l['h']*0.75 and all(l['blocks'][i]=='-' for i in mine)),None)
            room=row or next((l for l in lines if 'room' in l and abs(l['y']-y)<16 and all(l['blocks'][i] in('-',k) for i in mine)),None)
            if not room: room={'y':y,'room':1,'blocks':['-']*parts}; lines.append(room)
            for i in mine: room['blocks'][i]=k
        # A red or grey seat at the window is no door.
        bare=p.copy()
        for x in s: bare[max(0,x[3]-3):x[3]+x[5]+3,max(0,x[2]-3):x[2]+x[4]+3]=255
        for y in doors(bare,left,right):
            row=next((l for l in lines if 'n' in l and abs(l['y']-y)<l['h']*0.6),None)
            lines.append({'y':(row['y']-row['h']/2 if row else y),'door':1})
    lines.sort(key=lambda l:l['y'])
    kinds=[l['class'] for l in lines if 'n' in l]; out=[]; now=None; last=None
    for l in lines:
        if 'door' in l: out.append('exit'); last=None; continue
        if 'room' in l: out.append(' '.join(l['blocks'])); last=None; continue
        if len(set(kinds))>1 and l['class']!=now and l['class']: now=l['class']; out.append(f'class {now}'); last=None
        text=' '.join(l['blocks'])+l['marks']
        if last and last[1]+1==l['n'] and last[2]==text: last[1]=l['n']; out[-1]=f'{last[0]}-{last[1]} {text}'
        else: last=[l['n'],l['n'],text]; out.append(f"{l['n']} {text}")
    wing=wings(p,left,right,[(l['n'],l['y']) for l in lines if 'n' in l]) if p is not None else None
    return out,wing,unsure
def layout(page,path,ways=1,decks=False):
    """The lines, the rows at the wing, and how many rooms were left out. ways: how many aisles a plane of this type has. decks: whether it can have two decks."""
    s=sorted(seats(page),key=lambda x:x[3]); p=picture(path) if path else None; old=bool(path) and not path.endswith('.svg')
    cuts=[(b[3]-a[3],i+1) for i,(a,b) in enumerate(zip(s,s[1:]))]
    if not decks or max(cuts)[0]<300: return cabin(s,p,old,ways)
    at=max(cuts)[1]; one,two=s[:at],s[at:]; across=lambda d:max(Counter(x[0] for x in d).values())
    y=(one[-1][3]+two[0][3])//2; out=[]; wing=None; unsure=0
    for d,(a,b) in((one,(0,y)),(two,(y,None))):
        lines,w,u=cabin([(*x[:3],x[3]-a,*x[4:]) for x in d],p[a:b] if p is not None else None,old,ways)
        out+=['deck '+('main' if (across(d),d is one)==max((across(one),True),(across(two),False)) else 'upper')]+lines; wing=wing or w; unsure+=u
    return out,wing,unsure
if __name__=='__main__':
    import sys
    for f in [a for a in sys.argv[1:] if a!='--two']:
        import glob
        d=json.load(open(f))
        for r in d.get('runs',[]):
            page=gzip.open(f"{f[:-5]}__{r['until']}.html.gz").read().decode(errors='ignore')
            try: out,wing,unsure=layout(page,r.get('picture'),2 if '--two' in sys.argv else 1)
            except Exception as e: print(f,r['until'],'TROUBLE',repr(e)); continue
            print('==',f,r['from'][:8],r['until'][:8],len(r['seats']),'wing',wing,'unsure',unsure); print('\n'.join(out))
