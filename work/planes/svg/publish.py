"""Puts the finished Alitalia A319s, with their source and licence, into work/planes/ready for planes/index.py."""
import json,pathlib,shutil
W=pathlib.Path(__file__).resolve().parents[1]; R=W/'ready'; shutil.rmtree(R,ignore_errors=True); R.mkdir()
for reg,day,photo in (('EI-IMG','2018-05-22','EI-IMG at Heathrow, 22 May 2018'),('EI-IME','2019-12-08','EI-IME at Frankfurt, 8 December 2019 (its right side: a name on the left is not known)'),('EI-IMJ','2021-09-27','EI-IMJ at Heathrow, 27 September 2021')):
    s=(W/f'gen/{reg}.svg').read_text(); i=s.index('<defs>')
    s=s[:i]+f'<desc>{reg}. Shape after "Airbus A319 v1.0" by Julien Scavini, Wikimedia Commons, changed: parts lifted out, coloured, livery added. This picture is under CC BY-SA 3.0.</desc>'+s[i:]
    (R/f'{reg}-{day}.svg').write_text(s)
    (R/f'{reg}-{day}.json').write_text(json.dumps({"airline":"AZ","type":"A319","size":[1373,490],"from":day,"until":None,"for":False,"licence":"CC BY-SA 3.0","sources":["Shape: Airbus A319 v1.0 by Julien Scavini, https://commons.wikimedia.org/wiki/File:Airbus_A319_v1.0.png, CC BY-SA 3.0","Livery: photo of "+photo+"; colours and places measured on EI-IMG"],"notes":"Landing gear and cargo doors of the drawing left out."},indent=1))
