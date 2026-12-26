"""Puts finished planes into work/planes/ready, with source, licence and the days they are proven for."""
import json,pathlib,re,shutil
R=pathlib.Path(__file__).resolve().parents[1]/'ready'
def start(): shutil.rmtree(R,ignore_errors=True); R.mkdir()
def put(name,s,airline,ty,drawing,livery,since=None,until=None,every=False,near=(),also='',lic='3.0',notes='Landing gear and cargo doors of the drawing left out.'):
    i=s.index('<defs>'); s=s[:i]+f'<desc>{name}. Shape after "{drawing}" by Julien Scavini, Wikimedia Commons, changed: parts lifted out, coloured, livery added.{" "+also if also else ""} This picture is under CC BY-SA {lic}.</desc>'+s[i:]
    b=[float(v) for v in re.search(r'viewBox="([^"]+)',s)[1].split()]; (R/f'{name}.svg').write_text(s)
    d={"airline":airline,"type":ty,"size":b[2:],"from":since,"until":until,"for":every,"licence":f"CC BY-SA {lic}","sources":[f"Shape: {drawing} by Julien Scavini, https://commons.wikimedia.org/wiki/File:{drawing.replace(' ','_')}.png, CC BY-SA 3.0","Livery: "+livery]+([also] if also else []),"notes":notes}
    if near: d["near"]=list(near)
    (R/f'{name}.json').write_text(json.dumps(d,indent=1))
