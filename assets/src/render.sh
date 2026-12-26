#!/usr/bin/env bash
# Rebuilds assets/banner.webp (README) and assets/social-preview.png (repository settings, Social preview)
# from art.html. Needs Chromium or Chrome, ImageMagick and network access for the fonts.
set -euo pipefail
cd "$(dirname "$0")"
browser=${CHROME:-$(command -v chromium || command -v google-chrome-stable || command -v google-chrome)}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# Headless Chrome paints a viewport shorter than its window, so shoot a taller one and crop.
shoot() { # <hash> <height> <scale> <png>
	timeout 40 "$browser" --headless --disable-gpu --hide-scrollbars --allow-file-access-from-files \
		--user-data-dir="$tmp/profile-$2" --force-device-scale-factor="$3" --window-size="1280,$(($2 + 200))" \
		--virtual-time-budget=8000 --screenshot="$4" "file://$PWD/art.html#$1" 2> /dev/null
}

shoot banner 440 2 "$tmp/banner.png" &
banner=$!
shoot social 640 1 "$tmp/social.png" &
social=$!
wait "$banner"
wait "$social"
magick "$tmp/banner.png" -crop 2560x880+0+0 +repage -quality 90 ../banner.webp
magick "$tmp/social.png" -crop 1280x640+0+0 +repage -strip ../social-preview.png
