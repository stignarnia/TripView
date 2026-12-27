"""Alidaunia's AW139, for the line from Foggia to the Tremiti Islands: measured on I-LIDE, 13 June 2018, left side, set on Agusta's drawing by nine places from the nose to the tip of the tail. The coat of arms after a photo of 14 June 2018 from close by. Paint and signs were the same on 7 August 2020."""
from aw139 import *
RED,BLUE,NAVY='#d3201f','#1f3f8c','#0f1a5c'; PLANES={'I-LIDE':AW139}
WORD=re.search(r' d="([^"]+)"',L('alidaunia'))[1]
P_=lambda d,f:f'<path d="{d}" fill="{f}"/>'
# The stripe: its upper and its lower edge, and those of the blue in it.
TOP='12,100.5 36.8,99 57,98.1 76,97.6 92,96.8 108,95.8 140,92.8 172,89.2 188,87 212,82.7 236,78 260,73.4 284,69 332,60 356,56.2 388,52 412,49.8 436,48.3 468,46.3 474,46.1'; FOOT='12,100.8 36.8,100.3 57,101.7 76,101.4 92,101.1 108,100.6 140,98.4 172,95.4 188,93.2 212,89.2 236,84.6 260,79.2 284,74.2 332,65.4 356,62.2 388,56.8 412,53.2 436,50.5 468,47.1 474,46.2'
UP='57,99.3 76,98.9 92,98.2 108,97.4 140,94.7 172,91.3 188,89.1 212,84.8 236,80.2 260,75.4 284,70.7 332,61.8 356,58 388,53.6 412,50.9 440,48.6'; LOW='57,100.6 76,100.2 92,99.7 108,99 140,96.5 172,93.3 188,91.1 212,87 236,82.4 260,77.3 284,72.4 332,63.6 356,60.2 388,55.1 412,52 440,48.7'
band=lambda a,b:smooth(pts(a))+'L%.1f,%.1f'%pts(b)[-1]+smooth(pts(b)[::-1],False)+'z'
def arms():
    """The coat of arms of Apulia, in a box 100 wide: crown, castle's battlement with five discs, octagon, olive tree."""
    o='M50,48L81,60L94,90L81,121L50,134L19,121L6,90L19,60z'
    return (P_('M9,8C30,-3 70,-3 91,8L88,26C70,18 30,18 12,26z','#e8c62c')+'<path d="M12,26C30,18 70,18 88,26C70,33 30,33 12,26z" fill="none" stroke="#e8c62c" stroke-width="4"/><ellipse cx="50" cy="8.500" rx="10" ry="6" fill="#2b2a7c"/><circle cx="26" cy="11" r="4.500" fill="#1f9d55"/><circle cx="74" cy="11" r="4.500" fill="#1f9d55"/>'
      +P_('M2,38H98V122Q98,136 84,136H60L50,144L40,136H16Q2,136 2,122z','#2b2a7c')+P_('M0,36H100V54H0z','#e8c62c')+''.join(f'<circle cx="{x}" cy="45" r="5" fill="#1f9d55"/>' for x in (14,32,50,68,86))+P_(o,'#d8372f')+'<path d="M50,57L75,67L85,90L75,114L50,125L25,114L15,90L25,67z" fill="#6f7c8c"/>'
      +P_('M46,92C47,102 45,108 36,116L48,110L50,118L53,110L65,115C56,108 54,101 55,92z','#33241d')+P_('M33,91C27,84 31,76 37,76C37,67 47,64 52,68C60,64 68,70 66,77C72,80 71,90 64,92C58,97 53,92 50,94C44,97 37,96 33,91z','#1f9d55'))
def blades():
    """Bands on the blades of the tail rotor: yellow at the tip, then red and white. How far out, in parts of the radius, on the blade that stands up in the photo."""
    from aw139 import c; hub=(504.5,-22); o=''
    for a in (-109,-19.5,160.5,71):
        k=math.radians(a); u=(math.cos(k),math.sin(k)); n=(-u[1],u[0]); R=53.2
        for r0,r1,f in ((.88,1.05,'#c8952a'),(.70,.78,'#a01d22'),(.53,.61,'#a01d22'),(.38,.45,'#a01d22')):
            q=[(hub[0]+u[0]*R*r+n[0]*s,hub[1]+u[1]*R*r+n[1]*s) for r,s in ((r0,-14),(r1,-14),(r1,14),(r0,14))]; o+=P_('M'+'L'.join('%.1f,%.1f'%z for z in q)+'z',f)
    return o
def draw(reg,plain=False):
    s=PLANES[reg]; crown=q(*CROWN,fill=True)
    hull=(P_(band(TOP,FOOT),RED)+P_(band(UP,LOW),BLUE)
      +P_('M430,-60H560V30H505.4V16.3'+smooth(pts('505.4,16.3 496.4,14.4 485.9,13.4 471,13.4 461,14.4'),False)+'L440,16z',RED)+P_(band('461,10.8 466.9,9.7 475.3,8.5 488,8.8 497.5,10 509,12.6','459,12.6 463.5,11.8 472.2,10.7 486.9,10.9 495.4,12.1 508,14.7'),BLUE)
      +P_(crown,RED)+f'<clipPath id="cr"><path d="{crown}"/></clipPath><g clip-path="url(#cr)">{P_(band("150,8.6 160,5 168,2.9 177,1.9 193.7,1.3 212,1.8 236,4.6","150,11 160,7.4 168,5.2 177,4.1 193.7,3.4 212,3.4 236,4.8"),BLUE)}</g>'+P_('M308,20H321V28.2L312,24.6z',RED)
      +f'<path d="{"".join(s.glass[2:3]+s.glass[4:])}" fill="none" stroke="#9aa1a8" stroke-width="3.600"/><path d="M134,45.800H260" stroke="#3a444c" stroke-width=".9"/>')
    grille='<path d="M239.2,10.8H249.5V33H239.2z" fill="url(#gr)"/>'+''.join(f'<path d="M{x:.1f},27.200h1.100v5.800h-1.100z" fill="#aab2b8"/>' for x in (258,260,262,264))+'<circle cx="260" cy="20" r="1.900" fill="#9aa3aa"/><path d="M258,13.500h7.500v2h-7.500z" fill="#c3c9cd"/>'
    top=fit([WORD],144,201.5,24.4,34,NAVY)+grille+'<circle cx="311.900" cy="53.400" r="5.700" fill="#d8302a" stroke="#a11d1a" stroke-width=".5"/><path d="M310.900,52.200h3.400v2.600h-3.400z" fill="#f4e9e6"/>'+P_('M436.5,54.6L445.5,54.3V53.2L448.6,54.6L445.5,56V55.300L436.5,55.6z','#a01d22')
    top+=f'<g transform="translate(203.500,71.200) rotate(-10.400) scale(.089)">{arms()}</g><g transform="rotate(-10.400 214.600 80.800)">{text("REGIONE",214.6,80.8,12,BLUE,"SemiBold",width=43.5)}{text("PUGLIA",266.6,80.8,12,BLUE,"SemiBold",width=34.8)}</g>'
    top+=f'<g transform="translate(467.100,25.900) skewX(-10)">{text("AW",0,0,9.6,RED,"SemiBold",width=12.6)}{text("139",12.9,0,9.6,NAVY,"SemiBold",width=12.6)}</g>'
    if not plain: top+=f'<g transform="rotate(-2.300 99.300 108.300)">{letters(reg,99.300,101.900,6.500," id=%stail%s"%(chr(34),chr(34)),colour=NAVY,wide=1.02,w=16)}</g>'
    aerial=P_('M84.7,19.9L86.2,20.2L103.5,33.6L107,36.6L99,37.600L96.700,32.500z','#eef0f1')
    return plane(s,hull=hull,top=top,under=aerial,over_parts={'tailblade':blades()},parts={'cap':RED,'exhaust':'#2a211b','recess':'#5a4738','blade':'#4b4c45'},defs=grad('gr',10,33,'#5e666c','#30363b'))
