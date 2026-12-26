"""Ryanair's 737-800s into work/planes/ready. For each: day of the photo, the days it is proven for, and what the photo shows. Outside those days it is linked as similar."""
import json,pathlib,re,shutil,sys; import ryanair_free as F
R=pathlib.Path(__file__).resolve().parents[1]/'ready'; shutil.rmtree(R,ignore_errors=True); R.mkdir()
OLD='2019-06-01'   # Malta Air and its 9H- tail numbers began in June 2019.
REFIT='2023-01-22'  # EI-DLY was the first with double wing tips, 23 January 2023.
T={'9H-QAD':('2022-11-10',OLD,REFIT,'plain, with the name'),'9H-QAI':('2020-08-06',OLD,REFIT,'plain, with the name'),'9H-QCB':('2023-11-20',OLD,'2023-11-20','plain, with the name'),
'9H-QCR':('2024-04-12',OLD,'2025-05-23','plain, with the name'),'9H-QDD':('2020-08-08',OLD,REFIT,'plain, with the name'),'9H-QDI':('2026-10-05',OLD,'2026-10-05','plain, with the name'),
'9H-QDK':('2026-05-31',OLD,'2026-05-31','plain, with the name'),'9H-QES':('2026-04-18',OLD,'2026-04-18','plain, with the name'),'9H-QEI':('2024-04-29',OLD,'2024-07-14','plain, with the name'),
'9H-QBF':('2026-05-15','2026-05-15',None,'double'),'EI-DCO':('2025-07-25','2025-07-25','2025-07-25','plain, with the name'),'EI-DHF':('2026-10-01','2026-10-01',None,'double'),
'EI-DWM':('2012-03-21','2009-12-06','2012-03-21','plain, with the name'),'EI-DPV':('2022-08-15','2022-08-15','2022-08-15','plain, with a yellow stripe'),'EI-DWW':('2026-10-19','2026-10-19',None,'double'),'EI-DWY':('2020-06-06','2020-01-01',REFIT,'plain, with the name'),
'EI-EFG':('2023-09-25','2023-09-25','2023-09-25','plain, with the name'),'EI-ENF':('2025-03-12','2025-03-12',None,'double'),'EI-ENG':('2025-04-14','2025-01-03','2025-04-14','plain, with the name'),
'EI-FTH':('2017-08-12','2017-08-12',REFIT,'plain, with the name'),'SP-RKI':('2025-05-15','2023-05-01','2025-05-15','plain, with the name'),'SP-RKL':('2024-07-21','2022-08-02','2024-07-21','plain, with the name'),'SP-RSF':('2025-10-16','2019-02-14','2025-10-16','plain, with the name')}
SRC=["Shape: Boeing 737-800 v1.0 by Julien Scavini, https://commons.wikimedia.org/wiki/File:Boeing_737-800_v1.0.png, CC BY-SA 3.0"]
def out(name,s,who,d):
    i=s.index('<defs>'); s=s[:i]+f'<desc>{who} Shape after "Boeing 737-800 v1.0" by Julien Scavini, Wikimedia Commons, changed: parts lifted out, coloured, livery added. This picture is under CC BY-SA 3.0.</desc>'+s[i:]
    (R/f'{name}.svg').write_text(s); (R/f'{name}.json').write_text(json.dumps({"airline":"FR","type":"B738","size":[1600,480],**d,"licence":"CC BY-SA 3.0"},indent=1))
for t in sys.argv[1:] or T:
    day,a,b,tip=T[t]
    out(f'{t}-{day}',F.draw(t),f'{t}.',{"from":a,"until":b,"for":False,"near":[{"tail":t}],"sources":SRC+["Livery: measured on a photo of SP-RSF, 16 October 2025, left side",f"Wing tips: {tip}, on a photo of {t}, {day}, Wikimedia Commons" if t!="9H-QDD" else "Wing tips: the photo of 8 August 2020 does not show them; plain, for the first double ones came in January 2023, and with the name, as on its sisters"],"notes":"Landing gear and cargo doors of the drawing left out. Outside the days given, the wing tips are not known for sure."})
if not sys.argv[1:]:
    s=F.draw('EI-FTH',plain=True); assert 'id="tail"' not in s
    out('like-FR-B738',s,'Ryanair Boeing 737-800, no particular plane.',{"from":None,"until":None,"for":True,"sources":SRC+["Livery: as SP-RSF, without its tail number and flag"],"notes":"Stands for planes of this airline and type that have no picture of their own."})
print(len(list(R.glob('*.svg'))))
