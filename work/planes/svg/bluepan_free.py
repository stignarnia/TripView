"""Blue Panorama on the 737-400: measured on EI-FVA, 7 September 2017, left side, and 20 June 2018, right side. Sign and letters after the airline's logo."""
from classic import *; from svgpathtools import parse_path
NAVY='#132a5e'; SKYB='#2f8fd0'
_d=re.search(r'<path[^>]*?\sd="([^"]+)"',L('blue_panorama'),re.S)[1]; SUB=[(p.d(),p.bbox()) for p in parse_path(_d).continuous_subpaths()]
_x0,_y1=min(b[0] for _,b in SUB),max(b[3] for _,b in SUB); W_=max(b[1] for _,b in SUB)-_x0; H_=_y1-min(b[2] for _,b in SUB); _t=_y1-H_
BIRD=[d for d,b in SUB if b[0]-_x0<.24*W_]; WORD=[d for d,b in SUB if b[0]-_x0>=.24*W_ and b[3]-_t<.70*H_]
_w=[(d,b) for d,b in SUB if d in WORD]; _w.sort(key=lambda q:q[1][0]); _r=0; _cut=(0,0)
for d,b in _w:   # The widest gap is the one between the two words.
    if _r and b[0]-_r>_cut[0]: _cut=(b[0]-_r,b[0])
    _r=max(_r,b[1])
_cut=_cut[1]
BLUE=[d for d,b in _w if b[0]<_cut-1]; PANO=[d for d,b in _w if b[0]>=_cut-1]; _top,_foot=min(b[2] for _,b in _w),max(b[3] for _,b in _w)
def heavy(ds,x0,x1):
    """The letters of the plane are heavier than those of the logo."""
    a,b,c,e=box(ds); k=25/(_foot-_top); y=14+(c-_top)*k; return fit(ds,x0,x1,y,y+(e-c)*k,NAVY).replace('/>',f' stroke="{NAVY}" stroke-width="{1.5/k:.2f}" stroke-linejoin="round"/>')
PLANES={'EI-FVA':1}
rear=smooth(pts('1030,-1 1100,2 1160,8 1200,15 1228,26 1243,41 1248,56 1243,72 1226,87 1200,99 1160,115 1110,133 1060,149 1020,160'))
back=lambda dx,dy=0:smooth([(x-dx*min(1,max(0,(x-1100)/120)),y+dy*(0 if 40<y<72 else 1 if y<56 else -1)) for x,y in pts('1030,-1 1100,2 1160,8 1200,15 1228,26 1243,41 1248,56 1243,72 1226,87 1200,99 1160,115 1110,133 1060,149 1020,160')])
FRONT='79,40 79,62 75,84 74.500,104 77,120 84,133 96,143 115,151 140,157 175,161'
front=lambda dx:smooth([(x+dx*(1 if y<135 else 1+(y-135)/9),y-dx*.18*max(0,(y-120)/20)) for x,y in pts(FRONT)])
def draw(reg,plain=False):
    s=B734
    hull=(f'<path d="{front(0)}L175,190H-20V56L60,58.500z" fill="url(#nv)"/><path d="{front(8.500)}" fill="none" stroke="{NAVY}" stroke-width="4.600"/>'
      f'<path d="{rear}L1020,200H1500V-20H1030z" fill="url(#nv)"/><path d="{back(11,3)}" fill="none" stroke="{NAVY}" stroke-width="5"/>')
    top=fit(BIRD,222,298,14.500,91.500,NAVY)+heavy(BLUE,312,377)+heavy(PANO,383,535)
    y=28; top+=f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{text("www.",634,y,15,NAVY,"ExtraBold",width=58)}{text("blu",695,y,15,NAVY,"ExtraBold",width=37)}{text("-express.com",733,y,15,SKYB,"ExtraBold",width=138)}</g>'
    if not plain: top+=letters(reg,1024,20,11,' id="tail"',colour='#1b2130',wide=1.02,w=15)+'<g transform="translate(1001,19)"><path d="M0,0h13v12h-13z" fill="#2350a0"/><path d="M0,3h4.300v9h-4.300z" fill="#1d7a45"/><path d="M4.300,3h4.300v9h-4.300z" fill="#f3f4f5"/><path d="M8.600,3h4.400v9h-4.400z" fill="#d2222d"/></g>'+text('città di Venezia',291,84,14.500,'#1b2130','SemiBold',width=101)
    tail=fit(BIRD,1254,1353,-134,-15,'#e4e7ea')
    cowl=f'<path d="M495,90H620V190H495z" fill="url(#cb)"/>'+fit(BIRD,528,566,119,160,'#e4e7ea')
    return plane(s,hull=hull,tail=tail,top=top,cowl=cowl,fin_colour=NAVY,lead='#dfe3e6',parts={'cone':'#101f49','tailplane':'#c3cad0'},
      defs=grad('nv',10,158,(0,'#1b3a7a'),(.35,'#16306b'),(.75,'#0e2150'),(1,'#081434'))+grad('cb',104,180,(0,'#17336f'),(.25,'#1e418a'),(.6,'#142d63'),(1,'#081638')))
if __name__=='__main__': run(draw,PLANES)
