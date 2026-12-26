"""Every letter must be as tall as the others. Draws the three planes large and measures."""
from PIL import Image; import numpy as np; from scipy import ndimage as N
Image.MAX_IMAGE_PIXELS=None; Z=8; S='/tmp/planes/'; o=Image.new('RGB',(1300,1290)); bad=0
for r in ('IMG','IME','IMJ'):
    im=Image.open(f'{S}big{r}.png').convert('RGB'); i=np.asarray(im).astype(int)
    box=lambda x0,y0,x1,y1:((x0+20)*Z,(y0+245)*Z,(x1+20)*Z,(y1+245)*Z)
    for n,b,dark in (('fin',(1226,-224,1256,-203),0),('body',(872,86,925,109),1)):
        x0,y0,x1,y1=box(*b); c=i[y0:y1,x0:x1]; m=(c.max(2)<90) if dark else (c.min(2)>170); l,_=N.label(m)
        h=[(round(q[0].start/Z+b[1],1),round(q[0].stop/Z+b[1],1)) for q in sorted(N.find_objects(l),key=lambda q:q[1].start) if q[1].stop-q[1].start>8 and q[0].stop-q[0].start>24]
        d=max(max(k)-min(k) for k in zip(*h)); bad|=d>.26; print(r,n,h,'LEVEL' if d<=.26 else 'NOT LEVEL')
    if r=='IMJ':
        o.paste(im.resize((1300,464),1),(0,0)); o.paste(im.crop(box(80,-10,260,105)).resize((650,415),1),(0,470)); o.paste(im.crop(box(1000,-110,1140,-20)).resize((650,415),1),(650,470))
        o.paste(im.crop(box(720,60,930,170)).resize((750,393),1),(0,892)); o.paste(im.crop(box(1200,-235,1300,-190)).resize((540,243),1),(755,892))
o.save(S+'f.png'); raise SystemExit(bad)
