"""SkyTeam's silver livery, on Vietnam Airlines' A321 with V2500 engines: measured on VN-A327, 26 April 2026, left side, laid flat. Letters, sign, lotus and word after the logos; the large ribbon is traced from the photo."""
import math; from kit import *; from vueling321 import CLASSIC; from kit738 import fit; from form import smooth,pts,moved; from skyteam import SKY as T_
NAVY,GOLD,TEAL='#222f63','#b8842c','#2a6a92'; PLANES=['VN-A327']; LOTUS,WORD=re.findall(r' d="([^"]+)"',L('vietnam_airlines'))[:2]
_r=lambda *t:moved(''.join(smooth(pts(a)) if k==0 else 'L%g,%g'%pts(a)[0]+smooth(pts(a),False) for k,a in enumerate(t))+'z',lambda x,y:(1010+x/2.857,-5+(y-383)/2.857))
A_=_r('440,529 380,520 310,517 230,523 150,540 95,565 65,590 62,610 80,630 120,650 180,663 240,666 300,660 360,642 420,615 480,580 520,555 570,525 620,497 680,468 740,445 800,430 870,425 940,430 1015,446','1015,446 960,425 880,414 800,414 730,421 660,437 600,460 540,492 490,517 450,538 390,575 330,610 280,633 220,645 170,640 130,620 119,595 135,565 175,545 230,538 290,536 350,537 400,540 440,547')
D_=_r('430,528 520,550 620,578 720,598 830,622 900,636','900,650 820,636 720,612 620,590 520,562 430,545')
B_=_r('247,735 300,752 350,760 410,755 480,735 540,710 600,675 660,635 720,595 770,560 820,528 870,508 930,498 1000,500 1050,507 1088,517','1088,517 1040,494 990,480 930,474 870,477 810,489 760,508 710,537 660,567 600,605 540,645 480,685 430,715 370,735 310,740 247,735')
C_=_r('305,813 380,821 469,821 544,816 628,797.400 687,773.500 772,726 857,673 905,646','905,646 930,652 980,660 1060,664 1130,658 1180,640 1200,618 1190,597 1150,578 1090,565 1040,561 985,566 931,578 888,598.500 828.500,635.600 772,672.700 687,723 628,755 544,785.700 469,799 400,808 305,813')+_r('930,633 960,612 1000,595 1050,585 1100,583 1140,592 1150,605 1140,622 1100,632 1050,638 980,638 930,633')
RIBBON=''.join(f'<path d="{d}" fill-rule="evenodd"/>' for d in (A_,D_,B_,C_))
LET=(('path3',221.900,250.500),('path5',276.900,327.700),('path7',346,398.800),('path9',416.400,465.100),('path11',488.100,529.200),('path13',547.800,597.300),('path15',616.600,677))
def sign(cx,cy,r,c):
    """The round sign on the fin: letters about a ring that is open to the upper left."""
    m='matrix(0.13333333,0,0,-0.13333333,-6,186)'; k=r/12.700; o=f'<g transform="translate({cx},{cy}) scale({k:.3f})" fill="{c}" stroke="{c}" stroke-width=".160">'
    for p,q,dx,dy,a in (('path3',222.5,-12.5,4.4,-111),('path5',284,-12.7,-1.2,-94),('path7',340,-10.5,-5.7,-61),('path9',396,-7.6,-9.1,-40),('path11',453.6,-3.6,-11.2,-18),('path13',512,1.2,-11.7,6),('path15',578,6.6,-11,31)): o+=f'<g transform="translate({dx},{dy}) rotate({a}) scale(.074) translate({-q},-88.6)"><path transform="{m}" d="{T_[p]}"/></g>'
    return o+'</g>'+fit([T_['path1']],1585,1661,-79,-128.600,c)+fit([T_['path17']],1588.500,1677,-50.600,-136.500,c)
def draw(reg,plain=False):
    tail=f'<path d="M1200,-245H1760V40H1200z" fill="url(#fi)"/>'+sign(1624.600,-103,54.300,'#eceae4')
    hull=f'<path d="M-10,60H42C38,85 38,120 43,150H-10z" fill="#8f98a6" opacity=".38"/><g fill="url(#rb)">{RIBBON}</g>'
    top=''.join(fit([T_[p]],a,b,46.300,22.500,NAVY) for p,a,b in LET)+fit([LOTUS],223.400,265.400,64.800,92,GOLD)+fit([WORD],268.500,547,69.500,92,TEAL)
    if not plain: top+=letters(reg,1457.500,45,8.600,' id="tail"',colour='#2b3035',wide=.98,w=13)+f'<path d="M1457.500,27h27.500v9.600h-27.500z" fill="#d0202c"/><path d="M{" ".join(f"{1471.2+(3.3 if i%2==0 else 1.3)*math.sin(math.pi*i/5):.1f},{31.9-(3.3 if i%2==0 else 1.3)*math.cos(math.pi*i/5):.1f}" for i in range(10))}z" fill="#f7cf2f"/>'
    return plane('A321',hull,tail,top,colours=((0,'#d3d4d5'),(.16,'#eceded'),(.5,'#d9dadb'),(.78,'#bcbec1'),(1,'#85898e')),cabin=CLASSIC,iae={},parts={'fence':'#e4e7e9','pod':'#c3c8cb'},
      defs='<linearGradient id="fi" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="#222e5a"/><stop offset=".5" stop-color="#2c3a6c"/><stop offset="1" stop-color="#263361"/></linearGradient>'+'<linearGradient id="rb" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2="155"><stop offset="0" stop-color="#26397a"/><stop offset=".5" stop-color="#1f2d63"/><stop offset="1" stop-color="#121a3d"/></linearGradient>')
if __name__=='__main__': run(draw,PLANES)
