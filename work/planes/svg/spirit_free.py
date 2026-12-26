"""Spirit, 2007: measured on N640NK, 9 March 2017 and 1 December 2021, left side. Letters after the airline's logo."""
from kit import *; from svgpathtools import parse_path
PLANES={'N640NK':'A320ws'}; B,R,G,Y,C='#0b2a80','#e3281f','#8fcf3c','#fccb05','#33bdf0'
def _moved():
    """The paths of the logo, each brought to its place."""
    o=[]
    for t in re.findall(r'<path[^>]*>',L('spirit'),re.S):
        d=re.search(r' d="([^"]+)"',t,re.S)[1]; m=re.search(r'transform="(\w+)\(([^)]+)\)"',t); v=[float(a) for a in re.split(r'[ ,]+',m[2])]; a,b,c,e,f,g=(1,0,0,1,*v) if m[1]=='translate' else v; p=parse_path(d)
        f_=lambda z:complex(a*z.real+c*z.imag+f,b*z.real+e*z.imag+g); s=''
        for q in p.continuous_subpaths():
            s+='M%.3f,%.3f'%(lambda z:(z.real,z.imag))(f_(q[0].start))
            for k in q: P=[f_(z) for z in k.bpoints()[1:]]; s+={1:'L',3:'C'}[len(P)]+' '.join('%.3f,%.3f'%(z.real,z.imag) for z in P)
            s+='z'
        o.append(s)
    return o
W=_moved(); BB=[parse_path(d).bbox() for d in W]; W=[(d,b) for d,b in zip(W,BB) if b[1]-b[0]>12]; X0,X1,Y0,Y1=min(b[0] for _,b in W),max(b[1] for _,b in W),min(b[2] for _,b in W),max(b[3] for _,b in W)
# The red drop of the r is the fifth in the file.
def word(x,y,w,c,drop=None):
    k=w/(X1-X0); return f'<g transform="translate({x},{y}) scale({k:.4f}) translate({-X0:.2f},{-Y0:.2f})" fill-rule="evenodd">'+''.join(f'<path d="{d}" fill="{drop if drop and i==4 else c}"/>' for i,(d,_) in enumerate(W))+'</g>'
def draw(reg,plain=False):
    kind=PLANES[reg]; s=shape(kind)
    tail=(f'<path d="M1000,-245H{s.W}V30H1000z" fill="{B}"/><path d="M1281,-117C1296,-140 1305,-150 1313,-155C1335,-167 1362,-168 1392,-168C1405,-168 1417,-166 1440,-162L1440,-156C1415,-158 1393,-158 1372,-157C1346,-154 1329,-146 1318,-139C1306,-130 1299,-120 1299,-110C1299,-105 1300,-101 1302,-98C1291,-104 1285,-110 1281,-117z" fill="{R}"/>'
      f'<path d="M1440,-153C1412,-153 1390,-151 1372,-149C1348,-146 1331,-139 1320,-131C1309,-123 1305,-114 1305,-106C1305,-91 1319,-79 1340,-73L1334,-99C1343,-113 1361,-122 1385,-129C1401,-133 1420,-135 1440,-137z" fill="{G}"/>'
      f'<path d="M1210,-47.500C1240,-43 1262,-42 1283,-42C1309,-43 1331,-48 1342,-57C1348,-62 1350,-65 1350,-68L1344,-94C1362,-88 1379,-74 1379,-60C1379,-45 1362,-36 1345,-30C1329,-25 1311,-23 1296,-23C1269,-24 1243,-29 1230,-33C1222,-36 1216,-40 1210,-44z" fill="{Y}"/>'
      f'<path d="M1384,-70C1391,-67 1396,-64 1402,-60L1440,-60L1440,-29H1392C1377,-14 1350,-8 1322,-7.500C1290,-7 1265,-13 1250,-19C1244,-22 1240,-24 1237,-27C1262,-20 1285,-19 1306,-19C1333,-20 1356,-27 1370,-35C1382,-43 1388,-53 1386,-63z" fill="{C}"/>')
    edge='M868,-1.500C915,0 965,4 1000,9C1035,14 1066,23 1100,36L1150,55C1185,68 1210,78 1228,87C1248,97 1264,107 1284,122'
    hull=f'<path d="{edge}L1300,140H{s.W}V-20H868z" fill="url(#blue)"/><path d="{edge}L1234,130C1226,113 1215,101 1205,94C1190,83 1172,76 1150,67L1100,48C1066,35 1035,24 1000,16C965,9 925,2 868,-1.500z" fill="{R}"/>'
    top=word(235,18.500,291,B,R)+word(1006,79,69,B)+text('.com',1074.500,95.300,22,B,'LightItalic',width=49)+f'<circle cx="95.500" cy="117.500" r="3.200" fill="#5a636b"/>'+text('AIRBUS A320',101,120,7.200,'#3c464f','SemiBold',width=54)
    if not plain: top+=letters(reg,1187.5,33.500,10.600,' id="tail"',colour='#eef2f5',wide=1.04,w=16)+'<g transform="translate(1189.5,47.500)"><path d="M0,0h18.500v9.700h-18.500z" fill="#f3f4f5"/>'+''.join(f'<path d="M0,{i*1.492:.2f}h18.500v.746h-18.500z" fill="#c23a3c"/>' for i in range(7))+'<path d="M0,0h7.800v5.200h-7.800z" fill="#33477f"/></g>'
    svg=plane(kind,hull,tail,top,iae=dict(cowl=f'<path d="M440,110H620V210H440z" fill="{B}"/><path d="M592,110H620V210H592z" fill="{R}"/>'),parts={'fence':R,'pod':'#c3c8cb'},strip='#d5dadd',defs=grad('blue',0,140,(0,'#12369a'),(.4,'#0b2a80'),(1,'#061a55')),white_doors=f'<path d="{edge}L1300,140H{s.W}V-20H868z"/>')
    # Written up along the wing tip.
    return svg.replace('</svg>',f'<g transform="translate(869.5,32) rotate(-58)">{word(0,-7.6,27,"#f3f5f6")}{text(".com",27.2,0,8.6,"#f3f5f6","LightItalic",width=19)}</g></svg>')
if __name__=='__main__': print(len(W),(X1-X0)/(Y1-Y0)); run(draw,PLANES)
