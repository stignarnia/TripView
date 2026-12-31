#!/usr/bin/env bash
# Builds TripView and puts it in the menu, for this user. The program stays in this folder, with the data beside it:
# only the menu entry, which also opens tripview:// links, and the icon go outside, into ~/.local/share.
set -euo pipefail

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
program=$here/tripview
share=${XDG_DATA_HOME:-$HOME/.local/share}
entry=$share/applications/tripview.desktop
icon=$share/icons/hicolor/scalable/apps/tripview.svg

usage() {
    cat <<END
Usage: ./install.sh [--dev | --uninstall]

Without options: builds TripView and adds it to the menu. Run it again to update.
  --dev         the same with the quick build, to try changes
  --uninstall   removes the program, menu entry and icon. Your trips stay.
  -h, --help    shows this
END
}
die() { echo "install.sh: $*" >&2; exit 1; }

# Tells the desktop, where it has these. Without them it finds out by itself, later.
refresh() {
    if command -v update-desktop-database >/dev/null && [ -d "$share/applications" ]; then update-desktop-database -q "$share/applications" || true; fi
    if command -v kbuildsycoca6 >/dev/null; then kbuildsycoca6 >/dev/null 2>&1 || true; fi
}

install_it() {
    local profile=$1
    command -v cargo >/dev/null || die "Rust is missing. Install it from https://rustup.rs"
    # These mean something else in a menu entry.
    case $here in *[\"\`\$\\%]*) die "the path of this folder must not contain \" \` \$ \\ or %: $here" ;; esac

    echo "Building TripView. The first time takes several minutes."
    (cd "$here/app" && cargo build --locked --profile "$profile" --bin tripview --target-dir "$here/target")
    # `install` puts a new file in place of the old one, so it works while TripView is open.
    install -m 755 "$here/target/$profile/tripview" "$program"
    install -Dm 644 "$here/app/linux/tripview.svg" "$icon"
    mkdir -p "${entry%/*}"
    while IFS= read -r line; do
        case $line in Exec=*) line="Exec=\"$program\" %u" ;; esac
        printf '%s\n' "$line"
    done < "$here/app/linux/tripview.desktop" > "$entry"
    refresh
    echo "TripView is installed: open it from the menu. Keep this folder, the program and your trips are in it: $here"
    echo "If you move it, run install.sh again."
}

uninstall_it() {
    rm -f -- "$program" "$entry" "$icon"
    refresh
    echo "TripView is uninstalled."
    if [ -d "$here/data" ]; then echo "Your trips are still in $here/data"; fi
}

[ $# -le 1 ] || { usage >&2; exit 2; }
case ${1-} in
    -h | --help) usage; exit ;;
    "" | --dev | --uninstall) ;;
    *) usage >&2; exit 2 ;;
esac
[ "$(id -u)" != 0 ] || die "run it as yourself, without sudo"
[ "$(uname -s)" = Linux ] || die "this is for Linux. For Android see CLAUDE.md"
case ${1-} in
    --uninstall) uninstall_it ;;
    --dev) install_it linux-dev ;;
    *) install_it linux-release ;;
esac
