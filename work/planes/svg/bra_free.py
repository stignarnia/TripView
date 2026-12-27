"""Braathens (BRA) on the ATR 72-600, flying for SAS: measured on SE-MKE, 5 March 2026, left side, and 7 May 2026, right side. Letters drawn as strokes of even width."""
from atr import *
ATR72_BLADES=[d for n,d,_ in ATR72.parts if n=='blade'][:2]
GREY='#a3a8ad'; DARK='#6f6b68'
# Width and path in a height of 100; the pen is 19 wide.
AB={'B':(80,'M9.500,9.500H50C72,9.500 72,47 48,47H20M48,47C78,47 76,90.500 48,90.500H9.500V9.500'),'R':(82,'M9.500,108V9.500H50C76,9.500 76,56 48,56H24M46,56L74,108'),'A':(92,'M4,110L40,14Q43,9.500 48,9.500Q54,9.500 57,16L86,110M26,70H72'),
    'F':(66,'M9.500,108V24Q9.500,9.500 24,9.500H64M9.500,53H56'),'L':(62,'M9.500,0V90.500H60'),'Y':(82,'M2,-8L40,56L78,-8M40,52V108'),'G':(84,'M76,24Q70,9.500 46,9.500C0,9.500 0,90.500 46,90.500H72V53H46'),'.':(20,'M9.500,79V108'),'S':(74,'M68,24Q64,9.500 40,9.500C2,9.500 2,48 38,48.500C76,50 74,90.500 38,90.500Q10,90.500 6,74'),'E':(66,'M64,9.500H9.500V90.500H64M9.500,50H56')}
def word(t,x0,x1,y0,y1,c,lean=.22,gap=9):
    w=sum(AB[a][0]+gap for a in t)-gap; v=(y1-y0)/100; k=(x1-x0-lean*(y1-y0))/w; o='';X=0
    for a in t: o+=f'<path transform="translate({X},0)" d="{AB[a][1]}"/>'; X+=AB[a][0]+gap
    i=f'w{len(t)}'; return f'<clipPath id="{i}"><path d="M-9,0H{X+9}V100H-9z"/></clipPath><g transform="matrix({k:.4f},0,{-lean*v:.4f},{v:.4f},{x0+lean*(y1-y0):.2f},{y0})" fill="none" stroke="{c}" stroke-width="19"><g clip-path="url(#{i})">{o}</g></g>'
BANDS=[('#1767d2',-170,-170),('#f2c21d',-145,-144),('#c51f45',-129,-122),('#12a3c6',-112,-107),('#f98d28',-93,-91),('#3f78d3',-74,-73),('#57b522',-54,-56),('#0b8bbd',-34,-38),('#9a9a98',-10,-19)]
def draw(reg,plain=False):
    tail=''
    for c,a,b in BANDS: tail+=f'<path d="M700,{a}C820,{a-1.5} 880,{b} 940,{b}H1100V40H700z" fill="{c}"/>'
    tail+='<path d="M985,1.500H1040V30H975z" fill="#eef0f1"/>'
    top=word('BRA',607,775,16.500,72,GREY)+word('FLYGBRA.SE',207,370,61.500,83,DARK)
    if not plain: top+=letters(reg,878,32,12.500,' id="tail"',colour='#24282c',wide=.98,w=15)
    tips=''.join(f'<clipPath id="t{i}"><path d="{d}"/></clipPath><path clip-path="url(#t{i})" d="M350,{y}h26v10h-26z" fill="#e0b52c"/>' for i,(d,y) in enumerate(((ATR72_BLADES[0],-68),(ATR72_BLADES[1],78))))
    return plane(ATR72,tail=tail,top=top,fin_colour='#9a9a98').replace('</svg>',tips+'</svg>')
PLANES={'SE-MKE':1}
if __name__=='__main__': run(draw,PLANES)
