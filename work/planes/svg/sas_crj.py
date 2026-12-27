"""SAS on the CRJ-900 of CityJet. The livery of 2019 measured on EI-GEC, 2 July 2025, left side; that of 1998 on EI-FPS, 30 April 2025 and 25 January 2026."""
from crj import *; from sas_free import logo,ribbon,squares; from kit import sky
BLUE='#1b27a3'; HULL=((0,'#eceeef'),(.2,'#f7f8f8'),(.55,'#eceeef'),(.8,'#d3d7da'),(1,'#a6aeb4'))
REAR='M1192,-20L1190,8'+smooth(pts('1190,8 1180,12 1166,26 1152,42 1136,60 1108,77 1076,91 1040,102 1010,108'),False)+'H1330V-20z'
def new(reg,plain=False):
    s=CRJ9
    tail=f'<path d="M1193,20L1198,-12C1202,-24 1210,-34 1218,-42L1243,-68L1246,-76L1240,-90V-130H1420V40H1190z" fill="{BLUE}"/>'+logo(1217,-39.500,87,'#fff',33)
    top=ribbon(877,13,102,6.500)+f'<g transform="translate(146,31) scale(.74)">{sky(0,0)}</g>'+logo(224,13.500,212,'#d2d5d8',75)
    if not plain: top+=letters(reg,874,53,11,' id="tail"',colour='#474d52',wide=1.0,w=12)+ribbon(93,54,36,2.600)+text('Regin Viking',103,63,4.600,'#6b7277',width=20)
    cowl='<path d="M1005,-10h16.500q-3,30 -2.500,68h-16z" fill="#1c2f9c"/>'+text('Scandinavian',1024,31,12,'#54595e',width=56)
    return plane(s,hull=f'<path d="{REAR}" fill="url(#blue)"/>',tail=tail,top=top,cowl=cowl,colours=HULL,fin_colour='#f1f3f4',parts={'tip':'#1f2f9f','root':'#1a2590'},white_doors=f'<path d="{REAR}"/>',
      defs=grad('blue',0,106,(0,'#1a27ad'),(.3,'#1722a4'),(.7,'#111a86'),(1,'#0a1057')))
OLD='#23277f'
def old(reg,plain=False):
    s=CRJ9
    tail=f'<path d="M1100,-130H1420V40H1100z" fill="{OLD}"/>'+logo(1217,-38,87,'#fff',33)
    top=text('Scandinavian',221,31.500,33,'#9fa8b4',width=179)+text('Airlines',218,75,33,'#ffffff',width=101)+squares(851,9.500,60,13.500)
    if not plain: top+=letters(reg,917,53,11,' id="tail"',colour='#474d52',wide=1.0,w=12)
    top+=f'<rect x="100" y="45.500" width="8" height="8" fill="{OLD}"/>'+logo(101,48,6,'#fff')+squares(108.500,45.500,22,8)
    cowl='<path d="M1016,-10h50q-3,30 -3,68h-50q-1,-30 3,-68z" fill="#d6301f"/>'+text('Scandinavian',1019,26,9,'#f6f7f8',width=42)
    return plane(s,tail=tail,top=top,cowl=cowl,colours=((0,'#e4e4e1'),(.2,'#efefec'),(.55,'#e3e3e0'),(.8,'#c9cac8'),(1,'#9fa3a4')),fin_colour=OLD,parts={'tip':OLD,'root':OLD},tip=f'<g transform="translate(905,68) rotate(-38)">{logo(-14,-5,24,"#fff")}</g>',blind=(0,))
PLANES={'EI-GEC':new,'EI-FPS':old}
if __name__=='__main__': run(lambda r:PLANES[r](r),PLANES)
