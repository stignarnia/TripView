"""Air Belgium, 2018, on the A340-300: measured on OO-ABA, 11 April 2019, left side, laid flat; compared with its photos of 19 and 25 March 2018. Letters, crown and name after the airline's logo."""
from a330 import *; from british787 import affine
_t=L('air_belgium'); _t=_t[_t.index('<g>'):]; RED,YEL,BLACK='#e30613','#fdc300','#1a1a1c'
_E=[]
for g in re.finditer(r'<(path|rect|polygon)\s([^>]*)/>',_t):
    a=dict(re.findall(r'([\w-]+)="([^"]*)"',g[2])); n=lambda k:float(a[k])
    d=a['d'] if g[1]=='path' else f"M{n('x')},{n('y')}h{n('width')}v{n('height')}h-{n('width')}z" if g[1]=='rect' else 'M'+'L'.join(a['points'].split())+'z'
    _E.append((d,{'st0':RED,'st1':YEL}.get(a.get('class'),BLACK),a.get('y')=='74.2'))
AB,CROWN,NAME=_E[:4],_E[4:7],[d for d,c,f in _E[7:] if not f]
def fitted(E,x0,x1,y0,y1):
    a,b,c,e=box([d for d,_,_ in E]); k,v=(x1-x0)/(b-a),(y1-y0)/(e-c); return f'<g transform="translate({x0-a*k:.2f},{y0-c*v:.2f}) scale({k:.4f},{v:.4f})">'+''.join(f'<path d="{d}" fill="{c_}" fill-rule="evenodd"/>' for d,c_,_ in E)+'</g>'
sign=lambda x0,x1,y0,y1:fitted(AB,x0,x1,y0+.393*(y1-y0),y1)+fitted(CROWN,x0+.23*(x1-x0),x0+.88*(x1-x0),y0,y0+.322*(y1-y0))
def between(a,b): return smooth(pts(a))+'L%s,%s'%pts(b)[-1]+smooth(pts(b)[::-1],False)+'z'
R1='314.400,189.600 352,170.500 404,153.700 456,140.400 514,126 566,112.700 618,100 670,87 728,67.500 774,51 826,34 872.700,19 910,8 950,-6'; R2='314.400,189.600 335,180 369,168 421,159 491,149 560,140.500 624,135 676,129 710.700,121.500 768.600,105 826,88.500 884,74 942,61.500 1003,48 1060.700,33.500 1112,20 1155,7 1195,-6'
Y1='340,226 357.800,210 392.500,192.500 433,176 479,165.500 537,157.500 606.600,151 670,143.500 710.700,135 768.600,116 826,98 884,84 942,71 1003,58 1028.600,52.500 1093,36.500 1157,19.500 1195,7 1235,-6'; Y2='692,226 705,212.700 734,189.600 763,167.500 797.500,146.500 838,128.500 884,112.700 942,99 1000,85 1028.600,76.500 1093,60 1157,47.500 1221,37 1285.700,28.500 1350,21 1414,14 1478.600,7.500 1560,-6'
K1='715,226 728,212.700 760,186.700 791.700,163.600 832,142 872.700,127 930.600,112.500 1000,92.500 1028.600,83.500 1093,66.500 1157,53.600 1221,42.700 1285.700,33.700 1414,19.600 1543,9 1640,3 1700,-6'; K2='1700,-6 1690,3 1607,18 1543,31 1478.600,46.600 1400,62 1250,85 1130,103 1000,124 913,136 868,150 895,158 895,200 895,250 715,250'
FIN=[(p_,c) for p_,c in ((smooth(pts('2310,-272 2329,-277 2348.600,-281.500 2377,-293 2405.700,-305.700 2441,-323 2470,-340'))+'H2300z',RED),(smooth(pts('2300,-262 2327,-271 2359,-280.500 2395,-294 2430.700,-310.500 2463,-328 2480,-340'))+'H2530V-292L2484,-290'+smooth(pts('2484,-290 2441,-287 2395,-278 2359,-265.700 2323.600,-250 2298.600,-237.500 2270,-222'),False)+'z',YEL),
  (smooth(pts('2262,-211 2284,-225 2305.700,-238 2334,-251 2363,-262 2398.600,-273.500 2441,-282 2500,-285.500'))+'V-222'+smooth(pts('2500,-222 2459,-229 2430.700,-233 2395,-234.500 2359,-232 2323.600,-226 2284,-213 2259,-200 2240,-188'),False)+'z',BLACK))]
def draw(reg='OO-ABA',plain=False):
    s=A343.map(); s.marks=A343.marks; s.windows=[x for i,x in enumerate(A343.windows) if i not in(1,17,19,20,67,68)]; w=lambda i:s.windows.index(A343.windows[i]); s.aerials=['M491,2C500,-4 540,-4 549,2z','M373,2L383,1L393,-14L387,-14z','M1562,1L1572,1L1580,-13L1574,-13z','M1830,1L1838,1L1845,-10L1840,-10z']
    hull=''.join(f'<path d="{d}" fill="{c}"/>' for d,c in ((between(R1,R2),'url(#re)'),(between(Y1,Y2),'url(#ye)'),(smooth(pts(K1))+smooth(pts(K2)[:7],False)+'L'+'L'.join(K2.split()[7:])+'z','url(#bk)')))
    tail=''.join(f'<path d="{d}" fill="{c}"/>' for d,c in FIN)+sign(2229,2373,-189.600,-49)
    f=affine([(940,525),(1085,436),(1126,436),(1090,528)],[(1555,56.3),(1633.1,4.1),(1660.2,5.7),(1638,57.5)]); q=lambda t,c:'<path d="M'+'L'.join('%.1f,%.1f'%f(*p) for p in pts(t))+f'z" fill="{c}"/>'
    tip=q('960,512 1040,482 1100,452 1140,430 1060,420',RED)+q('950,522 1000,501 1070,474 1112,458 1150,446 1145,430 1100,449 1040,478 965,508',YEL)+q('935,532 1000,512 1070,490 1130,476 1140,452 1105,463 1050,485 1000,503 940,524',BLACK)
    top=fit(NAME,278,655.700,34,67,BLACK)
    if not plain: top+=letters(reg,2039.500,61,13,' id="tail"',colour='#23272b',wide=1.1,w=14)+'<path d="M2049,44h6v10h-6z" fill="#1c1c1e"/><path d="M2055,44h6v10h-6z" fill="#f6c213"/><path d="M2061,44h6v10h-6z" fill="#d2222d"/><path d="M2074,44h20v10h-20z" fill="#24408f"/>'+''.join(f'<circle cx="{2084+3.4*math.cos(math.pi*i/6):.2f}" cy="{49+3.4*math.sin(math.pi*i/6):.2f}" r=".600" fill="#f3d34a"/>' for i in range(12))
    svg=plane(s,hull=hull,tail=tail,top=top,tip=tip,blind=(w(2),w(18)),fin_colour='#f5f6f7',white_doors=f'<path d="{between(R1,Y2)}M1380,30H1440V130H1380z"/>',parts={'tip':'#f2f4f5'},
      defs=CFM_DEFS+grad('re',0,190,(0,'#e8141f'),(.5,'#e30613'),(1,'#a8040e'))+grad('ye',0,224,(0,'#ffcb1a'),(.5,'#fdc300'),(1,'#c08f00'))+grad('bk',0,224,(0,'#2b2b2e'),(.4,'#1a1a1c'),(1,'#0b0b0c')))
    return svg.replace('</svg>',sign(926,966,195,232)+sign(1190,1236,147,189)+'</svg>')
if __name__=='__main__': run(draw,['OO-ABA'])
