"""One plane at a time: more_out.py <function …> writes finished planes to work/planes/ready. After night_out.py."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]
N1,N3,N7,B='Airbus A319 v1.0','Airbus A320 v1.0','Boeing 737-800 v1.0','Landing gear and cargo doors of the drawing left out.'
def wingo():
    import wingo_free as M
    out.put('HP-1523CMP-2026-03-24',M.draw('HP-1523CMP'),'P5','B738',N7,'measured on photos of HP-1523CMP, 23 October 2021 and 24 March 2026, left side','2021-10-23','2026-03-24',near=[{"tail":"HP-1523CMP"}],also='The word after the logo of the airline.',notes=B+' On the photo of 2021 the two small signs behind the front door were blue and white.')
out.start()
for a in A: globals()[a]()
