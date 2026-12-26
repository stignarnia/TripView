"""Vueling's A321s with the V2500: measured on EC-MJR, 6 April 2026, left side, and 25 June 2024, right side, and EC-MHB, 9 September 2026, left side, and 13 May 2025, right side. Dots, word and fin are those of vueling_free.py, further apart."""
from vueling_free import *; import vueling_free as V
D=273.2
# The A321 with four doors on each side, the second before the wing. The windows of every A321 keep the same places, but for the doors.
CLASSIC=dict(windows=[a+20.98*i for a,n in ((242.4,13),(576.7,7),(734.5,1),(767.5,1),(792,8),(1020.6,17)) for i in range(n)],doors=(542.6,971),sills=(542.6,),sill=94)
PLANES={'EC-MJR':dict(),'EC-MHB':dict(name='EFFICIENCY & FRIENDLINESS',engine=True)}
def small(x,y,k):
    """vueling, on the engine."""
    a,b=BX[0][0],BX[6][1]; return f'<g transform="translate({x},{y}) scale({k})">'+''.join(fit([d],c[0]*.22,c[1]*.22,-28.5 if c[2]<5 else -20,0 if c[3]<200 else 9.6,'#77736a') for d,c in zip(LET[:7],BX))+'</g>'
def globe(x,y,r): return f'<g transform="translate({x},{y}) scale({r/10})"><circle r="10" fill="#666c71"/><path d="M-8.500,-1.500C-3,-7 2,-1.500 8.500,-4.500M-8,3.500C-2,-2 3,4.500 8.300,.800" fill="none" stroke="#eceff0" stroke-width="1.700"/></g>'
def draw(reg):
    p=PLANES[reg]; s=shape('A321ws'); W=s.W
    dark=f'<path d="M1352,-10C1340,10 1330,18 1337,34C1322,42 1330,52 1318,62C1302,66 1300,82 1309,92C1296,96 1286,102 1284,112H{W}V-10z" fill="url(#tail)"/><path d="M1366,13.500l6,-1.500 5,-1 -1,3 1.500,3 -5,.500 -6,.500 1,-2zM1350,61l1.500,1.500 -1.500,1.500 -1.500,-1.500zM1336,74.500l1.500,1.500 -1.500,1.500 -1.500,-1.500z" fill="#f0f2f3"/>'
    hull=f'<g transform="translate({D},0)">{dark}<path d="{"".join(el(*h) for h in HULL if h[0]<1330)}" fill="url(#hdots)"/></g>'
    top=word(240)+globe(244.6,74.300,6)+text('AIRBUS A321',253.500,77.200,8.200,'#565c62','Montserrat-SemiBold',width=57)
    top+=letters(reg,1242,72,11.400,' id="tail"',colour='#50565b',wide=1.18,w=9)+f'<g transform="translate(1324.600,72) scale(.9)">{flags(0,0)}</g>'
    if p.get('name'): top+=text(p['name'],62,86,6.4,'#3d4347','SemiBold',width=95)
    g='<linearGradient id="%s" gradientUnits="userSpaceOnUse" x1="1200" x2="1430" y1="%s" y2="%s"><stop offset="0" stop-color="%s"/><stop offset="1" stop-color="%s"/></linearGradient>'
    tip='<linearGradient id="yt" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="%s"/><stop offset=".64" stop-color="%s"/><stop offset=".64" stop-color="#dfe3e5"/><stop offset="1" stop-color="#dfe3e5"/></linearGradient>'%(Y,Y)
    return plane('A321ws',hull,fin_dots(D),top,iae=dict(cowl='<path d="M440,110H620V210H440z" fill="url(#yc)"/>',over=small(481,150.500,.37) if p.get('engine') else ''),parts={'fence':'url(#yt)','pod':'#c3c8cb'},cabin=CLASSIC,
      defs=tip+g%('dots',0,0,'#75797c','#4b525a')+g%('hdots',0,120,'#686d71','#3d444c')+grad('tail',0,120,(0,'#5a616a'),(.5,'#4b525a'),(1,'#2c323a'))+grad('yc',118,207,(0,'#eaa70c'),(.25,'#f9bb1c'),(.6,'#f2b010'),(1,'#d89a08')))
if __name__=='__main__': run(draw,PLANES)
