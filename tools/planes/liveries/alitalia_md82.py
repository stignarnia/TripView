"""Alitalia's MD-82 without tail number: from I-DAWC (alitalia_md82.svg: its paint, measured on photos of 23 May 2007). That of before 2005, with a black word and the red sign TEAM, measured on I-DAWI, 3 November 2002, left side."""
import re,pathlib; from kit import H,text; from md80 import shaped
S=shaped(pathlib.Path(__file__).with_suffix('.svg').read_text())
def dawc(): return re.sub(r'<desc>.*?</desc>','',S,flags=re.S)
def group(s,start):
    """The whole of the group that begins at start."""
    d=0
    for m in re.finditer(r'<g[ >]|</g>',s[start:]):
        d+=1 if m[0]!='</g>' else -1
        if d==0: return start,start+m.end()
def without(s,start): a,b=group(s,start); return s[:a]+s[b:]
def draw(old=False):
    s=S; s=re.sub(r'<desc>.*?</desc>','',s,flags=re.S)
    for i in ('<g id="tail">','<g id="tail-short">'): s=without(s,s.index(i))
    s=re.sub(r'<path d="M93\.7 89\.44[^>]*/>|<path d="M100,94\.2H109[^>]*/>|<path d="M101\.4,96H103\.4[^>]*/>','',s)   # Each plane has the name and arms of its own town.
    if old:
        s=without(s,s.index('<g transform="translate(211.5,28.6)"')); a,b=group(s,s.index('<g transform="translate(361.5,7.1)')); s=s[:a]+s[a:b].replace('#2b2459','#1b1b1d')+s[b:]
        add='<path d="M571,20.500h31v19.200h-31z" fill="#d92027"/>'+f'<g transform="translate(6.2,0) skewX(-11)">{text("TEAM",572.300,34,9.600,"#fff","ExtraBold",width=27.500)}</g>'+'<path d="M573,24h27M573,37h27" stroke="#fff" stroke-width=".9"/><path d="M1168,31h22v11h-22z" fill="#24327e"/><circle cx="1179" cy="36.500" r="3.300" fill="none" stroke="#f3d34a" stroke-width="1" stroke-dasharray=".7 1.030"/>'
        s=s.replace('</svg>',add+'</svg>')
    return s
