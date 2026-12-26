"""Pixels of a photo to inches from the nose, by doors that are known and rows of windows of even pitch: a camera that looks from the front is allowed for. Below, as an example, 9H-WAK."""
import numpy as np; from scipy.optimize import least_squares
def fit(doors,groups,pitch=20.98):
    """doors: {px: inches}. groups: lists of (px, index) of windows of even pitch, each with an unknown start."""
    def f(v):
        a,b,c,*w=v; x=lambda p:(a*p+b)/(1+c*p/1000)
        return [2*(x(p)-i) for p,i in doors.items()]+[x(p)-(w[g]+pitch*i) for g,G in enumerate(groups) for p,i in G]
    r=least_squares(f,[1.35,-60,0]+[300]*len(groups)); a,b,c,*w=r.x; X=lambda p:(a*p+b)/(1+c*p/1000); print('rms %.2f'%np.sqrt(np.mean(r.fun**2)),'starts',np.round(w,1),'c',round(c,3)); return X,w
if __name__=='__main__':
    A=[237.9,None,None,None,None,None,None,None,None,None,None,None,None,None,None,476.1,492.6,508,523.8,539.6,554.7,570.5,586]
    A=[(p,i) for i,p in enumerate(A) if p]; B=[(p,i) for i,p in enumerate([651.6,666.4,681.8,697.3,712.4,727.5,742.6,758,773.2,788.3,803,818.2])]; C=[(p,i) for i,p in enumerate([877.8,893,907.9,922.4,937,952,967,981.8,996,1011,1026.4,1041,1055.4,1069.9])]
    X,w=fit({201:198,1105:1435},[A,B,C]); print('nose',X(25),'exits',X(609),X(633.6),'door3',X(841.6),'end',X(1287),'edge',X(1262))
    print('last',w[0]+22*20.98,w[1]+11*20.98,w[2]+13*20.98)
