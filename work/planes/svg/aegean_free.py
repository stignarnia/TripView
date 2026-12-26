"""Aegean, from 2020: measured on SX-NEQ, 27 January 2024, right side, and SX-NEH, left side. Letters after the airline's logo."""
from kit import *
PLANES={'SX-NEQ':'A320ws'}; BLUE,PALE='#07207f','#86a6da'
px=lambda X,Y:(930+X/6,135+Y/6)   # From the enlarged fin back to the photo.
q=fin([px(1170,30),(1065,143.7),px(893,1195),(939,295.8)]); Q=lambda d:re.sub(r'(-?[\d.]+),(-?[\d.]+)',lambda m:'%.1f,%.1f'%q.to(*px(float(m[1]),float(m[2]))),d)
WHITE_=('M335,746C430,700 500,640 560,540C620,440 625,380 720,300C800,215 900,160 1020,135C1060,122 1100,119 1117,120L1115,133C1000,170 930,230 860,330C790,430 780,500 690,600C640,660 600,715 543,746z','M690,746C760,720 830,650 875,560C900,490 920,440 980,390C1030,350 1075,332 1120,318L1100,385C1060,470 1010,610 960,680C930,715 900,735 865,746z')
PALE_=('M335,746L543,746C600,780 660,840 700,900C760,1000 790,1080 850,1155L890,1200C905,1250 950,1310 1010,1335L1085,1368L1083,1380C1000,1370 900,1350 830,1310C760,1270 715,1230 708,1190C640,1110 610,1030 560,950C500,850 430,780 335,746z','M690,746L865,746C910,770 950,810 990,868L945,1052C900,1000 880,950 850,890C810,820 750,770 690,746z')
AEGEAN=[d for d in re.findall(r' d="([^"]+)"',open(H.parent/'refs/logos/aegean.svg').read())[4:]]
slant=lambda t,y:f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{t}</g>'
def draw(reg,plain=False):
    bird=''.join(f'<path d="{Q(d)}" fill="#f4f6f7"/>' for d in WHITE_)+''.join(f'<path d="{Q(d)}" fill="{PALE}"/>' for d in PALE_)
    W=shape('A320ws').W; tail=f'<path d="M1000,-245H{W}V30H1000z" fill="{BLUE}"/>'+bird
    hull=(f'<path d="M1163,30C1108,78 1048,114 992,141C962,153 930,162 880,168H1010L1150,60z" fill="{PALE}"/><path d="M1208,-6L1171,23L1131,59C1112,77 1086,97 1034,137C1018,148 1005,154 984,170H{W}V-20H1214z" fill="url(#blue)"/>'+bird)
    top=f'<g transform="translate(241,15.2) scale({294/177:.4f},{31.3/22.4:.4f}) translate(-1.4,-11.9)" fill="#0b2585">'+''.join(f'<path d="{d}" fill-rule="evenodd"/>' for d in AEGEAN)+'</g>'
    top+=text('A320',241,89,10.6,'#1c2c66','Bold',width=31)+slant(text('neo',273,86.2,7.6,'#1c2c66','Bold',width=17),86.2)+slant(text('aegeanair.com',991,40,11.5,'#8b94a6',width=113),40)+star(151.500,49,16,'#9aa1a6',words=False)
    if not plain: top+=side(reg)
    return plane('A320ws',hull,tail,top,neo={'nose':'url(#ec)','fan':'url(#ec)','rev':'url(#ec)','strake':'#0c2690','fin':'#0c2690'},pratt=True,parts={'fence':BLUE,'pod':'#c3c8cb'},strip='#c9ced1',mask=True,
      defs=grad('blue',0,165,(0,'#0d2a96'),(.3,'#0a2488'),(.7,'#061a68'),(1,'#030e42'))+'<linearGradient id="ec" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#0e2a94"/><stop offset=".25" stop-color="#1a3fbb"/><stop offset=".6" stop-color="#0a2283"/><stop offset="1" stop-color="#041250"/></linearGradient>',white_doors='<path d="M1208,-6L1171,23L1131,59L1034,137L984,170H1400V-20H1214z"/>')
def side(reg):
    import math
    gr='<path d="M1033,83h16.500v10.500h-16.500z" fill="#f4f6f7"/><path d="'+''.join(f'M1033,{83+i*2.333:.2f}h16.500v1.167h-16.500z' for i in range(5))+'M1033,83h5.800v5.833h-5.800z" fill="#2459a9"/><path d="M1035.350,83h1.100v5.833h-1.100zM1033,85.370h5.800v1.100h-5.800z" fill="#fff"/>'
    eu='<path d="M1047.500,76.500h16v10.500h-16z" fill="#0b2b8c"/>'+''.join(f'<circle cx="{1055.5+3.5*math.cos(math.pi*i/6):.2f}" cy="{81.75+3.5*math.sin(math.pi*i/6):.2f}" r=".5" fill="#f3d34a"/>' for i in range(12))
    return letters(reg,970,82.5,11.6,' id="tail"',colour='#14265f',wide=1.0,w=14)+eu+gr
if __name__=='__main__': run(draw,PLANES)
