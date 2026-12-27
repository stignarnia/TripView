"""Alitalia on the A330-200. EI-EJG in the livery of 2015, measured on its photo of 24 June 2019, left side; EI-EJP with the green band of 2005, on photos of 21 April 2019, right side, and 19 October 2014, left side. All laid flat."""
from a330 import *; import alitalia as AL; from skyteam import skyteam; from alitalia_free import GREEN,RED
W_='#f6f6f4'; p=lambda d,c:f'<path d="{moved(d,old)}" fill="{c}"/>'; line=lambda t:'M'+'L'.join(t.split())
F_=lambda y:float(__import__('numpy').interp(y,(0,25,50,75,100,130,170,200,240),(0,-16,-36,-60,-87,-122,-167,-200,-246)))
def ray(a,b): Y=(0,25,50,75,100,130,170,200,240); return smooth([(a+16+F_(y),y) for y in Y])+f'L{b+16+F_(240):.1f},240'+smooth([(b+16+F_(y),y) for y in Y[::-1]],False)+'z'
def new():
    """Stripes, and the fin with green, white, red."""
    rays=p(ray(1566,2300),'#fbfbf9')+''.join(p(ray(a,b),'#ebe5da') for a,b in ((1579,1610),(1626,1652),(1674,1696.500),(1729,1750),(1781,1792.500)))
    green='M2100,-400L1870,-58'+smooth(pts('1887,-51.500 1870,-30 1838.500,8 1801,49.500 1765.500,87.500 1708.500,146 1637,218 1610,245'),False)+'L1700,240'+smooth(pts('1700,240 1742,198 1794,140 1858.500,73.500 1901,30 1931,0'),False)+'L2228,-296L2113.700,-3L2069,97L2040,130L2120,120L2174,57L2200,-18L2360,-364V-400z'
    return rays,p(green,GREEN)+p('M2144,-177L1998,-20'+smooth(pts('1998,-20 1965.500,13.500 1901,78 1851,132 1790,199'),False)+'L1960,190L2026,106L2068,10z',RED)
def band():
    green=smooth(pts('142,132.500 180,124.500 222,111 250,102.500 272.600,95.500 288,90.800 305,88'))+'L1690,87.500'+smooth(pts('1690,87.500 1748,85.500 1770,79.500 1787,70.500 1806,55.500 1823,38.500 1840.500,18.500 1870,-14 1901,-49'),False)+'L2210,-364L2360,-380L2300,-20L2187,4L2100,3L2205,-264L1935,15'+smooth(pts('1935,15 1923,28 1898,52 1873,74 1844,96.500 1815,113 1787,122.500 1758,128.500 1720,132 1670,133.800'),False)+'L620,135L300,134z'
    return p(green,GREEN)+p('M2134,-157L1967.400,17L1873,115L2001,93.600L2045,87L2072.600,15z',RED)
PLANES={'EI-EJG':('RAFFAELLO SANZIO',[(469,538),(1464,1541)]),'EI-EJP':('MICHELANGELO BUONARROTI',[(457,515),(1494,1551)])}
def draw(reg,plain=False):
    name,dome=PLANES[reg]; s=A332.map(aerials=['M350,2L360,1L369,-14L363,-14z','M1603,1L1613,1L1619,-13L1614,-13z']); s.rows=rows; w=A332.windows; s.windows=[x for i,x in enumerate(w) if i not in (0,12)]
    if reg=='EI-EJG':
        rays,mark=new(); hull,tail=rays+mark,mark+(letters('JG',2200,-335,12,colour='#f3f5f4',w=19) if not plain else ''); top=AL.logo(290,87,236,56)+skyteam(163,77,'#a3a9ad',.62,True)+text('AIRBUS A330',1545,150,4.500,'#8a8f93','SemiBold',width=34)
        if not plain: top+=text(name,143,114,4,'#7c8186','SemiBold',width=50)+letters(reg,1615,146.500,11.500,' id="tail"',colour='#23292d',wide=.93,w=14)
        k=dict(colours=((0,'#e9e6df'),(.25,'#f3f1ec'),(.55,'#ebe8e1'),(.8,'#d2cec5'),(1,'#a9a59c')),white_doors='<path d="M1845,13.500L1772,87.500L1626,230H2100V0z"/>')
    else:
        mark=band(); hull,tail=mark,mark+'<path d="M1896,-41L1926,-69L2184,-331" stroke="#eceeee" stroke-width="7"/>'+(letters('JP',2203,-334,12,colour='#f3f5f4',w=19) if not plain else ''); top=AL.logo(307,34,235,32)+skyteam(163,77,'#a3a9ad',.62,True)
        if not plain: top+=text(name,275,147,4.500,'#5a6166','SemiBold',width=88)+letters(reg,1660,146,11.500,' id="tail"',colour='#23292d',wide=.85,w=14)
        k=dict(white_doors=f'<path d="M142,132L300,88H1700L1790,70L1840,18H1900V135H142z"/>')
    return plane(s,hull=hull,tail=tail,top=top,dome=dome,fin_colour=W_,door='#8f979d',**k)
if __name__=='__main__': run(draw,PLANES)
