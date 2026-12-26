"""grid.py out photo box… : crops, in 1400ths of the photo's width, with a grid."""
import sys; from PIL import Image,ImageDraw
out,ph,*B=sys.argv[1:]; i=Image.open(ph).convert('RGB'); s=i.width/1400; Z=[]
for b in B:
    x0,y0,x1,y1=map(int,b.split(',')); k=1400/(x1-x0); im=i.crop((int(x0*s),int(y0*s),int(x1*s),int(y1*s))).resize((1400,int((y1-y0)*k)),3); d=ImageDraw.Draw(im); st=10 if x1-x0<=520 else 50
    for x in range(x0//st*st+st,x1,st): m=x%(5*st)==0; d.line([((x-x0)*k,0),((x-x0)*k,im.height)],fill=(255,0,0) if m else (0,170,60)); m and d.text(((x-x0)*k+3,2),str(x),fill=(255,0,0),font_size=22)
    for y in range(y0//st*st+st,y1,st): m=y%(5*st)==0; d.line([(0,(y-y0)*k),(1400,(y-y0)*k)],fill=(255,0,0) if m else (0,170,60)); m and d.text((3,(y-y0)*k+2),str(y),fill=(255,0,0),font_size=22)
    Z.append(im)
w=Image.new('RGB',(1400,sum(z.height for z in Z))); y=0
for z in Z: w.paste(z,(0,y)); y+=z.height
w.save(out); print(w.size)
