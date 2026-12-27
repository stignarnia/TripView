"""British Airways on the 747-400: measured on G-CIVW, 20 March 2019, right side, 24 July 2019, left side, and 18 July 2015, left side (tail). Letters, ribbon and arms after the airline's logo, as in british.py."""
from b747 import *; import british as BA; from british787 import DEFS,ribbon,mail,NAVY,sheen
RED='#d8232f'; PLANES={'G-CIVW':1}
B744.windows=[55.500,76,118,138.500,159,180,221,241.500,282,302,422]+[501+19.600*i for i in range(8)]+[876+20.500*i for i in range(7)]+[1038,1079,1118]+[1288+20.300*i for i in range(14)]+[2119-19.600*i for i in range(23)][::-1]
B744.upper=(66,[373+20.400*i for i in range(10)]+[634+20.100*i for i in range(9)])
F_=lambda a,b:smooth(pts(a))+smooth(pts(b),False).replace('C','C',1)+'z'
S1='M2280,-88L2434,-226L2434,-211'+smooth(pts('2434,-213 2475,-217 2500,-224 2540,-245 2580,-275 2620,-305 2660,-322 2700,-329 2790,-331'),False)+'L2740,-203'+smooth(pts('2740,-203 2660,-205 2600,-200 2560,-188 2500,-158 2460,-135 2420,-115 2380,-102 2340,-95 2290,-90'),False)+'z'
S2=smooth(pts('2350,-66 2400,-75 2450,-88 2500,-112 2540,-130 2580,-147 2620,-153 2650,-152 2710,-146'))+'L2660,-15'+smooth(pts('2660,-15 2640,-30 2620,-45 2590,-62 2555,-67 2520,-66 2470,-55 2420,-52 2385,-57 2350,-66'),False)+'z'
S3=smooth(pts('2240,-62 2266,-58 2290,-35 2320,-20 2360,-10 2400,-7 2440,-9 2480,-10 2520,-3 2560,8 2600,13 2720,14'))+'L2720,130L2655,130'+smooth(pts('2655,130 2632,104 2610,88 2580,73 2545,62 2520,58.500 2480,58 2440,64 2400,70 2370,68 2340,60 2310,45 2285,25 2262,-5 2243,-40'),False)+'z'
V=(60,-120); BANDS=(sheen('s1','#dd2630','#e0444d',[((2430,-150),34,.75),((2686,-265),34,.75)],V,((2300,-92),(2775,-300)))+sheen('s2','#1f2f7c','#5f6b9f',[((2622,-105),32,.72)],V,((2350,-66),(2700,-120)))
 +sheen('s3','#dd2630','#dd2630',[((2282,0),24,.6)],V,((2240,-50),(2720,60))))
def draw(reg,plain=False,arms=True):
    s=B744; tail=f'<path d="{S1}" fill="url(#s1)"/><path d="{S2}" fill="url(#s2)"/><path d="{S3}" fill="url(#s3)"/>'
    if not plain: tail+=letters(reg[-3:],2712,-354,13,colour='#30363b',w=13)
    hull=f'<path d="M-20,230.500H2500V330H-20z" fill="url(#navy)"/><path d="{S3}" fill="url(#s3)"/>'
    top=ribbon(322,735,39,135)+fit([BA.WORD1+BA.WORD2],530,1032,104,146,NAVY)+(BA.arms(1062,96,46,50) if arms else '')+'<circle cx="405" cy="163" r="5" fill="#4a5aa8"/><path d="M400.500,163h9" stroke="#dfe4f2" stroke-width="1"/>'
    if not plain: top+=mail(2010,186)+letters(reg,2056,186,13,' id="tail"',colour='#2b3035',wide=.95,w=13)
    blue=lambda i:grad(i,198,302,(0,'#22357f'),(.22,'#3b52a8'),(.55,'#1d2d6d'),(1,'#0a1130'))
    down=lambda g:f'<g transform="translate(0,9)">{g}</g>'   # Measured from 9 inches above Boeing's roof line.
    a=plane(s,hull=down(hull),tail=down(tail),top=down(top),dome=(1262,1352),defs=DEFS+BANDS+grad('navy',228,310,(0,'#22347a'),(.4,'#1b2a63'),(1,'#0b1233'))+grad('cw933',249,353,(0,'#22357f'),(.22,'#3b52a8'),(.55,'#1d2d6d'),(1,'#0a1130'))+grad('cw1276',210,314,(0,'#22357f'),(.22,'#3b52a8'),(.55,'#1d2d6d'),(1,'#0a1130')))
    m=lambda x,y:f'<path d="M{x},{y}h13v19h-13z" fill="#eef0f4"/><path d="M{x+2.500},{y+6}h8M{x+2.500},{y+12}h8" stroke="#26418f" stroke-width="1.700"/>'
    return a.replace('</svg>',m(971,280)+m(1314,241)+f'<path d="M1039,248.500V353M1382,209.500V314" fill="none" stroke="#0d1740" stroke-width="1.300"/></svg>')
