"""ready.py <tail> <day> <type> <airline> <livery photo>: names source and licence, and puts the plane into work/planes/ready."""
import json,pathlib,shutil,sys
W=pathlib.Path(__file__).resolve().parents[1]; R=W/'ready'; shutil.rmtree(R,ignore_errors=True); R.mkdir(); reg,day,ty,al,photo=sys.argv[1:6]
s=(W/f'gen/{sys.argv[6] if len(sys.argv)>6 else reg}.svg').read_text(); i=s.index('<defs>'); k=f'Airbus {ty} v1.0' if ty[0]=='A' else f'Boeing 737-{ty} v1.0'
s=s[:i]+f'<desc>{reg}. Shape after "{k}" by Julien Scavini, Wikimedia Commons, changed: parts lifted out, coloured, livery added. This picture is under CC BY-SA 3.0.</desc>'+s[i:]
(R/f'{reg}-{day}.svg').write_text(s); v=s[s.index('viewBox="')+9:].split('"')[0].split()
(R/f'{reg}-{day}.json').write_text(json.dumps({"airline":al,"type":ty,"size":[int(v[2]),int(v[3])],"from":day,"until":None,"for":False,"licence":"CC BY-SA 3.0","sources":[f"Shape: {k} by Julien Scavini, https://commons.wikimedia.org/wiki/File:{k.replace(' ','_')}.png, CC BY-SA 3.0","Livery: "+photo],"notes":"Landing gear and cargo doors of the drawing left out."},indent=1))
