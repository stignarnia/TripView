"""crops.py <photo> <x0,y0,x1,y1>…: parts of a photo, large, below each other in pairs, in /tmp/planes/c.png."""
import sys; from PIL import Image
i=Image.open(sys.argv[1]).convert('RGB'); C=[i.crop(tuple(map(int,b.split(',')))) for b in sys.argv[2:]]; C=[c.resize((745,round(c.height*745/c.width)),3) for c in C]; R=[max(c.height for c in C[k:k+2])+6 for k in range(0,len(C),2)]
o=Image.new('RGB',(1500,sum(R))); y=0
for n,h in enumerate(R):
    for j,c in enumerate(C[2*n:2*n+2]): o.paste(c,(j*755,y))
    y+=h
o.save('/tmp/planes/c.png')
