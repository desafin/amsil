#!/bin/sh
# Draws the diagrams of ARCHITECTURE.md: every assets/architecture/*.mmd (Mermaid) becomes an .svg
# next to it. Run it after editing a source: tests/docs.rs fails while a picture is out of date.
# Usage: scripts/render-diagrams.sh
# Requires: Node.js (npx), and Chrome or Chromium. mermaid-cli starts a browser through Puppeteer.
# Where the one Puppeteer downloads cannot start (Ubuntu 23.10 and later block its sandbox), point
# PUPPETEER_EXECUTABLE_PATH at an installed one, for example /usr/bin/google-chrome.
set -eu

# Pinned: another version lays the diagrams out differently. After changing it, look at the
# pictures: the CSS in mermaid.json that widens the line spacing of labels (Mermaid fixes it at 1.1,
# where the tail of a "g" touches the Korean on the next line) relies on this version's class names.
# It enlarges each row's font size, which the row's position is measured in, and shrinks the text
# inside back to size.
mermaid_cli=12.2.0
root=$(cd "$(dirname "$0")/.." && pwd)
dir="$root/assets/architecture"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

for source in "$dir"/*.mmd; do
    name=$(basename "$source" .mmd)
    # Fonts are left out (they make each file several times larger); the viewer's own are used.
    npx -y "@mermaid-js/mermaid-cli@$mermaid_cli" -q -i "$source" -o "$tmp/$name.svg" \
        -c "$dir/mermaid.json" --no-font-embed
    if ! tail -n 1 "$tmp/$name.svg" | grep -q '</svg>[[:space:]]*$'; then
        echo "$name: the drawn file does not end with </svg>" >&2
        exit 1
    fi
    # The source goes into the picture, so the test can tell whether the picture is up to date.
    escaped=$(sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' "$source")
    {
        sed '$ s|</svg>[[:space:]]*$||' "$tmp/$name.svg"
        printf '<metadata>\n%s\n</metadata></svg>\n' "$escaped"
    } > "$dir/$name.svg"
    echo "Drew: assets/architecture/$name.svg"
done
