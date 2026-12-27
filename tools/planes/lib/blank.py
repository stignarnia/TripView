"""Every type without a livery: what the app shows for an airline that has no picture of its own on that type."""
import importlib,re
FORMS={'A139':('aw139','AW139'),'A332':('a330','A332'),'A333':('a330','A333'),'A343':('a330','A343'),'A359':('a350','A359'),'A388':('a380','A388'),'AT75':('atr','ATR72'),'AT76':('atr','ATR72'),'B38M':('b737max','MAX8'),'B712':('b717','B712'),'B733':('classic','B733'),'B734':('classic','B734'),
 'B744':('b747','B744'),'B77W':('b777','B77W'),'B788':('b787','B788'),'B789':('b787','B789'),'BCS1':('a220','A221'),'BCS3':('a220','A223'),'CRJ9':('crj','CRJ9'),'E190':('ejet','E190'),'E195':('ejet','E195'),'E75S':('ejet','E175')}
def family(t):
    import kit; P={'fence':'#e3e7e9','pod':'#c3c8cb'}
    if t=='A321': from vueling321 import CLASSIC; return kit.plane('A321',cabin=CLASSIC,parts=P)
    if t=='A21N': from wizz import CABIN; return kit.plane('A321ws',neo={},cabin=CABIN,parts=P)
    return kit.plane('A320ws',neo={},parts=P) if t=='A20N' else kit.plane(t,parts=P)
def md82():
    """I-DAWC without its paint."""
    from alitalia_md82 import S,group
    s=re.sub(r'<desc>.*?</desc>','',S,flags=re.S)
    for i in ('<g id="tail">','<g id="tail-short">','<g transform="translate(211.5,28.6)"','<g transform="translate(361.5,7.1)','<g fill="none" stroke="#30384a"'): a,b=group(s,s.index(i)); s=s[:a]+s[b:]
    s=re.sub(r'<path d="[^"]*" fill="#(?:00664a|d8232f|0b3a2c|c8302a)"/>|<rect [^>]*fill="#0b3a2c"/>','',s); s=re.sub(r'<path d="M(?:1343\.7,59\.3|1275\.07 66\.9)[^>]*/>','',s); return re.sub(r'<path d="M93\.7 89\.44[^>]*/>|<path d="M101\.4,96H103\.4[^>]*/>','',s)
def blank(t):
    if t in FORMS:
        m=importlib.import_module(FORMS[t][0]); f=getattr(m,FORMS[t][1])
        if t=='B744': import british747   # Its windows, which Boeing's side view leaves out, are measured on G-CIVW.
        return importlib.import_module('form').plane(f,defs=getattr(m,'DEFS',''))
    if t=='B738': return importlib.import_module('kit738').plane()
    return md82() if t=='MD82' else family(t)
