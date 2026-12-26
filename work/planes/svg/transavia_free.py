"""Transavia, from 2015: measured on F-HTVA, 31 August 2019, left side, PH-HZD, 18 January 2019, and PH-HSC, 21 June 2018 and 3 March 2022, right side. Letters and sign after the airline's logo."""
from kit738 import *
import kit738
PLANES={'PH-HSC':1,'PH-HZD':1}; GREEN='#17a86b'; q=fin([(1228.7,241),(1269,241),(1224,465),(1155,338)])
D=[parse_path(d).d() for d in re.findall(r'<path[^>]*? d="([^"]+)"',open(H.parent/'refs/logos/transavia.svg').read())]; B=[box([d]) for d in D]
if __name__=='__main__' and '-b' in sys.argv: print(B)
lo=min(b[0] for b in B); DISC=[d for d,b in zip(D,B) if b[0]<lo+.25*(max(c[1] for c in B)-lo) and b[1]<lo+.25*(max(c[1] for c in B)-lo)]; WORD=[d for d in D if d not in DISC]
def draw(reg,plain=False):
    if not kit738._s: kit738._s.append(B738())
    m=kit738._s[0].at((894,654)); ys,xs=np.nonzero(m); px=lambda c:X(c/2); py=lambda c:Y(c/2); x0,x1,y0,y1=px(xs.min()),px(xs.max()),py(ys.min()),py(ys.max())
    sign=lambda a,b,c,d,w='#f6f8f8':f'<ellipse cx="{(a+b)/2:.2f}" cy="{(c+d)/2:.2f}" rx="{(b-a)/2-.6:.2f}" ry="{(d-c)/2-.6:.2f}" fill="{w}"/>'+fit(DISC,a,b,c,d,GREEN)
    tail=f'<g transform="{q.matrix}">{sign(1118,1272,292.5,461.5)}</g>'
    hull=(f'<path d="M232,{W+101}C252,{W+96} 262,{W+82} 288,{W+81.5}H446C466,{W+81.5} 474,{W+90} 486,{W+104}V{W+130}H232z" fill="#b3203a"/><path d="M512,{W+102}C535,{W+90} 548,{W+74} 575,{W+73}H742C764,{W+74} 772,{W+92} 778,{W+112}H512z" fill="#138a58"/>'
      f'<path d="M892,{W+130}V{W+101}C905,{W+96} 912,{W+80} 935,{W+79}L1150,{W+69.5}Q1172,{W+68} 1166,{W+82}L1150,{W+130}z" fill="#1d2450"/>')
    top=fit(WORD,254,871,W-51,W+31.6,GREEN)
    if not plain: top+=letters(reg,1143,W+14.5,11.2,' id="tail"',colour='#2c3560',wide=1.0,w=14)
    y=W-4; top+=f'<g transform="translate({y*.2:.2f},0) skewX(-11.3)">{text("BOEING 737-800",1306,y,5,"#59636b","ExtraBold",width=54)}</g>'
    r=.29*(y1-y0); cx,cy=x0+.48*(x1-x0),(y0+y1)/2-1
    return plane(hull=hull,tail=tail,top=top,tip=f'<path d="M{X(1372)},{Y(488)}L{X(1446)},{Y(516)}H{X(1500)}V{Y(330)}H{X(1372)}z" fill="#e4e7e9"/>',cowl=sign(cx-r,cx+r,cy-r,cy+r))
if __name__=='__main__': run(draw,PLANES)
