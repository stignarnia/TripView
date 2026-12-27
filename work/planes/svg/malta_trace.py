"""The grey triangles on the fin of 9H-VUA, 16 September 2025: a lattice fitted to nodes read off the flattened photo (/tmp/planes/fin.png, 1130,-290 to 1560,20 in inches), and the shade of each triangle. Writes refs/logos/malta_fin.json."""
import json,numpy as np; from PIL import Image,ImageDraw; from scipy.interpolate import RBFInterpolator as R
K=1400/430; N={(0,0):(613.6,844),(1,0):(735,849),(2,0):(850,854),(3,0):(958,859),(4,0):(1062,864.5),(5,0):(1152,867),(0,1):(701,736),(1,1):(807,745.6),(2,1):(917,751.6),(3,1):(1021,755.5),(4,1):(1119,758.5),(0,2):(761,636),(1,2):(864,643),(2,2):(977,652),(0,3):(809,544.5),(0,4):(852,455),(1,4):(963,459.5),(3,4):(1175,457),(0,5):(902,370),(2,5):(1116,375.5),(3,5):(1223,375.5),(1,6):(1050,280),(2,6):(1163,282),(3,6):(1270,283.6),(1,7):(1095,191.4),(2,7):(1211,191.4),(3,7):(1313,187),(1,8):(1141,105),(2,8):(1266,105),(-1,0):(472,850),(-2,0):(333,863),(-3,0):(208,865),(-1,1):(576,738)}
g=np.array([(i+j/2,j) for i,j in N],float); p=np.array(list(N.values())); q=np.c_[1130+p[:,0]/K,-290+p[:,1]/K]; far=g[:,0]>=0
A=np.linalg.lstsq(np.c_[g[far],np.ones(far.sum())],q[far],rcond=None)[0]; print('base',A[0],'row',A[1],'at',A[2],'off',np.abs(np.c_[g,np.ones(len(g))]@A-q).max(0))
f=R(g,p,kernel='thin_plate_spline',smoothing=.01); im=np.asarray(Image.open('/tmp/planes/fin.png').convert('RGB')).astype(float); T=[]
C=[(835,566),(877,493),(824,420),(996,500),(912,326),(993,375),(1057,332),(996,500),(1158,433),(1118,507),(1157,580),(996,500),(1063,684),(998,630),(930,677),(996,500)]; C=[((x/3.111)*K,(y/3.111)*K) for x,y in C]
no=Image.new('1',(1400,1009)); d=ImageDraw.Draw(no); d.polygon(C,fill=1); d.line(C+C[:1],fill=1,width=34); no=np.asarray(no)
for j in range(-1,10):
    for i in range(-7,9):
        for up in(1,0):
            t=[(i+j/2,j),(i+1+j/2,j),(i+.5+j/2,j+1)] if up else [(i+j/2,j),(i+1+j/2,j),(i+.5+j/2,j-1)]; P=f(np.array(t,float)); c=P.mean(0); P=c+(P-c)*.72
            m=Image.new('1',(1400,1009)); ImageDraw.Draw(m).polygon([tuple(v) for v in P],fill=1); m=np.asarray(m)&~no
            if m.sum()<60: continue
            v=np.median(im[m],0); T.append((i,j,up,[round(float(x)) for x in v],int(m.sum())))
json.dump({'base':A[0].tolist(),'row':A[1].tolist(),'at':A[2].tolist(),'shades':[t[:4] for t in T]},open('refs/logos/malta_fin.json','w')); print(len(T))
