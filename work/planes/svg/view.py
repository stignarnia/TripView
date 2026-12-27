"""view.py <name> <x0,y0,x1,y1 in inches> [step]: as survey.py, for side views that come as pictures. VIEWS: file, pixel of the nose, of the roof, pixels for an inch along and up, turn in degrees."""
import sys,json,math; from PIL import Image,ImageDraw
V=json.load(open('refs/maker/views.json'))
def page(n,box,st,out='/tmp/planes/g.png'):
    f,nx,ry,kx,ky,t=V[n]; i=Image.open('refs/maker/'+f).convert('RGB'); x0,y0,x1,y1=box; K=1500/(x1-x0); w,h=1500,int((y1-y0)*K); a=math.radians(t)
    # pixel = nose + kx*(x cos + y sin), roof + ky*(-x sin + y cos)
    o=(nx+kx*(x0*math.cos(a)+y0*math.sin(a)),ry+ky*(-x0*math.sin(a)+y0*math.cos(a)))
    q=i.transform((w,h),Image.AFFINE,(kx*math.cos(a)/K,kx*math.sin(a)/K,o[0],-ky*math.sin(a)/K,ky*math.cos(a)/K,o[1]),Image.BICUBIC,fillcolor=(255,255,255)); d=ImageDraw.Draw(q,'RGBA')
    for x in range(int(x0//st*st+st),int(x1),st): b=x%(5*st)==0; d.line([((x-x0)*K,0),((x-x0)*K,h)],fill=(255,0,0,120) if b else (0,170,60,70)); b and d.text(((x-x0)*K+2,1),str(x),fill=(255,0,0),font_size=17)
    for y in range(int(y0//st*st+st),int(y1),st): b=y%(5*st)==0; d.line([(0,(y-y0)*K),(w,(y-y0)*K)],fill=(255,0,0,120) if b else (0,170,60,70)); b and d.text((2,(y-y0)*K+1),str(y),fill=(255,0,0),font_size=17)
    q.save(out)
if __name__=='__main__': page(sys.argv[1],tuple(map(float,sys.argv[2].split(','))),int(sys.argv[3]) if len(sys.argv)>3 else 20)
