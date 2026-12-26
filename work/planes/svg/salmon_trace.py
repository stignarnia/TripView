"""Spots of the skin and rays of the tail of N559AS, measured on the photo of 27 April 2013: refs/logos/salmon.json, in 1400ths of the photo's width."""
import json,numpy as np,potrace; from PIL import Image; from scipy import ndimage as N; from skimage.draw import polygon
i=Image.open('next4/as1.jpg').convert('RGB'); s=i.width/1400; a=np.asarray(i).astype(float); g=a.mean(2)
def region(p): m=np.zeros(g.shape,bool); r,c=polygon([v*s for _,v in p],[u*s for u,_ in p],g.shape); m[r,c]=True; return m
L=N.gaussian_filter(g,1.2); low=N.median_filter(L[::4,::4],size=21); low=N.zoom(low,4,order=1); low=np.pad(low,((0,max(0,g.shape[0]-low.shape[0])),(0,max(0,g.shape[1]-low.shape[1]))),mode='edge')[:g.shape[0],:g.shape[1]]
dark=(L<low-13)
R=region([(300,452),(400,436),(560,424),(740,426),(790,440),(990,434),(1040,416),(1100,398),(1150,385),(1150,412),(1105,455),(1060,470),(990,478),(850,488),(700,505),(610,506),(560,500),(420,492),(395,486),(300,480)])
R&=~region([(405,478),(445,452),(505,428),(545,428),(605,428),(642,446),(640,486),(560,505),(410,498)])&~region([(698,440),(955,426),(960,452),(960,466),(700,470)])
for u in (338,356,373,389,406,424,443,461,480,499,517,535,571,605,623,639,656,688,707,723,742,760,776,794,812,829,847,866,884,902,921,937,955,971,988,1005,1021,1038,1054):
    v=478.5-(u-338)*.0185; R&=~region([(u-7.5,v-9),(u+7.5,v-9),(u+7.5,v+9),(u-7.5,v+9)])
for x in (645,677): R&=~region([(x-2,460),(x+26,460),(x+26,503),(x-2,503)])
l,n=N.label(dark&R); spots=[]
for k,sl in enumerate(N.find_objects(l),1):
    y,x=np.nonzero(l[sl]==k); A=len(x)/s/s
    if not 1.2<A<30: continue
    cy,cx=y.mean(),x.mean(); c=np.cov(np.vstack([x,y])); w,v=np.linalg.eigh(c); big,small=2*np.sqrt(max(w[1],.1)),2*np.sqrt(max(w[0],.1))
    if big/small>4.5: continue
    spots.append([round((sl[1].start+cx)/s,1),round((sl[0].start+cy)/s,1),round(big/s,2),round(small/s,2),round(float(np.degrees(np.arctan2(v[1,1],v[0,1]))))])
T=region([(1306,230),(1285,238),(1265,249),(1240,269),(1215,293),(1196,321),(1190,342),(1206,350),(1228,366),(1240,385),(1240,405),(1235,422),(1300,422),(1311,372),(1301,345),(1298,320),(1298,300),(1299,280),(1301,250)])
y0,y1,x0,x1=[int(v*s) for v in (225,426,1185,1318)]; f=N.gaussian_filter(g,1.5)[y0:y1,x0:x1]; t=T[y0:y1,x0:x1]; out={}
print('tail tones',np.percentile(f[t],[5,25,50,75,95]).round())
for name,lev in (('mid',np.percentile(f[t],45)),('light',np.percentile(f[t],72))):
    m=(f>lev)&t; q,n=N.label(m); z=N.sum(m,q,range(n+1)); m=np.isin(q,[j for j in range(1,n+1) if z[j]>40]); big=N.zoom(m.astype(float),3,order=1)>.5; d=''
    pt=lambda p:'%.1f,%.1f'%((p.x/3+x0)/s,(p.y/3+y0)/s)
    for c in potrace.Bitmap(~big).trace(turdsize=90,alphamax=1.1,opttolerance=.8): d+='M'+pt(c.start_point)+''.join('L'+pt(k.c)+' '+pt(k.end_point) if k.is_corner else 'C'+' '.join(map(pt,(k.c1,k.c2,k.end_point))) for k in c.segments)+'z'
    out[name]=d
json.dump({'spots':spots,**out},open('refs/logos/salmon.json','w')); print(len(spots),{k:len(v) for k,v in out.items()})
