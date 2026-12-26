"""small.py <svg>…: writes the long paths of too large drawings with steps instead of places. Every point stays where it was, to the tenth."""
import re,sys
def short(d):
    t=re.findall(r'[A-Za-z]|-?\d*\.?\d+',d)
    if set(x for x in t if x.isalpha())-set('MLCz'): return d
    o=[]; x=y=sx=sy=0; i=0; c=''; last=''
    def n(v): s=f'{v/10:.1f}'.rstrip('0').rstrip('.'); s='0' if s in('-0','') else s; return s.replace('0.','.',1) if s.startswith(('0.','-0.')) else s
    while i<len(t):
        if t[i].isalpha():
            c=t[i]; i+=1
            if c=='z': o.append('z'); x,y=sx,sy; last='z'; continue
        k={'M':1,'L':1,'C':3}[c]; P=[(round(float(t[i+2*j])*10),round(float(t[i+2*j+1])*10)) for j in range(k)]; i+=2*k
        r=[n(v) for p in P for v in (p[0]-x,p[1]-y)]; s=''
        for v in r: s+=v if not s or v[0]=='-' else ' '+v
        q=c.lower(); o.append((q if q!=last or q=='m' else ('' if s[0]=='-' else ' '))+s); last=q; x,y=P[-1]
        if c=='M': sx,sy=x,y; c='L'; last='m'
    return ''.join(o)
for f in sys.argv[1:]:
    s=open(f).read()
    if len(s)>150_000: 
        z=re.sub(r' d="(M[^"]{600,})"',lambda m:f' d="{short(m[1])}"' if not re.search(r'\d\.\d\d',m[1]) else m[0],s); open(f,'w').write(z); print(f.split('/')[-1],len(s),'->',len(z))
