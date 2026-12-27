"""TAP Express on the Embraer 190 and 195: measured on CS-TTW, 22 March 2025, left side; details of each plane on its own photos. The sign after the airline's own, as in tap_free.py."""
from ejet import *; from tap_free import LG,DG,R
PALE='#c5dd72'; TXT='#2b2f35'
# Tail number: form, name, and where number and flag stand: below the windows, or behind the rear door.
PLANES={'CS-TTW':(E195,'','rear'),'CS-TTY':(E195,'LISBOA','rear'),'CS-TAY':(E195,'PORTO SANTO','both'),'CS-TPW':(E190,'COIMBRA','rear'),'CS-TPZ':(E190,'GUIMARÃES','tail')}
def up(t,x,y,h,em,c,face='Regular'):
    """Written upwards: x the line it stands on, y where it begins, h how long it is."""
    return f'<g transform="translate({x},{y}) rotate(-90)">{text(t,0,0,em,c,face,width=h)}</g>'
flag=lambda x,y,w=17,h=11:f'<g transform="translate({x},{y})"><path d="M0,0h{w}v{h}h-{w}z" fill="#d3222e"/><path d="M0,0h{w*.4:.1f}v{h}h-{w*.4:.1f}z" fill="#1c6b3a"/><circle cx="{w*.4:.1f}" cy="{h/2}" r="{h*.24:.2f}" fill="#f2cf3a"/></g>'
def fin(d):
    """d: how much further back the fin stands than on the E195."""
    p=lambda s,c:f'<path d="{s}" fill="{c}"/>'
    return f'<g transform="translate({-d:.1f},0)">'+p('M1300,12L1313,-34L1384,-31L1396,12V-160L1330,-90L1290,-52z',LG)+p('M1225,6L1234,-20L1240,-22L1236,6z',PALE)+p('M1234,6L1239,-26L1292,-60L1301,-36L1300,6z',DG)+p('M1345,-104L1352,-98L1367,-94L1360,-118z','#f4f6f7')+p('M1396,20V-240H1520V20z',R)+p('M1458,-144H1500V-114H1456z','#f4f6f7')+p('M1457,-53H1500V20H1454z','#f4f6f7')+up('express',1438.500,-19,128,37.500,'#f6f7f8')+'</g>'
def sign():
    p=lambda s,c:f'<path d="{s}" fill="{c}"/>'
    return (p('M214,9H321V121H319L314,103H278L272,121H241L238,36H214z',LG)+p('M271,9H297V36H271V103H278L272,121H240z',DG)+p('M291,49H300L303,68H287z','#f4f6f7')
      +p('M320.500,9H376A40.750,40.750 0 0 1 376,90.500H353V121H320.500z',R)+p('M353,36.500H376A8.900,8.900 0 0 1 376,54.300H353z','#f4f6f7')+up('express',343.500,103.500,82,21.500,'#f6f7f8'))
def draw(reg,plain=False):
    s,name,where=PLANES[reg]; d=0 if s is E195 else FR+RE
    top=sign()+(text('AIR',466,28.500,16,TXT,'SemiBold',width=36)+text('PORTUGAL',506,28.500,16,TXT,'Light',width=112) if s is E195 else text('AIR',444,28.500,16,TXT,'SemiBold',width=35)+text('PORTUGAL',482.500,28.500,16,TXT,'Light',width=107.500))+star(155,34,14,'#8c9499',words=False)
    top+=text('Operated by',388,99.500,4.600,'#6d747b',width=26)+text('Portugália Airlines',388,105,4.600,'#6d747b',width=40)
    x=1050.500-d; top+=text('flytap.com',x,29.500,18,TXT,width=104)
    if name and not plain: top+=text(name,103,66,5.200,'#8a9096',width=3.500*len(name))
    if not plain:
        if where=='rear': top+=letters(reg,1064-d,57,11,' id="tail"',colour=TXT,wide=.96,w=15)+flag(1134-d,57)
        elif where=='both': top+=letters(reg,1066-d,59,11,' id="tail"',colour=TXT,wide=.96,w=15)+flag(1221-d,19,18,10.500)+text('EMBRAER 195',1225-d,41,4.300,TXT,'ExtraBold',width=39)
        else: top+=letters(reg,1225-d,51,12.500,' id="tail"',colour=TXT,wide=.96,w=15)+flag(1226-d,24,17,10)+text('EMBRAER 190',1225-d,43,4.300,TXT,'ExtraBold',width=37)
    t=[q for n,q,_ in s.parts if n=='tip'][0]; tx=max(float(v) for v in re.findall(r'(-?[\d.]+),',t))
    return plane(s,tail=fin(d),top=top,tip=f'<path d="M{tx-27:.1f},-20h40v90h-44z" fill="{DG}"/>',parts={'tip':R})
if __name__=='__main__': run(draw,PLANES)
