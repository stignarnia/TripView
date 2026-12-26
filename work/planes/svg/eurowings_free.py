"""Eurowings, 2015: measured on D-AEWA, 4 March and 31 May 2016, left side. Letters and sign after the airline's logo."""
from kit import *; from kit738 import fit
from svgpathtools import parse_path
T_=L('eurowings'); POLY=[(re.search(r'fill="([^"]+)"',t)[1],'M'+'L'.join(re.search(r'points="([^"]+)"',t)[1].split())+'z') for t in re.findall(r'<polygon[^>]*>',T_)]
SH=[(re.search(r'fill="([^"]+)"',t)[1],parse_path(re.search(r'\sd="([^"]+)"',t)[1]).d()) for t in re.findall(r'<path[^>]*>',T_,re.S)]+[(c,parse_path(d).d()) for c,d in POLY]; BX=[parse_path(d).bbox() for _,d in SH]
WORD=[d for (c,d),b in zip(SH,BX) if b[2]>16]; ORDER={'#C8C4C3':0,'#7BCBE2':1,'#089BC9':2,'#8F174F':1,'#B4175E':2}
LEAVES=sorted([(c,d) for (c,d),b in zip(SH,BX) if b[2]<=16],key=lambda q:ORDER[q[0]])
PALE,SKYB,BURG,PINK,GREY='#77cfe6','#08a4d8','#8d1049','#bd0f63','#cfd2d6'
PLANES={'D-AEWA':'A320ws'}
def leaves(x,y,w):
    a=min(parse_path(d).bbox()[0] for _,d in LEAVES); t=min(parse_path(d).bbox()[2] for _,d in LEAVES); k=w/32.2
    return f'<g transform="translate({x},{y}) scale({k:.3f}) translate({-a:.2f},{-t:.2f})">'+''.join(f'<path d="{d}" fill="{c}"/>' for c,d in LEAVES)+'</g>'
# The leaves run over hull and fin alike: each is drawn once on both.
def paint(W):
    p=lambda d,c:f'<path d="{d}" fill="{c}"/>'
    return (p('M1040,77C1075,78 1105,71 1132,59C1156,57 1172,54 1186,47L1300,-90L1290,-87C1272,-81 1258,-73 1244,-67L1210,-52L1150,-60L1150,-5z',GREY)
      +p('M999,70L1041,-1V-20H1140L1200,-30L1187,-17C1179,-8 1171,0 1167,11C1165,24 1156,33 1145,41C1131,51 1112,60 1090,66.500C1069,73 1040,76 1012,73.500z',SKYB)+p('M999,70L1041,-1V-20H1112V2L1108,5L1083,22L1042,45z',PALE)
      +p('M1070,150L1083,134L1095,123L1125,100L1145,85L1165,67L1185,46C1193,37 1195,27 1200,16C1203,11 1205,9 1207,7L1240,-30L1265,-60C1279,-77 1290,-86 1306,-95C1322,-103 1342,-109 1370,-112L1422,-116.500L1385,-73L1350,-30L1320,5C1315,12 1314,22 1307,30L1297,41L1262,70C1248,86 1228,97 1200,108L1150,150z',BURG)
      +p('M1200,18L1207,20L1240,9L1290,-13L1354,-38L1320,5C1315,12 1314,22 1307,30L1297,41L1260,57C1236,60 1214,67 1192,79C1172,92 1152,99 1131,104L1121,102.500L1125,100L1145,85L1165,67L1185,46C1193,37 1195,27 1200,16z',PINK)
      +p('M1303,38L1262,70C1248,86 1228,97 1200,108L1140,160H1290V97L1330,62z',GREY)
      +p('M1275,115L1290,97L1312,79L1337,56L1358,33C1375,18 1396,9 1425,7H1475L1462,24L1447,47L1430,70z',BURG)+p('M1380,26C1400,18 1430,14 1470,13L1462,24L1450,43C1430,40 1400,46 1370,58z',PINK))
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind); W=s.W; R="#c8ccd0"
    tail=(f'<path d="M700,-245H{W}V30H700z" fill="#f4f5f6"/>'+paint(W)+f'<path d="M1290,-134C1300,-132 1310,-131 1325,-130C1360,-128 1398,-139 1450,-158V-215L1300,-140z" fill="{GREY}"/>'
      f'<path d="M1290,-135L1450,-234L1441,-204C1431,-179 1416,-163 1396,-152C1366,-138 1336,-132 1312,-132C1302,-132 1296,-133 1288,-134z" fill="{SKYB}"/><path d="M1286,-131.500L1449,-233.500V-250H1286z" fill="{PALE}"/>')
    top=fit(WORD,233,472,15.500,54.500,BURG)+leaves(91,80,34)
    if not plain: top+='<g transform="translate(883,32)"><path d="M0,0h19v10h-19z" fill="#24327e"/>'+''.join(f'<circle cx="{9.5+3.2*math.cos(math.pi*i/6):.2f}" cy="{5+3.2*math.sin(math.pi*i/6):.2f}" r=".5" fill="#f3d34a"/>' for i in range(12))+'<path d="M22,0h20v10h-20z" fill="#1c1c1e"/><path d="M22,3.330h20v6.670h-20z" fill="#d2222d"/><path d="M22,6.670h20v3.330h-20z" fill="#f6c213"/></g>'+letters(reg,929,31.500,10.500,' id="tail"',colour='#26292d',wide=1.12,w=14)
    return plane(kind,paint(W),tail,top,parts={'fence':'#e4e7e9','pod':'#c9ced2'},strip='#d3d7da',dome=None,white_doors='<path d="M1060,-20H1300V160H1060z"/>')
import math
if __name__=='__main__': run(draw,PLANES)
