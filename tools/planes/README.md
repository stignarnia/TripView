# Drawing the planes

Everything needed to add a plane to `planes/`. All is in inches, from the nose (x) and from the roof of the hull (y, downwards; the fin is above, so negative).

## Set up

Needs Python 3.12 or newer and `rsvg-convert` (package `librsvg`, on Debian `librsvg2-bin`). From this folder:

    python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
    .venv/bin/python plane.py check EI-DTN-2025-05-13

The last line must say `1 of 1 are the same`. `.venv/`, `photos/` and `out/` are ignored by git.

## What is here

- `plane.py`: the one program. `plane.py -h` lists its commands.
- `types/`: the shapes, without livery. Each `.svg` is the lines of a real side view, in inches; the `.py` beside it says which closed part is the wing, the fin and so on (`plane.py parts` shows them). The A320neo, the A321 and its neo come out of the A320. `types.json` says for each type which file, how long it is, where its windows are, and its source.
- `sources.py`: where each maker's drawing is fetched, and how its side view is cut out of it. The makers' files are not kept here.
- `liveries/`: one file for each livery, with only what is painted. Its `draw(tail number, plain)` returns the picture; `plain` leaves out number and name, for stand-ins.
- `logos/`, `fonts/`: letters and signs, as vectors.
- `lib/`: what all share.
- `planes.json`: for every picture, which call draws it. `finish` writes it.

The MD-82 has a way of its own: `liveries/alitalia_md82.svg` is the painted plane, and `types/md80.py` puts Boeing's fin, wing, engine and tail into it.

## A plane, from tail number to finished picture

The example is EI-HLB, an A220-100 of ITA Airways, whose livery is there already. `p` stands for `.venv/bin/python plane.py`.

1. **Photos.** Find dated ones of that plane and put them into `photos/<tail number>/` (ignored by git). Look at all of them: is it the right plane, the right livery for the day wanted, the left side, nearly side-on? Name them as source; they never go into the repository. Measure a sister plane if there is no good one, and say so. **Do not use Wikimedia.** Sites that refuse programs are left alone.
2. **Set one level.** Read four places on the photo at full size, in pixels: the tip of the nose, the end of the tail cone, the middle of a window in front and of one far back.
   `p level photos/EI-HLB/….jpg BCS1 77,1347 3645,1331 868,1198 2708,1282`
   writes `….level.png` (four pixels to the inch) and `….grid.png` (with the inches written on it). Read every place from the grid. A photo is never quite flat: what is far from the windows, such as fin and belly, stands a few inches off, so check against the doors and edges of the type.
3. **The livery.** If the airline has one for that type, add the plane to the table at its top (`PLANES`), with what differs on it: name, type, stickers. Here: `'EI-HLB':(A221,'GIUSEPPE MEAZZA',0,0)`. That is not all: on the photo of 2024 it wears the sign of SkyTeam and no line of the Lufthansa Group, which `ita220.py` draws as in 2026. Such things depend on the day, and the livery must be told. Else copy the nearest from the table below and change it.
4. **Draw it and compare.** `p draw ita220 EI-HLB`, then `p compare EI-HLB photos/EI-HLB/….level.png` shows drawing, photo, and both on top of each other; four numbers more (`0,-20,300,160`) show a part of it large. Look at the front, the middle, the engine and the tail, each large. Go back to 3 until nothing is off.
5. **Finish.** `p finish EI-HLB 2024-01-15 ita220 AZ BCS1 --painted "measured on a photo of EI-HLB, 15 January 2024, left side"` checks it, puts it into `planes/` with its sources, and writes the index. `--from` and `--until` are the days the photos prove it looked so. `--plain` makes the stand-in `like-AZ-BCS1`.
6. **In the app.** `cargo test --lib planes` in `app/`.

After a change in `lib/` or `types/`, `p check` draws all of them again (about a minute) and names those that differ. If that is meant, `p redraw <picture> …` takes them over. Look at them first.

## Which livery to copy

| Type | How it is painted | Livery to copy |
| --- | --- | --- |
| A319, A320, A321 and neo | `from kit import *`, `plane(kind, …)` | `airfrance.py`, `tap.py` (all three), `iberia.py` |
| 737-800 | `from kit738 import *`, `plane(…)` | `klm.py` |
| all others | `from <type> import *`, `plane(FORM, …)` from `lib/form.py` | `delta330.py`, `ryanair_max.py`, `ita220.py`; a helicopter: `alidaunia.py` |

`kind` is `A319`, `A320` or `A321`, with `s` for sharklets, `w` for one window more at the back, `2` for two exits over the wing of an A319: `A320ws`. `neo=` in `plane` gives the new engines, `iae=` those of IAE.

`plane()` takes `hull` (on the body, under windows and doors), `tail` (on the fin), `top` (signs, over all), `cowl` (on the engine), `tip` (on the winglet), `parts` (colours by name) and `defs` (gradients, with `grad`). Helpers: `text` and `letters` turn words into shapes, `fit` and `sized` put a logo into a box, `L('klm')` reads `logos/klm.svg`, `star` and `sky` are the signs of two alliances. The tail number is drawn with ` id="tail"`: the app looks for it.

## A new type

**Never invent a shape.** Hull, nose, cockpit, wing, engine, fin and tailplane are lifted from a real drawing of that very type: the maker's own CAD 3-view (Boeing and Airbus give them as DWG) or the side view in its airport planning manual (PDF, whose lines are lines). Points set by eye do not count, not even for a wing. If there is no drawing, say so and stop.

1. Put the maker's file into a folder outside the repository. DWG becomes DXF with `dwg2dxf` of LibreDWG.
2. Add a recipe to `sources.py`: the box around the side view, where the nose and the roof are, how large an inch is, and what to leave out (`without`: gear, dimensions, words). `python sources.py <folder> <name>` writes `types/<name>.svg`. Check length and height against the figures printed in the manual: some makers' figures are squashed (that of the E190 is, that of the E175 is stretched; `tall` sets them right).
   Where the maker's drawing is only to be had as a picture in a PDF, `scan` in `lib/take.py` finds the middle of its lines to a fraction of a pixel (the AW139, out of an accident report: those often print the maker's three views with their measures).
3. `plane.py parts <name>` shows every closed part with a point in it. The type's module names them by those points, with `Cad` from `lib/cad.py`; `types/b717.py` is a short one to copy. Lines that end just short of another are joined by themselves; the few that end further off are named in `joins`.
4. Add it to `types.json`, to `FORMS` in `lib/blank.py`, and run `plane.py blank <type>`. **Every type has its blank:** it is what the app shows for an airline that is new on that type. A test in `app/src/planes.rs` fails without it. Where the app must know the type by name too, that is `TYPES` in `app/src/live.rs`.

## Rules

- Native SVG from exact shapes. No picture, filter or text inside it, no patchwork, no traced photo for doors, windows and signs: a tracer takes shadows along.
- Never a guess. What no photo proves is not drawn, and is said in `--notes`.
- Days come from the data of the photo, never from memory. The day in a name is that of the photo, **never of a flight**: days of flights are private and go nowhere in this repository.
- No photos in the repository. Nothing that costs money.
- Keep the source and licence of every drawing. Pictures after Scavini name him and are under CC BY-SA 3.0.
- Logos and letters keep their own proportions. Compare them letter by letter: an airline may wear old letters in a new livery.
- A plane that was repainted has a picture for each livery.

## Mistakes made before

- **The cockpit.** The A220 had windows of the wrong shape, and the 737 MAX a nose, wing and engine drawn from scratch although real drawings were there. Twenty-two types had a wing, fin or engine set by eye, and all had to be drawn again. The small overview hides it. Compare the nose at large size, always.
- Colours that stop too early: they reach the windscreen, go over the doors and on to the tail cone.
- A camera that looks from the front bends upright edges. On the plane they are upright.
- Winglets, extra exits, antennas and closed windows differ within a type. Count them on the photo.
- A livery is not the owner's: HP-1523CMP of Copa was flown in Wingo's livery. LID is Alidaunia, and I-LIDE is one of its helicopters (AW139).

## Licences

`types/a319.svg`, `a320.svg` and `b738.svg`, and what comes out of them: CC BY-SA 3.0, after Julien Scavini. All other shapes are lifted from the makers' own drawings, which `types.json` and each picture name. Logos belong to the companies, as in `../../logos/LICENSE`. Of the fonts, Open Sans, Montserrat and Liberation Sans are under the SIL OFL (`fonts/Montserrat-OFL.txt`), Z003 by URW is under the AGPL with an exception for documents.
