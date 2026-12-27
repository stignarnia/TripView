"""Delta, 2007, on the 717: measured on N966AT, 24 June 2014, left side, and N922AT, 8 November 2015, left side. Letters and sign after the airline's logo."""
from b717 import *; from svgpathtools import parse_path
DARKRED='#98002e'; NAVY,RED,DARK='#1b2a6b','#c8102e','#7a1322'
_T=L('delta'); _C={'st0':DARKRED,'st1':'#e31837','st2':NAVY}
_p=[(re.search(r'class="(\w+)"',t)[1],re.search(r'\sd="([^"]+)"',t,re.S)[1] if ' d="' in t else 'M'+'L'.join(re.search(r'points="([^"]+)"',t,re.S)[1].split())+'z') for t in re.findall(r'<(?:path|polyline|polygon)[^>]*>',_T,re.S)]
SUB=[(_C[c],q.d()+('z' if 'z' not in q.d().lower() else ''),q.bbox()) for c,d in _p if not 'M200.6' in d for q in parse_path(d).continuous_subpaths()]   # Without the small sign for a trademark.
def word(x0,x1,xt0,xt1,y0,y1,yt0,yt1):
    """Sign from x0 to x1 and y0 to y1, letters from xt0 to xt1 and yt0 to yt1."""
    S=[q for q in SUB if q[2][0]<190]; T=[q for q in SUB if q[2][0]>=200]; a,b,c,e=(min(q[2][0] for q in S),max(q[2][1] for q in S),min(q[2][2] for q in S),max(q[2][3] for q in S))
    k,v=(x1-x0)/(b-a),(y1-y0)/(e-c); o=f'<g transform="translate({x0-a*k:.2f},{y0-c*v:.2f}) scale({k:.4f},{v:.4f})">'
    byc={}
    for c_,d,_ in S: byc.setdefault(c_,[]).append(d)
    o+=''.join(f'<path d="{"".join(d)}" fill="{c_}" fill-rule="evenodd"/>' for c_,d in byc.items())+'</g>'
    return o+fit([d for _,d,_ in T],xt0,xt1,yt0,yt1,NAVY)
p_=lambda d,c:f'<path d="{d}" fill="{c}"/>'
def fin():
    return (p_('M1230.500,-82.400L1256,-107L1400,-104L1304,-43.500L1294,-42z',RED)+p_('M1207,-61L1230.500,-82.400L1294,-42L1284.500,-15L1281,40H1244L1222,-29z',DARK)
      +p_('M1392,-80L1318,-24.500L1309,-4L1304,40H1330L1400,-60z',RED)+p_('M1314.500,-18L1331,1L1312,30L1303,40L1309,0z',DARK)
      +'<path d="M1392,-137.500L1326,-146.500C1308,-147 1295,-140 1290,-130C1292,-122 1305,-108 1316,-101L1362,-107.500" fill="none" stroke="#b9bfc6" stroke-width="5" stroke-linejoin="round"/>')
BELLY='M45,140.500'+smooth(pts('45,140.5 100,137.500 150,135.500 200,133 250,130 300,126.500 400,121 500,116 560,112 625,106 660,98'),False)+'L900,96L925,128L960,170H45z'
def draw(reg,plain=False):
    s=B712; top=word(213,249,262,432,15,44,17,40.500)
    if not plain: top+='<g transform="translate(771,27)"><path d="M0,0h36v17h-36z" fill="#f3f4f5"/>'+''.join(f'<path d="M0,{i*2.615:.2f}h36v1.308h-36z" fill="#c8404a"/>' for i in range(7))+'<path d="M0,0h14.500v9.150h-14.500z" fill="#33477f"/></g>'+letters(reg,839,31.500,11.500,' id="tail"',colour='#1b2546',wide=1.0,w=15)
    return plane(s,hull=f'<path d="{BELLY}" fill="url(#bl)"/>',tail=fin(),top=top,fin_colour=NAVY,lead='#dfe3e6',parts={'flap':'#18235c'},defs=grad('bl',95,142,(0,'#1f2f78'),(.6,'#18235c'),(1,'#0d1439')))
PLANES={'N966AT':1}
if __name__=='__main__': run(draw,PLANES)
