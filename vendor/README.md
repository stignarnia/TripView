# Libraries we had to change

Copies of other people's libraries, because the newest releases do not work together yet.
The commit that added this folder holds them unchanged; `git log -p vendor/` shows every change since.
Left out: their examples, tests, benchmarks, websites and iOS code.

| Folder | From | Why it is here |
|---|---|---|
| `gpui-maps` | github.com/swatmobility/gpui-maps, commit 2d1b20b (0.9.2) | moved to gpui 0.3.0 and wgpu 31; draws on GPUI's own device; no compass of its own |
| `glyphon` | crates.io 0.12.0 | moved to wgpu 31 |
| `gpui_renderer_wgpu` | crates.io 0.3.0 | shares its device and shows the map under the interface |
| `gpui-mobile` | github.com/itsbalamurali/gpui-mobile, commit a6d4262 | tells the app where each finger is |

When a new release supports our gpui version, drop the copy or carry the change over.
