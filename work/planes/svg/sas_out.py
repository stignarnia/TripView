import out,sas_free as B
out.start(); AIR='The engine after Airbus, A320 Aircraft Characteristics, figure 2-12-0-991-055.'
P={'SE-ROZ':('2021-06-13','2021-06-13'),'EI-SIS':('2024-07-14','2024-07-14'),'EI-SIL':('2024-07-13','2024-07-13'),'SE-RZE':('2025-03-31','2026-07-21'),'SE-ROT':('2024-06-10','2024-06-10'),'SE-ROR':('2025-04-17','2025-04-17'),'SE-ROF':('2025-03-29','2025-03-29'),'SE-ROO':('2026-06-08','2026-07-21')}
for t,(a,b) in P.items():
    new=B.PLANES[t][1]; m='measured on photos of SE-ROZ, 13 June 2021, and SE-RZE, 31 March 2025' if new else 'measured on photos of SE-ROT, 10 June 2024, and SE-ROO, 21 July 2026'
    out.put(f'{t}-{a}',B.draw(t),'SK','A20N','Airbus A320 v1.0',f'{m}; the same on photos of {t}, {a}'+(f' and {b}' if b!=a else '')+f'. Name: {B.PLANES[t][0]} Viking',a,b,near=[{"tail":t}],also=AIR,notes='Landing gear and cargo doors of the drawing left out. The alliance sign beside the door changed in autumn 2024: only the days of the photos are proven.')
s=B.draw('SE-ROZ',plain=True); assert 'id="tail"' not in s
out.put('like-SK-A20N',s,'SK','A20N','Airbus A320 v1.0','as SE-ROZ, without tail number, name and alliance sign','2019-09-19',None,every=True,also=AIR,notes='Stands for planes of this airline and type that have no picture of their own.')
