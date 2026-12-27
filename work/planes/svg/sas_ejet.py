"""SAS, 2019, on the Embraer 195: measured on SE-RST, 26 September 2025, left side. Letters, ribbon and sign as in sas_free.py."""
from ejet import *; from sas_free import logo,ribbon; from kit import sky
BLUE='#1b27a3'; TIPB='#1f2f9f'; PLANES={'SE-RST':E195}
HULL=((0,'#eceeef'),(.2,'#f7f8f8'),(.55,'#eceeef'),(.8,'#d3d7da'),(1,'#a6aeb4'))
REAR='M1330,-70L1301,-38L1262,3'+smooth(pts('1262,3 1256,18 1236,37 1202,59 1174,76 1130,87 1085,100 1040,116 1000,131 970,141'),False)+'H1540V-70z'
def draw(reg,plain=False):
    s=PLANES[reg]; tail=f'<path d="{REAR}" fill="{BLUE}"/><path d="M1540,-215H1420L1262,-10V20H1540z" fill="{BLUE}"/><path d="M1200,-42L1306,-42L1262,3H1160z" fill="#f1f3f4"/>'+logo(1333.500,-68.500,128,'#fff')
    top=ribbon(961,17,137,7.500)+sky(159,35)+logo(233,12,257,'#c6cbd0',80)
    if not plain: top+=letters(reg,953,59,10.500,' id="tail"',colour='#474d52',wide=.95,w=11)+ribbon(84,61,44,3)
    a=[q for n,q,_ in s.parts if n=='cowl'][0]; x=min(float(v) for v in re.findall(r'(-?[\d.]+),',a))
    cowl=f'<path d="M{x+15.500:.1f},80h7.500v100h-7.500z" fill="#1c2f9c"/>'+text('Scandinavian',x+33,140,12.500,'#54595e',width=61)
    return plane(s,hull=f'<path d="{REAR}" fill="url(#blue)"/>',tail=tail,top=top,cowl=cowl,colours=HULL,fin_colour='#f1f3f4',parts={'tip':TIPB},white_doors=f'<path d="{REAR}"/>',
      defs=grad('blue',0,130,(0,'#1a27ad'),(.3,'#1722a4'),(.7,'#111a86'),(1,'#0a1057')))
if __name__=='__main__': run(draw,PLANES)
