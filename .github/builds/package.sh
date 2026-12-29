#!/bin/bash
# Puts the programs of one system in a file that a player can download and open.
#
#   package.sh SYSTEM VERSION PROGRAMS OUT
#
# SYSTEM is linux-x86_64, linux-aarch64, windows-x86_64 or macos. PROGRAMS has
# what the build left; for macOS, a folder for each processor. It prints the
# name of the file that it leaves in OUT.
#
# In the packages the programs are called "ferrumland" and "ferrumland-server":
# the names of the crates are only for who compiles the game.
set -euo pipefail

system="$1" version="$2"
programs="$(cd "$3" && pwd)"
mkdir -p "$4"
out="$(cd "$4" && pwd)"
cd "$(dirname "$0")/../.."
here=.github/builds
# In the newest versions of bash, "&" in the new text would mean the old one.
shopt -u patsub_replacement 2>/dev/null || true
name="ferrumland-$version-$system"
work="$(mktemp -d)"
folder="$work/ferrumland-$version"
mkdir "$folder"

# Only what is in the repository, and the real files, not their LFS pointers.
assets() {
    if ! git lfs ls-files | awk '$2 == "-" { missing = 1 } END { exit missing }'; then
        echo "Some LFS files are not here. Run: git lfs pull" >&2
        exit 1
    fi
    git ls-files -z assets | tar --null -T - -cf - | tar -xf - -C "$1"
}

# The texts that go with the programs.
texts() {
    local start="$1" saves="$2" needs="$3" text
    local server="" credits='the file "credits.ron" of the folder "assets"'
    if [ "$system" = macos ]; then
        server=":
/Applications/Ferrumland.app/Contents/MacOS/ferrumland-server"
        credits='the game itself, in Credits'
    fi
    text="$(cat "$here/README.txt")"
    text="${text//@VERSION@/$version}"
    text="${text//@COMMIT@/$(git rev-parse HEAD)}"
    text="${text//@START@/$start}"
    text="${text//@NEEDS@/$needs}"
    text="${text//@SERVER@/$server}"
    text="${text//@CREDITS@/$credits}"
    printf '%s\n' "${text//@SAVES@/$saves}" >"$folder/README.txt"
    cp LICENSE "$folder/LICENSE.txt"
}

fail() {
    echo "$1" >&2
    exit 1
}

# The texts promise systems with these versions, and nothing to install.
check_linux() {
    local program="$1" others limit newest
    others="$(readelf -dW "$program" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' |
        grep -vE '^(ld-linux-.*|lib(c|m|dl|rt|pthread|gcc_s|stdc\+\+|asound|udev)\.so\.[0-9]+)$' || true)"
    [ -z "$others" ] || fail "$program needs more libraries: $others"
    for limit in GLIBC_2.34 GLIBCXX_3.4.30; do
        newest="$(readelf -VW "$program" | { grep -oE "\b${limit%%_*}_[0-9.]+" || true; } |
            cat - <(echo "$limit") | sort -V | tail -1)"
        [ "$newest" = "$limit" ] || fail "$program needs $newest, and the limit is $limit"
    done
}

# Windows does not bring the libraries of Visual C++.
check_windows() {
    local program="$1" all others
    all="$(objdump -p "$program" | sed -n 's/.*DLL Name: //p')"
    [ -n "$all" ] || fail "$program says nothing about its libraries"
    others="$(grep -iE '^(vcruntime|msvc|concrt|ucrt|api-ms-win-crt|dxcompiler|d3dcompiler|vulkan)' <<<"$all" || true)"
    [ -z "$others" ] || fail "$program needs more libraries: $others"
}

case "$system" in
linux-*)
    texts 'Open the program "ferrumland". From a terminal: ./ferrumland' \
        '    ~/.local/share/ferrumland/userdata' \
        ' Keep the folder "assets" next to the
programs. The game also needs these libraries, which most desktops already have:
ALSA, libstdc++, libudev, libxkbcommon, and a Vulkan or OpenGL driver; on X11,
also libX11, libX11-xcb, libXcursor, libXi and libxkbcommon-x11. The server only
needs the certificates of the system (the package "ca-certificates").'
    cp "$programs/THIRD-PARTY-LICENSES.txt" "$folder/"
    install -m 755 "$programs/veloren-voxygen" "$folder/ferrumland"
    install -m 755 "$programs/veloren-server-cli" "$folder/ferrumland-server"
    check_linux "$folder/ferrumland"
    check_linux "$folder/ferrumland-server"
    assets "$folder"
    file="$name.tar.xz"
    XZ_OPT="-T0" tar -C "$work" --owner=0 --group=0 -cJf "$out/$file" "ferrumland-$version"
    ;;
windows-*)
    texts 'Extract the whole .zip file, and then open "ferrumland.exe".

The first time, Windows may say that it protected your PC, because the program
is not signed: choose "More info" and "Run anyway".' \
        '    %APPDATA%\ferrumland\ferrumland\data\userdata' \
        ' Keep the folder "assets" next to the
programs.'
    cp "$programs/THIRD-PARTY-LICENSES.txt" "$folder/"
    cp "$programs/veloren-voxygen.exe" "$folder/ferrumland.exe"
    cp "$programs/veloren-server-cli.exe" "$folder/ferrumland-server.exe"
    check_windows "$folder/ferrumland.exe"
    check_windows "$folder/ferrumland-server.exe"
    # So that Notepad, also an old one, shows the lines.
    sed -i 's/$/\r/' "$folder"/*.txt
    assets "$folder"
    file="$name.zip"
    (cd "$work" && zip -qr -9 "$out/$file" "ferrumland-$version")
    ;;
macos)
    texts 'Drag "Ferrumland" to the folder "Applications", and open it from there.

The first time, macOS says that it could not verify it, because the application
is not signed by a developer registered with Apple. Close that window, go to
System Settings, Privacy & Security, and choose "Open Anyway" at the end.' \
        '    ~/Library/Application Support/org.ferrumland.ferrumland/userdata' ''
    contents="$folder/Ferrumland.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources"
    # One application for the two processors.
    lipo -create "$programs"/*/veloren-voxygen -output "$contents/MacOS/ferrumland"
    lipo -create "$programs"/*/veloren-server-cli -output "$contents/MacOS/ferrumland-server"
    chmod 755 "$contents"/MacOS/*
    lipo -archs "$contents/MacOS/ferrumland" >&2
    # The oldest macOS where both programs open, from the programs themselves.
    oldest="$(otool -arch all -l "$contents"/MacOS/* | awk '$1 == "minos" { print $2 }' | sort -V | tail -1)"
    [ "$oldest" = 11.0 ] || fail "They ask for macOS $oldest, and the texts say 11"
    # macOS wants numbers here. A build without a tag has none.
    number="$version"
    [[ "$number" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || number=0.0.0
    sed -e "s/@NUMBER@/$number/" -e "s/@MACOS@/$oldest/" \
        "$here/Info.plist" >"$contents/Info.plist"
    plutil -lint "$contents/Info.plist" >&2
    cp docs/logo/island.icns "$contents/Resources/ferrumland.icns"
    # Each build writes the list of the two processors.
    cp "$programs/programs-macos-aarch64/THIRD-PARTY-LICENSES.txt" "$folder/"
    cp "$folder"/*.txt "$contents/Resources/"
    assets "$contents/Resources"
    # Signed with no identity. Without this macOS says that the application is
    # damaged, and gives no way to open it.
    codesign --force --sign - "$contents/MacOS/ferrumland-server" >&2
    codesign --force --sign - "$folder/Ferrumland.app" >&2
    codesign --verify --deep --strict "$folder/Ferrumland.app" >&2
    ln -s /Applications "$folder/Applications"
    file="$name.dmg"
    # It sometimes fails with "Resource busy", when macOS is indexing the disk.
    for try in 1 2 3 4 5; do
        hdiutil create -volname "Ferrumland $version" -srcfolder "$folder" -format ULFO -ov "$out/$file" >&2 && break
        [ "$try" != 5 ] || exit 1
        sleep 10
    done
    ;;
*)
    fail "Unknown system: $system"
    ;;
esac

rm -rf "$work"
echo "$file"
