"""Vueling: measured on EC-NUO, 14 February 2026, both sides. The dots of the fin are a square grid (dots.py); those of the hull stand where they stand on the photo. Letters after the airline's logo, "com" set in the same hand."""
from kit import *; from kit738 import fit; from svgpathtools import parse_path; import math
Y='#f1ab0b'; HULL=[[1050.0, 147.0, 5.0, 2.1],[1055.4, 136.2, 5.3, 3.2],[1065.4, 122.5, 4.9, 3.7],[1077.0, 107.1, 4.8, 3.8],[1081.0, 144.2, 5.0, 2.1],[1089.7, 132.7, 5.3, 3.2],[1090.7, 91.0, 5.4, 4.2],[1100.4, 118.4, 5.2, 3.5],[1106.0, 75.8, 5.4, 4.3],[1113.1, 102.4, 5.8, 4.1],[1115.0, 140.7, 5.4, 2.2],[1121.8, 61.7, 5.2, 4.2],[1124.0, 126.4, 5.4, 3.7],[1127.3, 85.2, 5.6, 4.2],[1137.0, 114.3, 5.6, 4.5],[1137.4, 48.1, 4.8, 3.8],[1142.0, 71.3, 5.3, 5.3],[1148.0, 97.7, 5.4, 5.0],[1150.0, 132.7, 5.8, 2.8],[1151.4, 35.5, 5.2, 3.3],[1157.8, 57.3, 6.1, 4.3],[1162.3, 80.8, 5.6, 5.5],[1164.0, 22.9, 4.3, 1.8],[1170.7, 44.2, 4.8, 4.0],[1173.6, 14.2, 4.5, 2.0],[1177.2, 65.4, 5.7, 5.7],[1182.0, 126.2, 6.4, 3.1],[1182.1, 89.1, 5.8, 5.5],[1183.6, 30.7, 5.8, 4.7],[1184.6, 6.1, 4.3, 2.3],[1190.3, 52.1, 5.2, 4.8],[1192.9, 111.4, 6.4, 4.5],[1194.2, 19.8, 4.6, 2.8],[1196.7, 73.5, 6.0, 5.5],[1203.2, 38.4, 5.2, 4.3],[1203.6, 11.1, 4.1, 1.7],[1203.8, 95.6, 6.3, 4.9],[1210.2, 59.1, 5.8, 5.6],[1215.0, 116.4, 7.0, 3.7],[1215.1, 25.4, 5.1, 3.5],[1217.6, 79.8, 6.6, 5.8],[1223.8, 44.6, 6.3, 5.5],[1225.0, 15.0, 4.9, 2.1],[1226.6, 101.2, 7.4, 4.8],[1231.7, 65.1, 6.8, 6.2],[1236.2, 30.7, 5.8, 4.6],[1239.2, 85.1, 7.2, 6.0],[1245.4, 50.4, 6.6, 6.5],[1247.2, 18.6, 5.9, 3.2],[1248.2, 105.7, 6.5, 3.7],[1253.2, 70.6, 7.2, 6.8],[1255.2, 9.3, 5.5, 3.3],[1258.1, 35.8, 6.9, 6.1],[1261.0, 89.8, 8.6, 6.0],[1268.7, 54.7, 6.7, 6.7],[1269.7, 22.2, 6.8, 4.6],[1275.0, 76.0, 8.1, 6.7],[1279.4, 9.4, 6.2, 3.4],[1281.5, 40.0, 6.8, 6.4],[1292.7, 26.6, 7.8, 6.6],[1302.4, 14.4, 8.0, 3.8]]
O,A,B=np.array([1339.84,-135.26]),np.array([15.924,12.941]),np.array([-12.283,16.643])
LET=[parse_path(d).d() for d in re.findall(r'<path[^>]*?\sd="([^"]+)"',L('vueling'))]; BX=[parse_path(d).bbox() for d in LET]
PLANES={'EC-NUO':'A320'}
def el(x,y,a,b):
    a,b=round(a,1),round(b,1); return f'M{x-a:.1f},{y:.1f}a{a:.1f},{b:.1f} 0 1 0 {2*a:.1f},0a{a:.1f},{b:.1f} 0 1 0 {-2*a:.1f},0z'
def fin_dots(dx=0):
    o=yel=''
    for i in range(-22,23):
        for j in range(-22,23):
            x,y=O+i*A+j*B; r=7.63+.0469*(x-1300)+.0074*(y+100)-.0099*((x-1300)/100)**2+.0009*max(0,x-1360)**2
            if r<2.5 or not(1150<x<1480 and -260<y<20): continue
            if i==j==0: yel=el(x,y,9.3,9.3)
            else: o+=el(x,y,min(r,17),min(r,17))
    return f'<g transform="translate({dx},0)"><path d="{o}" fill="url(#dots)"/><path d="M1404,-260h90v290h-110z" fill="url(#dots)"/><path d="{yel}" fill="{Y}"/></g>'
def word(x=246,c='#6c7073'):
    k=.22; o=''
    for d,b in zip(LET[:7],BX): o+=fit([d],x+b[0]*k,x+b[1]*k,9.5 if b[2]<5 else 18,37.4 if b[3]<200 else 47.6,c)
    x+=0; s=lambda d:f'<path d="{d}" fill="none" stroke="{Y}" stroke-width="5.6" stroke-linecap="round" stroke-linejoin="round"/>'
    return o+f'<ellipse cx="{x+157.5}" cy="12.6" rx="4.6" ry="2.4" fill="{Y}"/><g transform="translate({x-246},0)">'+s('M431.500,20.900C421,18.900 416.800,22 416.800,27.700C416.800,34 421.500,36 432,34.200')+f'<ellipse cx="448.700" cy="27.700" rx="10.500" ry="7.100" fill="none" stroke="{Y}" stroke-width="5.600"/>'+s('M470,34.700V26C470,21.200 473.500,20.700 477.500,20.700C484,20.700 487,22 487,27V34.700M487,27C487,22 490,20.700 495,20.700C501.500,20.700 504.300,23 504.300,27.500V34.700')+'</g>'
def flags(x,y):
    s=f'<g transform="translate({x},{y})"><path d="M0,0h19v10.500h-19z" fill="#c8202c"/><path d="M0,2.600h19v5.300h-19z" fill="#f4bf12"/><path d="M4.200,3.700h3.200v3q-1.600,1.300 -3.200,0z" fill="#a8432a"/><path d="M22,0h19v10.500h-19z" fill="#24327e"/>'
    return s+''.join(f'<circle cx="{31.5+3.4*math.cos(math.pi*i/6):.2f}" cy="{5.25+3.4*math.sin(math.pi*i/6):.2f}" r=".5" fill="#f3d34a"/>' for i in range(12))+'</g>'
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind); W=s.W
    # Behind the last single dots the hull is dark, with a few white stars left between them.
    dark=f'<path d="M1352,-10C1340,10 1330,18 1337,34C1322,42 1330,52 1318,62C1302,66 1300,82 1309,92C1296,96 1286,102 1284,112H{W}V-10z" fill="url(#tail)"/><path d="M1366,13.500l6,-1.500 5,-1 -1,3 1.500,3 -5,.500 -6,.500 1,-2zM1350,61l1.500,1.500 -1.500,1.500 -1.500,-1.500zM1336,74.500l1.500,1.500 -1.500,1.500 -1.500,-1.500z" fill="#f0f2f3"/>'
    hull=dark+f'<path d="{"".join(el(*h) for h in HULL if h[0]<1330)}" fill="url(#hdots)"/>'
    top=word()+text('AIRBUS A320',246,74.500,7.200,'#5a6066','Bold',width=55)
    if not plain: top+=letters(reg,971,70.500,11.600,' id="tail"',colour='#26292c',wide=1.02,w=15)+flags(1041,71)
    g='<linearGradient id="%s" gradientUnits="userSpaceOnUse" x1="1200" x2="1430" y1="%s" y2="%s"><stop offset="0" stop-color="%s"/><stop offset="1" stop-color="%s"/></linearGradient>'
    return plane(kind,hull,fin_dots(),top,cowl=lambda a,b,c,d:'',parts={'cowl':'url(#yc)','fence':Y,'pod':'#c3c8cb'},
      defs=g%('dots',0,0,'#75797c','#4b525a')+g%('hdots',0,120,'#686d71','#3d444c')+grad('tail',0,120,(0,'#5a616a'),(.5,'#4b525a'),(1,'#2c323a'))+grad('yc',118,207,(0,'#e59f06'),(.25,'#f9bb1c'),(.6,'#eeaa0a'),(1,'#93640a')))
if __name__=='__main__': run(draw,PLANES)
