"""airberlin, 2008, on the A330-200: measured on D-ALPI, 20 July 2015, left side, laid flat, and 11 March 2016, right side. Letters and sign after the airline's logo; the sign stands in the fin as on the photo."""
from a330 import *; import numpy as np; from airberlin_free import SIGN,RED,affine,word
EDGE=moved(smooth(pts('740,199 1000,200 1180,199 1260,190 1326,176 1394,158 1499,134 1582,109 1647,83 1698,58.500 1753.600,31 1790,7.600 1812,-9 1841,-25 1872,-42 1899,-62')),old)
def draw(reg='D-ALPI',plain=True):
    m=affine([(0,112),(56,0),(114,37),(100,102),(38,145),(18,54)],[old(*q) for q in [(2090,-122),(2205,-323),(2264,-278),(2222,-113),(2139,-73),(2119,-213)]])
    halo=moved(smooth(pts('2165.600,-318 2195,-332 2230.400,-337 2265.800,-332 2305,-312'))+'L2215,-20'+smooth(pts('2195,-24 2171.500,-15.800 2136,-8.700 2100.700,-11 2071,-26 2058,-54 2058,-84 2068,-122 2089,-189.600 2109.600,-260'),False)+'L2140,-310z',old)
    red=f'{EDGE}L2130,-335V-400H2470V260H740z'; tail=f'<path d="{red}" fill="url(#rf)"/><path d="{halo}" fill="#f5f6f7"/><path transform="{m}" d="{"".join(SIGN)}" fill="{RED}" fill-rule="evenodd"/><path d="M1841,-22L1872.500,-38L1900.500,-54.300L1921,-70L2182,-335" fill="none" stroke="#a4abb0" stroke-width="6"/>'
    hull=f'<path d="{smooth(pts("215,214 260,210.500 300,208 380,204.500 456,202 620,200 740,199"))}V260H215z" fill="url(#rb)"/><path d="{red}" fill="url(#rb)"/><path d="{EDGE}" fill="none" stroke="#a4abb0" stroke-width="4"/>'
    cowl=word(746,832,209,228,'#eef0f2')+text('.com',833,228,24,'#eef0f2','Light',width=37)
    s=A332P.map(); s.rows=rows; s.windows=A332P.windows[1:]; svg=plane(s,hull=hull,tail=tail,top=word(282,690,40,117.500,RED),cowl=cowl,parts={'cowl':'url(#rc)','tip':'url(#rt)'},white_doors=f'<path d="{red}"/>',dome=(468,530),
      defs=grad('rb',0,224,(0,'#e2231a'),(.35,'#ea2a20'),(.7,'#c91a13'),(1,'#7a0d0a'))+grad('rf',-364,20,(0,'#dd2018'),(1,'#e5261c'))+grad('rt',0,60,(0,'#dd2018'),(1,'#b81710'))+grad('rc',159,284,(0,'#d21e16'),(.25,'#ec3026'),(.6,'#d81f17'),(1,'#7c0e0a')))
    return svg.replace('</svg>',f'<g transform="translate(1470,49) rotate(-34)">{word(0,40,-7.500,0,"#f6f7f8")}</g></svg>')
if __name__=='__main__': run(draw,['like-AB-A332'])
