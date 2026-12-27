"""Vietnam Airlines, 2015, on the A321 with V2500 engines: measured on VN-A356, 18 November 2025, left side, laid flat. Small lotus and word after the airline's logo, the large lotus of the fin traced from the photo."""
import math; from kit import *; from vueling321 import CLASSIC; from kit738 import fit; from form import smooth,pts,moved; from skyteam import skyteam
GOLD,BLUE='#dca452','#07628a'; PLANES=['VN-A356']; LOTUS,WORD=re.findall(r' d="([^"]+)"',L('vietnam_airlines'))[:2]
_i=lambda d:moved(d,lambda x,y:(1430+x/4.242,-245+y/4.242)); _s=lambda *r:_i(smooth(pts(r[0]))+''.join('L%s,%s'%pts(t)[0]+smooth(pts(t),False) for t in r[1:])+'z')
PETALS=[_s('186,1048 200,1005 235,945 290,895 340,873 385,869 415,880 445,912','470,960 560,1010 640,1070','345,1076 300,1052 250,1040 186,1052'),
 _s('394,640 408,720 420,790 437,850 462,912 510,975 565,1000','620,960 572,890 560,830 562,760 572,705 577,665 568,620 540,585 500,560 470,553','440,560 394,640'),
 _s('608,955 575,890 563,830 566,760 583,680 600,625 630,555 670,485 715,405 735,360 736,325 745,310 765,308 785,335 800,400 802,480 795,570 780,650 762,710 740,745 700,775 660,815','660,900 608,955'),
 _s('772,745 775,700 795,640 825,555 870,470 930,395 990,340 1030,320 1050,322 1058,338 1045,365 1022,405 1012,480 1003,550 985,650 960,725 925,800 880,870 840,920 780,960','740,900 800,850 805,805 772,745'),
 _s('780,965 840,925 885,872 930,802 965,725 985,668 1010,635 1045,610 1090,596','1150,1090 780,1000')]
BASE=_i('M'+'L'.join('445,930 560,860 660,800 740,785 800,800 880,860 1000,900 1110,1080 712,1070 680,1038 640,1070 345,1076'.split())+'z')
RING=_i(smooth(pts('690,908 655,885 645,850 660,815 695,790 740,787 785,797 812,835 800,880 770,905 735,912')))
LINES=''.join(_i(smooth(pts(t))) for t in ('415,868 440,900 470,945 510,985 560,996','580,672 566,750 561,830 572,890 590,925 608,948','990,650 965,725 928,800 883,870 840,920 780,960','1010,895 940,955 870,995 808,1008'))
LOT=f'<g fill="{GOLD}">'+''.join(f'<path d="{d}"/>' for d in PETALS)+f'<path d="{BASE}"/></g><path d="{_i("M780,690C765,725 735,765 690,790L745,784L795,800C780,775 770,750 772,735z")}" fill="{BLUE}"/><path d="{RING}{LINES}" fill="none" stroke="{BLUE}" stroke-width="2.800" stroke-linecap="round"/>'
UP='60,152 100,140 155,125 237.500,117.600 342,111.500 501.500,104 620,99 800,95.500 1000,94.800 1163,96.400 1326,99 1423,102.500 1510,108 1600,115'; LOW='1540,146 1461,131.500 1407,125.500 1353,119.200 1298,114.300 1163,112.200 1000,110.500 800,109.800 620,110.800 501.500,115 342,121.500 237.500,127.500 171.500,134 90,149'
def draw(reg,plain=False):
    f='<path d="M1652.500,-215.500L1684.500,-216.500L1677,-198L1645,-196.500z" fill="#d8141f"/>'+f'<path d="M{" ".join(f"{1666+(6 if i%2==0 else 2.4)*math.sin(math.pi*i/5):.1f},{-206.500-(6 if i%2==0 else 2.4)*math.cos(math.pi*i/5):.1f}" for i in range(10))}z" fill="#f7cf2f"/>'
    tail=f'<path d="M1200,-245H1760V40H1200z" fill="url(#fi)"/>{LOT}{f}'
    hull=f'<path d="{smooth(pts(UP))}V190H50z" fill="url(#br)"/><path d="{smooth(pts(LOW))}V190H1540z" fill="url(#cr)"/>'
    top=fit([LOTUS],240.300,285.400,27.200,48.600,GOLD)+fit([WORD],288.700,588,27.200,49,'#f4f4ec')+skyteam(146,55,'#d5dfe2',.6,True)
    if not plain: top+=letters(reg,1340.400,34.500,10.500,' id="tail"',colour='#f1f3ee',wide=.90,w=18)
    top+=f'<g transform="translate(16,0) skewX(-12)">{text("AIRBUS A321",1333,77,6.200,"#f1f3ee","ExtraBold",width=49)}</g>'
    return plane('A321',hull,tail,top,colours=((0,'#2199bd'),(.13,'#0d82a9'),(.4,'#07658c'),(.65,'#054b6e'),(1,'#032f49')),cabin=CLASSIC,iae=dict(cowl='<path d="M440,110H620V210H440z" fill="url(#cw)"/>'),parts={'fence':'#0a5f83','pod':'#b7bdc1'},white_doors='<path d="M-20,-20H1760V200H-20z"/>',door='#d5dee2',
      defs='<linearGradient id="fi" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="#0a779d"/><stop offset=".5" stop-color="#07628a"/><stop offset="1" stop-color="#064d70"/></linearGradient>'+grad('cr',110,166,(0,'#efe9d6'),(.45,'#ddd6c0'),(1,'#a19b87'))+grad('br',95,140,(0,'#c58a45'),(.5,'#b1762f'),(1,'#8f5b20'))+grad('cw',118,207,(0,'#1d8db2'),(.2,'#0b7399'),(.55,'#065378'),(1,'#032b43')))
if __name__=='__main__': run(draw,PLANES)
