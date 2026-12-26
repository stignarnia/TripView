import sys,pathlib,re
H=pathlib.Path(__file__).parent; sys.path[:0]=[str(H),str(H/'a320')]
from parts import Parts; import alitalia as L; from family import grad
import numpy as np; from scipy import ndimage as N
h=lambda *v:tuple(a/2 for a in v)
P=Parts(H.parent/'refs/free/Airbus_A319_v1.0.png',(40,40,1210,412),1.2985,51.5,191.5,
  erase=[h(0,712,2340,744),h(330,624.5,412,744),h(1044,643,1190,744),h(1106,601,1190,744),h(1042,618,1190,636.5),h(365,406,476,421.5),h(1630,403,1718,421.5),h(1701,403,1720,424.5),h(1279,539,1412,564),h(1280,573.5,1298,631),h(1295,611,1336,620.2),h(1358,600,1412,620.2),h(1347,618.6,1360,620.2),h(1354,613,1360,620.2)],drop=[h(530,530,655,625),h(1268,522,1412,632)],lines=[h(1036,637,1242,640)])
P.bridge(*h(1276,1302,554,584)); P.bridge(*h(1276,1302,624,646))
door=np.zeros_like(P.ink)
for x0,y0,x1,y1 in ((370,419,446,545),(1630,419,1706,545),(903,446,939,508)): door[y0*2:y1*2,x0*2:x1*2]=True
FIN={'G':'M1251.4,-216.2Q1250.4,-218 1247.6,-218Q1244,-218 1244,-213.7Q1244,-209.5 1247.6,-209.5Q1251.4,-209.5 1251.4,-213H1248','E':'M1251,-218H1244.6V-209.5H1251M1244.6,-213.9H1250.2','J':'M1250,-219V-212.4Q1250,-209.5 1247.1,-209.5Q1244.4,-209.5 1244.4,-212.4'}
at=lambda *p:P.at(*[h(*q) for q in p])
out=N.binary_dilation(at((1185,310),(700,700)),iterations=3); body=~out&~N.binary_dilation(at((1887,239),(2009,243),(441,372),(1362,372)),iterations=3); fin=at((1887,239),(2009,243))
win=[(x,471) for x in (473,505,537,569,602,634,666,698,731,763,795,827,873,920,956,988,1020,1052,1084,1117,1149,1181,1213,1245,1374,1406,1439,1471,1503,1535)]+[(1277,464),(1309,464)]
o=[];A=o.append; fill=lambda m,c,g=4:A(f'<path d="{P.path(m,g)}" fill="{c}"/>')
def draw(reg):
    o.clear()
    A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 1373 490"><defs>'+L.defs().replace('#128049','#0b6238').replace('#0a5a33','#0b6238').replace('stop-opacity=".10"/><stop offset=".24"','stop-opacity="0"/><stop offset=".24"')+grad('nac',118,207,*L.NACELLE)+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',42,66,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{P.path(body,0)}"/></clipPath><clipPath id="f"><path d="{P.path(fin,4)}"/></clipPath></defs>')
    fill(at((441,372),(1362,372)),'#e8ecee')
    A('<g clip-path="url(#f)"><path d="M900,-245H1340V30H900z" fill="url(#fin)"/><g transform="translate(-146.9,0)">')
    t=[];L.fin(t.append,reg); A(re.sub(r'<g transform="translate\(1377.*?</g>','',t[0].replace('\n',''))); A('</g></g><g clip-path="url(#b)"><path d="M-20,-20H1400V200H-20z" fill="#f0ede7"/><g transform="translate(-145,0)">')
    L.rear_paint(A); A('</g>'); fill(at((740,560),(1240,608),(1325,600)),'#efece6'); A('<path d="M-20,-20H1400V200H-20z" fill="url(#round)"/></g>')
    A('<g transform="translate(-4,4)">'); L.front(A,reg); A('</g><g transform="translate(-146.9,0)">'); L.rear(A,reg); A('</g>')
    fill(at(*win),'url(#glass)',2); fill(at((213,468),(254,469),(297,468)),'url(#glass)',2)
    fill(at((987,581)),'#8d969e'); fill(at((1034,551),(1147,531),(1249,496)),'#c3cad0'); fill(at((1297,494),(1210,544)),'#aab3ba')
    fill(at((995,533),(1069,519),(1144,504),(1218,489)),'#e9edf0'); fill(at((1238,526),(1152,556),(1161,593)),'#b3bcc3'); fill(at((1350,470)),'#eef1f3')
    fill(at((826,640)),'url(#nac)'); fill(at((724,638)),'#aeb7be'); fill(at((975,638)),'url(#hot)')
    fill(at((1934,447)),'#c3cad0'); fill(at((2035,443)),'#aab3ba'); fill(at((1890,489)),'#efece6'); fill(at((2151,432)),'#59626a')
    A('<g transform="translate(-59,-2)">'); L.engine(A); A('</g>')
    A('<clipPath id="t"><path d="M1220,-219H1260V-208.5H1220z"/></clipPath><path clip-path="url(#t)" d="M1230.6,-208.5V-219L1235,-212L1239.4,-219V-208.5'+FIN[reg[-1]]+'" fill="none" stroke="#f3f5f4" stroke-width="2" stroke-miterlimit="8"/>')
    ink=N.binary_erosion(P.ink,iterations=2)
    A(f'<path d="{P.path(ink&door,0)}" fill="#8b9298" fill-rule="evenodd"/><path d="{P.path(ink&~door,0)}" fill="#39434b" fill-rule="evenodd"/></svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in ('EI-IMG','EI-IME','EI-IMJ'): f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
