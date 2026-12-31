"""python3 -I web/build.py [dev] [folder]: the page for shared trips, ready to be put online, into target/page/ or that folder. It is TripView itself (app/src/web.rs), with the pictures of planes and logos beside it.
Needs the target wasm32-unknown-unknown (rustup), and fetches wasm-bindgen of the version in Cargo.lock into target/tools/. `dev` is for trying things: only what was changed is built again, and the program is larger. To try it: python3 -I -m http.server --bind 127.0.0.1 in there."""
import gzip, json, pathlib, re, shutil, subprocess, sys
args = sys.argv[1:]; DEV = "dev" in args[:1]; HOW = "web-dev" if DEV else "web-release"; args = args[DEV:]
R = pathlib.Path(__file__).resolve().parent.parent; TO = pathlib.Path(args[0] if args else R / "target/page").resolve(); TOOLS = R / "target/tools"
def run(*a): subprocess.run([str(x) for x in a], cwd=R, check=True)
version = re.search(r'name = "wasm-bindgen"\nversion = "([^"]+)"', (R / "Cargo.lock").read_text()).group(1); bind = TOOLS / "bin/wasm-bindgen"
if not bind.exists() or version not in subprocess.run([bind, "--version"], capture_output=True, text=True).stdout: run("cargo", "install", "--root", TOOLS, "wasm-bindgen-cli", "--version", version, "--locked")
run("cargo", "build", "--locked", "-p", "tripview", "--lib", "--profile", HOW, "--target", "wasm32-unknown-unknown")
if TO.exists(): shutil.rmtree(TO)
TO.mkdir(parents=True)
run(bind, "--target", "web", "--no-typescript", "--out-dir", TO, "--out-name", "tripview", R / "target/wasm32-unknown-unknown" / HOW / "tripview.wasm")
for f in ("index.html", "start.js"): shutil.copy(R / "web" / f, TO)
icon = (R / "app/linux/tripview.svg").read_text(); (TO / "icon.svg").write_text(icon)
# While it loads: the plane goes round the planet, in front of it and then behind, as `planet` in app/src/frame.rs draws it.
def plane(front): return f'''<g transform="translate(18 18) rotate(-24.06)" visibility="hidden"><set attributeName="visibility" to="visible" begin="0s"/>
<path fill="#ff8a00" d="M6.5 0L1.5 1.3L-2 5.5L-3.2 5.5L-1.2 1.2L-4 1L-5.2 2.6L-6 2.6L-5.2 0L-6 -2.6L-5.2 -2.6L-4 -1L-1.2 -1.2L-3.2 -5.5L-2 -5.5L1.5 -1.3z">
<animateMotion dur="2.4s" repeatCount="indefinite" rotate="auto" path="M15 0A15 5 0 0 1 -15 0A15 5 0 0 1 15 0"/>
<animate attributeName="opacity" dur="2.4s" repeatCount="indefinite" calcMode="discrete" keyTimes="0;.5" values="{"1;0" if front else "0;1"}"/></path></g>'''
(TO / "loading.svg").write_text(re.sub(r'<path fill="#ff8a00"[^>]*/>', lambda _: plane(False), icon).replace("</svg>", plane(True) + "</svg>"))
names = []
for folder, ends in (("planes", (".svg", "index.json", "LICENSE")), ("logos", (".png", "LICENSE"))):
    (TO / folder).mkdir()
    for f in sorted((R / folder).iterdir()):
        if f.name.endswith(ends): shutil.copy(f, TO / folder); names.append(f"{folder}/{f.name}")
(TO / "files.json").write_text(json.dumps(names))
v = json.loads(gzip.decompress((R / "app/src/licences.json.gz").read_bytes()))
(TO / "licences.txt").write_text((R / "LICENSE").read_text() + "\n\nThe libraries in it:\n\n" + "".join(f"{n} {ver} ({lic}) {where}: {', '.join(f'text {i + 1}' for i in texts)}\n" for n, ver, lic, where, texts in v["libraries"]) + "".join(f"\n\n===== text {i + 1} =====\n{t}\n" for i, t in enumerate(v["texts"])) + "\n\n===== the letters, Inter =====\n" + (R / "app/fonts/LICENSE.txt").read_text())
print("the program:", (TO / "tripview_bg.wasm").stat().st_size, "bytes; all:", sum(f.stat().st_size for f in TO.rglob("*") if f.is_file()))
