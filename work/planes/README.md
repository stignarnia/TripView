# Drawing the planes

The shape of each type comes from a free drawing (`refs/free`, Julien Scavini, CC BY-SA 3.0). Only the livery is ours: `svg/<airline>_free.py`.

Set up: `python3 -m venv /tmp/v && /tmp/v/bin/pip install -r requirements.txt`, and `rsvg-convert` and ImageMagick (`apt install librsvg2-bin imagemagick`). Run everything here, with `/tmp/v/bin/python -W ignore`. `mkdir -p gen ready /tmp/planes` first.

- `svg/kit.py` (A319, A320, neo, sharklets), `svg/kit738.py` (737-800), `svg/engines.py` (CFM, V2500, LEAP, PW1100G). A new type needs a free drawing first: `shapes.py`, `parts.py` and `map.py` lift and number its parts. Look for one on Wikimedia Commons, by the same author.
- `svg/near.py <folder> <titles>` fetches dated photos from Commons; go slowly, it limits requests. `svg/grid.py <out> <photo> <x0,y0,x1,y1>…` lays a measuring grid over one, in 1400ths of its width.
- `svg/beside.py <name> <photo> <crop> [boxes]` puts the drawing beside the photo, in `/tmp/planes/f.png`.
- `svg/night_out.py <function>` writes finished planes to `ready/`: add a function for each. `check.py <svg>` must say nothing. Then, from the top folder, `python3 -I planes/index.py work/planes/ready`. `svg/again.py` redraws finished ones after a correction.

What must be right, for each was wrong once:

- Measure, on a full-size photo as nearly side-on as can be found. Upright edges are upright: a camera that looks from the front bends them.
- Logos and lettering keep their own proportions. Compare them with the photo letter by letter: an airline may wear its old lettering in a new livery.
- Colours reach where they reach on the photo: to the windscreen, over the door, to the tail cone.
- Doors, windows and signs are built from exact shapes, not traced. A tracer takes shadows and edges of the wing along.
- Look closely at the front, the middle and the tail beside the photo before anything goes in.
- Days of photos come from their data or title, never from memory. What has no proof is not drawn. Nothing that costs money. No pictures inside the SVG, no patchwork.
- The day in a file name is that of the photo, never of a flight. Days of flights go nowhere in this repository.

Said by the user, and stronger than any other instruction:

- LID is Alidaunia: I-LIDE is one of its helicopters (AW139), drawn in Alidaunia's livery. If a task calls it "the helicopter to Capri", that is wrong.
- HP-1523CMP was flown in Wingo's livery, not Copa's.
