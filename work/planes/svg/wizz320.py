"""Wizz Air's A320 and A320neo in the livery of wizz_free.py: measured on HA-LJD, 29 August 2020, left side, and 27 September 2020, right side."""
from kit import *; import wizz_free as F; from wizz_free import smooth,logo,flag,PINK
from shapes import KIND
FRONT=smooth([(641,-10),(635,0),(620,12),(600,29),(590,38),(580,50),(570,62),(557,75),(545,86),(533,100),(520,113),(495,141),(467,168),(460,176)])
REAR=smooth([(1172,-10),(1160,2),(1148,9),(1130,15.5),(1100,30),(1075,42),(1050,53.5),(1030,65),(1010,76),(980,95),(950,118),(920,140),(895,157),(870,172)])
FIN='M900,60V-41H1212L1215,-39.500L1250,-59.500L1300,-93L1350,-129L1400,-161.500L1433,-182.500L1520,-240V60z'
def rims(kind,c='#cfd3e6'):
    """Light frames of the windows, where the hull is painted."""
    k=KIND['A320']; X=[(p/2-14)*1.2985 for p in k['front']+k['mid']+k['rear']+([k['rear'][-1]+32] if 'w' in kind else [])]
    return f'<path d="'+''.join(f'M{x-5.3:.1f},54.500a5.3,5 0 0 1 10.600,0v5a5.3,5 0 0 1 -10.600,0z' for x in X)+f'" fill="{c}"/>'
PLANES={'HA-LJD':'HA','HA-LWB':'HA'}
COWL='<path d="M440,110H620V210H440z" fill="#e2007d"/>'+text('wizzair.com',477,160.500,16,'#fbfbfc','Montserrat-Bold',width=88)   # Measured on HA-LWB, 2 January 2021, left side.
def draw(reg,plain=False,kind='A320ws',**k):
    tail=f'<path d="M900,-245H1900V30H900z" fill="{PINK}"/><path d="{FIN}" fill="url(#wb)"/><path d="M1206.5,-39.6L1368.8,-229.2" stroke="#eceff2" stroke-width="5"/>'
    paint=f'<path d="{FRONT}H1900V-10z" fill="url(#wp)"/><path d="{REAR}H1900V-10z" fill="url(#wbh)"/><clipPath id="r"><path d="{FRONT}H1900V-10z"/></clipPath><g clip-path="url(#r)">{rims(kind)}</g>'
    top=logo(226.5,11,219.5)+text('wizzair.com',834,39,34.300,'#fbfbfc','Montserrat-Bold',width=205)
    neo=kind.endswith('s') and 'neo' not in k
    if neo: top+=text('AIRBUS A320',972,73.500,6.400,'#eceff6','SemiBold',width=49)+(f'<g transform="translate({71*.2:.2f},0) skewX(-11.3)">{text("neo",1022,71.300,4.800,"#eceff6","SemiBold",width=13)}</g>' if neo else '')
    if not plain: top+=flag(PLANES[reg],1195.500,22.500).replace(' skewX(26)',' scale(.9,.87)')+letters(reg,1194.500,35.200,11.600,' id="tail"',colour='#f1f3f7',wide=1.0,w=15)
    cw=lambda i,a,b,c,e:f'<linearGradient id="{i}" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="{a}"/><stop offset=".25" stop-color="{b}"/><stop offset=".6" stop-color="{c}"/><stop offset="1" stop-color="{e}"/></linearGradient>'
    a=dict(neo={'nose':'url(#wn)','fan':'url(#wn)','rev':'url(#wn)','strake':'#b0005f','fin':'#d1006f','lip':'#e9ecee'},pratt=True,over=text('wizzair.com',1017,283,34,'#fbfbfc','Montserrat-Bold',width=173)); a.update({x:y for x,y in k.items() if x!='neo'}); 
    if k.get('neo',1) is None: a.pop('neo'); a.pop('pratt'); a.pop('over')
    return plane(kind,hull=paint,tail=tail,top=top,parts={'fence':PINK,'root':'#eceff1'},white_doors=f'<path d="{FRONT}H1900V-10z"/>',mask=neo,
      defs=grad('wp',0,165,(0,'#d3047a'),(.2,'#ee0a88'),(.55,'#e2007d'),(1,'#8d0b52'))+grad('wbh',0,165,(0,'#1b3dab'),(.25,'#183aa6'),(.6,'#112c90'),(1,'#0a1a5c'))+grad('wb',-233,10,(0,'#223a9e'),(1,'#1d36a0'))+cw('wn','#d9067c','#ee0a88','#e2007d','#8d0b52'),**a)
def old(reg,plain=False):
    """The A320 with V2500 engines and small fences."""
    return draw(reg,plain,'A320w',neo=None,iae=dict(cowl=COWL))
if __name__=='__main__': run(lambda r:old(r) if r=='HA-LWB' else draw(r),PLANES)
