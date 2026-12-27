"""One plane at a time: wide_out.py <entry …>. The wide ones, on forms of our own (form.py)."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]; from small_out import put
D7="Shape: drawn for this app from measures, after Boeing's D6-58333, details after photos"; N='Landing gear and cargo doors left out.'
def ux():
    import aireuropa787 as M; W='measured on photos of EC-MMY, 2 February 2024 and 10 February 2025, left side, and EC-MIH, 26 January 2025, right side, and 14 September 2025, left side'; E="Letters and sign after the logo of the airline."
    put('EC-MMY-2025-02-10',M.draw('EC-MMY'),'UX','B788',D7,W,'2024-01-28','2025-08-15',near=[{"tail":"EC-MMY"}],also=E)
    put('EC-MIH-2025-09-14',M.draw('EC-MIH'),'UX','B788',D7,W,'2025-01-26','2026-05-29',near=[{"tail":"EC-MIH"}],also=E)
def ba787():
    import british787 as M
    put('G-ZBKN-2026-01-27',M.draw('G-ZBKN'),'BA','B789',D7,'measured on photos of G-ZBKN, 17 June 2025 and 27 January 2026, left side','2025-06-17','2026-02-15',near=[{"tail":"G-ZBKN"}],also='Letters, ribbon and arms after the logo of the airline.')
def af():
    import af777 as M; T7="Shape: drawn for this app from measures, after Boeing's D6-58329-2, details after photos"; W='measured on photos of F-GSQS, 31 August 2019, right side, and 13 January 2020, left side'; E='Letters, sign and seahorse after the logo of the airline.'
    put('F-GSQS-2019-08-31',M.draw('F-GSQS'),'AF','B77W',T7,W+'; the same on 22 April 2018','2018-04-22','2020-01-19',near=[{"tail":"F-GSQS","from":"2010-09-04"}],also=E,notes=N+' On 3 September 2010 it still had the livery before this one.')
    put('like-AF-B77W',M.draw('F-GSQS',plain=True),'AF','B77W',T7,W+', without tail number; the same on F-GSQA, 14 August 2010 and 12 December 2014','2010-08-14','2020-12-31',every=True,also=E,notes=N+' Stands for planes of this airline and type that have no picture of their own.')
def ba747():
    import british747 as M; T="Shape: drawn for this app from measures, after Boeing's D6-58326-1, engines and windows after photos"; W='measured on photos of G-CIVW, 20 March 2019, right side, 24 July 2019 and 18 July 2015, left side'; E='Letters, ribbon and arms after the logo of the airline.'; S=' Stands for planes of this airline and type that have no picture of their own.'
    put('G-CIVW-2019-03-20',M.draw('G-CIVW'),'BA','B744',T,W,'2015-07-18','2019-07-24',near=[{"tail":"G-CIVW"}],also=E,notes=N+' On 6 July 2013 it did not have the arms behind the title yet.')
    put('like-BA-B744-old',M.draw('G-CIVW',plain=True,arms=False),'BA','B744',T,W+', without tail number and arms; the same on G-BNLU, 8 August 2011, and G-CIVW, 6 July 2013','2011-08-08','2013-12-31',every=True,also=E,notes=N+S)
    put('like-BA-B744',M.draw('G-CIVW',plain=True),'BA','B744',T,W+', without tail number','2014-01-01',None,every=True,also=E,notes=N+S)
A5="Shape: drawn for this app from measures, after Airbus's Aircraft Characteristics of the A350, details after photos"
def lh():
    import lufthansa_free as M
    put('D-AIXP-2025-06-14',M.draw('D-AIXP'),'LH','A359',A5,'measured on photos of D-AIXP, 21 September 2024, right side, and 14 June 2025, left side','2024-09-21','2025-11-17',near=[{"tail":"D-AIXP"}],also='Crane and word after the logo of the airline.')
def vn():
    import vietnam350 as M
    for r,a,b,t in (('VN-A889','2024-10-04','2026-12-26','measured on a photo of VN-A889, 4 October 2024, left side, checked on photos of 3 October and 26 December 2026'),('VN-A898','2025-11-24','2025-11-24','measured on a photo of VN-A889, 4 October 2024, left side, checked on a photo of VN-A898, 24 November 2025, right side')):
        put(f'{r}-{b}',M.draw(r),'VN','A359',A5,t,a,b,near=[{"tail":r}],also='Small lotus and word after the logo of the airline.')
A3="Shape: drawn for this app from measures, after Airbus's Aircraft Characteristics of the A330, details after photos"
def aza():
    import alitalia330 as M
    for r,d,a,b,t in (('EI-EJG','2019-06-24','2016-08-12','2021-10-07','measured on a photo of EI-EJG, 24 June 2019, left side'),('EI-EJP','2019-04-21','2014-10-19','2021-10-07','measured on photos of EI-EJP, 21 April 2019, right side, and 19 October 2014, left side')):
        put(f'{r}-{d}',M.draw(r),'AZA','A332',A3,t,a,b,near=[{"tail":r}],notes=N,also='Word after the logo of the airline.')
def ab():
    import airberlin330 as M
    put('like-AB-A332',M.draw(),'AB','A332',A3,'measured on photos of D-ALPI, 20 July 2015, left side, and 11 March 2016, right side, without tail number','2015-03-04','2017-10-27',every=True,also='Letters and sign after the logo of the airline.',notes=N+' Stands for planes of this airline and type that have no picture of their own.')
def dl():
    import delta330 as M
    for t in ('A333','A332'): put(f'like-DL-{t}',M.draw(f'like-DL-{t}'),'DL',t,A3,'measured on photos of N812NW, 2 June 2013, left side, and N855NW, 30 June 2013, left side, without tail number and number of the fleet; checked on photos of 14 July 2012 and November 2026','2012-07-14',None,every=True,also='Letters and sign after the logo of the airline.',notes=N+' Stands for planes of this airline and type that have no picture of their own.')
def kf():
    import airbelgium343 as M
    put('OO-ABA-2019-04-11',M.draw(),'KF','A343',A3.replace('of the A330','of the A340-200/-300'),'measured on a photo of OO-ABA, 11 April 2019, left side, compared with photos of 19 and 25 March 2018 and 19 October 2019','2018-03-19','2019-10-19',near=[{"tail":"OO-ABA"}],notes=N,also='Letters, crown and name after the logo of the airline.')
def ek():
    import emirates380 as M
    T='Shape: drawn anew after Julien Scavini, Wikimedia Commons, Airbus A380-800 v1.0, CC BY-SA 3.0, details after photos'; W='measured on photos of A6-EEN, 6 June 2025 and 13 May 2022, left side, and 16 August 2024'; O='Word and sign after the logo of the airline.'
    put('A6-EEN-2022-05-13',M.draw(),'EK','A388',T,W,'2022-05-13','2022-05-16',near=[{"tail":"A6-EEN","until":"2022-06-11"}],notes=N+' With the grey sign of Expo 2020, blue in 2017 and gone on photos of 12 June 2022.',also=O)
    put('A6-EEN-2025-06-06',M.draw(sign=False),'EK','A388',T,W+'; without the sign of Expo 2020 since 12 June 2022','2022-06-12','2025-06-15',near=[{"tail":"A6-EEN","from":"2022-06-12"}],notes=N,also=O)
AM="Shape: wing, flaps and tailplane from Boeing 737-800 v1.0 by Julien Scavini, https://commons.wikimedia.org/wiki/File:Boeing_737-800_v1.0.png, CC BY-SA 3.0; hull, fin, engine, winglet and tail cone drawn for this app from measures, after Boeing's D6-38A004, and photos of 9H-VUR, 16 December 2021 and 17 December 2023"
def frm():
    import ryanair_max as M
    for r,d,a,b in (('9H-VUI','2024-04-04','2023-12-11','2026-04-12'),('9H-VUO','2025-12-30','2021-12-31','2026-07-24'),('9H-VUR','2021-12-16','2021-12-16','2026-09-11'),('9H-VUV','2022-03-20','2022-03-20','2025-12-26'),('9H-VUX','2024-08-17','2023-06-07','2026-08-01'),('9H-VVA','2025-11-14','2022-12-16','2026-09-05'),('EI-IJC','2025-10-23','2024-07-28','2025-10-23')):
        put(f'{r}-{d}',M.draw(r),'FR','B38M',AM,f'measured on a photo of 9H-VUR, 16 December 2021, left side; compared with photos of {r} from {a} to {b}',a,b,near=[{"tail":r}],notes=N,also='Word and harp after the logo of the airline.')
def mt():
    import malta_max as M
    put('9H-VUA-2025-09-16',M.draw('9H-VUA'),'FR','B38M',AM,'measured on a photo of 9H-VUA, 16 September 2025, left side; compared with photos from 19 November 2021 to 30 June 2026','2021-11-19','2026-06-30',near=[{"tail":"9H-VUA"}],notes=N+" The livery is that of Malta Air.",also='Letters, cross and triangles drawn from the photo.')
A21=' The A320 of the drawing lengthened by the two rings of hull that Airbus gives for the A321; doors, exits and windows set where the photos show them.'
def ib():
    import iberia321 as M,out
    out.put('EC-HUH-2022-05-08',M.draw('EC-HUH'),'IB','A321','Airbus A320 v1.0','measured on a photo of EC-HUH, 8 May 2022, left side; compared with photos from 16 January to 5 July 2022. Name: Benidorm','2022-01-16','2022-07-05',near=[{"tail":"EC-HUH"}],notes='Landing gear left out.'+A21,also='Word and sign after the logo of the airline.')
def vna():
    import vietnam321 as M,out
    out.put('VN-A356-2025-11-18',M.draw('VN-A356'),'VN','A321','Airbus A320 v1.0','measured on a photo of VN-A356, 18 November 2025, left side; compared with photos of 3 January and 7 November 2026. It wore another livery until 2025','2025-11-18','2026-11-07',near=[{"tail":"VN-A356"}],notes='Landing gear left out.'+A21,also='Small lotus and word after the logo of the airline. The engine after a photo of G-EUUF, 26 February 2012.')
def st():
    import skyteam321 as M,out
    out.put('VN-A327-2026-04-26',M.draw('VN-A327'),'VN','A321','Airbus A320 v1.0','measured on a photo of VN-A327, 26 April 2026, left side; compared with photos from 10 March 2024 to 6 December 2026. The livery is that of the alliance SkyTeam','2024-03-10','2026-12-06',near=[{"tail":"VN-A327"}],notes='Landing gear left out.'+A21,also='Letters, sign, lotus and words after the logos. The engine after a photo of G-EUUF, 26 February 2012.')
if __name__=='__main__':
    out.start()
    for a in A: globals()[a]()
