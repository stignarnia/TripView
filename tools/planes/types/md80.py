"""The MD-82: fin, wing, engine and tail out of Boeing's side view of the MD-81 (md80.svg), which has the same shape. The hull is that of McDonnell Douglas's manual MDC J2904; exits, windows and the rounded tail cone are where photos of I-DAWC show them, for the side view draws those only roughly."""
import re; from cad import Cad
c=Cad('md80'); q=c.part
FIN=q((1508,-23),(1626,-59),(1623,-23),(1603,-129)); COWL=q((1271,44),(1310,84),(1410,68),(1334,96),(1214,54),(1215,61),(1233,54),(1233,61),(1252,54),(1252,62),(1254,98),(1246,59.8),fill=True)
HOT=q((1427,51),(1432,85),(1436,62),(1446,68),(1422,68)); PLUG=q((1472,69),(1472,76)); BULLET=q((1436,62),(1446,68))
WING=q((928,111),(1088,86),(1102,82)); PODS=q((992,123),(975,121))+q((1023,117))+q((1043,109)); TAIL=q((1603,-129),(1713,-121),(1731,-119))
# What each path of the drawing begins with, and what takes its place.
NEW={'M1375,0C1380.42':FIN,'M1532.64,13.5':q((1626,-59)),'M1583,22.5L1628':q((1623,-23)),'M770,108C770,101':WING,'M862,122.6L912,126.4L961,122.6L998,111L1025,107.4L1052,101L1086,92.6L':'','M862,122.6L912':'','M768,109C768':'','M961,120L997':PODS,
 'M1084,82.8L1138':q((1102,82)),'M1205.5,62C1205':COWL,'M1417.7,46.6L1452':HOT,'M1452,53.4Q1448':'','M1459,70L1484':PLUG,'M1402,64.6C1404':BULLET,'M1322,97L1328':q((1334,96)),'M1204,28H1218.5':'M1190,28H1215Q1218,62 1213,100L1190,100z','M1218.5,28Q1222':'M1215,28Q1218,62 1213,100M1249,29V104M1252,77L1419,86',
 'M1569,-124.4C1569':TAIL,'M1702,-119.2L1712':q((1731,-119))}
def shaped(s):
    n=0
    for k,d in NEW.items():
        s,m=re.subn(r'<path( [^>]*)? d="'+re.escape(k)+r'[^"]*"([^>]*/>)',(lambda m:f'<path{m[1] or ""} d="{d}"{m[2]}') if d else '',s); n+=m; assert m or k.startswith('M862'),k
    s=s.replace(f'<path d="{NEW["M1702,-119.2L1712"]}"',f'<path fill="none" d="{NEW["M1702,-119.2L1712"]}"')
    s=re.sub(r'<path (d="M1584\.4,-118C)',r'<path transform="translate(0,-5)" \1',s)
    return s.replace('viewBox="-12 -156 1802 314"','viewBox="-12 -174 1802 332"')
