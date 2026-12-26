"""ITA Airways A320neo: measured on EI-HOI, 24 January 2025, right side, and 19 April 2025, left side. Fin, stripes and letters are those of ita_free.py."""
from kit import *; import ita_free as T_, ita as I; from skyteam import skyteam
WHITE_,GREEN,RED='#e9edf2','#0b5f45','#c9232d'
PLANES={'EI-HOI':('A320ws','ENRICO FABRIS')}
BLUES=((0,'#2c6fe0'),(.16,'#3f82ee'),(.42,'#2262d6'),(.72,'#174aad'),(1,'#0f3179'))
def draw(reg,plain=False):
    kind,name=PLANES[reg]; s=shape(kind); T=s.T; put,TI,TA,R,M=T_.put,T_.TI,T_.TA,T_.R,T_.M
    tail=f'<g transform="translate({T:.1f},0)"><path d="M900,-245H1340V30H900z" fill="url(#finb)"/><path d="{T_.PAT}" fill="#8fc6f2" opacity=".24"/><path d="M1059.6,-39.6L1221.9,-229.2" stroke="#d9dfe4" stroke-width="7"/>'
    for j,c in enumerate((GREEN,WHITE_,RED)): tail+=f'<path d="M{1303.6+T_.OFF[0][j]:.1f},-248L{1303.6+T_.OFF[0][j+1]:.1f},-248L{1236.3+T_.OFF[1][j+1]:.1f},15L{1236.3+T_.OFF[1][j]:.1f},15z" fill="{c}"/>'
    if not plain: tail+=letters(reg[-2:],1243,-227.8,6.7)
    tail+='</g>'; hull=f'<g transform="translate({T:.1f},0)">'
    for j,c in enumerate((GREEN,WHITE_,RED)):
        l=[(x[j],y) for y,x in T_.BODY]; r=[(x[j+1],y) for y,x in T_.BODY][::-1]; l=[(l[0][0]+3,-5)]+l; r=r+[(r[-1][0]+3,-5)]
        hull+='<path d="M'+f'{l[0][0]},{l[0][1]}'+I.S.smooth(l,start=False)+f'L{r[0][0]},{r[0][1]}'+I.S.smooth(r,start=False)+f'z" fill="{c}"/>'
    hull+='</g>'
    top=put([(TI,WHITE_),(R,RED)],252.2,18.4,426.9,47.6)+put([(TA,WHITE_)],268.2,68,417.9,88.5)+put([(M,WHITE_),(R,RED)],222,26.4,237,33.5)
    y=83; top+=text('AIRBUS A320',967,y,7.6,WHITE_,'SemiBold',width=52)+f'<g transform="translate({(y-2.4)*.2:.2f},0) skewX(-11.3)">{text("neo",1019.5,y-2.4,5.6,WHITE_,"SemiBold",width=14)}</g>'
    if not plain: top+=skyteam(159.5,57,WHITE_,1,True)+I.text(name,121,105,3.6,'#dfe6ef',font='plain',wide=.95)+letters(reg,1061,70,11.8,' id="tail"',colour='#eef2f6',wide=1.0,w=15)
    over=f'<path d="M1081,236H1120L1064,311H1029z" fill="{GREEN}"/><path d="M1084,284H1125L1110,311H1069z" fill="{RED}"/><path d="M1034,319h9M1038,316v14M1050,318h9M1050,325h9" stroke="#b02822" stroke-width="1.6"/>'
    return plane(kind,hull,tail,top,neo={},pratt=True,over=over,colours=BLUES,defs=grad('finb',-233,8,(0,'#4a8ae4'),(1,'#3a7ae0')),parts={'pod':'#c9ced2'},strip='#e6e9ea',dome=(983,1080),ink='#1d2f4d',mask=True,white_doors=f'<path d="M-20,-20H{s.W}V200H-20z"/>')
if __name__=='__main__': run(draw,PLANES)
