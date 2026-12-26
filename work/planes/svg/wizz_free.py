"""Wizz Air, from 2015, white, pink and blue: measured on 9H-WAK, 1 November 2022, left side, and 10 December 2022, right side. The outline of the word after the airline's logo."""
from kit import *
W6=(H.parent/'refs/logos/wizz_air.svg').read_text(); PINK='#e6007e'; BLUE='#12309b'
even=lambda a,n:[a+20.98*i for i in range(n)]
CABIN=dict(windows=even(246.5,23)+even(797.1,12)+even(1111.3,14),exits=(739.5,773),doors=(1060.4,))   # Two exits over the wing and one behind: the A321neo with 239 seats.
PLANES={'9H-WAK':'9H','HA-LZR':'HA'}
q=fin([(1279,240.4),(1227.8,239.5),(1237,427),(1110,390.3)],'A321')
def smooth(P):
    d=f'M{P[0][0]:.1f},{P[0][1]:.1f}'
    for i in range(len(P)-1): a,b,c,e=P[max(i-1,0)],P[i],P[i+1],P[min(i+2,len(P)-1)]; d+=f'C{b[0]+(c[0]-a[0])/6:.1f},{b[1]+(c[1]-a[1])/6:.1f} {c[0]-(e[0]-b[0])/6:.1f},{c[1]-(e[1]-b[1])/6:.1f} {c[0]:.1f},{c[1]:.1f}'
    return d
FRONT=smooth([(774,-10),(775.5,0),(775,12),(771,28),(761,47),(746,68),(731,86),(709,111.5),(680,141),(652,168),(645,176)])
REAR=smooth([(1428,-8),(1417,4),(1373,33),(1341,57),(1309,83),(1266,111),(1223,136),(1185,154),(1150,170)])
def word():
    d=re.findall(r'<path[^>]*?\sd="([^"]+)"',W6,re.S); return d
def logo(x,y,w):
    k=w/130; return f'<linearGradient id="wz" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2="60"><stop offset="0" stop-color="#e5117f"/><stop offset=".44" stop-color="#d2187f"/><stop offset=".6" stop-color="#2b1a80"/><stop offset="1" stop-color="#1b1873"/></linearGradient><g transform="translate({x},{y}) scale({k:.4f})" fill="url(#wz)" fill-rule="evenodd">'+''.join(f'<path d="{re.sub(chr(92)+"s+"," ",d)}"/>' for d in word())+'</g>'
def flag(kind,x,y):
    w,h=21,11.5; t=f'<g transform="translate({x},{y}) skewX(26)">'
    if kind=='9H': return t+f'<path d="M0,0h{w}v{h}h-{w}z" fill="#f4f5f6"/><path d="M{w/2},0h{w/2}v{h}h-{w/2}z" fill="#e23a3c"/></g>'
    return t+''.join(f'<path d="M0,{h/3*i:.2f}h{w}v{h/3:.2f}h-{w}z" fill="{c}"/>' for i,c in enumerate(('#cd2a3e','#f4f5f6','#436f4d')))+'</g>'
def draw(reg,plain=False,kind='A321ws',cabin=CABIN):
    tail=f'<path d="M900,-245H1900V30H900z" fill="{PINK}"/><path d="{q("M900,391.6L1105,391.6L1272.3,279.4L1340,234L1340,520L900,520z")}" fill="url(#wb)"/>'
    paint=f'<path d="{FRONT}H1900V-10z" fill="url(#wp)"/><path d="{REAR}H1900V-10z" fill="url(#wbh)"/>'
    top=logo(268,11,219.5)+text('wizzair.com',1088,42.5,36,'#fbfbfc','Montserrat-Bold',width=216)
    if not plain: top+=flag(PLANES[reg],1457,14.5)+f'<g id="tail">'+text(reg,1463,42.500,16.500,'#f1f3f7','Bold',width=56)+'</g>'
    cw=lambda i,a,b,c,e:f'<linearGradient id="{i}" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset=".25" stop-color="{b}"/><stop offset=".6" stop-color="{c}"/><stop offset="1" stop-color="{e}"/></linearGradient>'
    return plane(kind,hull=paint,tail=tail,top=top,neo={'nose':'url(#wn)','fan':'url(#wn)','rev':'url(#wn)','strake':'#d1006f','fin':'#d1006f'},pratt=True,over=text('wizzair.com',1017,283,34,'#fbfbfc','Montserrat-Bold',width=173),
      parts={'fence':PINK,'root':'#eceff1'},cabin=cabin,white_doors=f'<path d="{FRONT}H1900V-10z"/>',
      defs=grad('wp',0,165,(0,'#d3047a'),(.2,'#ee0a88'),(.55,'#e2007d'),(1,'#8d0b52'))+grad('wbh',0,165,(0,'#1b3dab'),(.25,'#183aa6'),(.6,'#112c90'),(1,'#0a1a5c'))+grad('wb',-233,10,(0,'#223a9e'),(1,'#1d36a0'))+cw('wn','#d9067c','#ee0a88','#e2007d','#8d0b52'))
if __name__=='__main__': run(draw,PLANES)
