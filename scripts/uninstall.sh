#!/usr/bin/env bash
# Removes what install.sh installed.
#
#   uninstall.sh [--prefix DIR] [--dry-run]
#
# DIR is the one given to install.sh (default: ~/.local). Your projects, settings, presets, AI
# models and log (~/.config/amsil, ~/.local/share/amsil, ~/.local/state/amsil) are not touched. Saved previews
# (~/.cache/amsil) are not touched either; they are safe to delete.
# --dry-run only prints what would happen.
set -euo pipefail

dry_run=0
prefix="$HOME/.local"
while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run) dry_run=1 ;;
        --prefix)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                echo "uninstall.sh: --prefix needs a directory" >&2
                exit 2
            fi
            prefix="$2"
            shift
            ;;
        --prefix=*) prefix="${1#--prefix=}" ;;
        -h | --help)
            sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "uninstall.sh: unknown option: $1" >&2
            exit 2
            ;;
    esac
    shift
done
case "$prefix" in
    /*) ;;
    *) prefix="$PWD/$prefix" ;;
esac

lib_dir="$prefix/lib/amsil"
bin_dir="$prefix/bin"
apps_dir="$prefix/share/applications"
icons_dir="$prefix/share/icons/hicolor"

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

if [ -d "$lib_dir" ]; then
    run rm -rf -- "$lib_dir"
else
    echo "not installed: $lib_dir"
fi
# Only remove the command if it is our link (not some other program called amsil).
if [ -L "$bin_dir/amsil" ] && [ "$(readlink "$bin_dir/amsil")" = "$lib_dir/amsil" ]; then
    run rm -f -- "$bin_dir/amsil"
elif [ -e "$bin_dir/amsil" ]; then
    echo "left alone: $bin_dir/amsil (not a link made by install.sh)"
fi
for file in "$apps_dir/amsil.desktop" "$icons_dir/scalable/apps/amsil.svg" \
    "$icons_dir"/*/apps/amsil.png; do
    if [ -e "$file" ]; then
        run rm -f -- "$file"
    fi
done

if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$apps_dir" ]; then
    run update-desktop-database -q "$apps_dir"
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -d "$icons_dir" ]; then
    run gtk-update-icon-cache -q -t "$icons_dir" || true
fi

echo "kept: ~/.config/amsil, ~/.local/share/amsil and ~/.local/state/amsil (settings, presets, AI models, log)"
echo "kept: ~/.cache/amsil (saved previews; safe to delete)"
if [ "$dry_run" -eq 1 ]; then
    echo "dry run finished: nothing was changed"
fi
