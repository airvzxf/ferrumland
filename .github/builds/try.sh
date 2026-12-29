#!/bin/bash
# Opens a package as a player would, on a machine that has nothing of ours: the
# game has to reach its main menu, and the server has to accept players.
#
#   try.sh PACKAGE OUT
#
# OUT gets the logs and a picture of the screen. The machine may have no
# graphics card: then the processor draws, and slowly.
set -euo pipefail

# The packages write in the data folder of the user, with the real saves.
if [ "${CI:-}" != true ]; then
    echo "Only for the machines of the CI: it would touch your own saves." >&2
    exit 1
fi

package="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
mkdir -p "$2"
out="$(cd "$2" && pwd)"
place="$(mktemp -d)"
cd "$place"

case "$package" in
*.tar.xz)
    tar -xf "$package"
    programs="$(echo "$place"/ferrumland-*)"
    saves="$HOME/.local/share/ferrumland/userdata"
    ;;
*.zip)
    # With the program that Windows itself uses.
    powershell -NoProfile -Command "Expand-Archive -Path '$(cygpath -w "$package")' -DestinationPath '$(cygpath -w "$place")'"
    programs="$(echo "$place"/ferrumland-*)"
    saves="$(cygpath "$APPDATA")/ferrumland/ferrumland/data/userdata"
    ;;
*.dmg)
    hdiutil attach -readonly -nobrowse -mountpoint "$place/disk" "$package"
    cp -R "$place/disk/Ferrumland.app" "$place/"
    hdiutil detach "$place/disk" || true
    codesign --verify --deep --strict "$place/Ferrumland.app"
    programs="$place/Ferrumland.app/Contents/MacOS"
    saves="$HOME/Library/Application Support/org.ferrumland.ferrumland/userdata"
    ;;
esac
ls -l "$programs"

picture() {
    case "$(uname -s)" in
    Darwin) screencapture -x "$1" ;;
    Linux) import -window root "$1" ;;
    *)
        powershell -NoProfile -Command "
            Add-Type -AssemblyName System.Windows.Forms, System.Drawing
            \$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
            \$image = New-Object System.Drawing.Bitmap \$area.Width, \$area.Height
            [System.Drawing.Graphics]::FromImage(\$image).CopyFromScreen(0, 0, 0, 0, \$image.Size)
            \$image.Save('$(cygpath -w "$1")')"
        ;;
    esac
}

# Waits until a program says something in its log, and fails if it ends before.
wait_for() {
    local what="$1" log="$2" pid="$3" seconds="$4"
    until grep -q "$what" "$log"; do
        if ! kill -0 "$pid" 2>/dev/null || grep -q 'panicked at' "$log" || [ "$((seconds -= 2))" -lt 0 ]; then
            echo "It did not say \"$what\". The end of its log:"
            tail -n 40 "$log"
            return 1
        fi
        sleep 2
    done
}

failed=0

echo "== The game"
RUST_LOG=veloren_voxygen::run=debug NO_COLOR=1 "$programs/ferrumland" >"$out/game.log" 2>&1 &
game=$!
if wait_for 'Started game with state' "$out/game.log" "$game" 180; then
    # It keeps preparing things after it shows the menu.
    sleep 45
    if kill -0 "$game" 2>/dev/null && ! grep -q 'panicked at' "$out/game.log"; then
        echo "The game reached its main menu."
    else
        echo "The game closed by itself. The end of its log:"
        tail -n 40 "$out/game.log"
        failed=1
    fi
else
    failed=1
fi
picture "$out/screen.png" || echo "No picture of the screen."
kill "$game" 2>/dev/null || true
wait "$game" 2>/dev/null || true
grep -m 1 'selected graphics device' "$out/game.log" | cut -c 1-200 || true
if [ ! -d "$saves/voxygen" ]; then
    echo "The saves are not where README.txt says: $saves"
    failed=1
fi

echo "== The server"
NO_COLOR=1 "$programs/ferrumland-server" --non-interactive --no-auth >"$out/server.log" 2>&1 &
server=$!
if wait_for 'Server is ready to accept connections' "$out/server.log" "$server" 600; then
    echo "The server is ready."
else
    failed=1
fi
kill "$server" 2>/dev/null || true
wait "$server" 2>/dev/null || true

exit "$failed"
