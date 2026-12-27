"""The Boeing 737-300 and -400, out of Boeing's own side views (b733.svg, b734.svg): every outline, window and door. The wheels, their doors and the cargo doors are left out."""
from form import *; from cad import Cad
def _form(name,dx,dw,exits,joins):
    """dx: how much further back the tail is than on the -300; dw: the same for the wing."""
    c=Cad(name,joins=joins); w=lambda *p,**k:c.part(*[(x+dw,y) for x,y in p],**k); t=lambda *p,**k:c.part(*[(x+dx,y) for x,y in p],**k)
    long=1267+dx; fin=t(*([(1142,-95)] if dx else []),(1046,-19),(1114,-31),(1163,-11),(1209,-13),(1189,-25),(1248,-232),(1199.5,-106),(1200,-104))
    h=dict(seeds=[(300,30),(26,97),(125,149),(155,151)],roof=[(1194+dx,1263+dx)],belly=[(385+dw,770+dw)]); D=[c.box(205,32),c.box(1024+dx,62)]
    return Form(W=long+90,sky=-265,deep=462,high=157,long=long,row=57,pane=(9.5,14),cowl=(102,181),
     body=c.hull(**h),fin=fin,lead=c.line((1128+dx,-120),(1201+dx,-206)),fin_lines=[c.line((1166+dx,9),(1278+dx,-222))],belly='',lines=[],aerials=[],
     glass=[c.part((73,52)),c.part((91,55)),c.part((111,53))],windows=[q[0] for q in c.middles(50,64,225,1000+dx)],doors=[(*d,5,'door') for d in D]+[(*c.box(x,75),5,'exit') for x in exits],
     parts=[('fairing',w((536,94)),'#e6eaed'),('under',w((594,126),(754,133),(479,103)),'#dfe3e6'),('pod',w((718,124)),'#b3bcc3'),('wing',w((626,107)),'#c3cad0'),('pod',w((708,112)),'#b3bcc3'),('pod',w((750,101)),'#b3bcc3'),('tip',w((775,75)),'#aab3ba'),
      ('plug',w((589,149)),'#6d757b'),('nozzle',w((570,150)),'url(#hot)'),('cowl',w((475,142),(545,117),(549,115.5),(549,177.5),(551,179.5)),'url(#cowl)'),('lip',c.rim((475+dw,142),wide=8),'#c9d0d5'),
      ('tailplane',t((1248,17)),'#c3cad0'),('elevator',t((1287,1)),'#aab3ba'),('cone',t((1248,52),(1255,52)),'url(#cone)')])
B734=_form('b734',120,72,(609,647),(((147,154.1),(162.8,155.1)),((1384.9,26.7),(1384.9,12))))
B733=_form('b733',0,0,(576,),(((147.5,155.2),(163.3,156.2)),((602.5,157.9),(601.8,154.97)),((1264.5,28.7),(1264.5,12))))
