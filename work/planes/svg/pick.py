"""pick.py <folder> <how many> TAIL …: fetches that many photos of each plane, spread over the years, out of refs/dated.json."""
import json,sys,subprocess
D,n,*T=sys.argv[1:]; n=int(n); A=json.load(open('refs/dated.json')); L=[]
for t in T:
    k=t.replace('-','').lower(); c=[x for x in A[t] if len(x['date'])==10 and x['w']>=1000 and 1.25<x['w']/x['h']<2.4 and k in x['title'].replace('-','').lower() and not any(w in x['title'].lower() for w in ('cockpit','cabin','interior','engine','wing view'))]
    days={}; [days.setdefault(x['date'],x) for x in sorted(c,key=lambda x:-x['w'])]; c=[days[d] for d in sorted(days)]
    s=c if len(c)<=n else [c[round(i*(len(c)-1)/(n-1))] for i in range(n)]; print(t,[x['date'] for x in s],'of',len(c)); L+=[x['title'][5:] for x in s]
subprocess.run([sys.executable,'svg/near.py',D,*L])
