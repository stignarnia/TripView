"""Air France, 2009: measured on F-HBND, 31 August 2019, left side; F-GRHK, 12 March 2015, right side."""
import math; from kit import *
Q={k:fin([(443,24),(322,38),(350,448),(53,364)],k) for k in('A319','A320')}; P=re.findall(r'd="([^"]+)"',L('air_france')); HORSE=re.findall(r'<path\s[^>]*?\bd="([^"]+)"',L('air_france_seahorse'))
PLANES={'F-HBND':('A320w',(977,1064)),'F-GRHK':('A319',None)}
def draw(reg,plain=False):
    kind,dome=PLANES[reg]; s=shape(kind); a320=s.kind=='A320'; q=Q[s.kind]; e=0; B='#101f52'; R='#ee2a24'
    if plain: dome=None
    tail=''.join(f'<path d="{q(d)}" fill="{c}"/>' for d,c in (('M338,28L345,-10L440,-10L413,24L175,322C150,355 140,402 100,406L45,409C70,400 85,342 100,322z',B),('M460,2L185,342C160,375 150,405 122,407L140,407C172,404 185,370 207,340L470,16z',B),('M440,87L213,362C195,385 188,404 168,406L176,406C200,402 212,382 227,361L440,101z',B),('M430,146L250,358C235,378 225,404 204,405L262,404C300,402 305,380 325,352L420,235z',R)))
    x,y=q.to(322,110); tail+=''.join(f'<circle cx="{x+6.6*math.cos(math.pi*i/6):.1f}" cy="{y+6.6*math.sin(math.pi*i/6):.1f}" r="1" fill="#f7c600"/>' for i in range(12))
    top=f'<g transform="translate({234.5+e:.1f},19) scale(1.457)"><path d="{P[0]}" fill="{R}"/><path d="{P[1]}" fill="{B}"/></g>'+text(f'Airbus A{s.kind[1:]}',299+e,80,5.6,'#5b6470')+text('AIRFRANCE KLM',80+e,91,5.4,'#4a5f8c','SemiBold')
    if not plain: top+=sky(155,51)+letters(reg,*((1043,30,11.5) if a320 else (884,28.5,11.5)),' id="tail"',colour='#2a3140',wide=1.1,w=14)
    cowl=lambda x0,y0,x1,y1:f'<g transform="translate({x0+9:.1f},{(y0+y1)/2-9:.1f}) scale(.034)"><circle cx="249" cy="252" r="236" fill="#fff"/>'+f'<g fill="#1b2d63">'+''.join(f'<path d="{d}"/>' for d in HORSE[1:])+'</g></g>'
    return plane(kind,tail=tail,top=top,dome=dome,cowl=cowl)
if __name__=='__main__': run(draw,PLANES)
