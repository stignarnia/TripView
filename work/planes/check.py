"""Refuses what is not a native drawing. python3 -I check.py [folder]"""
import json, pathlib, re, sys, xml.dom.minidom as x
bad=0
for f in sorted(pathlib.Path(sys.argv[1] if len(sys.argv)>1 else 'done').glob('*.svg')):
    s=f.read_text(); w=[]
    try: x.parseString(s)
    except Exception as e: w.append(f'not valid: {e}')
    w+=[f'has {t}' for t in('<image','<filter','<text','<foreignObject','data:') if t in s]
    if len(s)>150_000: w.append('too large')
    if not re.search(r'viewBox=',s): w.append('no viewBox')
    if 'id="tail"' not in s: w.append('no <g id="tail">')
    if 'evenodd' not in s: w.append('no evenodd: are the holes of the letters open?')
    if not re.fullmatch(r'.+-\d{4}-\d\d-\d\d',f.stem): w.append('name is not tail number and date')
    j=f.with_suffix('.json')
    if not j.exists(): w.append('no json')
    else:
        d=json.loads(j.read_text()); w+=[f'json without {k}' for k in('airline','type','size','from','until','sources','notes') if k not in d]
    if not f.with_name(f.stem+'.check.png').exists(): w.append('no check.png')
    print(f.stem,'; '.join(w) or 'ok'); bad+=bool(w)
sys.exit(bad>0)
