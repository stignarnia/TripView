"""Alitalia CityLiner, 2015, on the Embraer 190 and 175: measured on EI-RNC, 22 May 2019, left side; the 175 on photos of EI-RDM."""
from ejet import *; import alitalia as AL; from skyteam import skyteam; from alitalia_free import GREEN,RED
W_='#f3f4f2'
PLANES={'EI-RNC':(E190,'Parco Nazionale Arcipelago Toscano',0,'EMBRAER 190'),'EI-RDM':(E175,'Parco Nazionale della Majella',MID,'EMBRAER 175')}
def paint(d,start=126):
    """d: how much further forward the tail stands than on the E190."""
    f=lambda x,y:(x-d if x>600 else x,y); p=lambda s,c:f'<path d="{moved(s,f)}" fill="{c}"/>'
    band=f'M{start},92L245,64L700,64L1060,64'+smooth(pts('1060,64 1090,63 1115,59 1130,51 1145,38 1157,25 1163,15 1167,5'),False)+'L1204,-42L1325,-196L1360,-196L1360,-150L1351,-139L1221,8'+smooth(pts('1221,8 1214,20 1205,33 1190,50 1165,70 1140,83 1118,89.500 1090,92'),False)+'L700,92z'
    red='M1323,-82L1241,8'+smooth(pts('1241,8 1232,20 1220,37 1200,58 1180,77 1158,93'),False)+'L1240,110L1284,70L1297,13z'
    return p('M1330,-205L1430,-205L1430,40L1345,75L1296,75L1312,14L1351,-139L1340,-150z',GREEN)+p(band,GREEN)+p(red,RED)
def draw(reg,plain=False):
    s,name,d,ty=PLANES[reg]; t=paint(d); tail=t if plain else t+letters(reg[-2:],1347-d,-192,10.500,colour='#f3f5f4',w=19)
    top=AL.logo(247,9.500,121,20.500)+text('CityLiner',96,61.500,8.200,'#6f6a60','SemiBold',width=31)+skyteam(147,35,'#8d949b',.5,True)
    top+=text(ty,1027-d,98.500,3.800,'#50565b','Bold',width=26)
    if not plain: top+=text(name,251,99,4.200,'#3d4348','SemiBold',width=60)+letters(reg,1001-d,19.500,10.300,' id="tail"',colour='#2b3034',wide=.98,w=13)
    return plane(s,hull=t,tail=tail,top=top,fin_colour=W_,white_doors=f'<path d="M126,92L245,64H1090V92z"/>',door='#8f979d')
if __name__=='__main__': run(draw,PLANES)
