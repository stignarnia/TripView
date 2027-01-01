#!/usr/bin/env bash
# Packs TripView for any Linux: one file, target/TripView-<version>-x86_64.AppImage, with the pictures in it. `.github/workflows/release.yml` runs this.
# It runs on systems as old as the one it is built on, or newer. --dev: with the quick build, to try it.
set -euo pipefail

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
profile=linux-release
case ${1-} in "") ;; --dev) profile=linux-dev ;; *) echo "Usage: app/linux/appimage.sh [--dev]" >&2; exit 2 ;; esac
[ "$(uname -m)" = x86_64 ] || { echo "appimage.sh: this is only for x86_64" >&2; exit 1; }
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)
tools=$here/target/tools inside=$here/target/appimage out=$here/target/TripView-$version-x86_64.AppImage

# Of one version each, and nothing else than what was looked at.
fetch() {
    local file=$tools/$1
    echo "$3  $file" | sha256sum --check --status 2>/dev/null && return
    mkdir -p "$tools"
    curl --fail --location --silent --show-error --retry 3 --output "$file" "https://github.com/AppImage/$2"
    echo "$3  $file" | sha256sum --check --quiet
    chmod +x "$file"
}
fetch appimagetool appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch runtime type2-runtime/releases/download/20251108/runtime-x86_64 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

(cd "$here/app" && cargo build --locked --profile "$profile" --bin tripview --target-dir "$here/target")

rm -rf "$inside"
mkdir -p "$inside"
install -m 755 "$here/target/$profile/tripview" "$inside/AppRun"
install -m 644 "$here/app/linux/tripview.desktop" "$here/app/linux/tripview.svg" "$here/LICENSE" "$inside/"
ln -s tripview.svg "$inside/.DirIcon"
# The same files as in the package for Android.
for folder in planes logos seats; do
    mkdir "$inside/$folder"
    find "$here/$folder" -maxdepth 1 -type f \( -name '*.txt' -o -name '*.svg' -o -name '*.png' -o -name '*.webp' -o -name index.json -o -name LICENSE \) -exec cp -t "$inside/$folder" {} +
done
# Where there is no FUSE, as in a container, the tool unpacks itself.
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tools/appimagetool" --no-appstream --runtime-file "$tools/runtime" "$inside" "$out"
echo "$out"
