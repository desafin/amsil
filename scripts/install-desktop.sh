#!/bin/sh
# Adds Amsil to the desktop's application menu with its icon, for the current user only.
# Run it from the unpacked release bundle; the menu entry starts the `amsil` next to this script,
# so run it again if you move the folder.
# Usage: ./install-desktop.sh            add (or update) the menu entry
#        ./install-desktop.sh --remove   remove it again
set -eu

here=$(cd "$(dirname "$0")" && pwd)
data="${XDG_DATA_HOME:-$HOME/.local/share}"
desktop="$data/applications/amsil.desktop"
icons="$data/icons/hicolor"
sizes="16 24 32 48 64 128 256 512"

refresh() {
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q "$data/applications" || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$icons" || true
}

if [ "${1:-}" = "--remove" ]; then
    rm -f "$desktop" "$icons/scalable/apps/amsil.svg"
    for size in $sizes; do
        rm -f "$icons/${size}x${size}/apps/amsil.png"
    done
    refresh
    echo "Removed the Amsil menu entry."
    exit 0
fi

if [ ! -x "$here/amsil" ] || [ ! -d "$here/assets/icon" ]; then
    echo "Run this from the unpacked release bundle (next to the amsil program)." >&2
    exit 1
fi

for size in $sizes; do
    mkdir -p "$icons/${size}x${size}/apps"
    cp "$here/assets/icon/amsil-$size.png" "$icons/${size}x${size}/apps/amsil.png"
done
mkdir -p "$icons/scalable/apps" "$data/applications"
cp "$here/assets/icon/amsil.svg" "$icons/scalable/apps/amsil.svg"

# Exec needs the path quoted when it contains spaces.
cat > "$desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Amsil
Name[ko]=암실
GenericName=RAW Photo Developer
GenericName[ko]=RAW 사진 현상
Comment=Edit RAW photos in batches and export them as small HEIF files
Comment[ko]=RAW 사진을 한꺼번에 보정해 용량이 작은 HEIF로 내보냅니다
Exec="$here/amsil"
Icon=amsil
Terminal=false
Categories=Graphics;Photography;
StartupWMClass=amsil
EOF
refresh
echo "Added Amsil to the application menu ($desktop)."
