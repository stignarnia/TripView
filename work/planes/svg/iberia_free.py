"""Iberia, 2013, here with the sign of its alliance: measured on EC-NFZ, 30 January 2021, left side."""
from kit import *
q=fin([(477,14),(364,20),(383,405),(92,328)]); R,Y='#d7192d','#f5a81c'
W=re.search(r'viewBox="([^"]+)"',L('oneworld_logo'))
PLANES={'EC-NFZ':('A320ws','')}
def draw(reg,plain=False):
    kind,name=PLANES[reg]
    tail=f'<path d="M1000,-245H1520V30H1000z" fill="{R}"/><path d="{q("M100,330C140,283 185,233 260,187C300,166 350,153 447,146L560,140L560,-60L200,-60z")}" fill="#f2f4f5"/><path d="{q("M205,205C250,155 300,120 370,98C400,91 430,89 463,88L560,84L560,-60L200,-60z")}" fill="{Y}"/><path d="M1000,30H1160L1171,1L1187,-17L1150,-45L1000,-60z" fill="#f2f4f5"/>'
    hull=f'<path d="M1183,-10L1171,3L1137,46C1120,63 1106,83 1094,101C1077,126 1062,147 1040,176H1270L1308,154C1330,147 1350,133 1367,108C1379,90 1387,60 1392,-10z" fill="url(#red)"/>'
    N1='#1d2d63'; top=text('member of',250,27,17.5,N1,'LightItalic',width=85)+text('one',250,79.5,88,N1,'ExtraBold',width=156)+text('world',415,79.5,86,N1,'Light',width=210)+text('IBERIA',247,115.5,25.5,R,'ExtraBold',width=122)
    if not plain: top+='<radialGradient id="globe" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#6fa8dc"/><stop offset="1" stop-color="#16246b"/></radialGradient><circle cx="231.500" cy="29" r="6.500" fill="url(#globe)"/>'+letters(reg,982,84,11,' id="tail"',colour='#30363c',wide=1.0,w=14)+'<g transform="translate(953,84)"><rect width="18" height="11" fill="#c8102e"/><rect y="2.750" width="18" height="5.500" fill="#f6c213"/></g>'
    return plane(kind,hull,tail,top,neo={},over=text('IBERIA',1034,1362,15,R,'ExtraBold',width=48)+f'<path d="M1088,1362C1094,1358 1096,1351 1106,1348C1104,1356 1098,1362 1088,1362z" fill="{R}"/><path d="M1096,1350C1100,1347 1103,1345 1108,1344L1106,1348C1102,1348 1099,1349 1096,1350z" fill="{Y}"/>',defs=grad('red',0,165,(0,'#d9202f'),(.3,'#dc2534'),(.7,'#c31527'),(1,'#7f0c18')),parts={'fence':R,'pod':'#c3c8cb'},mask=True,white_doors=f'<path d="M1183,3L1137,46L1094,101L1040,176H1300V-10H1192z"/>')
if __name__=='__main__': run(draw,PLANES)
