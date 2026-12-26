"""pair.py <plane> <plane> <photo.png>: two planes and the photo of the first, one under the other."""
import sys,subprocess; from PIL import Image
S='/tmp/planes/'; I=[]
for r in sys.argv[1:3]: subprocess.run(['rsvg-convert','-z','4','-b','#a9c8e6',f'gen/{r}.svg','-o',S+'x.png'],check=True); I.append(Image.open(S+'x.png').convert('RGB'))
b=lambda x0,y0,x1,y1:tuple(int(v*4) for v in (x0+20,y0+245,x1+20,y1+245)); i,j=I; c=Image.open(sys.argv[3]).convert('RGB')
o=Image.new('RGB',(1300,1760)); o.paste(i.resize((1300,1300*i.height//i.width),1),(0,0)); o.paste(c.resize((1300,1300*c.height//c.width),1),(0,468)); o.paste(i.crop(b(90,-5,590,160)).resize((900,297),1),(0,942)); o.paste(i.crop(b(850,-10,1060,110)).resize((390,223),1),(908,942)); o.paste(j.resize((1300,1300*j.height//j.width),1),(0,1245)); o.save(S+'f.png')
