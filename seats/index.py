"""Writes index.json from the layouts in this folder. The app reads it with the same code as that of planes/ (app/src/planes.rs)."""
import json, pathlib
here=pathlib.Path(__file__).parent; names,links={},[]
for f in sorted(here.glob('*.txt')):
    head=[l.split(None,1) for l in f.read_text().split('\n\n')[0].splitlines() if not l.startswith('#')]
    d=dict(head); days={k:d[k] for k in('from','until') if k in d}
    names[f.stem]={}
    links.append({'airline':d['airline'],'type':d['type'],**days,'same':True,'to':f.stem})
    links+=[dict(zip(('airline','type'),v.split()),to=f.stem) for k,v in head if k=='near']
# What holds for the very layout comes before what is only near.
links.sort(key=lambda l:not l.get('same'))
(here/'index.json').write_text('{\n "pictures": {\n'+',\n'.join(f'  {json.dumps(k)}: {json.dumps(v)}' for k,v in names.items())+'\n },\n "links": ['+','.join('\n  '+json.dumps(l) for l in links)+'\n ]\n}\n')
print(len(names),'layouts,',len(links),'links')
