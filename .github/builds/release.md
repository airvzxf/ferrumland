<!-- The notes of a release. The workflow fills @VERSION@ and @COMMIT@, and the
     owner writes what is new before publishing it. -->

(What is new.)

## Download

| System | File |
|--------|------|
| Windows 10 or later | `ferrumland-@VERSION@-windows-x86_64.zip` |
| macOS 11 or later, Apple silicon and Intel | `ferrumland-@VERSION@-macos.dmg` |
| Linux, x86_64 | `ferrumland-@VERSION@-linux-x86_64.tar.xz` |
| Linux, aarch64 | `ferrumland-@VERSION@-linux-aarch64.tar.xz` |

**Windows:** extract the whole `.zip` and open `ferrumland.exe`. The first time,
Windows may say that it protected your PC, because the program is not signed:
choose "More info" and "Run anyway".

**macOS:** open the `.dmg`, drag Ferrumland to Applications and open it from
there. The first time, macOS says that it could not verify it, because the
application is not signed by a developer registered with Apple. Close that
window, go to System Settings → Privacy & Security, and choose "Open Anyway".

**Linux:** extract the file and open `ferrumland`. It needs glibc 2.34 or later:
Debian 12, Ubuntu 22.04, Fedora 35 and anything newer. It also uses ALSA,
libstdc++, libudev, libxkbcommon, and a Vulkan or OpenGL driver; on X11, also
libX11, libX11-xcb, libXcursor, libXi and libxkbcommon-x11. Most desktops
already have them.

`SHA256SUMS.txt` has the checksums. Every file includes the license, the credits
and a program to start your own server.

Built by [GitHub Actions](https://github.com/airvzxf/ferrumland/actions/workflows/builds.yml)
from commit @COMMIT@. Based on [Veloren](https://veloren.net), made by its
community; this is not an official Veloren project.
