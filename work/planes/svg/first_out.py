import out,af_free as AF,tap_free as TP,iberia_free as IB
out.start(); LEAP='The engine after Airbus, A320 Aircraft Characteristics, figure 2-12-0-991-055.'
def one(M,t,al,ty,draw,a,b=None,also='',notes='Landing gear and cargo doors of the drawing left out.',livery=None): out.put(f'{t}-{a}',M.draw(t),al,ty,draw,livery or f'measured on a photo of {t}, {a}',a,b or a,near=[{"tail":t}],also=also,notes=notes)
A,B='Airbus A319 v1.0','Airbus A320 v1.0'
one(AF,'F-HBND','AF','A320',B,'2019-08-31'); one(AF,'F-GRHK','AF','A319',A,'2015-03-12',livery='measured on photos of F-HBND, 31 August 2019, left side, and F-GRHK, 12 March 2015, right side')
one(TP,'CS-TVB','TP','A20N',B,'2020-03-08',also=LEAP); one(TP,'CS-TNL','TP','A320',B,'2024-06-04',livery='measured on photos of CS-TVB, 8 March 2020, and CS-TNL, 4 June 2024')
one(IB,'EC-NFZ','IB','A20N',B,'2019-10-25','2021-01-30',also=LEAP,notes='Painted for the oneworld alliance, not in the usual livery. The small crown beside the flag is left out.')
N='Stands for planes of this airline and type that have no picture of their own.'
for M,t,al,ty,d,since,al2 in ((AF,'F-HBND','AF','A320',B,'2009-02-11',''),(AF,'F-GRHK','AF','A319',A,'2009-02-11',''),(TP,'CS-TVB','TP','A20N',B,None,LEAP),(TP,'CS-TNL','TP','A320',B,None,'')):
    s=M.draw(t,plain=True); assert 'id="tail"' not in s; out.put(f'like-{al}-{ty}',s,al,ty,d,f'as {t}, without tail number and name',since or '2017-01-01',None,every=True,also=al2,notes=N)
