"""beside.py <name> <photo> <x0,y0,x1,y1 of the photo> [box in inches …]: the drawing over its photo, and parts of it large."""
import sys,subprocess; from PIL import Image
n,ph,cr,*B=sys.argv[1:]; S='/tmp/planes/'; K=float(__import__("os").environ.get("K","2.4"))
W=float(open(f'gen/{n}.svg').read().split('viewBox="')[1].split()[2]); subprocess.run(['rsvg-convert','-w',str(round(W*K)),'-b','#a9c8e6',f'gen/{n}.svg','-o',S+'d.png'],check=True)
d=Image.open(S+'d.png').convert('RGB'); p=Image.open(ph).convert('RGB').crop(tuple(map(int,cr.split(',')))); f=1400/d.width; a=d.resize((1400,round(d.height*f)),1); p=p.resize((1400,round(p.height*1400/p.width)),1)
c=[]; VY=-float(open(f'gen/{n}.svg').read().split('viewBox="')[1].split()[1])
for b in B: x0,y0,x1,y1=map(float,b.split(',')); q=d.crop(tuple(round(v*K) for v in(x0+20,y0+VY,x1+20,y1+VY))); c.append(q.resize((695,round(q.height*695/q.width)),3))
rows=[max(i.height for i in c[k:k+2])+6 for k in range(0,len(c),2)]; o=Image.new('RGB',(1400,a.height+p.height+6+sum(rows))); o.paste(a,(0,0)); o.paste(p,(0,a.height)); y=a.height+p.height+6
for k,h in enumerate(rows):
    for j,i in enumerate(c[2*k:2*k+2]): o.paste(i,(j*705,y))
    y+=h
o.save(S+'f.png')
