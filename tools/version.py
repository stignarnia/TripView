"""python3 -I tools/version.py v1.2.3: gives everything that version, in Cargo.toml and Cargo.lock. The workflows do it with the tag before they build, so nobody has to."""
import pathlib, re, sys
R = pathlib.Path(__file__).resolve().parent.parent
tag = re.fullmatch(r"v((?:0|[1-9]\d{0,2})(?:\.(?:0|[1-9]\d{0,2})){2})", sys.argv[1] if len(sys.argv) == 2 else "")
if not tag: sys.exit("version.py: a version is v1.2.3, each number below 1000")
for name, what, times in (("Cargo.toml", r'(\[workspace\.package\]\nversion = ")[^"]+', 1), ("Cargo.lock", r'(name = "tripview(?:-core)?"\nversion = ")[^"]+', 2)):
    text, n = re.subn(what, lambda m: m[1] + tag[1], (R / name).read_text())
    if n != times: sys.exit(f"version.py: {name} is not as expected")
    (R / name).write_text(text)
