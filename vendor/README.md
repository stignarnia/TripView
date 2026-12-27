# Libraries we had to change

Copies of other people's libraries, because the newest releases do not work together yet.
The commit that added this folder holds them unchanged; `git log -p vendor/` shows every change since.
Left out: their examples, tests, benchmarks, websites and iOS code.

| Folder | From | Licence we use | Why it is here |
|---|---|---|---|
| `gpui-maps` | github.com/swatmobility/gpui-maps, commit 2d1b20b (0.9.2) | MIT | moved to gpui 0.3.0 and wgpu 31; draws on GPUI's own device; no compass of its own |
| `gpui_renderer_wgpu` | crates.io 0.3.0 | Apache-2.0 | shares its device and shows the map under the interface |
| `pdf-extract` | crates.io 0.12.1 | MIT | it read the widths of letters given as a range wrongly, which put spaces inside words and numbers; moved to the newest `lopdf` |
| `gpui-mobile` | github.com/itsbalamurali/gpui-mobile, commit a6d4262 | Apache-2.0, not its GPL option | tells the app where each finger is; keeps passwords for real |

Files changed in the Apache-2.0 ones say so at the top, as that licence asks: keep doing it.
Keep every licence file. `gpui-maps/NOTICE` and `ATTRIBUTION.md` list what it contains itself.

When a new release supports our gpui version, drop the copy or carry the change over.
What needs no change of ours is not here: `glyphon` comes from its own repository, at the commit that moved to wgpu 31, until a release has it.
