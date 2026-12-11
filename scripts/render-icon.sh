#!/bin/sh
# Renders assets/icon/amsil.svg to the PNG sizes next to it (used for the window icon and by
# install-desktop.sh). Run after editing the SVG.
# Requires: google-chrome (or chromium), python3 with Pillow
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
icon="$root/assets/icon"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
chrome=$(command -v google-chrome || command -v chromium || command -v chromium-browser)

printf '<html><body style="margin:0;background:transparent"><img src="file://%s" width="512" height="512" style="display:block"></body></html>' \
    "$icon/amsil.svg" > "$work/icon.html"
"$chrome" --headless=new --disable-gpu --hide-scrollbars --default-background-color=00000000 \
    --window-size=512,512 --screenshot="$work/512.png" "file://$work/icon.html" 2>/dev/null

python3 -I - "$work/512.png" "$icon" <<'PY'
import sys
from PIL import Image
source, out = sys.argv[1], sys.argv[2]
image = Image.open(source).convert("RGBA")
for size in [16, 24, 32, 48, 64, 128, 256, 512]:
    scaled = image if size == 512 else image.resize((size, size), Image.LANCZOS)
    scaled.save(f"{out}/amsil-{size}.png", optimize=True)
PY
echo "Rendered: $icon/amsil-*.png"
