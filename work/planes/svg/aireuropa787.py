"""Air Europa on the 787-8: measured on EC-MMY, 2 February 2024 and 10 February 2025, left side, and EC-MIH, 26 January 2025, right side, and 14 September 2025, left side. Letters and sign after the airline's logo."""
from b787 import *; from svgpathtools import parse_path
BLUE='#1580d6'; INKB='#2a3138'
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',L('air_europa'))]; B_=[box([d]) for d in D]; _w=max(range(len(D)),key=lambda i:B_[i][3]-B_[i][2]); SIGN=[D[_w]]; WORD=[d for i,d in enumerate(D) if i!=_w]
PLANES={'EC-MMY':('Desde 1218','Universidad de Salamanca. VIII Centenario'),'EC-MIH':('','Julio Iglesias')}
def thin(t,x0,x1,foot,cap,c=INKB): return text(t,x0,foot,cap/.714,c,'Light',width=x1-x0)
def dreamliner(x,y,c=INKB):
    """The maker's sign, from x on and standing on y: 167 inches wide."""
    return thin('DREAM',x,x+87,y,16.500,c)+thin('LINER',x+102,x+167,y,16.500,c)+f'<path d="M{x+81},{y-25}C{x+103},{y-23} {x+103},{y+8} {x+79},{y+9}C{x+96},{y+4} {x+97},{y-18} {x+81},{y-25}z" fill="{c}"/>'
slant=lambda t,y,a=.2:f'<g transform="translate({y*a:.2f},0) skewX({-math.degrees(math.atan(a)):.2f})">{t}</g>'
def draw(reg,plain=False):
    a,b=PLANES[reg]; s=B788
    tail=f'<path d="M1700,40L1740,-4C1776,-11 1800,-26 1825,-45L1862,-80L2079,-303L2100,-345H2230V60H1700z" fill="{BLUE}"/>'+fit(SIGN,1906,2077,-158,-47,'#f4f6f7')
    top=fit(WORD,322,845,27,125,BLUE)+f'<g transform="translate(183,87) scale(1.12)">{sky(0,0,"#4a6382")}</g>'+dreamliner(1499,157)+slant(text('BOEING 787-8',1594,123.500,6.500,INKB,'ExtraBold',width=70),123.500)
    top+='<path d="M784,192h18v26h-18z" fill="#26418f"/>' if 0 else ''
    if not plain:
        r=letters(reg,1591,50,12.500,' id="tail"',colour='#1f262c',wide=1.03,w=14); top+=(r if reg=='EC-MMY' else slant(r,62.500))+'<g transform="translate(1552,48)"><path d="M0,0h30v13h-30z" fill="#c8202c"/><path d="M0,3.250h30v6.500h-30z" fill="#f4bf12"/></g>'
        if a: top+=text(a,87,140,9.500,'#3a4249','SemiBold',width=54)+text(b,86,156.500,9.500,'#3a4249','SemiBold',width=217)
        else: top+=text(b,90,152,14,'#2b3238','SemiBold',width=74)
    cowl='<path d="M784,194h17v26h-17z" fill="#26418f"/><path d="M787,205h11M787,209h11" stroke="#fff" stroke-width="1.600"/>'
    return plane(s,tail=tail,top=top,cowl=cowl,dome=(664,738),parts={'lip':'#aeb6bc'})
if __name__=='__main__': run(draw,PLANES)
