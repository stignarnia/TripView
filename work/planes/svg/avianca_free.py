"""Avianca, 2013, and with the lower-case word of 2023. Measured on N750AV, 7 December 2019, left side, and 20 January 2026, right side, and N411AV, 2 January and 18 March 2024, left side, and 12 August 2026, right side. Letters and bird after the airline's logo, each letter where it stands on the plane."""
from kit import *; from kit738 import fit,box
from svgpathtools import parse_path
R,DEEP,O='#e1121a','#98060f','#f2650f'
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*?\sd="([^"]+)"',L('avianca_2023'))]
DOT,LAST,I,V_,N_,C_,A2,A1=D[:8]; BIRD=D[8:]   # In the order of the file: dot, last a, i, v, n, c, a, first a.
CAP='M352.5,0H391.5L461,110H424L409,83H334L319,110H283zM371,24L344,64H400z'
KEEP={'N750AV':('A320ws',True),'N411AV':('A320w',False)}
def bird(x0,x1,y0,y1,c):
    """The bird looks the other way on the left side."""
    return f'<g transform="translate({x0+x1},0) scale(-1,1)">{fit(BIRD,x0,x1,y0,y1,c)}</g>'
def flag(x,y,w,h):
    return f'<g transform="translate({x},{y}) scale({w/27:.4f},{h/14:.4f})"><path d="M0,0h27v14h-27z" fill="#f7b50c"/><path d="M0,7h27v3.500h-27z" fill="#1d2350"/><path d="M0,10.500h27v3.500h-27z" fill="#c8182a"/><circle cx="13.500" cy="7" r="1.900" fill="#d8dce0"/><circle cx="13.500" cy="7" r="1.100" fill="#6b3b2a"/></g>'
def draw(reg,new=False,plain=False):
    kind,tall=KEEP[reg]; s=shape(kind); W=s.W
    tail=(f'<path d="M1000,-245H{W}V40H1000z" fill="#f2f4f5"/><path d="M1100,30V-14L1238,-40L1226,-14L1211,9V30z" fill="{O}"/>'
      f'<path d="M1251,-100L1251,-84C1247,-68 1241,-54 1233,-39C1226,-18 1220,-6 1211,9V40H{W}V-213L1409.500,-176L1409,-215L1404,-245H1251z" fill="{R}"/>'
      f'<path d="M1233,-39C1268,-57 1302,-78 1330,-98C1360,-121 1386,-146 1412,-176C1409,-136 1400,-104 1389,-70C1378,-39 1364,-12 1349,12V40H1200L1211,9C1220,-6 1226,-18 1233,-39z" fill="url(#deep)"/>'+flag(1411,-232,28,14))
    # Below the fin the band goes on over the door to the belly.
    hull=f'<path d="M1212,7C1203,22 1192,34 1180,46C1171,53 1160,61 1150,67L1130,78L1100,97C1087,103 1073,109 1060,114C1040,124 1020,134 1000,142C975,152 950,159 920,168H1230C1255,120 1290,92 1312,65C1322,52 1335,33 1356,5z" fill="url(#band)"/>'
    top=(fit([D[7]],322,360,38,80,R)+fit([D[3]],358,402,38.5,79,R)+fit([D[2]],407,419,38.5,79,R)+fit([D[0]],406,420,23.5,34.5,R)+fit([D[6]],427,465,38,80,R)+fit([D[4]],471,511,38,79,R)+fit([D[5]],517,555,38,80,R)+fit([D[1]],561,599,38,80,R)) if new else \
        (fit([CAP],326,381,25,79.5,R)+fit([D[3]],374,418,38.500,79,R)+fit([D[2]],422,435,38.500,79,R)+fit([D[0]],421,436,22.500,33,R)+fit([D[6]],441,479,38,80,R)+fit([D[4]],486,525,38,79,R)+fit([D[5]],530,566,38,80,R)+fit([D[1]],570,608,38,80,R))
    top+=bird(225,301,21.500,97,R)+flag(92.500,80,26,13)+text('COLOMBIA',92.500,99,4.300,'#aeb4b9','SemiBold',width=26)+star(147,48.500,17,'#8c9499',words=False)+text('AIRBUS A320',64,83.500,4.300,'#aeb4b9','SemiBold',width=24)
    if not plain: top+=letters(reg,1044,66.500,11.800,' id="tail"',colour='#26282b',wide=.93,w=15)
    def cowl(x0,y0,x1,y1): w,h=x1-x0,y1-y0; return bird(x0+.31*w,x0+.62*w,y0+.25*h,y0+.72*h,'#f6f7f8')
    return plane(kind,hull,tail,top,cowl=cowl,strip='#e6e9ea',defs=grad('deep',-176,10,(0,'#8e0308'),(1,'#a3071c'))+grad('band',0,165,(0,'#cf0f1b'),(.45,'#e01119'),(.75,'#b80a12'),(1,'#6e0408'))+grad('redcowl',118,207,(0,'#cf0f18'),(.3,'#ec1c24'),(.65,'#d3101a'),(1,'#7d060c')),parts={'cowl':'url(#redcowl)','fence':R,'pod':'#c3c8cb'})
def run2():
    for n,a in (('N750AV',('N750AV',True)),('N411AV',('N411AV',False)),('N411AVn',('N411AV',True))): (H.parent/f'gen/{n}.svg').write_text(draw(*a))
if __name__=='__main__': run2()
