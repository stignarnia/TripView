"""What all A319s, A320s and A320neos share. A livery says only what is painted: see af_free.py, tap_free.py, iberia_free.py."""
import re,numpy as np; from scipy import ndimage as N; from shapes import shape,H; from family import grad; from ita_free import letters; import engines as G
from sas_free import text,rounded,box,STAR,SKY,L
WHITE=((0,'#eef0f1'),(.2,'#fbfbfb'),(.55,'#f0f2f3'),(.8,'#d7dbde'),(1,'#a9b1b7'))
def fin(photo,kind='A320'):
    """From a photo to the fin: the pixels of the corners trail-top, lead-top, trail-foot, and of the front edge 39.6 inches above the hull."""
    dx={'A320':146.9,'A321':420.1}.get(kind,0); dst=[(1299.8+dx,-233),(1221.9+dx,-229.2),(1238.1+dx,7.8),(1059.6+dx,-39.6)]; A=[];B=[]
    for (X,Y),(x,y) in zip(photo,dst): A+=[[X,Y,1,0,0,0,-x*X,-x*Y],[0,0,0,X,Y,1,-y*X,-y*Y]]; B+=[x,y]
    q=np.linalg.solve(np.array(A,float),np.array(B,float))
    def to(X,Y): w=q[6]*X+q[7]*Y+1; return (q[0]*X+q[1]*Y+q[2])/w,(q[3]*X+q[4]*Y+q[5])/w
    path=lambda d:re.sub(r'(-?[\d.]+),(-?[\d.]+)',lambda m:'%.1f,%.1f'%to(float(m[1]),float(m[2])),d); path.to=to; return path
def star(x,y,w,c='#8c9296',words=True):
    k=w/84; return f'<g transform="translate({x},{y}) scale({k:.4f}) translate(-58,-1.900)">'+''.join(f'<path d="{d}" fill="{a}"/>' for a,d in STAR)+'</g>'+(text('STAR ALLIANCE',x-1,y+80*k+5,2.8,c,width=w+2) if words else '')
def sky(x,y,c='#7d8488'):
    return f'<g transform="translate({x},{y}) scale(.172) translate(-88,-84) matrix(.13333,0,0,-.13333,-6,186)" fill="{c}">'+''.join(f'<path d="{d}"/>' for d in SKY)+'</g>'+text('SKYTEAM',0,0,5.6,c,'SemiBold',arc=(x,y,12.6,190,74))
def plane(kind,hull='',tail='',top='',under='',defs='',colours=WHITE,parts={},neo=None,over='',cowl='',mask=False,strip='#e6e9ea',on_tip=None,dome=None,white_doors='',door='#87919a',ink='#3a444c',iae=None,pratt=False,cabin=None):
    """iae: what G.iae takes, for a V2500 engine. hull: painted on the body, below windows and doors. tail: on the fin. under: beneath everything. top: over the hull, unclipped, such as signs and the tail number. white_doors: where doors are outlined in white. neo: colours of a LEAP engine; without it, the CFM of the drawing. cowl: laid on the CFM's cowl, given its box. cabin, for the A321: windows, their middles in inches from the nose; exits, over the wing; doors, the two in the middle; sills, those of them with a sill."""
    s=shape(kind); W=s.W; o=[]; A=o.append; old=np.zeros_like(s.ink); neo_=neo is not None or iae is not None; far=getattr(s,'front',0); iae={**iae,'dx':iae.get('dx',0)+far} if iae is not None else None; ex=(iae or {}).get('dx',far)
    for p in ((826,640),(724,638),(975,638)): old|=s.at(p)
    low=np.arange(s.ink.shape[0])[:,None]>(165/1.2985+191.5)*4; near=N.binary_dilation(old,iterations=14); body=s.body&~(near&low) if neo_ else s.body
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -245 {W} 490"><defs>'+grad('hull',0,165,*colours)+grad('glass',42,66,'#46535f','#141b22')+grad('nac',118,207,(0,'#dfe3e5'),(.25,'#fbfcfc'),(.6,'#e3e6e8'),(1,'#a4adb3'))+grad('hot',138,188,'#5b6268','#a7aeb3','#6b7277','#3a4045')+defs
      +f'<clipPath id="b"><path d="{s.d(body,0)}"/></clipPath><clipPath id="f"><path d="{s.d(s.fin)}"/></clipPath>'+(f'<clipPath id="p">{white_doors}</clipPath>' if white_doors else '')+'</defs>')
    A(f'<path d="{s.d(s.aerials)}" fill="#eceff1"/>'+under)
    if dome: a,b=dome; A(f'<path d="M{a},3C{a+.18*(b-a):.1f},-6 {a+.28*(b-a):.1f},-11 {(a+b)/2},-11C{b-.28*(b-a):.1f},-11 {b-.18*(b-a):.1f},-6 {b},3z" fill="#eceff1" stroke="{ink}" stroke-width=".9"/>')
    A(f'<g clip-path="url(#f)"><path d="M700,-245H{W}V30H700z" fill="#f2f4f5"/>{tail}</g><g clip-path="url(#b)"><path d="M-20,-20H{W}V200H-20z" fill="url(#hull)"/>{hull}</g>{top}')
    if mask: from skimage.morphology import convex_hull_image as hullof; A(f'<path d="{s.d(rounded(hullof(s.glass))&s.body)}" fill="#1a2026"/>')
    if cabin:
        rings=''.join(ring(x-13,35.5,x+13,90.5,6,1.1) for x in cabin.get('exits',()))+''.join(ring(x-18,27,x+18,cabin.get('sill',92),6,1.1)+ring(x-2.6,54.500,x+2.6,59.700,2.6,.9) for x in cabin.get('doors',()))+''.join(f'M{x-21},94.500h2.200q.5,3 3.300,3h31q2.800,0 3.300,-3h2.200v2.500q-.6,3.200 -3.800,3.200h-34.400q-3.200,0 -3.800,-3.200z' for x in cabin.get('sills',())); g=''.join(f'M{x-4.6:.1f},54.9a4.6,4.2 0 0 1 9.2,0v4.400a4.6,4.2 0 0 1 -9.2,0z' for x in list(cabin['windows'])+list(cabin.get('exits',())))
        A((f'<g clip-path="url(#p)" fill="none" stroke="#f6f8f9"><path d="{g}" stroke-width="3.200"/></g>' if white_doors else '')+f'<path d="{rings}" fill="{door}" fill-rule="evenodd"/>'+(f'<g clip-path="url(#p)"><path d="{rings}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".9" fill-rule="evenodd"/></g>' if white_doors else '')+f'<path d="{g}" fill="url(#glass)" stroke="{ink}" stroke-width=".8"/>')
    A(f'<path d="{s.d(s.win,2)}" fill="url(#glass)"/><path d="{s.d(s.glass,2)}" fill="url(#glass)"/>'+s.parts({**parts,**({'engine':0} if neo_ else {})}))
    m=s.at((1383,383)) if s.tall else None; K=1.2985/4; ix=lambda c:c*K-(51.5+s.n/2)*1.2985; iy=lambda r:r*K-191.5*1.2985
    if s.tall and strip:   # The front of the wing tip in another colour.
        ys=np.flatnonzero(m.any(1)); t,b=ys[0],ys[-1]; a=[];z=[]
        for r in range(b,t+int(.12*(b-t)),-6): c=np.flatnonzero(m[r]); u=(b-r)/(b-t); w=c[-1]-c[0]; a.append((ix(c[0])-1,iy(r))); z.append((ix(c[0]+w*(.40-.22*u)),iy(r)))
        a.insert(0,(min(p[0] for p in a),iy(b)+4)); z=[(max(q[0] for q in z[:6]),y) if i<5 else (x,y) for i,(x,y) in enumerate(z)]; z.insert(0,(z[0][0],iy(b)+4))
        A(f'<clipPath id="tip"><path d="{s.d(m)}"/></clipPath><path clip-path="url(#tip)" d="M'+'L'.join(f'{x:.1f},{y:.1f}' for x,y in a+z[::-1])+f'z" fill="{strip}"/>')
    if cowl: c=s.at((826,640)); ys,xs=np.nonzero(c); A(cowl(ix(xs.min()),iy(ys.min()),ix(xs.max()),iy(ys.max())))
    d=s.d(s.ink&s.door,0)
    A(f'<path d="{d}" fill="{door}" fill-rule="evenodd"/>'+(f'<g clip-path="url(#p)"><path d="{d}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".9" fill-rule="evenodd"/></g>' if white_doors else ''))
    lines=s.ink&~s.door
    if neo_: lines=lines&~N.binary_dilation(old&low,iterations=14)&~box(s,649+ex,152.5,665+ex,164)
    A(f'<path d="{s.d(lines,0)}" fill="{ink}" fill-rule="evenodd"/>'+(f'<path d="M{560+ex:.1f},165.300H{664+ex:.1f}" stroke="{ink}" stroke-width="1.1"/>'+(G.iae(**iae) if iae is not None else (G.pw if pratt else G.leap)(x=442+far,c=neo,over=over)) if neo_ else '')+'</svg>'); return '\n'.join(o)
def ring(l,t,r,b,q,w):
    """A rounded frame, w wide."""
    o=''
    for g in (0,w): k=q-g; a,c,e,f=l+g,t+g,r-g,b-g; z=f'A{k:.1f},{k:.1f} 0 0 1 '; o+=f'M{a+k:.1f},{c:.1f}H{e-k:.1f}{z}{e:.1f},{c+k:.1f}V{f-k:.1f}{z}{e-k:.1f},{f:.1f}H{a+k:.1f}{z}{a:.1f},{f-k:.1f}V{c+k:.1f}{z}{a+k:.1f},{c:.1f}z'
    return o
def run(draw,names):
    import sys
    for r in sys.argv[1:] or names: f=H.parent/f'gen/{r}.svg'; f.write_text(draw(r)); print(r,f.stat().st_size)
