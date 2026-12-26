S='/tmp/planes/'; from PIL import Image,ImageChops
print('IMX unchanged by the new program:',ImageChops.difference(Image.open(S+'b1.png').convert('RGBA'),Image.open(S+'b2.png').convert('RGBA')).getbbox())
i=Image.open(S+'bigDTN.png').convert('RGB'); o=Image.new('RGB',(1300,1500)); o.paste(i.resize((1300,1300*i.height//i.width),1),(0,0)); b=lambda x0,y0,x1,y1:tuple(int(v*4) for v in (x0+20,y0+245,x1+20,y1+245)); o.paste(i.crop(b(730,60,980,190)).resize((645,335),1),(0,425))
def nose(f,x0,y0,x1,y1,at,w=645):
    p=Image.open('refs/photos/AZ-A320/'+f).convert('RGB'); k=p.width/650; c=p.crop(tuple(int(v*k) for v in (x0,y0,x1,y1))); o.paste(c.resize((w,w*c.height//c.width),1),at)
nose('EI-DTN_AIRCRAFT_Airbus_A320-216_-1a.jpg',25,125,155,190,(655,425))
nose('ITA_Airways_EI-EIE_Airbus_A320-216_52728202049_.jpg',20,100,150,165,(0,765)); nose('ITA_Airways_EI-EIA_Airbus_A320-216_52727423587_.jpg',20,100,150,165,(655,765))
p=Image.open('refs/photos/AZ-A319_ps/EI-IMW.jpg').convert('RGB'); o.paste(p.crop((330,85,415,115)).resize((1020,360),1),(0,1110)); o.save(S+'f.png')
