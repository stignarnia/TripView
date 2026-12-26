"""One plane at a time: more_out.py <function …> writes finished planes to work/planes/ready. After night_out.py."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]
N1,N3,N7,B='Airbus A319 v1.0','Airbus A320 v1.0','Boeing 737-800 v1.0','Landing gear and cargo doors of the drawing left out.'
def wingo():
    import wingo_free as M
    out.put('HP-1523CMP-2026-03-24',M.draw('HP-1523CMP'),'P5','B738',N7,'measured on photos of HP-1523CMP, 23 October 2021 and 24 March 2026, left side','2021-10-23','2026-03-24',near=[{"tail":"HP-1523CMP"}],also='The word after the logo of the airline.',notes=B+' On the photo of 2021 the two small signs behind the front door were blue and white.')
L3='Airbus A320 v1.0'; LONG=' The A320 of the drawing lengthened by the two rings of hull that Airbus gives for the A321; doors, exits and windows set where the photos show them.'
def wak():
    import wizz_free as M
    out.put('9H-WAK-2022-11-01',M.draw('9H-WAK'),'W6','A21N',L3,'measured on photos of 9H-WAK, 1 November 2022, left side, and 10 December 2022, right side; the same on photos up to 29 June 2026','2022-11-01','2026-06-29',near=[{"tail":"9H-WAK"}],also='The word after the logo of the airline, wizzair.com in the free font Montserrat. The engine and the wing tip after drawings of Airbus.',notes=B+LONG)
def lzr():
    import wizz_free as M; E='The word after the logo of the airline, wizzair.com in the free font Montserrat. The engine and the wing tip after drawings of Airbus.'
    out.put('HA-LZR-2023-06-15',M.draw('HA-LZR'),'W6','A21N',L3,'measured on photos of 9H-WAK, 1 November 2022, left side, and HA-LZR, 15 June 2023, left side, and 7 November 2022, right side','2022-11-07','2023-06-15',near=[{"tail":"HA-LZR"}],also=E,notes=B+LONG)
    out.put('like-W6-A21N',M.draw('HA-LZR',plain=True),'W6','A21N',L3,'measured on photos of 9H-WAK, 1 November 2022, and HA-LZR, 15 June 2023, without tail number; the same livery on photos of HA-LVD, 17 August 2019 and 8 November 2020','2019-08-17',None,every=True,also=E,notes=B+LONG+' Stands for planes of this airline and type that have no picture of their own.')
def uzbek():
    import uzbek_free as M
    out.put('UK32102-2023-07-07',M.draw('UK32102'),'HY','A21N',L3,'measured on photos of UK32102, 7 July 2023 and 7 March 2022, left side; the same on one of 9 September 2022','2022-09-09','2023-07-07',near=[{"tail":"UK32102"}],also='Word and bird after the logo of the airline. The engine and the wing tip after drawings of Airbus.',notes=B+LONG)
def tjo():
    import tap_free as M
    out.put('CS-TJO-2025-10-17',M.draw('CS-TJO'),'TP','A21N',L3,'measured on photos of CS-TJO, 29 August and 17 April 2023, left side; the same on photos of 4 July and 17 October 2025. Sign, fin and lettering as on CS-TVB, 8 March 2020. Name: Vieira da Silva','2023-04-17','2025-10-17',near=[{"tail":"CS-TJO"}],also='The engine and the wing tip after drawings of Airbus.',notes=B+LONG)
def vy321():
    import vueling321 as M; E='Dots, word and fin as on EC-NUO, 14 February 2026; the word after the logo of the airline. The engine after a photo of G-EUUF, 26 February 2012, the wing tip after drawings of Airbus.'
    out.put('EC-MJR-2026-04-06',M.draw('EC-MJR'),'VY','A321',L3,'measured on photos of EC-MJR, 6 April 2026, left side, and 25 June 2024, right side','2024-06-25','2026-04-06',near=[{"tail":"EC-MJR"}],also=E,notes=B+LONG+' The left engine had no word on 6 April 2026, the right one still had it in June 2024.')
    out.put('EC-MHB-2026-09-09',M.draw('EC-MHB'),'VY','A321',L3,'measured on photos of EC-MHB, 9 September 2026, left side, and 13 May 2025, right side. Name: Efficiency & Friendliness','2025-05-13','2026-09-09',near=[{"tail":"EC-MHB"}],also=E,notes=B+LONG)
def finnair():
    import finnair_free as M; E='The word after the logo of the airline, wound around the hull.'
    out.put('OH-LZE-2024-11-03',M.draw('OH-LZE'),'AY','A321',L3,'measured on photos of OH-LZE, 3 November 2024, left side, and 21 July 2025, right side','2024-11-03','2025-07-21',near=[{"tail":"OH-LZE"}],also=E,notes=B+LONG+' On the photo of 2025 the last two windows were closed.')
    out.put('OH-LZS-2023-03-19',M.draw('OH-LZS'),'AY','A321',L3,'measured on photos of OH-LZS, 19 March 2023 and 8 April 2022, left side; the same on photos of 24 June 2022 and 25 January 2026, right side','2022-04-08','2026-01-25',near=[{"tail":"OH-LZS"}],also=E+' The engine after a photo of G-EUUF, 26 February 2012, the wing tip after drawings of Airbus.',notes=B+LONG)
out.start()
for a in A: globals()[a]()
