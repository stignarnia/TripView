"""blu-express, a brand of Blue Panorama, on the 737-300: measured on I-BPAI, 26 July 2017, left side; the curve below the wing on its right side, 28 May 2016. Nose and tail as on the 737-400 of bluepan_free.py."""
from bluepan_free import *; from sas_free import text as _t; import ita as I
PALE='#9fcdf3'; MID='#7fb2ec'; PLANES={'I-BPAI':1}
def broad(t,x0,x1,foot,cap,c):
    """The broad letters of the brand: from x0 to x1, standing on foot, cap high."""
    f,g,m,u=I.FONTS['heavy']; k=cap/(f['OS/2'].sCapHeight or .7*u); B=[]
    from fontTools.pens.boundsPen import BoundsPen; from fontTools.pens.svgPathPen import SVGPathPen; from fontTools.pens.transformPen import TransformPen
    p=SVGPathPen(g,ntos=lambda v:f'{v:.2f}'.rstrip('0').rstrip('.')); X=0; W=[]
    for a in t: b=BoundsPen(g); g[m[ord(a)]].draw(b); W.append((X,b.bounds)); X+=g[m[ord(a)]].width
    l=W[0][0]+W[0][1][0]; r=W[-1][0]+W[-1][1][2]; h=(x1-x0)/(r-l)
    for a,(q,_) in zip(t,W): g[m[ord(a)]].draw(TransformPen(p,(h,0,0,-k,x0+(q-l)*h,foot)))
    return f'<path d="{p.getCommands()}" fill="{c}"/>'
p_=lambda d,c:f'<path d="{d}" fill="{c}"/>'
eu=lambda x,y,w,h:f'<path d="M{x},{y}h{w}v{h}h-{w}z" fill="#24327e"/>'+''.join(f'<circle cx="{x+w/2+.33*h*math.cos(math.pi*i/6):.2f}" cy="{y+h/2+.33*h*math.sin(math.pi*i/6):.2f}" r=".5" fill="#f3d34a"/>' for i in range(12))
flags=lambda x,y:p_(f'M{x},{y}h6v9.500h-6z','#2f9e63')+p_(f'M{x+6},{y}h6v9.500h-6z','#f5f6f7')+p_(f'M{x+12},{y}h6v9.500h-6z','#d93a40')+eu(x+18,y,13,9.500)
def draw(reg,plain=False):
    s=B733; k=lambda d:moved(d,lambda x,y:(x-120,y))
    hull=(f'<path d="{front(0)}L175,190H-20V56L60,58.500z" fill="url(#nv)"/><path d="{front(8.500)}" fill="none" stroke="{NAVY}" stroke-width="4.600"/>'
      f'<path d="{k(rear)}L900,200H1380V-20H910z" fill="url(#nv)"/><path d="{k(back(11,3))}" fill="none" stroke="{NAVY}" stroke-width="5"/>'
      +p_('M331,96.500C380,97.500 440,106 520,130L518,139C440,111 385,101 331,96.500z',MID)+p_('M505,58C525,80 565,92 640,99L640,101.500C560,95 520,82 505,58z',MID)
      +p_('M893,38C906,50 912,66 911,84C910,108 890,128 850,137C810,146 750,147 690,144V139C750,140 800,138 838,129C876,120 897,102 900,82C902,66 900,52 893,38z',MID))
    top=broad('blu',267,365,38.500,28,NAVY)+p_('M371,24.500h14v5h-14z',PALE)+broad('express',388,676,38.500,28,PALE)+p_('M680.500,31.500h8v7h-8z',NAVY)+broad('com',693,812,38.500,28,PALE)
    top+=broad('città di Roma'.replace('à','\u00e0'),273,361,75,8.800,'#3a4252')+p_('M274,81L300,100L329,87.500z',MID)+p_('M274,81H346L329,87.500L324,95L318,90L329,87.500z',NAVY)
    top+=p_('M822,15.500L854,34.500L881,31z',PALE)+p_('M822,15.500L911,32L884,31L880,37.500L874,31.500z',NAVY)
    top+=flags(221,29)
    if not plain: top+=flags(919,30.500)+letters(reg,955,30,10.500,' id="tail"',colour='#1b2130',wide=1.0,w=14)
    tail=p_('M1190,-181L1201,-154L1212,-155.500L1219,-150L1226,-155z',PALE)+p_('M1190,-181L1242,-150L1226,-154.500L1218,-148.500L1213,-160z','#f3f5f6')+p_('M1221,-145C1240,-120 1243,-88 1229,-67C1215,-45 1190,-39 1165,-46C1140,-54 1122,-75 1113,-97C1129,-75 1147,-58 1170,-53.500C1195,-49 1213,-55 1224,-75C1235,-95 1233,-122 1221,-145z','#f3f5f6')
    tail+=broad('blu',1126,1143,-104,8.500,'#f3f5f6')+broad('-express',1144,1194,-102.500,8.500,PALE)+broad('.com',1195.500,1217,-101.500,7.500,PALE)+p_('M1214,-250H1300V-233.500H1200z',PALE)
    cowl='<path d="M435,90H560V190H435z" fill="url(#cb)"/>'+p_('M473,124L478,129L483,127.500L486,129L488,121z',PALE)+'<path d="M480,133C476,152 496,158 508,146" fill="none" stroke="#eef1f3" stroke-width="2"/>'+broad('blu',483,495,146,6.500,'#f3f5f6')+broad('-express',496,520,146,6.500,PALE)+broad('.com',521,533,146,5.800,PALE)
    return plane(s,hull=hull,tail=tail,top=top,cowl=cowl,fin_colour=NAVY,lead='#dfe3e6',parts={'cone':'#101f49'},
      defs=grad('nv',10,158,(0,'#1b3a7a'),(.35,'#16306b'),(.75,'#0e2150'),(1,'#081434'))+grad('cb',104,180,(0,'#17336f'),(.25,'#1e418a'),(.6,'#142d63'),(1,'#081638')))
if __name__=='__main__': run(draw,PLANES)
