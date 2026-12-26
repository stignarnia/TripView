"""germanwings, from 2013: measured on D-AGWG, 1 September 2017, left side. Word and sign from the airline's logo."""
from kit import *
from sas_free import F; from fontTools.ttLib import TTFont
F['Helv']=TTFont(H.parent/'refs/fonts/LiberationSans-Bold.ttf')
import xml.etree.ElementTree as X; from fontTools.svgLib.path import parse_path; from fontTools.pens.svgPathPen import SVGPathPen; from fontTools.pens.transformPen import TransformPen; from fontTools.misc.transform import Transform as T
PLANES={'D-AGWG':'A3192'}; RED,DARK,PINK,YEL='#7d1040','#75194b','#b5175c','#fba912'
def flat(e,t,out):
    m=e.get('transform') or ''; n=[float(a) for a in re.findall(r'-?[\d.]+',m)]
    if m.startswith('tr'): t=t.translate(*n)
    elif m: t=t.transform(n)
    if e.tag.endswith('}path'): out.append((e.get('d'),t,re.search('#\\w+',e.get('style'))[0]))
    for c in e:
        if not c.tag.endswith(('defs','metadata')): flat(c,t,out)
    return out
LOGO=flat(X.parse(H.parent/'refs/logos/gw/logo.svg').getroot(),T(),[]); WORD,SIGN=LOGO[:-7],LOGO[-7:]
def put(parts,at):
    o=''
    for d,t,c in parts: p=SVGPathPen(None,ntos=lambda v:f'{v:.2f}'.rstrip('0').rstrip('.')); parse_path(d,TransformPen(p,at.transform(t))); o+=f'<path d="{p.getCommands()}" fill="{c}"/>'
    return o
q=fin([(840,333),(595,348),(662,1097),(100,952)],'A319')
FIN=((RED,'M640,336C600,365 590,400 580,440L413,1095L283,1095L415,580L560,300L640,300z'),(RED,'M760,340C715,375 700,400 690,440L526,1097L690,1097L900,300z'),
 (YEL,'M60,955L163,885L283,1087C275,1117 250,1143 215,1143C180,1143 155,1120 135,1085z'),(YEL,'M312,705L445,960L526,1095C520,1125 495,1147 458,1146C430,1145 405,1135 385,1092L228,805L270,700z'),
 (PINK,'M175,1140C205,1147 265,1142 283,1092L413,1092C395,1150 345,1187 285,1187C240,1187 205,1170 175,1140z'),(PINK,'M398,1133C440,1155 510,1147 526,1095L655,1095C640,1150 590,1187 490,1187C455,1183 425,1165 398,1133z'),
 (DARK,'M283,1092L413,1092C405,1115 392,1130 376,1140C335,1150 300,1125 283,1092z'),(DARK,'M526,1095L656,1095C648,1125 635,1140 615,1148C570,1150 540,1130 526,1095z'),
 ('#a80f41','M359,790L445,960L411,1097L385,1092L313,965z'))
def draw(reg):
    s=shape(PLANES[reg]); f=''.join(f'<path d="{q(d)}" fill="{c}"/>' for c,d in FIN); left=lambda s:np.flatnonzero(s.at((826,640)).any(0))[0]*1.2985/4-(51.5+s.n/2)*1.2985; DX=left(s)-left(shape('A320'))
    belly='<path d="M-20,113.500H320C400,114.500 470,126 560,129C700,131 850,131.500 1040,131.500V200H-20z" fill="url(#belly)"/>'
    top=put(WORD,T(1,0,-.2,1,0,0).transform((.391,0,0,.3595,244,-9)))+put(SIGN,T(.2181,0,0,.2200,-73,82.300))
    top+=text('Lufthansa Group',233,86.5,16.5,'#7d8589','Helv',width=132)+text('Airbus A319-100',873.5,79.5,7.4,'#8d9599','Helv',width=61)
    top+=''.join(f'<path d="M856.5,{34.2+i*3.5:.1f}h18.500v3.550h-18.500z" fill="{c}"/>' for i,c in enumerate(('#1d1d1b','#d5232c','#f7b515')))+letters(reg,878.500,34.2,10.6,' id="tail"',colour='#1b2440',wide=1.0,w=12.6)
    eng='<path d="M531,115C526,140 525,180 529,210" fill="none" stroke="#6b757c" stroke-width=".9"/><path d="M480,144.500C489,140 499,138 507,137.500L508.500,143C500,143 490,144 480,144.500z" fill="#6f7a81"/>'
    return plane(PLANES[reg],hull=belly+f,tail=f,top=top,defs=grad('belly',112,165,'#aab5bb','#8a979e'),dome=(811,905),iae=dict(cowl='<path d="M440,110H620V210H440z" fill="#c4cdd2" opacity=".55"/>',over=eng,dx=DX))
if __name__=='__main__': run(draw,PLANES)
