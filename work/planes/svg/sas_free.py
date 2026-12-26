"""SAS A320neo. The livery of 2019 (new=True) measured on SE-ROZ, 13 June 2021, and SE-RZE, 31 March 2025; the one of 1998 on SE-ROT, 10 June 2024, and SE-ROO, 21 July 2026."""
import re,sys,math; from shapes import shape,H; import numpy as np; from scipy import ndimage as N; from family import grad; from ita_free import letters; import engines as G
from fontTools.ttLib import TTFont; from fontTools.pens.svgPathPen import SVGPathPen; from fontTools.pens.transformPen import TransformPen
F={}
def text(t,x,y,em,colour,face='Regular',width=None,arc=None):
    """Letters as shapes. y: the line they stand on. arc: (x, y, radius, first and last angle) to set them on a circle."""
    f=F.get(face) or F.setdefault(face,TTFont(H.parent/f'refs/fonts/{face if "-" in face else "OpenSans-"+face}.ttf')); g=f.getGlyphSet(); c=f.getBestCmap(); k=em/f['head'].unitsPerEm; p=SVGPathPen(g,ntos=lambda v:f'{v:.2f}'.rstrip('0').rstrip('.')); X=0; full=sum(g[c[ord(a)]].width for a in t)*k; q=(width/full if width else 1)
    for n,a in enumerate(t):
        w=g[c[ord(a)]].width
        if arc: cx,cy,r,a0,a1=arc; th=math.radians(a0+(a1-a0)*n/(len(t)-1)); s,o=math.sin(th),math.cos(th); m=(k*s,-k*o*-1,k*o,-k*s,0,0); m=(k*s,k*o,k*o,-k*s,cx+r*o-w/2*k*s,cy-r*s-w/2*k*o)
        else: m=(k*q,0,0,-k,x+X*k*q,y)
        g[c[ord(a)]].draw(TransformPen(p,m)); X+=w
    return f'<path d="{p.getCommands()}" fill="{colour}"/>'
L=lambda n:open(H.parent/f'refs/logos/{n}.svg').read()
SAS=re.search(r'<path d="([^"]+)"',L('sas'))[1]; STAR=re.findall(r'fill="(#\w+)" d="([^"]+)"',L('star_alliance_mark')); SKY=[re.search(rf'id="path{i}"\s+d="([^"]+)"',L('skyteam_logo'),re.S)[1] for i in (1,17)]
logo=lambda x,y,w,c,h=None:f'<path transform="translate({x},{y}) scale({w/114:.4f},{(h or w*40/114)/40:.4f})" d="{SAS}" fill="{c}"/>'
R,B,Y,V='#e8412c','#1d2b84','#f4cf1f','#ffffff'
def ribbon(x,y,w,h):   # The five flags as one ribbon.
    return f'<rect x="{x-1}" y="{y-.6}" width="{w+2}" height="{h+1.2}" fill="#fff"/>'+''.join(f'<rect x="{x+a*w:.2f}" y="{y}" width="{(b-a)*w:.2f}" height="{h}" fill="{c}"/>' for a,b,c in ((0,.063,R),(.09,.15,B),(.18,.335,R),(.33,.4,B),(.4,.465,Y),(.465,.67,B),(.665,.73,R),(.785,1,R)))
ROW=((R,B,R,B,Y,B,R,V,R),(B,B,B,Y,Y,Y,V,V,V),(R,B,R,B,Y,B,R,V,R))
def squares(x,y,w,h):
    a,b=w/9,h/3; return ''.join(f'<rect x="{x+i*a+a*.1:.2f}" y="{y+j*b+b*.1:.2f}" width="{a*.76:.2f}" height="{b*.76:.2f}" fill="{c}"/>' for j,r in enumerate(ROW) for i,c in enumerate(r))
# name, new livery, alliance sign, aerial on the roof, blue band and tips
PLANES={'SE-ROZ':('Ossur',1,'star','',1),'EI-SIS':('Borghild',1,'star','',1),'EI-SIL':('Brun',1,'star','',0),'SE-RZE':('Ebbe',1,'','',1),
 'SE-ROT':('Hysing',0,'star','dome',1),'SE-ROR':('Gandalf',0,'sky','dome',1),'SE-ROF':('Skallagrim',0,'sky','dome',1),'SE-ROO':('Nokve',0,'sky','plate',1),'OY-KAS':('Igulfast',0,'sky','rear',1)}
IAE={'OY-KAS'}   # The older A320, with wing fences and V2500 engines.
def box(s,x0,y0,x1,y1):
    m=np.zeros_like(s.ink); c=lambda x:int((x/1.2985+51.5+s.n/2)*4); r=lambda y:int((y/1.2985+191.5)*4); m[r(y0):r(y1),c(x0):c(x1)]=True; return m
def rounded(m):   # A little larger, with round corners.
    out=N.distance_transform_edt(~m)<11; small=N.distance_transform_edt(out)>30; return (N.distance_transform_edt(~small)<=30)|(N.distance_transform_edt(~m)<4)
def draw(reg,plain=False):
    name,new,sign,roof,band=PLANES[reg]; iae=reg in IAE; s=shape('A320' if iae else 'A320ws'); W=s.W; o=[];A=o.append; 
    if plain: sign=''
    blue='#141f9e' if new else '#2a2b88'
    hull=((0,'#eceeef'),(.2,'#f7f8f8'),(.55,'#eceeef'),(.8,'#d3d7da'),(1,'#a6aeb4')) if new else ((0,'#e4e4e1'),(.2,'#efefec'),(.55,'#e3e3e0'),(.8,'#c9cac8'),(1,'#9fa3a4'))
    old=np.zeros_like(s.ink)
    for p in ((826,640),(724,638),(975,638)): old|=s.at(p)
    near=N.binary_dilation(old,iterations=14); low=np.arange(s.ink.shape[0])[:,None]>(165/1.2985+191.5)*4; body=s.body&~(near&low)   # The hull ends where the old engine hung below it.
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,*hull)+grad('blue',0,165,(0,'#1a27ad'),(.3,'#1722a4'),(.7,'#111a86'),(1,'#0a1057'))+grad('glass',42,66,'#46535f','#141b22')
      +f'<clipPath id="b"><path d="{s.d(body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath>')
    rear='M1136,-8L1129,17C1123,33 1115,46 1104,59C1093,73 1081,85 1066,97C1047,112 1028,123 1006,133C988,141 968,147 947,152C930,156 914,160 890,166L880,176H1377V127L1386,59L1394,-8z'
    if new: A(f'<clipPath id="p"><path d="{rear}"/></clipPath>')
    A(f'</defs><path d="{s.d(s.aerials)}" fill="#eceff1"/>')
    if roof=='dome': A('<path d="M932,3C945,-6 953,-11 966,-11C983,-11 994,-6 1006,3z" fill="#eeeeeb" stroke="#3a444c" stroke-width=".9"/>')
    if roof=='rear': A('<path d="M984,3C1000,-5 1014,-11 1032,-11C1052,-11 1066,-6 1082,3z" fill="#eeeeeb" stroke="#3a444c" stroke-width=".9"/>')
    if roof=='plate': A('<path d="M906,2L911,-2.500H935L941,2z" fill="#eeeeeb" stroke="#3a444c" stroke-width=".9"/>')
    A(f'<g clip-path="url(#f)"><path d="M900,-245H{W}V30H900z" fill="{blue}"/>')
    if new: A('<path d="M1000,20H1137L1141,0L1174,-46L1100,-60z" fill="#f1f3f4"/>')
    A('<path d="M1206.500,-39.600L1368.800,-229.200" stroke="#d5dade" stroke-width="4"/>'+logo(1214,-74,173,'#fff')+'</g>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-20H{W}V200H-20z" fill="url(#hull)"/>')
    if new: A(f'<path d="{rear}" fill="url(#blue)"/>'+logo(238,10,280,'#c9ced1'))
    else: A(text('Scandinavian',231,43,42,'#b9bec2',width=230)+text('Airlines',244,103,42,'#ffffff',width=128))
    if iae: A('<path d="M-20,60H35.500V160H-20z" fill="#fff" opacity=".6"/>')   # The nose is whiter than the rest.
    A('</g>'+(ribbon(963,23,114,8.5) if new else squares(*((915,16,84,18.500) if iae else (942,16,77,18)))))
    if not plain:
        A(letters(reg,975,75.5,9.5,' id="tail"',colour='#474d52',wide=.93,w=11) if new else letters(reg,*((1015,73.5,12.2) if iae else (1043.5,73,10.5)),' id="tail"',colour='#474d52',wide=1.02 if iae else .86,w=12 if iae else 11))
        A((ribbon(89,83,39,3) if new else logo(82,95,7.4,'#fff') and f'<rect x="80" y="91" width="9" height="11" fill="{blue}"/>'+logo(81,96.500,7,'#fff')+squares(89.5,91,30,11))+text(name+' Viking',(97 if new else 87) if name not in('Borghild','Skallagrim') else (92 if new else 83),92.5 if new else 108.5,5.2,'#5d6468' if new else '#8d9294'))
    if sign=='star': A('<g transform="translate(143.5,34) scale(.2) translate(-58,-1.900)">'+''.join(f'<path d="{d}" fill="{c}"/>' for c,d in STAR)+'</g>'+text('STAR ALLIANCE',142,57,2.8,'#8c9296',width=20))
    if sign=='sky': A(f'<g transform="translate(155,51) scale(.172) translate(-88,-84) matrix(.13333,0,0,-.13333,-6,186)" fill="#7d8488">'+''.join(f'<path d="{d}"/>' for d in SKY)+'</g>'+text('SKYTEAM',0,0,5.6,'#7d8488','SemiBold',arc=(155,51,12.6,190,74)))
    g=s.glass; ys,xs=np.nonzero(g)
    if new:   # The black mask around the cockpit windows.
        from skimage.morphology import convex_hull_image as hullof
        A(f'<path d="{s.d(rounded(hullof(g))&s.body)}" fill="#1a2026"/>')
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>')
    tip=blue if band else '#eceff1'; A(s.parts({'fence':tip,'pod':'#c3c8cb','root':'#e2e5e7','engine':0}))
    if s.tall:
        m=s.at((1383,383)); ys=np.flatnonzero(m.any(1)); t,b=ys[0],ys[-1]; K=1.2985/4; ix=lambda c:c*K-(51.5+s.n/2)*1.2985; iy=lambda r:r*K-191.5*1.2985; a=[];z=[]
        if band:
            for r in range(b,t+int(.12*(b-t)),-6): c=np.flatnonzero(m[r]); u=(b-r)/(b-t); w=c[-1]-c[0]; a.append((ix(c[0])-1,iy(r))); z.append((ix(c[0]+w*(.40-.22*u)),iy(r)))
            A(f'<clipPath id="tip"><path d="{s.d(m,0)}"/></clipPath><path clip-path="url(#tip)" d="M'+'L'.join(f'{x:.1f},{y:.1f}' for x,y in a+z[::-1])+'z" fill="#e6e9ea"/>')
            if not new: r=b-int(.13*(b-t)); c=np.flatnonzero(m[r]); A(logo(round(ix(c[0]+(c[-1]-c[0])*.42),1),round(iy(r)-6.5,1),round((c[-1]-c[0])*.56*K,1),'#fff'))
    c={'fan':'url(#red)','strake':'#e03434'} if not new else {}
    over='<rect x="1006" y="1280" width="25" height="190" fill="#1722a4"/>' if new and band else ''
    over+=text('Scandinavian',1036,1386,22,'#3c4348',width=112) if new else text('Scandinavian',1024,1366,14,'#fff','SemiBold',width=76)
    A('<linearGradient id="red" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#c71f27"/><stop offset=".25" stop-color="#ec3a3c"/><stop offset=".6" stop-color="#d9242b"/><stop offset="1" stop-color="#8e1319"/></linearGradient>')
    d=s.d(s.ink&s.door,0); A(f'<path d="{d}" fill="#87919a" fill-rule="evenodd"/>'+(f'<g clip-path="url(#p)"><path d="{d}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".9" fill-rule="evenodd"/></g>' if new else ''))
    A(f'<path d="{s.d(s.ink&~s.door&~N.binary_dilation(old&low,iterations=14)&~box(s,649,152.5,665,164),0)}" fill="#3a444c" fill-rule="evenodd"/><path d="M560,165.300H664" stroke="#3a444c" stroke-width="1.1"/>'+(G.iae('<path d="M440,110H473C471,140 471,180 473,210H440z" fill="#fbfbfa"/><path d="M473,110H549C555,140 555,180 549,210H473C471,180 471,140 473,110z" fill="#dd4427"/>','<path d="M534,110C539,140 539,180 534,210" fill="none" stroke="#8c2413" stroke-width=".6"/>'+text('Scandinavian',478,151.500,8.6,'#fff','SemiBold',width=46)) if iae else G.leap(c=c,over=over))+'</svg>')
    return '\n'.join(o)
if __name__=='__main__':
    for r in sys.argv[1:] or PLANES: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
