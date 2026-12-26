"""px.py <photo> <x0,y0,x1,y1>…: parts of a photo, 1500 wide each, with marks every 5 and 25 pixels along the edges and thin lines every 25, to read landmarks from. In /tmp/planes/p.png."""
import sys; from PIL import Image,ImageDraw
i=Image.open(sys.argv[1]).convert('RGB'); O=[]
for b in sys.argv[2:]:
    x0,y0,x1,y1=map(int,b.split(',')); k=1500/(x1-x0); c=i.crop((x0,y0,x1,y1)).resize((1500,round((y1-y0)*k)),3); d=ImageDraw.Draw(c,'RGBA')
    for x in range(x0-x0%5+5,x1,5): m=x%25==0; d.line([((x-x0)*k,0),((x-x0)*k,c.height if m else 8)],fill=(255,255,0,110 if m else 255)); m and d.text(((x-x0)*k+2,8),str(x),fill=(255,0,255),font_size=16)
    for y in range(y0-y0%5+5,y1,5): m=y%25==0; d.line([(0,(y-y0)*k),(1500 if m else 8,(y-y0)*k)],fill=(255,255,0,110 if m else 255)); m and d.text((10,(y-y0)*k),str(y),fill=(255,0,255),font_size=16)
    O.append(c)
o=Image.new('RGB',(1500,sum(c.height+6 for c in O))); y=0
for c in O: o.paste(c,(0,y)); y+=c.height+6
o.save("/tmp/planes/p.png"); print(o.size,"scales",[round((int(b.split(",")[2])-int(b.split(",")[0]))/1500,5) for b in sys.argv[2:]])
