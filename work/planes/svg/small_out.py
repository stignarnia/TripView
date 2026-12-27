"""One plane at a time: small_out.py <entry …>. The types smaller than the A319, on forms of our own (form.py)."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]
EJ='Shape: drawn for this app from measures, lengths after the Airport Planning Manual APM-1901 of Embraer, heights and details after photos'
def put(name,s,airline,ty,shape,livery,since,until,near=(),notes='Landing gear and cargo doors left out.',every=False,also=''):
    """As out.put, for a shape that is not after a drawing of someone else."""
    import json; out.put(name,s,airline,ty,'x',livery,since,until,near=near,notes=notes,every=every,also=also); f=out.R/f'{name}.json'; d=json.loads(f.read_text()); d['sources'][0]=shape; f.write_text(json.dumps(d,indent=1))
    g=out.R/f'{name}.svg'; t=g.read_text(); i,j=t.index('<desc>'),t.index('</desc>'); g.write_text(t[:i]+f'<desc>{name}. {shape}. This picture is under CC BY-SA 3.0.'+t[j:])
def tapx():
    import tapexpress_free as M; W='measured on photos of CS-TTW, 22 March 2025, left side'; L='The sign after the logo of the airline.'
    put('CS-TTW-2025-06-29',M.draw('CS-TTW'),'TP','E195',EJ,W+', and 29 June 2025, left side','2025-03-16','2025-06-29',near=[{"tail":"CS-TTW"}],also=L,notes='Landing gear and cargo doors left out. The small name below the cockpit could not be read, and is left out.')
    put('CS-TAY-2025-09-18',M.draw('CS-TAY'),'TP','E195',EJ,W+', and of CS-TAY, 7 April and 18 September 2025, right side, and 6 April 2026, left side','2025-02-16','2026-06-26',near=[{"tail":"CS-TAY"}],also=L)
    put('CS-TTY-2026-09-18',M.draw('CS-TTY'),'TP','E195',EJ,W+', and of CS-TTY, 24 May 2026, left side, and 18 September 2026, right side','2026-05-24','2026-09-18',near=[{"tail":"CS-TTY"}],also=L)
    put('CS-TPW-2026-03-21',M.draw('CS-TPW'),'TP','E190',EJ,W+', and of CS-TPW, 21 March 2026, left side','2026-03-21','2026-03-21',near=[{"tail":"CS-TPW"}],also=L)
    put('CS-TPZ-2026-09-24',M.draw('CS-TPZ'),'TP','E190',EJ,W+', and of CS-TPZ, 17 September 2025, left side, and 24 September 2026, right side','2025-04-11','2026-09-24',near=[{"tail":"CS-TPZ"}],also=L)
def rnc():
    import alitalia_ejet as M
    put('EI-RNC-2019-05-22',M.draw('EI-RNC'),'AZA','E190',EJ,'measured on a photo of EI-RNC, 22 May 2019, left side, and compared with its right side, 26 April and 3 July 2019','2019-04-26','2019-07-03',near=[{"tail":"EI-RNC"}],also='Letters after the logo of the airline.')
def rdm():
    import alitalia_ejet as M
    put('EI-RDM-2019-09-26',M.draw('EI-RDM'),'AZA','E75S','Shape: drawn for this app from measures: that of the Embraer 190 after the Airport Planning Manual APM-1901, brought to the length and wheelbase of the 175, places and engine measured on photos of EI-RDM','measured on photos of EI-RDM, 31 July 2018 and 26 September 2019, left side, and EI-RNC, 22 May 2019','2018-04-29','2019-09-26',near=[{"tail":"EI-RDM"}],also='Letters after the logo of the airline.')
def rst():
    import sas_ejet as M
    put('SE-RST-2025-09-26',M.draw('SE-RST'),'SK','E195',EJ,'measured on a photo of SE-RST, 26 September 2025, left side, and compared with 26 April 2025, left side, and 16 January 2026, right side','2025-04-26','2026-09-14',near=[{"tail":"SE-RST"}],also='Letters after the logo of the airline.',notes='Landing gear and cargo doors left out. The small name below the cockpit could not be read, and is left out.')
def crj():
    import sas_crj as M; C='Shape: drawn for this app from measures, after the Airport Planning Manual CSP C-020 of Bombardier, details after photos'
    put('EI-GEC-2025-07-02',M.new('EI-GEC'),'SK','CRJ9',C,'measured on a photo of EI-GEC, 2 July 2025, left side, and compared with its right side, 8 February 2026. Name: Regin Viking','2025-07-02','2026-08-08',near=[{"tail":"EI-GEC"}],also='Letters after the logo of the airline.')
    put('EI-FPS-2026-01-25',M.old('EI-FPS'),'SK','CRJ9',C,'measured on photos of EI-FPS, 25 January 2026, left side, and 30 April 2025, right side, and of EI-GEC, 2 July 2025','2025-04-30','2026-01-25',near=[{"tail":"EI-FPS"}],also='Letters after the logo of the airline.',notes='Landing gear and cargo doors left out. The small name below the cockpit could not be read, and is left out.')
AT="Shape: drawn for this app from measures, after ATR's leaflet of the 72-500 with its dimensions, details after photos"
def atr():
    import finnair_atr as M; E='Word after the logo of the airline.'
    put('OH-ATP-2024-10-24',M.draw('OH-ATP'),'AY','AT75',AT,'measured on a photo of OH-ATP, 24 October 2024, left side','2024-07-30','2024-10-24',near=[{"tail":"OH-ATP"}],also=E)
    put('OH-ATF-2024-12-08',M.draw('OH-ATF'),'AY','AT75',AT,'measured on photos of OH-ATP, 24 October 2024, and OH-ATF, 8 December 2024, left side, and compared with its right side, 25 June 2024','2024-06-25','2024-12-08',near=[{"tail":"OH-ATF"}],also=E)
def mke():
    import bra_free as M
    put('SE-MKE-2026-03-05',M.draw('SE-MKE'),'SK','AT76',AT,'measured on photos of SE-MKE, 5 March 2026, left side, and 7 May 2026, right side: the livery of Braathens (BRA), which flies it','2026-03-05','2026-07-21',near=[{"tail":"SE-MKE"}])
CL="Shape: drawn for this app from measures, lengths, wing, engine and fin after Boeing's D6-58325-6; nose, cockpit and doors after Boeing 737-800 v1.0 by Julien Scavini, https://commons.wikimedia.org/wiki/File:Boeing_737-800_v1.0.png, CC BY-SA 3.0"
def bpa():
    import bluepan_free as M, bluexpress_free as X; E='Sign and letters after the logo of the airline.'; W='measured on photos of EI-FVA, 7 September 2017, left side, and 20 June 2018, right side'
    put('EI-FVA-2018-06-20',M.draw('EI-FVA'),'BPA','B734',CL,W,'2017-09-06','2018-06-28',near=[{"tail":"EI-FVA","from":"2016-09-19"}],also=E,notes='Landing gear and cargo doors left out. On 18 September 2016 it was still white.')
    put('like-BPA-B734',M.draw('EI-FVA',plain=True),'BPA','B734',CL,W+', without tail number and name; the same on I-BPAC, 29 May 2016 and 23 June 2019','2016-05-29','2019-12-31',every=True,also=E,notes='Landing gear and cargo doors left out. Stands for planes of this airline and type that have no picture of their own. Leased ones, such as 9H-AMW in 2018 and 9H-GTC in 2019, were white.')
    put('I-BPAI-2017-07-26',X.draw('I-BPAI'),'BPA','B733',CL,'measured on photos of I-BPAI, 26 July 2017, left side, and 28 May 2016, right side: the livery of its brand blu-express','2016-05-28','2017-07-26',near=[{"tail":"I-BPAI"}])
def ast():
    import alaska_free as M
    put('N778AS-2014-07-01',M.draw('N778AS'),'AS','B734',CL,'measured on photos of N778AS, 1 July 2014, left side, and 22 December 2014, both sides; signature and face traced from the plane, for they differ from the logo of today','2012-03-02','2014-12-22',near=[{"tail":"N778AS"}])
def dl():
    import delta717 as M
    put('like-DL-B712',M.draw('N966AT',plain=True),'DL','B712',"Shape: drawn for this app from measures, after Boeing's D6-58330, details after photos",'measured on photos of N966AT, 24 June 2014, left side, and N922AT, 8 November 2015, both sides, without tail number and number of the fleet; Delta flew this livery from 2007 on, and the 717 from the autumn of 2013','2013-09-01',None,every=True,also='Letters and sign after the logo of the airline.',notes='Landing gear and cargo doors left out. Stands for planes of this airline and type that have no picture of their own.')
def md82():
    import md82_free as M; SH='Shape: that of I-DAWC-2007-05-23, drawn for this app after Boeing: MD-80 Airplane Characteristics for Airport Planning (MDC J2904)'; N='Landing gear left out. Stands for planes of this airline and type that have no picture of their own.'
    put('like-AZA-MD82',M.draw(),'AZA','MD82',SH,'as I-DAWC, 23 May 2007, without tail number, town and arms; the same on I-DACR, 6 April 2006, and I-DAWL, 5 June 2006, right side','2005-01-01',None,every=True,notes=N)
    put('like-AZA-MD82-old',M.draw(True),'AZA','MD82',SH,'the word and the sign TEAM measured on a photo of I-DAWI, 3 November 2002, left side; the same on I-DAWS, 6 February 2002, I-DAWQ, 30 November 2002, and I-DATO, March 1999','1999-03-01','2004-12-31',every=True,notes=N)
def itab():
    import ita220 as M; A2='Shape: drawn for this app from measures taken on photos of EI-HLE, 24 October 2024 and 1 May 2025, and EI-HHS, 14 June 2026, with the length published by Airbus; nose and cockpit on photos of EI-HLB, 15 January 2024, and EI-HLA, 21 April 2025'
    put('EI-HLE-2026-09-21',M.draw('EI-HLE'),'AZ','BCS1',A2,'measured on photos of EI-HLE, 24 October 2024 and 21 September 2026, left side, and 16 June 2026, right side; the pattern of the tail traced from the first','2026-06-16','2026-09-21',near=[{"tail":"EI-HLE"}],also='Letters after the logo of the airline.',notes='Landing gear and cargo doors left out. In 2024 it had the sign of SkyTeam, and no line of the Lufthansa Group.')
    put('EI-HHS-2026-03-29',M.draw('EI-HHS'),'AZ','BCS3',A2,'measured on photos of EI-HHS, 29 March 2026, left side, and 14 June 2026, right side; the pattern of the tail traced from a photo of EI-HLE','2026-03-29','2026-06-14',near=[{"tail":"EI-HHS"}],also='Letters after the logo of the airline.',notes='Landing gear and cargo doors left out. The small name below the cockpit could not be read, and is left out.')
if __name__=='__main__':
    out.start()
    for a in A: globals()[a]()
