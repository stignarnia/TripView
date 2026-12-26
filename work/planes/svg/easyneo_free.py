"""easyJet's A320neo with the NEO artwork: measured on OE-LSN, 5 May 2023, left side, the same as OE-LSV, 2 May 2024 and 3 August 2026, right side."""
import math
from kit import *
import easyjet as J
PLANES={'OE-LSV':'A320ws'}; GREY='#7c8287'
at=lambda u,v:(1097+(u-1425)*.1902,57+(v-988)*.1902)          # The side of the hull, by the windows.
nose=lambda u,v:(129.600+(u-425)*.1300,90.500+(v-2023)*.1143)   # The small one below the cockpit.
def path(d,m): return re.sub(r'(-?[\d.]+),(-?[\d.]+)',lambda k:'%.2f,%.2f'%m(float(k[1]),float(k[2])),d)
# One of the 18 gaps between the blades, from the wheel unrolled: how far out, and its two edges in degrees.
R=(.2875,.31,.375,.45,.575,.70,.825,.925,.985); A=(7,7.8,10,11,12.6,12.4,9.6,7.6,7.4); B=(17,19.8,21.4,21,17,14.4,11,8.8,8.6)
def wheel(m,x,y,rx,ry):
    p=lambda r,a:'%.2f,%.2f'%m(x+rx*r*math.cos(math.radians(a+2.6)),y-ry*r*math.sin(math.radians(a+2.6)))
    fine=np.linspace(R[0],R[-1],24); a,b=(np.interp(fine,R,e) for e in (A,B)); a,b=(N.gaussian_filter1d(e,1,mode='nearest') for e in (a,b)); d=[]
    for k in range(18):
        t=20*k; lo,hi=b[0]+t,a[0]+t+20; out0,out1=b[-1]+t,a[-1]+t+20
        d+=[p(r,q+t) for r,q in zip(fine,b)]+[p(.985,out0+(out1-out0)*i/6) for i in range(1,6)]+[p(r,q+t+20) for r,q in zip(fine[::-1],a[::-1])]+[p(R[0],hi+(b[0]+t+20-hi)*i/3) for i in (1,2)]
    return f'<path d="M{"L".join(d)}z" fill="{GREY}"/>'
def ring(m,x,y,rx,ry,w,a0,a1):
    p=lambda a:'%.2f,%.2f'%m(x+rx*math.cos(math.radians(a)),y-ry*math.sin(math.radians(a))); n=60
    return f'<path d="M{"L".join(p(a0+(a1-a0)*i/n) for i in range(n+1))}" fill="none" stroke="{GREY}" stroke-width="{w}"/>'
line=lambda d,m,w,c=GREY:f'<path d="{path(d,m)}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
def art():
    o=line('M137,1180C155,1090 200,950 270,790C325,915 445,1145 503,1263C520,1180 560,1010 623,845',at,9.3)+line('M977,911L700,858C668,925 640,1030 587,1288L877,1346M650,1064L866,1115',at,8.2)
    return '<g id="neo-art">'+o+ring(at,1122,1165,248,228,9,154,-182)+wheel(at,1122,1172,205,195)+line('M1144,1210L1120,1210L1101,1193L1101,1172L1116,1158L1134,1165L1135,1182L1123,1186'.replace('L1120,1210L1101,1193L1101,1172L1116,1158L1134,1165L1135,1182L1123,1186','C1115,1214 1099,1196 1099,1178C1099,1164 1111,1156 1121,1158C1135,1161 1139,1174 1133,1182C1129,1187 1122,1186 1121,1181'),at,1,'#eef0f1')+'</g>'
def small():
    return '<g id="neo-nose">'+line('M137,2013L150,1890L223,2013L232,1890',nose,1)+line('M318,1885L250,1885L243,2014L318,2014M247,1948L300,1948',nose,1)+ring(nose,363,1950,57,68,1.300,160,-185)+wheel(nose,363,1950,47,56)+'</g>'
def draw(reg,plain=False):
    t=[]; J.front_paint(t.append); J.rear_paint(t.append); J.over_belly(t.append); paint=[re.search(r' d="([^"]+)"',x)[1] for x in t]; k=paint[1].index('L1075,166'); paint[1]='M1187,-5L1050,166'+paint[1][k:]
    P=''.join(f'<path d="{d}"/>' for d in paint); s=shape('A320ws'); T=s.T
    tail=f'<path d="M900,-245H{s.W}V30H900z" fill="#ef571b"/><g transform="translate({T-146.9:.1f},0)"><path d="M1100,8L1181,1.6L1218,-48L1130,-12z" fill="#f1f3f4"/><g transform="translate(1335,-119) rotate(-50) scale(.61) translate(-211,-201)"><path d="{J.LOGO}" fill="#fff" fill-rule="evenodd"/></g><path d="M1206.5,-39.6L1368.8,-229.2" stroke="#d9dfe3" stroke-width="5"/></g>'
    flag='<path d="M1187,61.800h38.400v14.700h-38.400z" fill="#f4f6f6"/><path d="M1188.400,63.300h16.800v3.700h-16.800zM1188.400,71.300h16.800v3.700h-16.800z" fill="#dc1f3c"/><path d="M1207.300,63.300h16.700v11.700h-16.700z" fill="#0b1f78"/>'+''.join(f'<circle cx="{1215.65+4.1*math.cos(math.pi*i/6):.2f}" cy="{69.15+4.1*math.sin(math.pi*i/6):.2f}" r=".6" fill="#f3d34a"/>' for i in range(12))
    top=J.logo(240,15,'.505,.424') if plain else J.logo(240,15,'.505,.424')+small()+flag+letters(reg,1189.500,86.7,11.2,' id="tail"',colour='#eef0f0',wide=1.05,w=14)
    over=''.join(f'<path d="{d}" fill="#f4f6f6"/>' for d in ('M1050,1412h9v10h-9z','M1066,1412h9v10h-9z'))
    return plane('A320ws',hull=f'<g fill="url(#or)">{P}</g>'+('' if plain else art()),tail=tail,top=top,defs=grad('or',0,165,(0,'#f2601f'),(.2,'#fb6a28'),(.6,'#ee5418'),(1,'#b83c0c'))+'<linearGradient id="oc" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#ee5a1e"/><stop offset=".25" stop-color="#fb6a28"/><stop offset=".6" stop-color="#ea5015"/><stop offset="1" stop-color="#a5350a"/></linearGradient>',
      neo={'nose':'url(#oc)','fan':'url(#oc)','rev':'url(#oc)','strake':'#e2521b','fin':'#e2521b'},over=over,parts={'fence':'#ef571b','pod':'#ea5a22','root':'#eceff1'},strip='#c9ced1',white_doors=P)
if __name__=='__main__': run(draw,PLANES)
