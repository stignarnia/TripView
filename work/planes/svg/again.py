"""Draws pictures that are already in planes/ once more, after a correction, with their old note of sources. again.py <folder> <part>/<parts>: writes them there and says where they changed."""
import sys,re,json,pathlib,subprocess,io
ONLY=sys.argv[3] if len(sys.argv)>3 else ""; out=pathlib.Path(sys.argv[1]); n,of=map(int,sys.argv[2].split('/')); sys.argv=sys.argv[:1]
import numpy as np; from PIL import Image
import tap_free as TP,easyjet_free as U2,alitalia_free as AB,a319_free as AP,aireuropa_free as UX,ryanair_free as FR,transavia_free as HV
G=pathlib.Path(__file__).resolve().parents[3]/'planes'
def bare(s):
    s=re.sub(r'<clipPath id="k\d"><path d="[^"]*"/></clipPath><g[^>]*><g clip-path="url\(#k\d\)"[^>]*>(?:<path [^>]*/>)*</g></g>','',s); s=re.sub(r'<clipPath id="[tu]"><path d="[^"]*"/></clipPath><path [^>]*/>','',s); assert 'id="tail"' not in s; return s
def of_a319(t): return AP.draw(t)
jobs=[]
for f in sorted(G.glob('*.svg')):
    k=f.stem; t=re.sub(r'-\d{4}-\d\d-\d\d$','',k); like=k.startswith('like-'); y=k[-10:-6]
    if like: al,ty=k.split('-')[1:3]
    else:
        al=next((a for a,m in (('TP',TP),('UX',UX),('HV',HV),('FR',FR)) if t in m.PLANES),None); ty=''
        if not al and t in U2.PLANES: al,ty='U2','A319' if U2.PLANES[t][:4]=='A319' else 'A320'
        if not al and t in AB.PLANES and y<'2021': al,ty='AZA','A320'
        if not al and t in ('EI-IME','EI-IMG','EI-IMJ'): al,ty='AZA','A319'
    M={'TP':TP,'UX':UX,'HV':HV,'FR':FR}.get(al) or (U2 if al=='U2' and ty=='A319' else AB if al=='AZA' and ty=='A320' else AP if al=='AZA' and ty=='A319' else None)
    if not M or ty=='MD82' or k.endswith('-old'): continue
    if ONLY and al!=ONLY: continue
    src={'like-FR-B738':'SP-RSF','like-U2-A319':'OE-LQQ','like-AZA-A319':'EI-IME','like-AZA-A320':'EI-DTN','like-TP-A20N':'CS-TVB','like-TP-A320':'CS-TNL','like-UX-B738':'EC-MUZ','like-HV-B738':'PH-HSC'}.get(k) or 'SP-RSF'
    jobs.append((f,k,M,src if like else t,like))
px=lambda b:np.asarray(Image.open(io.BytesIO(subprocess.run(['rsvg-convert','-w','1560','-b','#a9c8e6'],input=b,capture_output=True,check=True).stdout)).convert('RGB')).astype(int)
for f,k,M,t,like in jobs[n::of]:
    if like and M in (AB,AP): M.NAMES.clear() if hasattr(M,'NAMES') else None
    s=bare(M.draw(t)) if like and M in (U2,AB,AP) else M.draw(t,plain=True) if like else M.draw(t)
    old=f.read_text(); d=re.search(r'<desc>.*?</desc>',old,re.S)[0]; i=s.index('<defs>'); s=s[:i]+d+s[i:]; (out/f.name).write_text(s)
    a,b=px(old.encode()),px(s.encode()); m=abs(a-b).max(2)>24 if a.shape==b.shape else None
    if m is None: print(k,'OTHER SIZE',a.shape,b.shape); continue
    from scipy import ndimage as N; q,c=N.label(N.binary_dilation(m,iterations=12)); print(k,t,[(o[1].start+12,o[0].start+12,o[1].stop-12,o[0].stop-12) for o in N.find_objects(q)])
