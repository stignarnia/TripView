"""Lufthansa, 2018, on the A350-900: measured on D-AIXP, 21 September 2024, right side, and 14 June 2025, left side. Crane and word after the airline's logo (lh_trace.py)."""
from a350 import *; import json
BLUE='#05164d'; J_=json.load(open(H.parent/'refs/logos/lufthansa.json')); PLANES={'D-AIXP':'Braunschweig'}
EDGE='M2240,-58.400L2182,10'+smooth(pts('2182,10 2149,57 2115,98 2076,136 2037,170 1970,232'),False)+'V300H2720V-340H2240z'
flag=lambda x,y,w,h,*c:''.join(f'<path d="M{x},{y+h/3*i:.2f}h{w}v{h/3:.2f}h-{w}z" fill="{k}"/>' for i,k in enumerate(c))
def draw(reg,plain=False):
    s=A359; crane=lambda x,y,r,c:fit(J_['sign'],x-r,x+r,y-r,y+r,c)
    tail=f'<path d="M2100,60L2182,10L2290,-107L2508,-340H2720V60z" fill="{BLUE}"/><path d="M2166,2C2182,-4 2198,-13 2212,-27L2240,-58.400L2300,-121" fill="none" stroke="#f3f5f6" stroke-width="22"/><path d="M2296,-117L2497,-322.400" fill="none" stroke="#dfe4ea" stroke-width="8"/>'+crane(2393,-79,77,'#f4f6f7')
    top=fit(J_['word'],320,662,26.500,75.500,BLUE)+star(193,82,19,'#8c9499',words=False)+crane(135,145,15,'#1d2c60')+text('Airbus A350-900',326,121.500,7,'#2a3140','SemiBold',width=62)
    if not plain:
        top+=text(PLANES[reg],326,129.500,7,'#2a3140','SemiBold',width=50)+letters(reg,1847,119,12.500,' id="tail"',colour='#1f2530',wide=.93,w=13)+flag(1913,119,21,12.500,'#1c1c1e','#d2222d','#f6c213')+'<path d="M1941,119h21v12.500h-21z" fill="#24327e"/>'+''.join(f'<circle cx="{1951.5+4.2*math.cos(math.pi*i/6):.2f}" cy="{125.25+4.2*math.sin(math.pi*i/6):.2f}" r=".700" fill="#f3d34a"/>' for i in range(12))
    svg=plane(s,hull=f'<path d="{EDGE}" fill="url(#bl)"/>',tail=tail,top=top,dome=(1741,1826),fin_colour='#f3f5f6',blind=(15,40,58,59),white_doors=f'<path d="{EDGE}"/>',defs=grad('bl',10,240,(0,'#0d2060'),(.4,'#071a52'),(1,'#020925')),tip='')
    return svg.replace('</svg>',f'<g transform="rotate(-20 1762 22)">{crane(1762,22,14,"#3a4a78")}</g></svg>')
if __name__=='__main__': run(draw,PLANES)
