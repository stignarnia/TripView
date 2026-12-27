# Progress on the plane pictures

Begun 26 December 2026. The list of planes is in the task. Newest state here, so that a later session can go on.

## Where photos are found
- Wikimedia Commons: its search interface refuses nearly everything from here (429). The pages answer: `svg/cats.py` lists categories, `svg/take.py` fetches photos in full size with day and licence. Six seconds between requests.
- Flickr's public feed (`svg/feed.py`): 20 photos for a tag, with the day; 1024 wide.
- airplane-pictures.net refuses its photos to programs (403): only its captions (`/registration.php?p=<tail number>`) serve, as proof of a day and livery.
- `Category:<tail> (aircraft)` through the interface does answer, days included, if one waits as long as `retry-after` says; only the search is too busy. Flickr's search page (`/search/?text=`) names more photos than the feed; the page of a photo tells its day.
- From 27 December 2026, 00:23 on, upload.wikimedia.org refuses files with "does not comply with our robot policy": it wants a contact in the header, which the rules of this work exclude. So no more files from there; `fetch.py` is not to be run again.
- Shapes without a free drawing: `form.py` (curves of our own from measures). `survey.py` lays a grid in inches over a maker's manual, `flat.py` lays a photo flat into the inches of a form.
- Makers' manuals with side views and measures: boeing.com/commercial/airports/plan-manuals (737, 717, 747, 777, 787; all public), Airbus's aircraft characteristics, embraer.com, Bombardier's CSP C-020.
- Not used: planespotters.net and airport-data.com (they ask for proof of being human).

## Done
- EI-HOI (AZ A320neo): the state of January to May 2025. ita_neo.py
- HP-1523CMP (P5 737-800), in Wingo's livery, with the blade below the wing tip: photos of 2021 and 2026. wingo_free.py, more_out.py
- N640NK (NK A320): 9 March 2017. spirit_free.py
- 9H-WAK (W6 A321neo): photos of 2022 to 2026. wizz_free.py. The A321 (`shape('A321…')`) is the A320 lengthened by two rings of hull; `cabin` in kit.py names windows, exits and doors, which differ from plane to plane. `fitx.py` finds them: it fits the photo's pixels to inches by the doors and the even pitch of the windows (20.98 inches).
- 9H-WAK (W6 A321neo): photos of 2022 to 2026. wizz_free.py. The A321 (`shape('A321…')`) is the A320 lengthened by two rings of hull; `cabin` in kit.py names windows, exits and doors, which differ from plane to plane. /tmp-free way to get them: fit the photo's pixels to inches by doors and the even pitch of the windows (20.98 inches).
- N750AV (AV A320): 20 January 2026. N411AV: 2020 to March 2024 with the old word, August 2026 with the new one; in between it is not known. avianca_free.py
- HA-LJD (W6 A320neo): 2020 to 2022. wizz320.py
- HA-LZR (W6 A321neo) and like-W6-A21N, which stands for 2021 and 2023.
- like-W6-A320, 2021: after HA-LWB. wizz320.py
- UK32102 (HY A321neo, long range): photos of 2022 and 2023. uzbek_free.py. Its cabin: one exit over the wing, one door behind.
- EC-NUO (VY A320) and like-VY-A320, for 2016 and 2025. vueling_free.py; dots.py finds the grid of the dots
- CS-TJO (TP A321neo): photos of 2023 and 2025. tap_free.py. Previews of 1920 pixels, whose address the interface of Commons names (`iiurlwidth=1920`), arrive when the full pictures are refused.
- UK32016 (HY A320): 2021 to 2023. uzbekistan_free.py, whose swan, title and colours also serve the A321 UK32102
- EC-MHB and EC-MJR (VY A321): vueling321.py. `CLASSIC` in it is the cabin of every A321 with four doors on each side; checked against five planes, windows keep the same places.
- like-EW-A320, 2016: after D-AEWA. eurowings_free.py
- OH-LZE and OH-LZS (AY A321): finnair_free.py, with `wound`, which lays a word around the hull.
- like-AB-A320, 2016: after D-ABNF. airberlin_free.py, whose letters, sign and colours also serve the A330 and the E190
- like-U2-A320-old, 2007 to 2014: after G-EZUL. easyold_free.py
- like-KL-B738, 2013: after PH-BXN. klm_free.py
- CC-DIR (JA A320neo): 1 July 2025. jetsmart_free.py, deer_trace.py
- N524JB (B6 A320): tartan tail, proven from June 2017 to 2018. For 2016 it counts as similar only: in December 2014 it still had broad stripes, and no photo in between was found. jetblue_free.py
- CS-TTW, CS-TAY, CS-TTY (TP E195), CS-TPW, CS-TPZ (TP E190): tapexpress_free.py. The E-Jets are a form of our own (form.py, ejet.py): survey.py lays a grid over the maker's manual, whose figure is squashed by 1.084 in height
- EI-RNC (AZA E190): 2019. alitalia_ejet.py
- EI-RDM (AZA E175): 2018 and 2019. The 175 is measured on its photos (ejet.py)
- SE-RST (SK E195): sas_ejet.py
- EI-GEC and EI-FPS (SK CRJ-900): crj.py is the shape, sas_crj.py the two liveries
- OH-ATF and OH-ATP (AY ATR 72-500): atr.py is the shape, finnair_atr.py the livery
- SE-MKE (SK ATR 72-600): in Braathens' livery, as on its photos of 2026. bra_free.py
- EI-FVA and like-BPA-B734, I-BPAI (BPA 737-300, livery of blu-express): classic.py is the shape of the 737-300 and -400
- N778AS (AS 737-400): 2012 to 2014. alaska_trace.py, alaska_free.py
- like-DL-B712, 2013: after N966AT and N922AT. b717.py is the shape, delta717.py the livery
- like-AZA-MD82 (2006) and like-AZA-MD82-old (2002): md82_free.py
- EI-HLE (AZ A220-100) and EI-HHS (AZ A220-300): a220.py is the shape, measured on photos; ita220_trace.py the pattern, ita220.py the livery
- EC-MIH and EC-MMY (UX 787-8): b787.py is the shape, aireuropa787.py the livery; view.py lays the grid over side views that come as pictures
- G-ZBKN (BA 787-9): british787.py, whose stripes, ribbon and letters also serve the 747 and the A340 of Air Belgium's lease, if it wears them
- F-GSQS (AF 777-300ER) and like-AF-B77W, for 2013 and 2019: b777.py, af777.py
- G-CIVW (BA 747-400) and like-BA-B744, -old without the arms (2011): b747.py, british747.py
- D-AIXP (LH A350-900): photos of 2024 and 2025. a350.py, lufthansa_free.py, lh_trace.py
- VN-A889, VN-A898 (VN A350-900): vietnam350.py. No photo of VN-A898 in 2026 was found: proven on 24 November 2025
- EI-EJG (2015 livery with stripes), EI-EJP (green band) (AZA A330-200): a330.py, alitalia330.py. The feed's own shape, GE engines; other engines go in by engine()
- like-AB-A332: airberlin330.py, after D-ALPI. PW4000 engine: A332P in a330.py
- like-DL-A333, like-DL-A332: delta330.py. The A330-300 (A333 in a330.py) is the -200 made longer, with its own fin
- OO-ABA (Air Belgium's A340-300, as it flew for BA): airbelgium343.py, A343 in a330.py. A photo of March 2018 proves the livery
- A6-EEN (EK A380-800, May 2022, with the grey sign of Expo 2020): a380.py after Scavini's free drawing, emirates380.py
- A6-EEN from June 2022 on: the sign of Expo 2020 is gone on photos of 12 June 2022
- 9H-VUI, 9H-VUO, 9H-VUR, 9H-VUV, 9H-VUX, 9H-VVA, EI-IJC (FR 737 MAX 8-200): max8.py after Boeing's manual, ryanair_max.py. 9H-VUA wears Malta Air's own livery
- 9H-VUA (FR 737 MAX 8-200, Malta Air's livery): malta_max.py, malta_trace.py
- EC-HUH (IB A321): iberia321.py
- VN-A356 (VN A321, blue since the end of 2025): vietnam321.py
- VN-A327 (VN A321, SkyTeam's livery): skyteam321.py

## Who does what
Two sessions run at once since 26 December 2026. To not draw a plane twice:
- Session A (it did EI-HOI): all that the kits can draw (A319, A320, A320neo, 737-800), then the types smaller than those (ATR, Embraer, CRJ, A220, 717, MD-82, 737-300 and -400, AW139).
- Session B (it did HP-1523CMP): A321, A321neo and A321LR, then the 737 MAX, then the wide ones (A330, A340, A350, A380, 747, 777, 787).
- 27 December, 00:55 UTC: Session A is through with its share. Session B has pushed nothing since 22:23, so A goes on with the wide ones from the end: 787, 777, 747, then A380, A350, A340, A330; then the 737 MAX; last the A321s EC-HUH, VN-A356, VN-A327. If B is at work on one of these, it says so here and pushes.
Pull before each plane. Whoever ends first writes here what it takes next.

## Not possible, and why
- LID AW139 I-LIDE, 2026: the only photo that may be fetched is of 22 August 2014, at an angle, with the middle hidden behind a cart, and with "Regione Puglia" on it. It has flown the line to the Tremiti only since April 2019. How it looks in 2026 is not proven. AirHistory.net has a photo of 2 April 2019 (number 435823), but refuses programs.
- AB Embraer ERJ-190, 2016: no photo of an E190 in airberlin's paint was found. The seven of the group flew in Niki's, and were to go to Helvetic Airways. Who flew it for airberlin, and in which livery, is not proven.

