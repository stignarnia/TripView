"""The same planes without tail number and name, for flights whose own plane has no picture: they stand for an airline and a type. Into work/planes/ready."""
import re,json,shutil,pathlib,sys
sys.argv=sys.argv[:1]; import ita_free as I, alitalia_free as B, a319_free as P, alitalia as L
R=pathlib.Path(__file__).resolve().parents[1]/'ready'; shutil.rmtree(R,ignore_errors=True); R.mkdir()
for m in (I,B): m.NAMES.clear()
I.SKYTEAM=()
def bare(s,n):
    s,a=re.subn(r'<clipPath id="k\d"><path d="[^"]*"/></clipPath><g[^>]*><g clip-path="url\(#k\d\)"[^>]*>(?:<path [^>]*/>)*</g></g>','',s)
    s,b=re.subn(r'<clipPath id="[tu]"><path d="[^"]*"/></clipPath><path [^>]*/>','',s); assert a+b==n and 'id="tail"' not in s,(a,b); return s
def out(name,s,al,ty,since,until,like):
    i=s.index('<defs>'); s=s[:i]+f'<desc>{al} {ty}, no particular plane. Shape after "Airbus {ty} v1.0" by Julien Scavini, Wikimedia Commons, changed: parts lifted out, coloured, livery added. This picture is under CC BY-SA 3.0.</desc>'+s[i:]
    (R/f'{name}.svg').write_text(s); v=re.search(r'viewBox="([^"]+)',s)[1].split()
    (R/f'{name}.json').write_text(json.dumps({"airline":al,"type":ty,"size":[int(v[2]),int(v[3])],"from":since,"until":until,"for":True,"licence":"CC BY-SA 3.0","sources":[f"Shape: Airbus {ty} v1.0 by Julien Scavini, https://commons.wikimedia.org/wiki/File:Airbus_{ty}_v1.0.png, CC BY-SA 3.0",f"Livery: as {like}, without its tail number and name"],"notes":"Stands for planes of this airline and type that have no picture of their own."},indent=1))
out('like-AZ-A319',bare(I.draw('EI-IMX'),2),'AZ','A319','2022-01-01',None,'EI-IMX')
out('like-AZ-A320',bare(I.draw('EI-DTN'),2),'AZ','A320','2022-01-01',None,'EI-DTN')
out('like-AZA-A319',bare(P.draw('EI-IME'),2),'AZA','A319','2015-06-04','2021-10-14','EI-IME')
out('like-AZA-A320',bare(B.draw('EI-DTN'),2),'AZA','A320','2015-06-04','2021-10-14','EI-DTN')
import easyjet_free as J
def ej(r):
    s=bare(J.draw(r),1); return s
out('like-U2-A319',ej('OE-LQQ'),'U2','A319','2016-01-01',None,'OE-LQQ')
out('like-U2-A320',ej('OE-IDD'),'U2','A320','2016-01-01',None,'OE-IDD')
print(sorted(f.name for f in R.iterdir()))
