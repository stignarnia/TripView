"""survey.py <e190|crj9|…> <x0,y0,x1,y1 in inches> [step]: part of the maker's side view with a grid in inches from the nose (x) and below the roof (y), in /tmp/planes/g.png, to measure on. Nothing of these pages goes into a picture: the shapes are drawn anew from what is measured."""
import sys,math,pymupdf as F; from PIL import Image,ImageDraw
# File, page, where the side view lies on the page, how many inches it is long, points where nose and tail end, roof, turn in degrees.
D={'e190':('refs/maker/e190.pdf',18,1426.8),'crj9':('refs/maker/crj.pdf',38,1318.8),'b734':('refs/maker/737cl.pdf',34,1387),'b733':('refs/maker/737cl.pdf',32,1267),'b712':('refs/maker/717.pdf',12,1352),'b77w':('refs/maker/777.pdf',18,2877),'b744':('refs/maker/747.pdf',31,2705),'a359':('refs/maker/a350.pdf',108,2569),'a332':('refs/maker/s2371.pdf',96,2315.7),'a333':('refs/maker/s2371.pdf',98,2506.7),'a343':('refs/maker/s2372.pdf',76,2506.7),'atr5':('refs/maker/atr500.pdf',1,1069.5)}
import json,os
S=json.load(open('refs/maker/scale.json')) if os.path.exists('refs/maker/scale.json') else {}
def page(k,box,st,out='/tmp/planes/g.png'):
    f,n,_=D[k]; s=S[k]; p=F.open(f)[n-1]; x0,y0,x1,y1=box; K=min(1500/(x1-x0),12); u=s['pt']; w,h=int((x1-x0)*K),int((y1-y0)*K); a=math.radians(s.get('turn',0))   # pt: points of the page for an inch; turn: how far the roof climbs to the tail, in degrees.
    at=lambda x,y:(s['x']+u*(x*math.cos(a)+y*math.sin(a)),s['y']+u*(-x*math.sin(a)+y*math.cos(a)))
    q=[at(*c) for c in ((x0,y0),(x1,y0),(x0,y1),(x1,y1))]; r=F.Rect(min(c[0] for c in q),min(c[1] for c in q),max(c[0] for c in q),max(c[1] for c in q))&p.rect; Q=1.6*K/u; Q=min(Q,130); m=p.get_pixmap(matrix=F.Matrix(Q,Q),clip=r); g=Image.frombytes('RGB',(m.width,m.height),m.samples)
    o=at(x0,y0); e=u*Q/K; i=g.transform((w,h),Image.AFFINE,(e*math.cos(a),e*math.sin(a),(o[0]-r.x0)*Q,-e*math.sin(a),e*math.cos(a),(o[1]-r.y0)*Q),Image.BICUBIC,fillcolor=(255,255,255)); d=ImageDraw.Draw(i,'RGBA')
    for x in range(int(x0//st*st+st),int(x1),st): b=x%(5*st)==0; d.line([((x-x0)*K,0),((x-x0)*K,i.height)],fill=(255,0,0,120) if b else (0,170,60,70)); b and d.text(((x-x0)*K+2,1),str(x),fill=(255,0,0),font_size=17)
    for y in range(int(y0//st*st+st),int(y1),st): b=y%(5*st)==0; d.line([(0,(y-y0)*K),(i.width,(y-y0)*K)],fill=(255,0,0,120) if b else (0,170,60,70)); b and d.text((2,(y-y0)*K+1),str(y),fill=(255,0,0),font_size=17)
    i.save(out); print(i.size)
if __name__=='__main__': page(sys.argv[1],tuple(map(float,sys.argv[2].split(','))),int(sys.argv[3]) if len(sys.argv)>3 else 10)
