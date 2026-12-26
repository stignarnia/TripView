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
out.start()
for a in A: globals()[a]()
