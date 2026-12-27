"""JetBlue with the tartan tail: measured on N524JB, 12 June 2017, left side, and 25 August 2017, right side. Word after the airline's logo."""
from kit import *; import math; from kit738 import sized
from svgpathtools import parse_path
NAVY,SKYB,GRN='#1c3480','#2f8ff0','#86d46b'; PLANES={'N524JB':'A320'}
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*?\sd="([^"]+)"',L('jetblue'),re.S)]; D=[d for d in D if parse_path(d).bbox()[2]<150]   # The file also holds a second line, which the plane does not wear.
# Where the stripes of the fin run.
WIDE=['1378,-237 1437,-196','1351,-212 1428,-156','1317,-175 1412,-103','1300,-155 1408,-75','1240,-138 1267,-119 1313,-87 1396,-20','1235,-98 1285,-61 1325,-35 1362,0 1380,17','1200,-58 1212,-50 1265,-13 1292,6','1185,-38 1250,4',
      '1168,3 1186,-18 1200,-40','1204,0 1217,-30 1224,-48 1250,-92 1270,-122 1290,-152','1263,2 1290,-48 1313,-87 1345,-135 1358,-155 1385,-190 1423,-237','1300,8 1325,-38 1352,-80 1382,-125 1415,-168 1442,-208','1355,16 1380,-30 1405,-68']
THIN=['1355,-231 1436,-170','1300,-175 1411,-93','1295,-168 1409,-84','1245,-111 1298,-76 1337,-45 1384,0 1392,8','1200,-49 1281,2','1196,-43 1270,2','1180,3 1195,-20 1212,-50 1243,-95','1191,3 1207,-35 1235,-85','1281,3 1307,-42 1330,-78 1360,-120 1405,-182 1443,-238','1365,16 1394,-30','1376,14 1396,-22']
def fin(W): return f'<path d="M900,-245H{W}V30H900z" fill="{NAVY}"/><path d="{"".join("M"+p.replace(" ","L") for p in WIDE)}" fill="none" stroke="{SKYB}" stroke-width="4.600"/><path d="{"".join("M"+p.replace(" ","L") for p in THIN)}" fill="none" stroke="{GRN}" stroke-width="2.100"/><path d="M1190,-19L1206.5,-39.6L1368.8,-229.2" fill="none" stroke="#e4e7ea" stroke-width="3"/>'
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind); W=s.W
    tail=fin(W)+sized(D,1321.700,-61.800,40,114.500,'#f7f8f9')+f'<circle cx="1379.500" cy="-68" r="1.200" fill="#f7f8f9"/>'
    line='M-20,125C80,125 160,127.500 300,128H1300'
    hull=f'<path d="{line}V175H-20z" fill="url(#bb)"/><path d="{line}" fill="none" stroke="#9dbfdc" stroke-width="3"/>'
    top=sized(D,368,50.500,73,218,'#22408f')+'<circle cx="480" cy="34.500" r="2.300" fill="none" stroke="#9aa4b8" stroke-width=".7"/>'
    top+='<circle cx="1000.500" cy="76.500" r="2.600" fill="none" stroke="#7a828a" stroke-width=".9"/>'+f'<g transform="translate(16,0) skewX(-11.3)">{text("AIRBUS A320",1005,79.500,6.600,"#3f4a63","Bold",width=48)}</g>'
    if not plain:
        top+=letters(reg,1001,29,10.500,' id="tail"',colour='#3b4763',wide=1.05,w=13)+'<g transform="translate(977,29)"><path d="M0,0h19.500v10.500h-19.500z" fill="#f3f4f5"/>'+''.join(f'<path d="M0,{i*1.615:.2f}h19.500v.810h-19.500z" fill="#c8404a"/>' for i in range(7))+'<path d="M0,0h8.500v5.600h-8.500z" fill="#33477f"/></g>'
        top+=f'<g transform="translate(21,0) skewX(-11.3)">{text("Blue Belle",96,106.500,8.600,"#3a4460","Bold",width=36)}</g>'
    svg=plane(kind,hull,tail,top,iae=dict(cowl='<path d="M440,110H620V210H440z" fill="#1b3a9b"/>'+text('jetblue.com',497,160,15.500,'#f7f8f9','SemiBold',width=79)),dome=(741,862),parts={'fence':'#223f96','pod':'#c3c8cb'},door='#4a5674',
      defs=grad('bb',125,168,(0,'#1a3388'),(.5,'#142a70'),(1,'#091640')))
    return svg
if __name__=='__main__': run(draw,PLANES)
