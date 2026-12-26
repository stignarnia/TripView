"""Air Europa, from 2015: measured on EC-MUZ, 22 October 2020, left side, and EC-MVY, 18 August 2019, right side. Letters and sign after the airline's logo."""
from kit738 import *
PLANES={'EC-MUZ':1,'EC-MVY':1}; BLUE='#1f68cc'
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',open(H.parent/'refs/logos/air_europa.svg').read())]; B=[box([d]) for d in D]; w=max(range(len(D)),key=lambda i:B[i][3]-B[i][2]); SIGN=[D[w]]; WORD=[d for i,d in enumerate(D) if i!=w]
def draw(reg,plain=False):
    tail=f'<path d="M900,-290H1620V30H900z" fill="{BLUE}"/>{level(fit(SIGN,1400,1508,-131.500,-54.500,"#f4f6f7"))}'
    top=fit(WORD,237,605,W-34,W+38,BLUE)+sky(152,W-4,'#3f5fa8')
    if not plain:
        top+=f'<path d="M1082,{W-29:.1f}h37v14h-37z" fill="#c8202c"/><path d="M1082,{W-25.5:.1f}h37v7h-37z" fill="#f7c215"/><path d="M1090,{W-24:.1f}h4.500v4q-2.250,2.500 -4.500,0z" fill="#b5472a"/>'+letters(reg,1128,W-26.5,11,' id="tail"',colour='#23356e',wide=1.05,w=15)
    y=W+24; top+=f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{text("BOEING 737-800",1131,y,7,"#23356e","ExtraBold",width=79)}</g>'
    tip=f'<path d="M{X(1372)},{Y(488)}L{X(1446)},{Y(516)}H{X(1500)}V{Y(330)}H{X(1372)}z" fill="{BLUE}"/>'+sized(SIGN,X(1453),Y(431),Y(449)-Y(412),X(1470)-X(1436),'#f4f6f7')
    return plane(tail=tail,top=top,tip=tip,dome=(838,928),fin_colour=BLUE)
if __name__=='__main__': run(draw,PLANES)
