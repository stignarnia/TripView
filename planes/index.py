"""Takes finished planes (an SVG and its .json, side by side) into this folder, and writes index.json from what is here.
python3 -I index.py [folder with finished planes]
<name>.json: airline, type, size, from, until, sources, notes; "for": true if it also stands for flights of that airline, type and time whose tail number is not known.
"near": days (and tail number) for which it is only similar, such as before a new mark was put on."""
import json, pathlib, re, shutil, sys
here=pathlib.Path(__file__).parent; about=here/'about'; about.mkdir(exist_ok=True)
for f in sorted(pathlib.Path(sys.argv[1]).glob('*.svg')) if len(sys.argv)>1 else []:
    shutil.copy(f,here/f.name); shutil.copy(f.with_suffix('.json'),about/(f.stem+'.json'))
pictures,links={},[]
for f in sorted(here.glob('*.svg')):
    d=json.loads((about/(f.stem+'.json')).read_text()); s=f.read_text()
    box=[float(v) for v in re.search(r'viewBox="([^"]+)"',s)[1].split()]
    days={k:d[k] for k in('from','until') if d.get(k)}
    pictures[f.stem]={'size':box[2:],**days}
    for n in d.get('near',[]): links.append({**n,'to':f.stem})
    if d.get('for'): links.append({'airline':d['airline'],'type':d['type'],**days,'to':f.stem})
(here/'index.json').write_text('{\n "pictures": {\n'+',\n'.join(f'  {json.dumps(k)}: {json.dumps(v)}' for k,v in pictures.items())+'\n },\n "links": ['+','.join('\n  '+json.dumps(l) for l in links)+('\n ' if links else '')+']\n}\n')
print(len(pictures),'pictures,',len(links),'links')
