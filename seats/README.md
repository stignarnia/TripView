# Seat maps

One text file for each layout: `<airline>-<type>.txt`, with `-2` and so on if there are several. The app draws them (`app/src/seats.rs` reads them, `seat_page.rs` shows them). To add one, write the file and run `python3 -I seats/index.py`.

- `airline`, `type`: the codes, as in `planes/`. Brands that are one count as one (Malta Air is FR).
- `from`, `until`: the days for which a source proves it. Without them it holds always.
- `near <airline> <type>`: flights without a map of their own that are shown this one. The app says that it is of a similar plane.
- A flight with a seat that is not on its map proves the map wrong: the app then shows it no more for that airline and type.
- `wing 15-22`: the rows between the wings.
- `source`: where it is from. Only what is certain goes in: from the airline itself, or from sources that agree. Leave out what they do not agree on.
- Then the cabin from nose to tail, a line for each row, its groups of seats parted by the aisles: `3-12 ABC DEF`. A seat that is not there is a `-`. `more` after them: more room for the legs, or `more:DEF` for these alone.
- `exit`: doors on both sides. `wc` and `galley` stand where a group of seats would be, `-` for nothing.

Most are from SeatGuru, which closed in 2025, as the Internet Archive kept it. Only the facts are taken, never its drawings or words.
