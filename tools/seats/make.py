"""python3 -I make.py <folder of saved pages> <seats/>: writes a layout for each that can be read, and says which cannot. Layouts written by hand stay.
The folder is what common.py and rest.py make, work/seatguru/dump: <airline>__<plane>.json with the times a layout was seen, and beside it the pages and drawings."""
import glob,gzip,html,json,pathlib,re,sys
from collections import Counter
from multiprocessing import Pool
from statistics import median
sys.path.insert(0,str(pathlib.Path(__file__).parent)); import read
# As SeatGuru wrote them in its addresses. Alitalia is AZA in the app, for AZ is ITA Airways today.
AIRLINES=dict(p.split('=') for p in '''Aegean_Airlines=A3 Aer_Lingus=EI Aeroflot_Russian_Airlines=SU Aerolineas_Argentinas=AR AeroMexico=AM Air_Arabia=G9 Air_Astana=KC Air_Austral=UU Air_Baltic=BT
Air_Belgium=KF Air_Berlin=AB Air_Canada=AC Air_Caraibes=TX Air_China=CA Air_Corsica=XK Air_Dolomiti=EN Air_Europa=UX Air_France=AF Air_India=AI Air_India_Express=IX Air_Macau=NX Air_Malta=KM Air_Mauritius=MK
Air_Namibia=SW Air_New_Zealand=NZ Air_North=4N Air_Seoul=RS Air_Serbia=JU Air_Tahiti_Nui=TN Air_Transat=TS Air_Vanuatu=NF Air_Asia=AK AirAsia_X=D7 Aircalin=SB Alaska_Airlines=AS Alitalia_Airlines=AZA Allegiant_Air=G4
American_Airlines=AA ANA=NH Asiana=OZ Austrian_Airlines=OS Avianca=AV Azerbaijan_Airlines=J2 Azores_Airlines=S4 Azul_Airlines=AD Bamboo_Airways=QH Bangkok_Airways=PG British_Airways=BA Brussels_Airlines=SN
Caribbean_Airlines=BW Dragonair=KA Cathay_Pacific_Airways=CX Cayman_Airways=KX Cebu_Pacific=5J China_Airlines=CI China_Eastern=MU China_Southern=CZ Condor_Flugdienst=DE Copa_Airlines=CM Croatia_Airlines=OU
Czech_Airlines=OK Delta_Airlines=DL EasyJet_Airlines=U2 Edelweiss=WK Egyptair=MS El_Al=LY Emirates_Airlines=EK Ethiopian_Airlines=ET Etihad_Airways=EY Eurowings_Airlines=EW Eva_Airways=BR Fiji_Airways=FJ
Finnair=AY flydubai=FZ FlyOne=5F French_bee_Airlines=BF Frontier_Airlines=F9 Garuda_Indonesia=GA GOL=G3 Gulf_Air=GF Hainan_Airlines=HU Hawaiian_Airlines=HA Helvetic_Airways=2L Hong_Kong_Express=UO
Hong_Kong_Airlines=HX Iberia=IB Icelandair=FI IndiGo=6E Interjet=4O Japan_Airlines=JL Jeju_Air=7C Jet2com=LS JetBlue_Airways=B6 Jetstar=JQ Jin_Air=LJ Kenya_Airways=KQ KLM=KL Korean_Air=KE Comair_Limited=MN
La_Compagnie=B0 LATAM_Chile=LA Lion_Air=JT LOT_Polish_Airlines=LO Lufthansa=LH Luxair=LG Malaysia_Airlines=MH Mango=JE Middle_East_Airlines=ME Nok_Air=DD Nordwind_Airlines=N4 Norwegian_Air_Shuttle=DY
Djibouti_Air=D8 Norwegian_Air_Sweden=D8 Norwegian_Air_UK=DI Oman_Air=WY Pakistan_International=PK Peach=MM Pegasus_Airlines=PC Philippine_Airlines=PR Porter_Airlines=PD Qantas_Airways=QF Qatar_Airways=QR
Regional_Express=ZL Rossiya=FV Royal_Air_Maroc=AT Royal_Brunei=BI Royal_Jordanian=RJ RwandAir=WB Ryanair=FR S7=S7 SAS_Airlines=SK Saudia=SV Scoot_Airlines=TR Shanghai_Airlines=FM SilkAir=MI Silver_Airways=3M
Singapore_Air=SQ South_African_Airways=SA Southwest_Airlines=WN SpiceJet=SG Spirit_Airlines=NK Spring_Airlines=9C Spring_Japan_Airlines=IJ SriLankan_Airlines=UL Sun_Country=SY Sunclass_Airlines=DK
Sunwing_Airlines=WG Swiss_Airlines=LX Swoop_Airlines=WO TAAG_Angola_Airlines=DT Taca_International_Airlines=TA TAP_Portugal=TP Thai_Airways=TG Tigerair_Australia=TT Transavia_Airlines=HV Thomson_Airways=BY
TUIfly=X3 Tunisair=TU Turkish_Airlines=TK Ukraine_International_Airlines=PS United_Airlines=UA Ural_Airlines=U6 UTair_Aviation=UT Uzbekistan_Airlines=HY Vietnam_Airlines=VN Virgin_Atlantic_Airways=VS
Virgin_Australia=VA Vistara=UK Viva_Aerobus=VB Volaris=Y4 Volotea=V7 Vueling_Airlines=VY Westjet=WS Wizzair=W6 Xiamen_Airlines=MF
ATA_Airlines=TZ Adria_Airways=JP Aerolineas=AR AirTran_Airways=FL Air_Jamaica=JM Air_Pacific=FJ All_Nippon_Airways=NH Aloha_Airlines=AQ America_West_Airlines=HP Asiana_Airlines=OZ Atlasjet=KK Avianca_Brasil=O6
BMI=BD Cambodia_Angkor_Air=K6 Cape_Air=9K Cathay_Pacific=CX Citilink=QG CityJet=WX Click_Mexicana=QA Continental_Airlines=CO Corsair=SS Cubana_de_Aviacion=CU Delta=DL Emirates=EK Ethiad_Airlines=EY Flybe=BE
Germanwings=4U Go_Airlines=G8 Hi_Fly=5K Iberia_Airlines=IB Independence_Air=DH Jet_Airways=9W Jetstar_Airways=JQ Jetstar_Asia=3K Kingfisher_Airlines=IT LAN_Airlines=LA LATAM_Airlines=LA LATAM_Brasil=JJ
Meridiana_Airlines=IG Mexicana_Airlines=MX Midwest_Airlines=YX Monarch_Airlines=ZB Neos=NO Nordwind=N4 Northwest_Airlines=NW Norwegian=DY Olympic_Air=OA Peach_Aviation=MM Primera_Air=PF Qantas=QF
SATA_International=S4 Saudia_Airlines=SV Scoot=TR Shenzhen_Airlines=ZH Singapore_Airlines=SQ SmartWings=QS Southwest=WN Sri_Lankan_Airlines=UL Starlux_Airlines=JX Sun_Country_Airlines=SY Swiss=LX Thomas_Cook_Airlines=MT
Tiger_Airways=TR US_Airways=US Virgin_America=VX WOW_Air=WW bmi_regional=BM etihad=EY flyNIKI=HG silk_air=MI easyJet_Airlines=U2 TAM_Airlines=JJ Vanilla_Air=JW America_Airlines=AA'''.split())
TYPES=[(r'A220-?100|CS-?100','BCS1'),(r'A220-?300|CS-?300','BCS3'),(r'A310','A310'),(r'A300-?600','A306'),(r'MD-?11','MD11'),(r'DC-?9-?50','DC95'),(r'EMB.?120','E120'),(r'(?:Q|Dash.?8.*)100','DH8A'),(r'(?:Q|Dash.?8.*)200','DH8B'),(r'DHC-?6|Twin Otter','DHC6'),(r'(?:Beech|Beechcraft) ?1900','B190'),(r'RJ-?100\b(?=.*Avro)|Avro.*100','RJ1H'),(r'HS ?748','A748'),(r'IL ?-?96','IL96'),(r'A318','A318'),(r'A319 ?neo','A19N'),(r'A319','A319'),(r'A320.?neo','A20N'),(r'A320','A320'),(r'A321.?(?:neo|LR|XLR)','A21N'),(r'A321','A321'),
(r'A330-?200','A332'),(r'(?:A|Airbus )330-?300','A333'),(r'A330-?800','A338'),(r'A330-?900|A330.?neo','A339'),(r'A340-?200','A342'),(r'A340-?300','A343'),(r'A340-?500','A345'),(r'A340-?600','A346'),(r'A350-?900','A359'),(r'A350-?1000','A35K'),(r'A380','A388'),
(r'717','B712'),(r'737 ?-?MAX ?-?8|737-8 ?MAX|737-?MAX8','B38M'),(r'737 ?-?MAX ?-?9|737-9 ?MAX','B39M'),(r'737-?300','B733'),(r'737-?400','B734'),(r'737-?500','B735'),(r'737-?600','B736'),(r'737-?700','B737'),(r'737-?800','B738'),(r'737-?900','B739'),
(r'747-?400','B744'),(r'747-?8','B748'),(r'757-?200','B752'),(r'757-?300','B753'),(r'767-?200','B762'),(r'767-?3\d\d','B763'),(r'767-?400','B764'),(r'777-?200 ?LR','B77L'),(r'777-?200','B772'),(r'777-?300 ?ER','B77W'),(r'777-?300','B773'),
(r'787-?8','B788'),(r'787-?9','B789'),(r'787-?10','B78X'),(r'ATR.?42-?[23]00','AT43'),(r'(?:ATR|Alenia).?42-?500','AT45'),(r'ATR.?42-?600','AT46'),(r'ATR.?72-?[2]\d\d','AT72'),(r'(?:ATR|Alenia).?72-?500','AT75'),(r'ATR.?72-?600','AT76'),
(r'CRJ.?[12]00','CRJ2'),(r'CRJ.?(?:7\d\d|550)','CRJ7'),(r'CRJ.?900','CRJ9'),(r'CRJ.?1000','CRJX'),(r'(?:Q|Dash.?8.*)400','DH8D'),(r'(?:Q|Dash.?8.*)300','DH8C'),(r'E(?:RJ|MB|mbraer)?[ -]*170','E170'),(r'E(?:RJ|MB|mbraer)?[ -]*175','E75S'),
(r'E(?:RJ|MB|mbraer)?[ -]*190-?E2','E290'),(r'E(?:RJ|MB|mbraer)?[ -]*195-?E2','E295'),(r'E(?:RJ|MB|mbraer)?[ -]*190','E190'),(r'E(?:RJ|MB|mbraer)?[ -]*195','E195'),(r'E(?:RJ|MB|mbraer)?[ -]*1(?:35|40)','E135'),(r'E(?:RJ|MB|mbraer)?[ -]*145','E145'),
(r'MD-?82','MD82'),(r'MD-?83','MD83'),(r'MD-?88','MD88'),(r'MD-?90','MD90'),(r'Avro.*85|RJ-?85','RJ85'),(r'Fokker F-?100','F100'),(r'F(?:okker|okker F)?.?50\b','F50'),(r'Fokker.?70','F70'),(r'Fokker.?100','F100'),(r'Superjet|SSJ','SU95'),(r'Saab.?340','SF34'),(r'Dash.?8','')]
# Those with two aisles.
WIDE='A332 A333 A338 A339 A342 A343 A345 A346 A359 A35K A388 B744 B748 B762 B763 B764 B772 B77L B773 B77W B788 B789 B78X'.split()
def kind(name):
    # The more exact name first: "A330-900" is no "A330", and an E2 no E190.
    for r,t in sorted(TYPES,key=lambda x:x[1] not in('E290','E295')):
        if re.search(r,name,re.I): return t or None
def named(page):
    x=html.unescape(re.sub(r'\s+',' ',re.sub('<[^>]+>',' ',re.sub(r'<(script|style).*?</\1>','',page,flags=re.S)))); m=re.search(r'> Planes & Seat Maps > (.{4,60}?)(?:\(| Overview| Seat Maps)',x)
    return m[1].strip() if m else ''
def day(t): return f'{t[:4]}-{t[4:6]}-{t[6:8]}'
def told(lines):
    """Every seat the lines speak of, as the app reads them."""
    out=[]
    for l in lines:
        if m:=re.match(r'(\d+)(?:-(\d+))? ',l): out+=[f'{n}{c}' for n in range(int(m[1]),int(m[2] or m[1])+1) for g in l.split()[1:] if g.split(':')[0] not in('more','dark','exit') for c in g if c.isupper()]
    return out
def planes(f):
    folder=pathlib.Path(f).parent; good,bad=[],[]
    air,plane=f.split('/')[-1][:-5].split('__',1); code=next((c for n,c in AIRLINES.items() if n.lower()==air.lower()),None); d=json.load(open(f))
    kept='Common Crawl' if d.get('by')=='common crawl' else 'the Internet Archive'
    for r in d.get('runs',[]):
        if len(r['seats'])<8: bad.append('fewer than 8 seats'); continue
        if not code: bad.append('airline '+air); continue
        page=gzip.open(f"{f[:-5]}__{r['until']}.html.gz").read().decode(errors='ignore'); name=named(page) or plane.replace('_',' ')
        t=kind(name) or kind(plane.replace('_',' '))
        if not t: bad.append('type '+name); continue
        try: lines,wing,unsure=read.layout(page,r.get('picture') and str(folder/pathlib.Path(r['picture']).name),2 if t in WIDE else 1,t in('A388','B744','B748'))
        except Exception as e: bad.append(f'{air} {plane}: {e!r}'); continue
        if len(held:=told(lines))!=len(r['seats']) or len(set(held))!=len(held): bad.append(f'{air} {plane}: SeatGuru has a seat in the wrong place'); continue
        good.append(((code,t),(r['from'],r['until'],len(r['seats']),lines,wing,air,plane,name,'picture' in r,kept)))
    return good,bad
if __name__=='__main__':
    folder,to=sys.argv[1],pathlib.Path(sys.argv[2]); lacks=Counter(); made={}
    hand={f.name for f in to.glob('*.txt') if 'by hand' in f.read_text().split('\n\n')[0]}
    # Each page by itself, on all processors.
    with Pool() as pool: got=pool.map(planes,sorted(glob.glob(folder+'/*.json')),20)
    for good,bad in got:
        lacks.update(bad)
        for k,x in good: made.setdefault(k,[]).append(x)
    # Some pages only speak of a few seats, and are no map. The fewest of a real one is a quarter of what is usual for the type: the 32 of British Airways' A318.
    usual={t:median(x[2] for k,v in made.items() if k[1]==t for x in v) for t in {k[1] for k in made}}
    for k,v in list(made.items()):
        whole=[x for x in v if x[2]>=usual[k[1]]/5]; lacks['only some of the seats']+=len(v)-len(whole)
        if whole: made[k]=whole
        else: del made[k]
    for f in to.glob('*.txt'):
        if f.name not in hand: f.unlink()
    n=0
    for (code,t),all_ in sorted(made.items()):
        # The same cabin under two addresses is one.
        one={}
        for x in sorted(all_,key=lambda x:(not x[8],x[0])):
            k=frozenset(re.sub(r'^(?:class|deck|exit|[wcgaley \-]+$).*','',l) for l in x[3])
            if k in one: y=one[k]; one[k]=(min(x[0],y[0]),max(x[1],y[1]))+y[2:]
            else: one[k]=x
        for i,x in enumerate(sorted(one.values(),key=lambda x:(-int(x[1][:4]),-x[2]))):
            name=f"{code}-{t}{f'-{i+1}' if i else ''}.txt"
            if name in hand: continue
            (to/name).write_text(f"# {x[7]}: {x[2]} seats\nairline {code}\ntype {t}\nfrom {day(x[0])}\nuntil {day(x[1])}\n"+(f'wing {x[4][0]}-{x[4][1]}\n' if x[4] else '')+f"source seatguru.com/airlines/{x[5]}/{x[6]}.php, as {x[9]} kept it\n\n"+'\n'.join(x[3])+'\n'); n+=1
    print(n,'layouts for',len(made),'planes'); [print('left out:',c,k) for k,c in lacks.most_common()]
