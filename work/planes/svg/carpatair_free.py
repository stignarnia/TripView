"""Carpatair: measured on YR-ABA, 20 September 2022 and 26 March 2023, right side, and 15 November 2023, left side."""
from kit import *
PLANES={'YR-ABA':'A3192'}; q=fin([(1787,288),(1695,285),(1711,580),(1488,513)],'A319'); GREEN='#0a9384'; TITLE=open(H.parent/'refs/logos/carpatair_title.txt').read()
BOX='M1602,411L1717,417L1711,516L1598,510z'; PEAKS=('M1636,448L1603,503L1668,506z','M1645,457L1667,422L1707,508L1672,506.500z')
def draw(reg,plain=False):
    path=lambda f,w:f'<path d="{f(BOX)}" fill="none" stroke="#f6f8f8" stroke-width="{w}"/>'+''.join(f'<path d="{f(d)}" fill="#f6f8f8"/>' for d in PEAKS)
    tail=f'<path d="M900,-245H1353V30H900z" fill="{GREEN}"/>'+path(q,2.3)
    # The same sign on the engine, 38 inches wide.
    small=lambda x,y:lambda d:re.sub(r'(-?[\d.]+),(-?[\d.]+)',lambda m:'%.2f,%.2f'%(x+(float(m[1])-1598-(510-float(m[2]))*.04)*.332,y+(float(m[2])-411-(float(m[1])-1600)*.052)*.318),d)
    lip=lambda x0,y0,x1,y1:path(small(445,147),1)
    top=f'<path d="{TITLE}" fill="{GREEN}" fill-rule="evenodd"/>'
    if not plain: top+=''.join(f'<path d="M{826.500+i*5.75},81.500h5.750v11.500h-5.750z" fill="{c}"/>' for i,c in enumerate(('#1c2f7c','#f3cf2e','#cf2433')))+letters(reg,848,81.5,11.5,' id="tail"',colour='#262b30',wide=1.0,w=14)
    return plane(PLANES[reg],tail=tail,top=top,defs=grad('green',118,207,(0,'#12a896'),(.25,'#17ab9a'),(.6,'#078374'),(1,'#04594f')),parts={'cowl':'url(#green)','fence':GREEN},cowl=lip)
if __name__=='__main__': run(draw,PLANES)
