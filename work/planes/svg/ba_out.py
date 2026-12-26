import out,british_free as B
out.start(); M="measured on a photo of G-EUUF, 26 February 2012, left side"
out.put('G-EUUF-2012-02-26',B.draw('G-EUUF'),'BA','A320','Airbus A320 v1.0',M,'2003-03-13','2020-01-10')
out.put('G-EUOC-2018-06-23',B.draw('G-EUOC'),'BA','A319','Airbus A319 v1.0',M+"; the same on photos of G-EUOC, 2 November 2016 and 23 June 2018",'2016-11-02')
out.put('G-EUPJ-2017-09-01',B.draw('G-EUPJ'),'BA','A319','Airbus A319 v1.0',M+"; the same, with the arms behind the title, on photos of G-EUPJ, 1 September 2017 and 21 July 2019 (which does not show the place of the arms)",'2017-09-01','2019-07-21',also='The arms in grey after "Armorial Bearings of British Airways" by Ben1we, Wikimedia Commons, CC BY-SA 4.0.',lic='4.0')
for t,k in (('G-EUUF','A320'),('G-EUOC','A319')):
    s=B.draw(t,plain=True); assert 'id="tail"' not in s; out.put(f'like-BA-{k}',s,'BA',k,f'Airbus {k} v1.0',f'as {t}, without its tail number','2003-03-13',None,every=True,notes='Stands for planes of this airline and type that have no picture of their own.')
