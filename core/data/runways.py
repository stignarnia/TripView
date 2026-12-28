"""python3 -I runways.py <folder with airports.csv and runways.csv of OurAirports>: adds to each runway in about.tsv where it lies:
`01L/19R:3600@x,y,x,y`, both ends in metres east and north of the middle of the airport's runways, the end of the first name first.
Only where the two ends are as far apart as the runway is long. The files: https://davidmegginson.github.io/ourairports-data/"""
import csv,math,pathlib,sys
folder=pathlib.Path(sys.argv[1]); here=pathlib.Path(__file__).parent/'about.tsv'
by_icao,by_iata,of={},{},{}
for r in csv.DictReader(open(folder/'airports.csv',encoding='utf-8')):
    by_icao[r['ident']]=r['ident']
    for k in('icao_code','gps_code'):
        if r.get(k): by_icao.setdefault(r[k],r['ident'])
    if r['iata_code'] and r['type']!='closed': by_iata.setdefault(r['iata_code'],r['ident'])
for r in csv.DictReader(open(folder/'runways.csv',encoding='utf-8')):
    if r['closed']!='1': of.setdefault(r['airport_ident'],[]).append(r)
def number(v):
    try: return float(v)
    except ValueError: return None
out=[]; n=placed=0
for l in here.read_text().splitlines():
    code,icao,high,ways=l.split('\t'); ways=[w.split('@')[0].split(':') for w in ways.split()]; at={}
    for r in of.get(by_iata.get(code) or by_icao.get(icao),[]):
        p=[number(r[k]) for k in('le_longitude_deg','le_latitude_deg','he_longitude_deg','he_latitude_deg')]
        if None not in p: at[r['le_ident']+'/'+r['he_ident']]=p
    ends=[p for w,_ in ways if (p:=at.get(w))]
    if ends:
        lon=sum(p[0]+p[2] for p in ends)/2/len(ends); lat=sum(p[1]+p[3] for p in ends)/2/len(ends); k=111195
        x=lambda v:round((v-lon)*k*math.cos(math.radians(lat))); y=lambda v:round((v-lat)*k)
    text=[]
    for w,m in ways:
        n+=1; p=at.get(w); t=f'{w}:{m}'
        if p:
            q=(x(p[0]),y(p[1]),x(p[2]),y(p[3])); d=math.hypot(q[2]-q[0],q[3]-q[1])
            # A name says where it points, within some 25 degrees for what is magnetic there.
            says=w[:2]; turn=abs((math.degrees(math.atan2(q[2]-q[0],q[3]-q[1]))-int(says)*10+180)%360-180) if says.isdigit() else 0
            if abs(d/int(m)-1)<0.2 and turn<45 and max(map(abs,q))<15000: t+='@'+','.join(map(str,q)); placed+=1
        text.append(t)
    out.append('\t'.join((code,icao,high,' '.join(text))))
here.write_text('\n'.join(out)+'\n'); print(n,'runways,',placed,'with their place')
