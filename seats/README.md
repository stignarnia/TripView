# Seat maps

One text file for each layout: `<airline>-<type>.txt`, with `-2` and so on if there are several. The app draws them (`app/src/seats.rs` reads them, `seat_page.rs` shows them). To add one, write the file and run `python3 -I seats/index.py`.

- `airline`, `type`: the codes, as in `planes/`. Brands that are one count as one (Malta Air is FR).
- `from`, `until`: the days for which a source proves it, so that one plane can have a map for each time. Without them it holds always.
- `tail <tail number>`: only for that plane.
- A flight without a map of its own on that day is shown the nearest of that airline and type, or of a sister type (`SISTERS` in `index.py`), and the app says that it is of a similar plane. `near <airline> <type>` adds one by hand.
- A flight with a seat that is not on its map proves the map wrong: the app then shows it no more for that airline and type.
- `wing 15-22`: the rows between the wings.
- `source`: where it is from. Only what is certain goes in: from the airline itself, or from sources that agree. Leave out what they do not agree on.
- Then the cabin from nose to tail, a line for each row, its groups of seats parted by the aisles: `3-12 ABC DEF`. A seat that is not there is a `-`. `more` after them: more room for the legs, or `more:DEF` for these alone.
- `dark:A` in the same way: a seat at the side that has no window. `exit`: at an emergency exit.
- `class business` (`first`, `premium`, `economy`): what begins there. `deck upper`, `deck main`: another deck begins.
- `exit`: doors on both sides. `wc` and `galley` stand where a group of seats would be, `-` for nothing.

Nearly all are from SeatGuru, which closed in 2025, as Common Crawl or the Internet Archive kept it: each says which. Left out are pages that only speak of some seats, and those with a seat in the wrong place. Only the facts are taken, never its drawings or words: `tools/seats/` does it. A layout written by hand says so (`by hand` in its head), and is then never replaced.
