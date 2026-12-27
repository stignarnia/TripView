"""Finnair on the ATR 72-500 of Norra: measured on OH-ATP, 24 October 2024, left side, and OH-ATF, 8 December 2024, left side. Word after the airline's logo."""
from atr import *; from svgpathtools import parse_path
NAVY='#0f2350'; D=[parse_path(d).d() for d in re.findall(r'<path[^>]*?\sd="([^"]+)"',L('finnair'))]
F_='M850,-24.500L858,-28.500L895,-49.500H930C945,-50.500 950,-62 960,-75C969,-87 974,-96 988,-96H1034C1029,-86 1021,-75 1009,-75H980L973,-66H1006C1001,-57 996,-49 984,-49H962C953,-38 949,-28.500 934,-28.500H858z'
PLANES={'OH-ATP':1,'OH-ATF':1}
def draw(reg,plain=False):
    tail=f'<path d="{F_}" fill="{NAVY}"/><path d="M985,-144H1004L1012,-162H985z" fill="#b9cbe0" stroke="#3a444c" stroke-width=".8"/>'
    top=fit(D,126,434,30,65.500,NAVY)
    if not plain: top+=letters(reg,691,61,12.500,' id="tail"',colour='#1d2430',wide=.98,w=15)+letters(reg[-2:],74,9.500,4.200,colour='#2a3140',w=16)
    return plane(ATR72,tail=tail,top=top)
if __name__=='__main__': run(draw,PLANES)
