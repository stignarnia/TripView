"""Ryanair on the 737 MAX 8-200: measured on 9H-VUR, 16 December 2021, left side, laid flat. Word and harp after the airline's logo, as in ryanair_free.py."""
from max8 import *; from ryanair_free import WORD,HARP
NAVY,GOLD='#0a1f5c','#f2b90f'; FLAGS={'EI':('v','#169b62','#ffffff','#ff883e'),'9H':('v','#ffffff','#cf142b')}
PLANES='9H-VUI 9H-VUO 9H-VUR 9H-VUV 9H-VUX 9H-VVA EI-IJC'.split()
TOP=pts('46,138 58,132.500 111,123 172,116.500 230,108.700 261,104 302,100 404,94.400 505,90 648,84.500 780,82.500 900,81.300 1005,79.900 1110,78.500 1180,76.800 1236,74.300 1320,66.500 1404,54.500 1477,43 1539,31.500 1560,27.500')
LET=[(303,374,[0,7]),(376,453.6,[1]),(447,520,[2,9]),(528.5,597.7,[3]),(607,680,[4,10]),(692,713,[5]),(729.6,798,[6,8])]
def flags(reg,x=1072.500,y=27.300,h=10.600,w=17):
    """The flag of the state and that of Europe, before the tail number. EI-IJC has only the Irish one (photo of 23 October 2025)."""
    f=FLAGS[reg[:2]][1:]; n=len(f); alone=reg[:2]=='EI'
    if alone: x,w=1098,21
    g=x+w+5.200; o=''.join(f'<path d="M{x+w/n*i:.2f},{y}h{w/n:.2f}v{h}h-{w/n:.2f}z" fill="{c}"/>' for i,c in enumerate(f))+f'<path d="M{x},{y}h{w}v{h}h-{w}z" fill="none" stroke="#9aa3aa" stroke-width=".4"/>'
    return o if alone else o+f'<path d="M{g},{y}h{w}v{h}h-{w}z" fill="#1d3a8c"/>'+''.join(f'<circle cx="{g+w/2+3.4*math.cos(math.pi*i/6):.2f}" cy="{y+h/2+3.4*math.sin(math.pi*i/6):.2f}" r=".600" fill="#f3d34a"/>' for i in range(12))
def tip_word(d,c,x=943,y=38,l=60,a=-51.500):
    g=box(d); k=l/(g[1]-g[0]); return f'<g transform="translate({x},{y}) rotate({a}) scale({k:.4f}) translate({-g[0]:.2f},{-(g[2]+g[3])/2:.2f})"><path d="{"".join(d)}" fill="{c}" fill-rule="evenodd"/></g>'
def draw(reg,plain=False):
    low=[(x,y+6.600) for x,y in TOP]; hull=f'<path d="{smooth(TOP)}V200H40z" fill="{GOLD}"/><path d="{smooth(low)}V200H40z" fill="url(#navy)"/>'
    top=fit(HARP,222.400,291.700,21.600,85.700,NAVY)+''.join(fit([WORD[i] for i in ds],a,b,19.500,77,NAVY) for a,b,ds in LET)
    if not plain: top+=flags(reg)+letters(reg,1131.500 if reg[:2]=='EI' else 1123.500,27.300,10.500,' id="tail"',colour='#30363b',wide=1.06,w=13)
    cowl=f'<path d="M500,152.500L670,150V200H500z" fill="{GOLD}"/><path d="M500,161.500L670,159V200H500z" fill="url(#navy2)"/>'
    return plane(MAX,hull=hull,tail=fit(HARP,1372,1519.600,-157.700,-26.800,GOLD),top=top,cowl=cowl,tip=f'<path d="M910,50.500H985V65H910z" fill="{GOLD}"/>'+tip_word(WORD,GOLD),fin_colour=NAVY,lead='#e8ecef',parts={'fairing':'url(#navy)','tip':NAVY,'scimitar':GOLD},white_doors=f'<path d="{smooth(low)}V200H40z"/>',
      defs=grad('navy',60,160,(0,'#122a72'),(.45,'#0c2261'),(1,'#050f33'))+grad('navy2',155,192,(0,'#102768'),(1,'#050f33')))
if __name__=='__main__': run(draw,PLANES)
