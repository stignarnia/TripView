"""ITA Airways on the A220-100 and -300: measured on EI-HLE, 24 October 2024 and 21 September 2026, left side, and EI-HHS, 29 March 2026, left side. Letters as in ita_free.py, the pattern of the tail from ita220_trace.py."""
from a220 import *; import json; import ita_free as T_, ita as I
from ita_neo import BLUES,WHITE_,GREEN,RED
J_=json.load(open(H.parent/'refs/logos/ita220.json')); OPEN=lambda w:f'<g opacity=".33" fill="#8fc6f2"><path d="{J_[w]}"/></g>'
# Form, name, how much further back word and tail stand than on the A220-100.
PLANES={'EI-HLE':(A221,'GIOVANNA TRILLINI',0,0),'EI-HHS':(A223,'',23,FR+RE)}
_t=lambda n,p:P(3,p)
STRIPES=[('1168,60 920,820 878,945 848,1050 835,1100','1228,60 985,815 942,945 898,1080 890,1110',GREEN),('1228,60 985,815 942,945 898,1080 890,1110','1288,60 1040,850 1000,965 962,1070 950,1100',WHITE_),('1288,60 1040,850 1000,965 962,1070 950,1100','1348,60 1092,830 1055,945 1022,1050 1010,1085',RED)]
def draw(reg,plain=False):
    s,name,dw,dt=PLANES[reg]; o=''
    for a,b,c in STRIPES: A,B=P(3,a),P(3,b)[::-1]; o+=f'<path d="{smooth(A)}L{B[0][0]},{B[0][1]}{smooth(B,False)}z" fill="{c}"/>'
    g=lambda d:f'<g transform="translate({dt},0)">{d}</g>'
    tail=f'<path d="{s.fin}" fill="url(#finb)"/>'+g(OPEN('fin')+o)
    if not plain: x,y=at(680+1152*.22933,110+132*.22933); x2,y2=at(680+1200*.22933,110+162*.22933); tail+=letters(reg[-2:],x+dt,y,y2-y,colour='#eef2f6',w=19)
    hull=g(OPEN('hull')+o)
    (a,b),(c,d)=at(195.8,280.6),at(296.4,300.2); put,TI,TA,R,M=T_.put,T_.TI,T_.TA,T_.R,T_.M; top=put([(TI,WHITE_),(R,RED)],a+dw,b,c+dw,d)
    (a,b),(c,d)=at(203.3,313.8),at(290.4,327); top+=put([(TA,WHITE_)],a+dw,b,c+dw,d)
    x,y=at(126,305); top+=T_.star(x,y,11.5)
    x0,x1=(822,950) if dt==0 else (953,1073); top+=text('Member of',x0+2,12,9,WHITE_,'SemiBold',width=44)+f'<g transform="translate(5,0) skewX(-11)">{text("LUFTHANSA GROUP",x0,26,14.500,WHITE_,"ExtraBold",width=x1-x0)}</g>'
    if dt==0: (a,b),(c,d)=at(662.8,337.6),at(701,347.2); q=(at(609.5,340)[0],at(658,340)[0])
    else: (a,b),(c,d)=(1014,65),(1068,78); q=(934,1005)
    top+=text('AIRBUS A220-'+('100' if dt==0 else '300'),q[0],d-1,8,WHITE_,'SemiBold',width=q[1]-q[0])
    if not plain:
        top+=letters(reg,a,b,d-b,' id="tail"',colour='#eef2f6',wide=(c-a)/(sum(T_.AB[k][0]+16 for k in reg)-16)/((d-b)/100*1.113),w=15)
        if name: (a,b),(c,d)=at(72,331),at(103.500,333.700); top+=text(name,a,d,(d-b)*1.4,WHITE_,'SemiBold',width=c-a)
    G,R_=(poly(1,'1420,442 1475,442 1385,567 1330,567'),poly(1,'1435,522 1485,522 1445,567 1398,567')); k=lambda p:moved(p,lambda x,y:(x+(FR if dt else 0),y))
    dome=(848,908) if dt==0 else (976,1058)
    return plane(s,hull=hull,tail=tail,top=top,cowl=f'<path d="{k(G)}" fill="{GREEN}"/><path d="{k(R_)}" fill="{RED}"/>',colours=BLUES,ends=(0,150),fin_colour='#2f6fd8',lead='#d9dfe4' if 0 else None,dome=dome,ink='#1d2f4d',door='#e6ecf4',belly_line='#c3cfe4',frame='#d3dcea',white_doors=f'<path d="M-20,-20H{s.W}V200H-20z"/>',defs=grad('finb',-240,8,(0,'#3f86ea'),(1,'#2a6be0')),parts={'cone':'#8d8882'})
if __name__=='__main__': run(draw,PLANES)
