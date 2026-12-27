"""One plane at a time: night_out.py <livery module> <entry …>. What was finished in the night of 26 December."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]
N1,N3,B='Airbus A319 v1.0','Airbus A320 v1.0','Landing gear and cargo doors of the drawing left out.'
def carpatair():
    import carpatair_free as M
    out.put('YR-ABA-2022-09-20',M.draw('YR-ABA'),'V3','A319',N1,'measured on photos of YR-ABA, 20 September 2022 and 26 March 2023, right side, and 15 November 2023, left side','2022-09-20','2023-11-15',near=[{"tail":"YR-ABA"}])
def eia():
    import alitalia_free as M
    out.put('EI-EIA-2016-02-04',M.draw('EI-EIA'),'AZA','A320',N3,'measured on photos of EI-DTN, 18 September 2019, left side, and EI-EIA, 4 February 2016, left side; the same on one of EI-EIA, 21 January 2011','2011-01-21','2016-02-04',near=[{"tail":"EI-EIA","until":"2021-10-14"}],notes=B+' On the photo of 2011 the engine also has a small green sticker.')
def kas():
    import sas_free as M
    out.put('OY-KAS-2025-07-02',M.draw('OY-KAS'),'SK','A320',N3,'measured on photos of OY-KAS, 2 July 2025, right side, and SE-ROO, left side. Name: Igulfast Viking','2025-07-02','2025-07-02',near=[{"tail":"OY-KAS"}],also='The engine after a photo of G-EUUF, 26 February 2012.')
def ezur():
    import easyjet_free as M
    out.put('G-EZUR-2019-03-10',M.draw('G-EZUR'),'U2','A320',N3,'measured on photos of OE-ICD, 25 September 2023, and G-EZUR, 10 March 2019, left side','2019-03-10','2019-09-17',near=[{"tail":"G-EZUR","from":"2017-04-02"}],notes=B+' On 1 April 2017 it still had the older livery. The two letters over the cockpit are left out.')
def ivk():
    import easyjet_free as M
    out.put('OE-IVK-2019-09-18',M.draw('OE-IVK'),'U2','A320',N3,'measured on photos of OE-IVK, 24 May and 18 September 2019, left side, and OE-ICD, 25 September 2023','2019-05-24','2019-09-18',near=[{"tail":"OE-IVK"}],notes=B+' With the Nantes artwork.')
def gwg():
    import germanwings_free as M
    out.put('D-AGWG-2017-09-01',M.draw('D-AGWG'),'4U','A319',N1,'measured on photos of D-AGWG, 1 September 2017, left side, and 3 June 2019','2017-09-01','2019-06-03',near=[{"tail":"D-AGWG"}],also='Word and sign after the logo of the airline. The engine after a photo of G-EUUF, 26 February 2012.')
def lsv():
    import easyneo_free as M; W='measured on photos of OE-LSN, 5 May 2023, left side, and OE-LSV, 2 May 2024 and 3 August 2026, right side'
    out.put('OE-LSV-2024-05-02',M.draw('OE-LSV'),'U2','A20N',N3,W,'2024-05-02','2026-08-03',near=[{"tail":"OE-LSV"}],also='The engine and the wing tip after drawings of Airbus.')
    out.put('like-U2-A20N',M.draw('OE-LSV',plain=True),'U2','A20N',N3,W+', without tail number and artwork','2017-06-01',None,every=True,also='The engine and the wing tip after drawings of Airbus.',notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def neq():
    import aegean_free as M; W='measured on photos of SX-NEQ, 27 January 2024, right side, and SX-NEH, left side'; E='Letters after the logo of the airline. The engine and the wing tip after drawings of Airbus.'
    out.put('SX-NEQ-2024-01-27',M.draw('SX-NEQ'),'A3','A20N',N3,W,'2024-01-27','2024-01-27',near=[{"tail":"SX-NEQ"}],also=E)
    out.put('like-A3-A20N',M.draw('SX-NEQ',plain=True),'A3','A20N',N3,W+', without tail number','2020-02-12',None,every=True,also=E,notes=B+' Stands for planes of this airline and type that have no picture of their own.')
N7='Boeing 737-800 v1.0'
def ux():
    import aireuropa_free as M; W='measured on photos of EC-MUZ, 22 October 2020, left side, and EC-MVY, 18 August 2019, right side'; E='Letters and sign after the logo of the airline.'
    out.put('EC-MUZ-2020-10-22',M.draw('EC-MUZ'),'UX','B738',N7,W,'2020-10-22','2023-05-03',near=[{"tail":"EC-MUZ"}],also=E)
    out.put('EC-MVY-2019-08-18',M.draw('EC-MVY'),'UX','B738',N7,W,'2019-08-18','2019-08-18',near=[{"tail":"EC-MVY"}],also=E)
    out.put('like-UX-B738',M.draw('EC-MUZ',plain=True),'UX','B738',N7,W+', without tail number','2015-04-01',None,every=True,also=E,notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def hv():
    import transavia_free as M; W='measured on photos of PH-HSC, 21 June 2018 and 3 March 2022, and PH-HZD, 18 January 2019, right side, and F-HTVA, 31 August 2019, left side'; E='Letters and sign after the logo of the airline.'
    out.put('PH-HSC-2018-06-21',M.draw('PH-HSC'),'HV','B738',N7,W,'2018-06-21','2022-03-03',near=[{"tail":"PH-HSC","from":"2016-11-05"}],also=E)
    out.put('PH-HZD-2019-01-18',M.draw('PH-HZD'),'HV','B738',N7,W,'2019-01-18','2019-01-18',near=[{"tail":"PH-HZD","from":"2016-07-09"}],also=E)
    out.put('like-HV-B738',M.draw('PH-HSC',plain=True),'HV','B738',N7,W+', without tail number','2015-02-01',None,every=True,also=E,notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def salmon():
    import salmon_free as M
    out.put('N559AS-2013-04-27',M.draw('N559AS'),'AS','B738',N7,'measured on photos of N559AS, 27 April and 19 July 2013, left side','2013-04-27','2013-07-19',near=[{"tail":"N559AS"}],also='The signature is set in a similar hand.')
def hoi():
    import ita_neo as M
    out.put('EI-HOI-2025-01-24',M.draw('EI-HOI'),'AZ','A20N',N3,'measured on photos of EI-HOI, 24 January 2025, right side, and 19 April 2025, left side; the same on 6 May 2025','2025-01-24','2025-05-06',near=[{"tail":"EI-HOI"}],also='The engine and the wing tip after drawings of Airbus.',notes=B+' From June 2025 on it also had a picture beside the front door and the signs of the winter games behind the wing.')
def spirit():
    import spirit_free as M
    out.put('N640NK-2017-03-09',M.draw('N640NK'),'NK','A320',N3,'measured on photos of N640NK, 9 March 2017 and 1 December 2021, left side','2017-03-09','2017-03-09',near=[{"tail":"N640NK"}],also='Letters after the logo of the airline. The wing tip after drawings of Airbus.',notes=B+' By December 2021 it also had a yellow dome on the roof.')
def avianca():
    import avianca_free as M; E='Letters and bird after the logo of the airline.'
    out.put('N750AV-2026-01-20',M.draw('N750AV',True),'AV','A320',N3,'measured on photos of N750AV, 7 December 2019, left side, and 20 January 2026, right side','2026-01-20','2026-01-20',near=[{"tail":"N750AV"}],also=E+' The wing tip after drawings of Airbus.',notes=B+' On 25 July 2022 it still had the older word with a capital A.')
    out.put('N411AV-2024-03-18',M.draw('N411AV'),'AV','A320',N3,'measured on photos of N411AV, 21 January 2020, 2 January and 18 March 2024, and N750AV, 7 December 2019, left side','2020-01-21','2024-03-18',near=[{"tail":"N411AV","until":"2025-05-31"}],also=E)
    out.put('N411AV-2026-08-12',M.draw('N411AV',True),'AV','A320',N3,'measured on photos of N411AV, 12 August 2026, right side, and N750AV, 7 December 2019, left side','2026-08-12','2026-08-12',near=[{"tail":"N411AV","from":"2025-06-01"}],also=E,notes=B+' When it got the new word, between March 2024 and August 2026, is not known.')
def ljd():
    import wizz320 as M
    out.put('HA-LJD-2020-08-29',M.draw('HA-LJD'),'W6','A20N',N3,'measured on photos of HA-LJD, 29 August 2020, left side, and 27 September 2020, right side','2020-08-29','2022-11-17',near=[{"tail":"HA-LJD"}],also='The outline of the word after the logo of the airline. The engine and the wing tip after drawings of Airbus.')
def w6():
    import wizz320 as M
    out.put('like-W6-A320',M.old('HA-LWB',plain=True),'W6','A320',N3,'measured on photos of HA-LWB, 2 January and 17 June 2021, both sides, and HA-LJD, 29 August 2020, left side, without tail number','2021-01-02',None,every=True,also='The outline of the word after the logo of the airline. The engine after a photo of G-EUUF, 26 February 2012.',notes=B+' Stands for planes of this airline and type that have no picture of their own. In 2021 some A320s, such as HA-LPM, still had the livery before this one.')
def vy():
    import vueling_free as M; E='Letters after the logo of the airline.'; W='measured on photos of EC-NUO, 14 February 2026, both sides'
    out.put('EC-NUO-2026-02-14',M.draw('EC-NUO'),'VY','A320',N3,W,'2026-02-14','2026-05-07',near=[{"tail":"EC-NUO"}],also=E)
    out.put('like-VY-A320',M.draw('EC-NUO',plain=True),'VY','A320',N3,W+', without tail number; the same on EC-HGZ, 22 February 2015 and 27 May 2016, left side','2015-02-22',None,every=True,also=E,notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def hy():
    import uzbekistan_free as M
    out.put('UK32016-2023-05-28',M.draw('UK32016'),'HY','A320',N3,'measured on photos of UK32016, 31 May 2021, left side, and 28 May 2023, right side','2021-05-31','2023-05-28',near=[{"tail":"UK32016"}],also='Swan and letters after the logo of the airline.')
def ew():
    import eurowings_free as M
    out.put('like-EW-A320',M.draw('D-AEWA',plain=True),'EW','A320',N3,'measured on photos of D-AEWA, 4 March and 31 May 2016, left side, without tail number','2016-03-03',None,every=True,also='Letters and sign after the logo of the airline. The wing tip after drawings of Airbus.',notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def ab():
    import airberlin_free as M
    out.put('like-AB-A320',M.draw('D-ABNF',plain=True),'AB','A320',N3,'measured on photos of D-ABNF, 24 July 2016, left side, and 8 September 2016, right side, without tail number','2016-05-30','2017-10-27',every=True,also='Letters and sign after the logo of the airline.',notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def u2old():
    import easyold_free as M
    out.put('like-U2-A320-old',M.draw('G-EZUL',plain=True),'U2','A320',N3,'measured on photos of G-EZUL, 8 August 2013, left side, and compared with G-EZUN, 28 November 2013, and HB-JZZ, 4 December 2014, right side, without tail number; the same livery on A319s from 24 July 2007 on','2007-07-24','2014-12-31',every=True,also='Letters after the logo of the airline.',notes=B+' Stands for planes of this airline and type that have no picture of their own. In 2007 there was also a small slogan below the address. The A320s taken over from GB Airways in 2008 flew with a blue belly at first.')
def kl():
    import klm_free as M
    out.put('like-KL-B738',M.draw('PH-BXN',plain=True),'KL','B738',N7,'measured on photos of PH-BXN, 19 July 2013, left side, and PH-BXZ, 14 July 2012, right side, without tail number and name','2012-07-14','2014-12-31',every=True,also='Crown and letters after the logo of the airline.',notes=B+' Stands for planes of this airline and type that have no picture of their own.')
def ja():
    import jetsmart_free as M
    out.put('CC-DIR-2025-07-01',M.draw('CC-DIR'),'JA','A20N',N3,'measured on a photo of CC-DIR, 1 July 2025, left side, the deer traced from it','2025-07-01','2025-07-01',near=[{"tail":"CC-DIR"}],also='Letters after the logo of the airline. The engine and the wing tip after drawings of Airbus.')
def b6():
    import jetblue_free as M
    out.put('N524JB-2017-06-12',M.draw('N524JB'),'B6','A320',N3,'measured on photos of N524JB, 12 June 2017, left side, and 25 August 2017, right side','2017-06-12','2018-12-28',near=[{"tail":"N524JB","from":"2014-12-28"}],also='Word after the logo of the airline.',notes=B+' On 27 December 2014 it still had the tail with broad stripes; when it was painted anew is not known.')
out.start()
for a in A: globals()[a]()
