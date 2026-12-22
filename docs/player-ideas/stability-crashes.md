# Player ideas: Stability and crashes

See [README](README.md) for sources and method. Sorted by distinct players.

### Launcher (Airshipper) closes, freezes or goes blank on start with no error (dialog with cause and log path)

Support posts report the launcher closing, freezing or showing a blank window on launch with no error; players ask for a dialog with the cause and log path.

Value: high · Effort: — · Status in the fork: not done · Distinct players: 81

### Crash with "Critical error", panic or crash with no detail; dialog with summary, log path and copy report

Support posts report crashes with "Critical error" or panics without detail; players ask for a dialog with a summary, the log path and a copy-report button.

Value: high · Effort: — · Status in the fork: not done · Distinct players: 35 · Issue: #67

### Black, white or menu-only screen; detect the render failure and offer another backend

Support posts report a black or white screen or only menus visible, and ask to detect the render failure and offer another backend.

Value: high · Effort: — · Status in the fork: unknown · Distinct players: 29 · Issue: #68

### Graphics backend errors (wgpu, DX, Vulkan, no adapter): list backends and fall back to one that works

Support posts report graphics backend errors at start; players ask to list backends and fall back to a working one.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 28 · Issue: #68

### Changing a graphics setting leaves the game unable to start; safe-mode start and "reset graphics"

Support posts report that a graphics setting makes the game unable to start; players ask for a safe-mode start and a reset-graphics option.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 14 · Issue: #68

### Crash entering the world, generating the world or in a city, especially after updating

Support posts report crashes on entering the world, during world generation or in a city, mostly after an update.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 11 · Issue: #71

### Linux crash (Wayland/X11, flatpak, sway, NixOS, glibc): fall back to XWayland and document requirements

Support posts report crashes on Linux across Wayland, X11, flatpak, sway and NixOS; players ask to fall back to XWayland and document requirements.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 11

### Blank or gray textures, skins or NPCs; asset diagnostics and cache cleanup

Support posts report blank or gray textures, skins or NPCs, and ask for asset diagnostics and cache cleanup.

Value: high · Effort: — · Status in the fork: unknown · Distinct players: 10 · Issue: #72

### Antivirus or Windows flags launcher/game as a trojan; sign binaries and publish hashes

Support posts report antivirus or Windows flagging the launcher or game as a trojan; players ask to sign binaries and publish hashes.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 7

### Alt+Tab or minimizing breaks the image or mouse or closes the game; recover the render surface

Support posts report that alt+tab or minimizing breaks the image, the mouse or closes the game.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 6 · Issue: #35

### Keys lost or pressed on their own after alt+tab or a transition (WASD, Ctrl, glider)

Support posts report keys lost or stuck after minimizing, alt+tab or a transition, including WASD, Ctrl and the glider.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 6 · Issue: #35

### macOS: black screen or exit; hide OpenGL and default to Metal

Support posts report macOS black screens or closing at launch; players ask to hide OpenGL and use Metal by default.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 6 · Issue: #68

### Crash on exit or resolution change on X11; GPU OutOfMemory ending in panic

Support posts report a crash on exit or resolution change in X11 and a GPU memory error that ends in a panic.

Value: medium · Effort: S · Status in the fork: unknown · Distinct players: 5

### Audio crash when switching Bluetooth device (rodio panic); recreate the stream

Support posts report an audio panic when changing Bluetooth device; the audio stream should be recreated.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 4 · Issue: #75

### Server-side velocity damage deals random 50-100 fall damage during lag

Players say velocity damage combined with lag spikes kills them while walking on flat roads or on airships.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 3 · Issue: #64

### 7.1 audio with buzzing and static (Razer)

7.1 audio produces buzzing and static.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 2

### Combat and hitbox bugs: sword skills stuck in water; staff hitbox and range

Players report sword skills stuck in water, hitboxes that are too tall vertically, and a staff that must hit its hitbox with no damage outside it.

Value: medium · Effort: S · Status in the fork: not done · Distinct players: 2

### Division by zero when gliding over certain terrain (server crashes)

Support posts report a division by zero when gliding over some terrain that brings the server down.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 2

### Harmless WARN/ERROR log lines that look fatal

Support posts report log warnings and errors that are harmless but look fatal.

Value: medium · Effort: S · Status in the fork: unknown · Distinct players: 2

### Logged-out player models stay visible

Client misses entity deletion.

Value: medium · Effort: M · Status in the fork: unknown · Distinct players: 2

### No sound or odd audio

Missing audio, macOS.

Value: medium · Effort: M · Status in the fork: unknown · Distinct players: 2

### World or town: smooth terrain under buildings; walls that merge with the roof

Players report terrain under buildings and walls that fuse with roofs and ask to smooth them.

Value: low · Effort: M · Status in the fork: not done · Distinct players: 2

### /location command can lag the whole server

Switching rapidly through all /location teleports lags the entire server.

Value: medium · Effort: S · Status in the fork: unknown · Distinct players: 1

### Abrupt disconnect on server update without warning

Players are disconnected on a server update with no notice.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Crafting items vanish after equipping

Crafted items disappear after equipping.

Value: high · Effort: M · Status in the fork: unknown · Distinct players: 1

### Fatal fall (damage 100 to 0) after troll knockback against a wall

Troll knockback against a wall causes lethal fall damage.

Value: medium · Effort: S · Status in the fork: unknown · Distinct players: 1 · Issue: #64

### Game crashed after being left idle

A player had a crash after leaving the game idle and wants to reproduce it.

Value: low · Effort: M · Status in the fork: unknown · Distinct players: 1

### Gathering while riding a mount

Possible to gather without stopping.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Golems stuck half inside terrain with loot underneath

Golems get stuck in terrain with their loot underneath.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Group chat broken after an update

Group chat stopped working after an update.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Items vanish and flicker when picked up

Items disappear and flicker when picked up.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Missing asset on entering the official world (panic); validate assets in CI

Support posts report a panic from a missing asset when entering the official world; assets should be validated in CI.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 1

### Overflow on reconnect: huge coins or XP break the game

Reconnecting can produce enormous coin or XP values that break the game.

Value: high · Effort: S · Status in the fork: unknown · Distinct players: 1

### Players exploit client-side physics to fly and jump high

Some clients fly and one-shot everything.

Value: medium · Effort: L · Status in the fork: unknown · Distinct players: 1

### Resources and blocks desynchronised between clients

Different clients see different ores and blocks in the same place.

Value: high · Effort: L · Status in the fork: unknown · Distinct players: 1

### Server blocks or events break (cursekeeper, mob outside the world)

Server-side blocks or events break.

Value: medium · Effort: M · Status in the fork: unknown · Distinct players: 1

### Skills bug out after lag

Defence buff stuck greyed.

Value: low · Effort: M · Status in the fork: unknown · Distinct players: 1

### Stunned adlets t-pose before aggro

A player reports enemies stunned before aggro stand in a t-pose.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1

### Water splash audio keeps playing on land after mounting in water

Mounted-in-water splash sounds continue when running on land until dismounting.

Value: low · Effort: S · Status in the fork: unknown · Distinct players: 1
