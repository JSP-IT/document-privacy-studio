#!/usr/bin/env bash
# Takes the pictures of the README in both languages from a Linux package of the app and the demo documents.
#   scripts/screenshots.sh document-privacy-studio-0.3.0-linux-x64.deb
# Needs Docker. The app runs in a container without a network, on a screen of its own in memory. English goes to
# docs/screenshots/ and Finnish to docs/screenshots/fi/.
set -euo pipefail
deb=$(realpath "${1:?Give the .deb package of the app}")
cd "$(dirname "$0")/.."
image=document-privacy-studio-screenshots
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$deb" "$work/app.deb"
cat > "$work/Dockerfile" <<'EOF'
FROM ubuntu:24.04
COPY app.deb /tmp/
RUN apt-get update && apt-get install -y --no-install-recommends /tmp/app.deb xvfb xdotool openbox imagemagick locales \
      fonts-noto-core fonts-noto-mono adwaita-icon-theme \
 && locale-gen en_GB.UTF-8 fi_FI.UTF-8 && rm -rf /var/lib/apt/lists/*
EOF
docker build -q -t "$image" "$work" >/dev/null

cat > "$work/take.sh" <<'EOF'
#!/bin/bash
# take.sh <locale> <folder>
set -euo pipefail
export HOME=/tmp/home LANG=$1 LC_ALL=$1 DISPLAY=:7 GDK_SCALE=2
out=$2
# The folder that is inspected is the home folder: the programs keep their own files elsewhere.
export XDG_CONFIG_HOME=/tmp/xdg/config XDG_CACHE_HOME=/tmp/xdg/cache XDG_DATA_HOME=/tmp/xdg/data XDG_STATE_HOME=/tmp/xdg/state
mkdir -p "$HOME" "$XDG_CONFIG_HOME/openbox"
# Windows without a frame: the pictures show the app, not the desktop.
cat > "$XDG_CONFIG_HOME/openbox/rc.xml" <<'XML'
<openbox_config xmlns="http://openbox.org/3.4/rc"><applications><application class="*"><decor>no</decor></application></applications></openbox_config>
XML
Xvfb :7 -screen 0 2400x2000x24 >/dev/null 2>&1 &
sleep 1
openbox >/dev/null 2>&1 &
# picture <name> <document, or - for the whole folder> <width> <height> [how many times Page Down]
picture() {
  local arguments=("/documents/$2") app window
  if [ "$2" = - ]; then arguments=(); fi
  document-privacy-studio "${arguments[@]}" >/tmp/log 2>&1 &
  app=$!
  window=$(timeout 30 xdotool search --sync --onlyvisible --name 'Document Privacy Studio' | tail -1)
  xdotool windowsize --sync "$window" "$3" "$4" || true
  sleep 6
  if [ "$2" = - ]; then
    # The third button after the name of the app. In the window for choosing a folder Alt+Home goes to the home folder.
    cp /documents/* "$HOME/"
    xdotool mousemove --window "$window" 200 50 click 1
    for _ in 1 2 3; do xdotool key Tab; sleep 0.3; done
    xdotool key Return
    sleep 3
    xdotool key alt+Home
    sleep 2
    xdotool key Return
    sleep 5
  fi
  if [ "${5:-0}" -gt 0 ]; then
    xdotool mousemove --window "$window" $(($3 / 2)) $(($4 * 2 / 3)) click 1
    for _ in $(seq "$5"); do xdotool key Next; sleep 0.6; done
  fi
  xdotool mousemove 2399 1999
  sleep 1
  import -window "$window" -strip "$out/$1.png"
  kill "$app"; wait "$app" 2>/dev/null || true
  # The next picture must not find the window of this one.
  while xdotool search --onlyvisible --name 'Document Privacy Studio' >/dev/null 2>&1; do sleep 0.2; done
}
picture overview demo.docx 2200 1560
picture findings demo.docx 2200 1560 5
picture narrow-window demo.odt 1040 1640
picture pdf demo.pdf 2200 1560 3
picture folder - 2200 1560
EOF
mkdir -p docs/screenshots/fi
take() {
  mkdir -m 777 "$work/$1"
  docker run --rm --init --network none --shm-size 512m --user 1000:1000 \
    -v "$work/take.sh:/take.sh:ro" -v "$PWD/examples/documents:/documents:ro" -v "$work/$1:/out" "$image" bash /take.sh "$1" /out
  cp "$work/$1"/*.png "$2"
}
take en_GB.UTF-8 docs/screenshots & english=$!
take fi_FI.UTF-8 docs/screenshots/fi
wait "$english"
