"""Finnair, from 2010: measured on OH-LZE, 3 November 2024, left side, and OH-LZS, 19 March 2023 and 8 April 2022, left side. The word is the airline's logo, wound around the hull; the F of the fin traced corner by corner."""
from kit import *; from svgpathtools import parse_path,Line; import math; from vueling321 import CLASSIC,globe
NAVY='#0f2350'; q=fin([(1213,213),(923,210),(1020,1250),(257,1046)],'A321')
D=[parse_path(d) for d in re.findall(r'<path[^>]*?\sd="([^"]+)"',L('finnair'))]
B=[p.bbox() for p in D]; X0,X1,Y0,Y1=min(b[0] for b in B),max(b[1] for b in B),min(b[2] for b in B),max(b[3] for b in B)
def wound(x,y,k):
    """The word k times as large, from x on and standing on y: heights go with the angle around the hull."""
    t0=math.asin((82.5-y)/82.5); f=lambda z:(x+(z.real-X0)*k,82.5-82.5*math.sin(t0+(Y1-z.imag)*k/82.5)); o=''
    for p in D:
        for s in p.continuous_subpaths():
            P=[]
            for g in s: n=max(1,round(abs(g.end.imag-g.start.imag)*k/6)) if isinstance(g,Line) else max(3,round(g.length(error=1e-2)*k/2.5)); P+=[f(g.point(i/n)) for i in range(n)]
            o+='M'+'L'.join('%.1f,%.1f'%a for a in P)+'z'
    return f'<path d="{o}" fill="{NAVY}" fill-rule="evenodd"/>'
F='M200,974H590C630,967 665,940 690,900L722,853L850,854C885,853 915,838 935,808L967,765L776,757L800,722C806,712 812,708 825,708L1000,714C1040,712 1070,690 1095,650L1127,603L830,592C795,592 765,608 740,640L602,828C592,838 580,845 560,845L300,852z'
PLANES={'OH-LZE':'A321','OH-LZS':'A321ws'}
CABIN=dict(CLASSIC,windows=[263.4+20.98*i for i in range(12)]+CLASSIC['windows'][13:])   # No window beside the first row.
WORD=wound(237.5,87.6,724/(X1-X0))
def draw(reg):
    kind=PLANES[reg]; tail=f'<path d="{q(re.sub(r"H([0-9]+)",lambda m:"L"+m[1]+",974",F))}" fill="{NAVY}"/>'
    top=WORD+'<radialGradient id="ow" cx=".4" cy=".3" r=".8"><stop offset="0" stop-color="#4f8fd6"/><stop offset="1" stop-color="#1c3f94"/></radialGradient><circle cx="226" cy="63.800" r="5" fill="url(#ow)"/><path d="M222,63.800h8" stroke="#dfe8f3" stroke-width=".900"/>'
    top+='<g transform="translate(1251,35.300)"><path d="M0,0h18.500v10.500h-18.500z" fill="#fbfcfc"/><path d="M0,3.900h5.200v-3.900h2.900v3.900h10.400v2.700h-10.400v3.900h-2.900v-3.900h-5.200z" fill="#1d3f7f"/></g><g id="tail">'+text(reg,1273.700,45.700,14.300,'#1d2430','SemiBold',width=62)+'</g>'
    top+='<g transform="translate(1340,35.300)"><path d="M0,0h18.800v10.500h-18.800z" fill="#24408e"/>'+''.join(f'<circle cx="{9.4+3.5*math.cos(math.pi*i/6):.2f}" cy="{5.25+3.5*math.sin(math.pi*i/6):.2f}" r=".55" fill="#f3d34a"/>' for i in range(12))+'</g>'
    top+=(f'<g transform="translate(14.900,0) skewX(-11)">{text("AIRBUS A321",1316.500,78.600,7.200,"#2b3036","ExtraBold",width=47)}</g>' if reg=='OH-LZE' else globe(1308,76.300,4)+text('AIRBUS A321',1315,78.300,5.900,'#3a3f45','Montserrat-SemiBold',width=48))
    return plane(kind,'',tail,top,iae=dict(cowl='<path d="M440,110H620V210H440z" fill="#f3f5f6"/>') if reg=='OH-LZS' else None,parts={'fence':'#e3e7e9','pod':'#c3c8cb'},cabin=CABIN,white_doors=re.sub(' fill="#[^"]*"','',WORD),dome=(1211,1300) if reg=='OH-LZE' else (1210,1278))
if __name__=='__main__': run(draw,PLANES)
