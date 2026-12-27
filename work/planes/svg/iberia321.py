"""Iberia, 2013, on the A321 with CFM56 engines: measured on EC-HUH, 8 May 2022, left side. Fin and red of the tail are those of iberia_free.py, further back; the word after the airline's logo."""
from iberia_free import *; from vueling321 import CLASSIC; from kit738 import fit
D=273.2; _l=re.findall(r'\sd="([^"]+)"',L('iberia_wordmark'),re.S)[-3:]; WD,BIRD,WING=[[d] for d in _l]; from form import smooth,pts
q=fin([(938.6,139.9),(902.6,140.6),(913,263.6),(820,243.500)],'A321')
_c=lambda t:[(460+x*.29333,130+(y-552)*.29333) for x,y in pts(t)]   # From the enlarged photo to the photo.
PLANES={'EC-HUH':'BENIDORM'}
def crown(x,y,w):
    k=w/18; return f'<g transform="translate({x},{y}) scale({k:.3f})" fill="none" stroke="#c9982f" stroke-width="1.100"><path d="M1.500,10.500H16.500M2,8.600H16M2,8.500C0,5.500 1.500,3.500 4,4.500C6,2.500 8,2.800 9,4C10,2.800 12,2.500 14,4.500C16.500,3.500 18,5.500 16,8.500M4.500,4.500L6,8.500M9,4V8.500M13.500,4.500L12,8.500M9,3.800V.800M7.900,1.900H10.100"/></g>'
def draw(reg,plain=False):
    name=PLANES[reg]
    edge=q('M'+'L'.join('%.1f,%.1f'%p for p in _c('1170,1060 1215,975 1262,900 1335,829'))+'L881,194.400L902,186.700L930,179.200L945,177.500'); e=[tuple(map(float,v.split(','))) for v in edge[1:].split('L')]
    a=q('M'+'L'.join('%.1f,%.1f'%p for p in _c('1325,800'))+'L881,181L902,172L933.300,162.200L948,159.500'); u=[tuple(map(float,v.split(','))) for v in a[1:].split('L')]
    tail=f'<path d="{smooth(e)}L1800,-90V60H1400z" fill="{R}"/><path d="{smooth(u)}L1800,-190V-245H1450z" fill="{Y}"/>'
    x0=float(np.interp(0,[-v[1] for v in e][:3],[v[0] for v in e][:3])) if e[0][1]>0 else e[0][0]
    hull=f'<path d="M{x0+8:.1f},-14L{x0:.1f},0'+smooth([(x0,0),(1431,27),(1402,58),(1375,93),(1345,130),(1313,170)],False)+'V190H1543L1581,154C1603,147 1623,133 1640,108C1652,90 1660,60 1665,-20z" fill="url(#red)"/>'
    top=fit(WD,348,601.900,49.500,23.500,R)+text('AIRBUS A321',352.700,73.500,4.200,'#b4b9bd','SemiBold',width=44)+'<ellipse cx="226" cy="33.400" rx="7" ry="6.400" fill="#3a2f9c"/>'+text('oneworld',220.500,34.700,3.400,'#e6e6f4','SemiBold',width=11)
    if not plain: top+=text(name,92.800,98.500,4.800,'#5d6368','SemiBold',width=33)+crown(1209.600,83.500,18.400)+letters(reg,1266.800,84,11,' id="tail"',colour='#30363c',wide=1.03,w=14)+'<g transform="translate(1238.500,84)"><rect width="17.500" height="11" fill="#c8102e"/><rect y="2.750" width="17.500" height="5.500" fill="#f6c213"/></g>'
    def cowl(x0,y0,x1,y1): w,h=x1-x0,y1-y0; return fit(WD,x0+.38*w,x0+.66*w,y0+.40*h,y0+.31*h,R)+fit(BIRD,x0+.685*w,x0+.785*w,y0+.445*h,y0+.33*h,R)+fit(WING,x0+.73*w,x0+.795*w,y0+.355*h,y0+.285*h,Y)
    return plane('A321',hull,tail,top,cowl=cowl,cabin=CLASSIC,mask=True,defs=grad('red',0,165,(0,'#d9202f'),(.3,'#dc2534'),(.7,'#c31527'),(1,'#7f0c18')),parts={'pod':'#c3c8cb'},white_doors='<path d="M1456,3L1410,46L1367,101L1313,176H1573V-10H1465z"/>')
if __name__=='__main__': run(draw,PLANES)
