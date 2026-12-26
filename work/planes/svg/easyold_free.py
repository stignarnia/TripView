"""easyJet before 2015, white with the address in orange: A320 measured on G-EZUL, 8 August 2013, left side; the same on G-EZUN, 28 November 2013, and HB-JZZ, 4 December 2014. Letters after the airline's logo; ".com" drawn from exact shapes."""
import sys,pathlib; H_=pathlib.Path(__file__).parent; sys.path[:0]=[str(H_),str(H_/'a320')]
from kit import *; import easyjet as J
O='#f05e1c'; PLANES={'G-EZUL':'A320'}
el=lambda x,y,a,b:f'M{x-a:.2f},{y}a{a},{b} 0 1 0 {2*a:.2f},0a{a},{b} 0 1 0 {-2*a:.2f},0z'
def com(c):
    ring=lambda x,a:el(x,50.700,a,27)+el(x,50.700,a-9.500,20.300)
    m='M923,24.500H931L932,33C937,26.500 945,23.700 953,23.700C962,23.700 968,27 971,33.500C977,26.500 985,23.700 993,23.700C1006,23.700 1011,31 1011,43V77H1002V45C1002,35 998,30.500 990,30.500C980,30.500 972.500,37 972.500,47V77H963.500V44C963.500,35 959.500,30.500 951.500,30.500C941,30.500 932.500,38 932.500,49V77H923z'
    return (f'<circle cx="777" cy="70" r="7.800" fill="{c}"/><clipPath id="oc"><path d="M780,10H843L832,34L815,50.700L834,66L845,90H780z"/></clipPath><path clip-path="url(#oc)" d="{ring(821,31)}" fill="{c}" fill-rule="evenodd"/><path d="{ring(885,33)}" fill="{c}" fill-rule="evenodd"/><path d="{m}" fill="{c}"/>')
word=lambda x0,x1,y0,y1,c:f'<path transform="translate({x0},{y0}) scale({(x1-x0)/397.4:.4f},{(y1-y0)/89.1:.4f}) translate(-1.9,-159.7)" d="{J.LOGO}" fill="{c}" fill-rule="evenodd"/>'
def draw(reg,plain=False):
    kind=PLANES[reg]; W=shape(kind).W
    tail=f'<path d="M900,-245H{W}V30H900z" fill="{O}"/><path d="M1165,-3L1206.5,-39.6L1368.8,-229.2" fill="none" stroke="#dfe4e7" stroke-width="3.500"/><g transform="translate(1323,-114) rotate(-46.500) scale(.543) translate(-200.600,-199)"><path d="{J.LOGO}" fill="#f6f7f8" fill-rule="evenodd"/></g>'
    top=word(289,765,12.500,95,O)+com(O)
    if not plain: top+=letters(reg,1011,97,10.500,' id="tail"',colour='#26292c',wide=1.02,w=15)+'<path d="M1075,97h19v10.500h-19z" fill="#24327e"/>'+''.join(f'<circle cx="{1084.5+3.3*math.cos(math.pi*i/6):.2f}" cy="{102.2+3.3*math.sin(math.pi*i/6):.2f}" r=".5" fill="#f3d34a"/>' for i in range(12))
    cowl=lambda a,b,c,d:word(a+.27*(c-a),a+.79*(c-a),b+.39*(d-b),b+.60*(d-b),'#f8f9fa')
    return plane(kind,'',tail,top,cowl=cowl,parts={'cowl':'url(#oc2)','fence':O,'pod':'#e85a1c'},defs=grad('oc2',118,207,(0,'#e8591a'),(.25,'#f8702c'),(.6,'#ee5c1a'),(1,'#96370c')))
import math
if __name__=='__main__': run(draw,PLANES)
