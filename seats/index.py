"""Writes index.json from the layouts in this folder. The app reads it with the same code as that of planes/ (app/src/planes.rs).
Who has no layout of its own on a day is linked to the one nearest in time, else to that of a sister type of the same airline: the app says that it is a similar one."""
import datetime, json, pathlib
here=pathlib.Path(__file__).parent; names,sure,near={},[],[]; by={}
SISTERS=[p.split() for p in '''A20N A320 A319
A21N A321
A19N A319 A320
A320 A20N A319
A321 A21N
A319 A320 A20N
A318 A319
B38M B738
B738 B38M B737
B39M B739
B737 B738
B739 B39M B738
A339 A333 A332
A338 A332 A333
A332 A333 A339
A333 A332 A339
A343 A346 A342
A35K A359
A359 A35K
B78X B789 B788
B789 B788 B78X
B788 B789
B77W B773 B772
B773 B77W B772
B77L B772 B77W
B772 B77L B773
AT76 AT75 AT72
AT75 AT76 AT72
AT72 AT75 AT76
AT46 AT45 AT43
AT45 AT46 AT43
E295 E195 E190
E290 E190
E195 E190 E295
E190 E195 E290
E75S E170
E170 E75S
CRJX CRJ9
CRJ9 CRJX CRJ7
CRJ7 CRJ9
BCS3 BCS1
BCS1 BCS3
MD82 MD83 MD88
MD83 MD82 MD88
MD88 MD82 MD90'''.splitlines()]
for f in sorted(here.glob('*.txt')):
    head=[l.split(None,1) for l in f.read_text().split('\n\n')[0].splitlines() if l and not l.startswith('#')]
    d=dict(head); days={k:d[k] for k in('from','until') if k in d}
    names[f.stem]={}
    sure.append({'airline':d['airline'],'type':d['type'],**({'tail':d['tail']} if 'tail' in d else {}),**days,'same':True,'to':f.stem})
    by.setdefault((d['airline'],d['type']),[]).append((d.get('from',''),d.get('until','9'),f.stem))
    near+=[dict(zip(('airline','type'),v.split()),to=f.stem) for k,v in head if k=='near']
# Who took over the planes of another.
HEIRS={'AZ':'AZA'}
def nearest(air,of,to):
    """One after the other, each until the next begins."""
    all_=sorted(by[(air,of)]); out=[]
    for i,(a,z,n) in enumerate(all_):
        days={}
        if i: days['from']=a
        if i+1<len(all_):
            if all_[i+1][0]==a: continue
            days['until']=str(datetime.date.fromisoformat(all_[i+1][0])-datetime.timedelta(1))
        out.append({'airline':air,'type':to,**days,'to':n})
    return out
for air,t in sorted(by): near+=nearest(air,t,t)
for air in sorted({a for a,_ in by}):
    for to,*sisters in SISTERS:
        of=next((s for s in sisters if (air,s) in by),None)
        if of and (air,to) not in by: near+=nearest(air,of,to)
for heir,of in HEIRS.items(): near+=[{**l,'airline':heir} for l in near if l['airline']==of and (heir,l['type']) not in by]
links=sure+near
(here/'index.json').write_text('{\n "pictures": {\n'+',\n'.join(f'  {json.dumps(k)}: {json.dumps(v)}' for k,v in names.items())+'\n },\n "links": ['+','.join('\n  '+json.dumps(l) for l in links)+'\n ]\n}\n')
print(len(names),'layouts,',len(sure),'sure and',len(near),'near links')
