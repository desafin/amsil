#!/usr/bin/env bash
# Installs Amsil for the current user: the program with its libraries, an `amsil` command, the
# application menu entry and the icon.
#
#   install.sh [--prefix DIR] [--dry-run]
#
# From an unpacked release bundle (amsil-<version>/install.sh) it installs the bundled program;
# from the source tree (scripts/install.sh) it builds the release program first.
# Files go to DIR/lib/amsil (program and libraries), DIR/bin/amsil (a link to it),
# DIR/share/applications and DIR/share/icons (default DIR: ~/.local). Run it again to update.
# --dry-run only prints what would happen and changes nothing (the build is skipped too).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"

dry_run=0
prefix="$HOME/.local"
while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run) dry_run=1 ;;
        --prefix)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                echo "install.sh: --prefix needs a directory" >&2
                exit 2
            fi
            prefix="$2"
            shift
            ;;
        --prefix=*) prefix="${1#--prefix=}" ;;
        -h | --help)
            sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "install.sh: unknown option: $1" >&2
            exit 2
            ;;
    esac
    shift
done
case "$prefix" in
    /*) ;;
    *) prefix="$PWD/$prefix" ;;
esac

# A release bundle has the program, its libraries and the icons next to this script.
if [ -x "$here/amsil" ] && [ -d "$here/assets/icon" ]; then
    bundle=1
    from="$here"
    icons_from="$here/assets/icon"
else
    bundle=0
    root="$(cd "$here/.." && pwd)"
    from="${CARGO_TARGET_DIR:-$root/target}/release"
    icons_from="$root/assets/icon"
fi

lib_dir="$prefix/lib/amsil"
bin_dir="$prefix/bin"
apps_dir="$prefix/share/applications"
icons_dir="$prefix/share/icons/hicolor"
sizes="16 24 32 48 64 128 256 512"

# Prints the command in dry-run mode, runs it otherwise.
run() {
    if [ "$dry_run" -eq 1 ]; then
        printf 'would run:'
        printf ' %q' "$@"
        printf '\n'
    else
        "$@"
    fi
}

if [ "$dry_run" -eq 1 ]; then
    echo "dry run: nothing will be changed"
fi
if [ "$bundle" -eq 1 ]; then
    echo "installing the bundled program from $here"
elif [ "$dry_run" -eq 1 ]; then
    echo "would run: cargo build --release --locked (skipped in a dry run)"
else
    (cd "$root" && cargo build --release --locked)
fi
if [ "$dry_run" -eq 0 ] && [ ! -x "$from/amsil" ]; then
    echo "install.sh: $from/amsil is missing" >&2
    exit 1
fi

# The program finds its libraries next to itself (RPATH $ORIGIN), so they are installed together.
# The `amsil` in bin is a link: the loader follows it back to lib/amsil.
libraries=()
for file in "$from"/*.so "$from"/*.so.*; do
    [ -f "$file" ] && libraries+=("$file")
done

# Start from an empty folder so libraries from an older version don't linger.
run rm -rf -- "$lib_dir"
run install -d "$lib_dir" "$bin_dir" "$apps_dir" "$icons_dir/scalable/apps"
run install -m 755 "$from/amsil" "$lib_dir/amsil"
for file in ${libraries[@]+"${libraries[@]}"}; do
    run install -m 644 "$file" "$lib_dir/$(basename "$file")"
done
run ln -sfn "$lib_dir/amsil" "$bin_dir/amsil"

for size in $sizes; do
    run install -d "$icons_dir/${size}x${size}/apps"
    run install -m 644 "$icons_from/amsil-$size.png" "$icons_dir/${size}x${size}/apps/amsil.png"
done
run install -m 644 "$icons_from/amsil.svg" "$icons_dir/scalable/apps/amsil.svg"

# Desktop Entry Exec quoting: double quotes, with `"`, `` ` ``, `$` and `\` escaped.
quoted="$(printf '%s' "$bin_dir/amsil" | sed 's/[\\"`$]/\\\\&/g')"
entry="[Desktop Entry]
Type=Application
Name=Amsil
Name[ko]=암실
GenericName=RAW Photo Developer
GenericName[ko]=RAW 사진 현상
Comment=Edit RAW photos in batches and export them as small HEIF files or JPEG
Comment[ko]=RAW 사진을 한꺼번에 보정해 용량이 작은 HEIF나 JPEG로 내보냅니다
Exec=\"$quoted\"
Icon=amsil
Terminal=false
Categories=Graphics;Photography;
StartupWMClass=amsil"
if [ "$dry_run" -eq 1 ]; then
    echo "would write: $apps_dir/amsil.desktop (Exec=\"$quoted\")"
else
    printf '%s\n' "$entry" >"$apps_dir/amsil.desktop"
fi

if command -v update-desktop-database >/dev/null 2>&1; then
    run update-desktop-database -q "$apps_dir"
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    run gtk-update-icon-cache -q -t "$icons_dir" || true
fi

case ":$PATH:" in
    *":$bin_dir:"*) ;;
    *) echo "note: $bin_dir is not in PATH; start Amsil from the menu or run $bin_dir/amsil" >&2 ;;
esac
echo "AI models are separate: run fetch-models.sh once (they go to ~/.local/share/amsil/models)"
if [ "$dry_run" -eq 1 ]; then
    echo "dry run finished: nothing was changed"
else
    echo "installed Amsil to $lib_dir (command: $bin_dir/amsil)"
fi
