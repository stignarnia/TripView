"""Types for which there is no free drawing: their shape is drawn here from measures, in curves of our own. A form says, in inches from the nose (x) and below the roof (y), where outline, parts, windows and doors are. The makers' manuals give the measures (survey.py), photos prove them.
A livery calls plane(form, …) as it does in kit.py: hull is painted on the body, tail on the fin, top over both, cowl on the engine, tip on the winglet."""
import re,sys,math; from kit import H,letters,text,star,sky,L,ring; from family import grad; from kit738 import fit,sized,box
WHITE=((0,'#eef0f1'),(.2,'#fcfdfd'),(.55,'#f2f4f5'),(.8,'#d9dde0'),(1,'#aeb6bc'))
def smooth(P,start=True):
    """A soft curve through points."""
    d=f'M{P[0][0]:.1f},{P[0][1]:.1f}' if start else ''
    for i in range(len(P)-1): a,b,c,e=P[max(i-1,0)],P[i],P[i+1],P[min(i+2,len(P)-1)]; d+=f'C{b[0]+(c[0]-a[0])/6:.1f},{b[1]+(c[1]-a[1])/6:.1f} {c[0]-(e[0]-b[0])/6:.1f},{c[1]-(e[1]-b[1])/6:.1f} {c[0]:.1f},{c[1]:.1f}'
    return d
pts=lambda s:[tuple(map(float,p.split(','))) for p in s.split()]
def through(*runs):
    """Runs of points: each soft in itself, with corners between them."""
    d=smooth(pts(runs[0]))
    for r in runs[1:]: P=pts(r); d+=f'L{P[0][0]:.1f},{P[0][1]:.1f}'+smooth(P,False)
    return d+'z'
def moved(d,f):
    """Every point of a path (M, L and C with commas, or Q) through f."""
    return re.sub(r'(-?\d*\.?\d+),(-?\d*\.?\d+)',lambda m:'%.1f,%.1f'%f(float(m[1]),float(m[2])),d)
class Form:
    """body, fin, belly: paths. parts: (name, path, colour) in the order they are laid. lines: thin lines on hull or fin. glass: the cockpit. windows: middles, with size. doors: (left, top, right, foot, round, kind)."""
    def __init__(s,**k): s.__dict__.update(k)
    def map(s,fx=lambda x:x,fy=lambda y:y,**more):
        f=lambda x,y:(fx(x),fy(y)); k=dict(s.__dict__)
        for n in ('body','fin','belly','lead'):
            if n in k: k[n]=moved(k[n],f)
        for n in ('lines','fin_lines','glass','aerials'): k[n]=[moved(d,f) for d in k[n]]
        k['parts']=[(n,moved(d,f),c) for n,d,c in k['parts']]; k['windows']=[fx(x) for x in k['windows']]; k['doors']=[(fx(a),fy(b),fx(a)+c-a,fy(d),r,t) for a,b,c,d,r,t in k['doors']]; k['row']=fy(k['row']); k['W']=k['W']+fx(k['long'])-k['long']; k['long']=fx(k['long']); k.update(more); return Form(**k)
def plane(s,hull='',tail='',top='',defs='',colours=WHITE,parts={},cowl='',tip='',dome=None,door='#87919a',ink='#3a444c',white_doors='',fin_colour='#f2f4f5',blind=(),under='',lead=None,ends=None,belly_line=None,frame=None,over_parts={}):
    """parts: colours by name of part. blind: numbers of windows that are closed. ends: gradient ends of the hull. over_parts: paint laid on parts, by their name."""
    o=[];A=o.append; a,b=ends or (0,s.high); w,h=s.pane; e=f'stroke="{ink}" stroke-width="1" stroke-linejoin="round"'; C=dict(parts)
    A(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{getattr(s,"left",-20)} {s.sky} {s.W} {s.deep}"><defs>'+grad('hull',a,b,*colours)+grad('cowl',*s.cowl,'#fbfcfc','#eef0f2','#c6ccd1','#8e979e')+grad('hot',*s.cowl,'#5b6268','#a7aeb3','#6b7277','#3a4045')+grad('glass',s.row-h*.7,s.row+h*.7,'#46535f','#141b22')+defs+(grad('cone',s.row-28,s.row+16,'#8d8882','#a39c94','#6a6560','#3b3835') if any(n=='cone' for n,_,_ in s.parts) else '')
      +f'<clipPath id="b"><path d="{s.body}"/>'+(f'<path d="{s.belly}"/>' if s.belly else '')+f'</clipPath><clipPath id="f"><path d="{s.fin}"/></clipPath>'+''.join(f'<clipPath id="{i}"><path d="{d}"/></clipPath>' for i,n in (('e','cowl'),('w','tip')) for m,d,_ in s.parts if m==n)+(f'<clipPath id="p">{white_doors}</clipPath>' if white_doors else '')+'</defs>')
    A(under+''.join(f'<path d="{d}" fill="#eceff1" {e}/>' for d in s.aerials))
    for x,y in ([] if not dome else dome if isinstance(dome[0],tuple) else [dome]):
        t=s.roof(x) if hasattr(s,'roof') else 0; A(f'<path d="M{x},{t+3}C{x+.18*(y-x):.1f},{t-6} {x+.28*(y-x):.1f},{t-11} {(x+y)/2},{t-11}C{y-.28*(y-x):.1f},{t-11} {y-.18*(y-x):.1f},{t-6} {y},{t+3}z" fill="#eceff1" {e}/>')
    for n,d,c in s.parts:   # What stands behind the hull.
        if n[0]=='<':
            A(f'<path d="{d}" fill="{C.get(n[1:],c)}" {e}/>')
            if n[1:] in over_parts: i=f'o{len(o)}'; A(f'<clipPath id="{i}"><path d="{d}"/></clipPath><g clip-path="url(#{i})">{over_parts[n[1:]]}</g><path d="{d}" fill="none" {e}/>')
    A(f'<g clip-path="url(#f)"><path d="{s.fin}" fill="{fin_colour}"/>{tail}'+(f'<path d="{s.lead}" fill="none" stroke="{lead}" stroke-width="4"/>' if lead else '')+f'</g><path d="{s.fin}{"".join(s.fin_lines)}" fill="none" {e}/>')
    A(f'<g clip-path="url(#b)"><path d="M-20,-40H{s.W}V{s.high+60}H-20z" fill="url(#hull)"/>{hull}</g><path d="{s.body}" fill="none" {e}/>'+(f'<clipPath id="bb"><path d="{s.belly}"/></clipPath><g clip-path="url(#bb)"><path d="M-20,-40H{s.W}V{s.high+60}H-20z" fill="url(#hull)"/>{hull}</g><path d="{s.belly}" fill="none" stroke="{belly_line or ink}" stroke-width="1" stroke-linejoin="round"/>' if s.belly else '')+top)
    ring_=lambda x0,y0,x1,y1,r,w=1.1:ring(x0,y0,x1,y1,r,w); R=''
    for x0,y0,x1,y1,r,t in s.doors: R+=ring_(x0,y0,x1,y1,r)+(ring_((x0+x1)/2-2.8,y0+.36*(y1-y0),(x0+x1)/2+2.8,y0+.36*(y1-y0)+5.6,2.8,.9)+f'M{x0-1:.1f},{y1-.3:.1f}h{x1-x0+2:.1f}v2.600h{-(x1-x0+2):.1f}z' if t=='door' else ring_((x0+x1)/2-2.8,y0+.2*(y1-y0),(x0+x1)/2+2.8,y0+.2*(y1-y0)+5.6,2.8,.9) if t=='port' else '')
    if hasattr(s,'soft'): R+=''.join(ring_((x0+x1)/2-8,y0+.36*(y1-y0)+9,(x0+x1)/2+8,y0+.36*(y1-y0)+13,2,.8) for x0,y0,x1,y1,_,t in s.doors if t=='door')   # The handles.
    rows=getattr(s,'rows',lambda x:s.row)   # The row of windows may climb to the tail.
    pane=lambda x,r=None:(lambda r:f'M{x-w/2:.1f},{r-h*.12:.1f}a{w/2:.2f},{h*.38:.2f} 0 0 1 {w},0v{h*.24:.2f}a{w/2:.2f},{h*.38:.2f} 0 0 1 {-w},0z')(rows(x) if r is None else r)
    if hasattr(s,'soft'): q=s.soft; pane=lambda x,r=None:(lambda r:f'M{x-w/2+q:.1f},{r-h/2:.1f}h{w-2*q:.1f}a{q},{q} 0 0 1 {q},{q}v{h-2*q:.1f}a{q},{q} 0 0 1 {-q},{q}h{2*q-w:.1f}a{q},{q} 0 0 1 {-q},{-q}v{2*q-h:.1f}a{q},{q} 0 0 1 {q},{-q}z')(rows(x) if r is None else r)   # Panes with round corners, soft inches each.
    W=''.join(pane(x) for i,x in enumerate(s.windows) if i not in blind)
    if hasattr(s,'upper'): W+=''.join(pane(x,s.upper[0]) for x in s.upper[1])   # The upper deck: its row and its windows.
    A((f'<g clip-path="url(#p)" fill="none" stroke="#f6f8f9"><path d="{W}" stroke-width="3"/></g>' if white_doors else '')+f'<path d="{W}" fill="url(#glass)" stroke="{ink}" stroke-width=".8"/>'+(f'<path d="{"".join(pane(s.windows[i]) for i in blind)}" fill="#f1f2f2" stroke="{door}" stroke-width=".8"/>' if blind else '')+(f'<path d="{s.mask}" fill="#15191d"/>' if hasattr(s,'mask') else '')+(f'<path d="{"".join(s.glass)}" fill="none" stroke="{frame}" stroke-width="4" stroke-linejoin="round" clip-path="url(#b)"/>' if frame else '')+''.join(f'<path d="{d}" fill="url(#glass)" {e}/>' for d in s.glass)+f'<path d="{"".join(s.lines)}" fill="none" stroke="{ink}" stroke-width=".8"/><path d="{R}" fill="{door}" fill-rule="evenodd"/>'+(f'<g clip-path="url(#p)"><path d="{R}" fill="#f6f8f9" stroke="#f6f8f9" stroke-width=".8" fill-rule="evenodd"/></g>' if white_doors else ''))
    for n,d,c in s.parts:
        if n[0]=='<': continue
        A(f'<path d="{d}" fill="{C.get(n,c)}"/>'+(f'<g clip-path="url(#{"e" if n=="cowl" else "w"})">{cowl if n=="cowl" else tip}</g>' if (n=='cowl' and cowl) or (n=='tip' and tip) else '')+f'<path d="{d}" fill="none" {e}/>')
    A('</svg>'); o='\n'.join(o); k=getattr(s,'thin',1)   # A small aircraft fills the same space on the screen: its lines are thinner.
    return o if k==1 else re.sub(r'stroke-width="(1|\.8)"',lambda m:f'stroke-width="{float(m[1])*k:.2f}"',o)
