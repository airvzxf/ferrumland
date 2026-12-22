# Player ideas

What players of Veloren asked for and reported on its official Discord server,
between 2023-02-08 and 2026-12-04. This is the source for the issues labelled
`source:discord`.

Only the ideas are kept here, written in our own words. Names, messages and
links to them are left out on purpose: they belong to the people who wrote
them. Thank you to all of them.

## Method

1. The posts and messages were read in full and grouped into ideas, one per
   request or problem. The same request in other words counts as one idea.
2. **Distinct players** counts different accounts. Regular developers and
   contributors of Veloren are left out.
3. **Value** and **Effort** (`S`, `M`, `L`) are estimates for this project.
   **Status in the fork** is `done`, `partial`, `not done` or `unknown`. It
   was set by topic and is not checked in the code.
4. Ideas with 3 or more distinct players that can be fixed in game code got an
   issue. Support topics that depend on Veloren's own services (launcher,
   official servers, accounts, building from source, hosting) stay here only.

## Categories

| Category | Ideas |
|---|---|
| [UI and UX](ui-ux.md) | 87 |
| [Combat, pets and NPC AI](combat.md) | 174 |
| [Economy and trading](economy-trading.md) | 56 |
| [Social and chat](social-chat.md) | 46 |
| [World and map](world-map.md) | 88 |
| [Performance](performance.md) | 22 |
| [Stability and crashes](stability-crashes.md) | 39 |
| [Install, launcher and connection](install-launcher-connection.md) | 32 |
| [Accounts](accounts.md) | 10 |
| [Accessibility and controls](accessibility-controls.md) | 28 |
| [Other (crafting, progression, graphics, audio)](other.md) | 69 |
| [Discarded](discarded.md) | 7 |

## Most requested

| Idea | Category | Distinct players | Issue |
|---|---|---|---|
| Launcher (Airshipper) closes, freezes or goes blank on start with no error (dialog with cause and … | [Stability and crashes](stability-crashes.md) | 81 | — |
| Update or download stuck: "Retry" loop, "Try again" at the end, 0 MB/s; chunked retry and manual … | [Install, launcher and connection](install-launcher-connection.md) | 54 | — |
| "Connection lost" or "stream closed" disconnects with no cause: message with cause and … | [Install, launcher and connection](install-launcher-connection.md) | 46 | #65 |
| Infinite loading on connect ("Establishing connection", "Loading initialization data"); timeout … | [Install, launcher and connection](install-launcher-connection.md) | 42 | #65 |
| Hosting a server without a guide (ports, Docker, updating, silently failing settings.ron): hosting … | [Install, launcher and connection](install-launcher-connection.md) | 41 | — |
| Crash with "Critical error", panic or crash with no detail; dialog with summary, log path and copy … | [Stability and crashes](stability-crashes.md) | 35 | #67 |
| Displayed ping differs from real, 500-900 ms lag; live ping and its origin (network or server) | [Install, launcher and connection](install-launcher-connection.md) | 35 | — |
| Account recovery: forgot username or password, login link with form or instructions | [Accounts](accounts.md) | 35 | — |
| Storage, bank or chest in towns (expandable slots) | [Economy and trading](economy-trading.md) | 31 | #83 |
| Client/server version mismatch: show local and server version and the channel to use | [Install, launcher and connection](install-launcher-connection.md) | 31 | #66 |
| Black, white or menu-only screen; detect the render failure and offer another backend | [Stability and crashes](stability-crashes.md) | 29 | #68 |
| Connect with friends or own server (ports, IP, LAN, VPN): in-game port checker | [Install, launcher and connection](install-launcher-connection.md) | 29 | — |
| Graphics backend errors (wgpu, DX, Vulkan, no adapter): list backends and fall back to one that … | [Stability and crashes](stability-crashes.md) | 28 | #68 |
| Bans for words or names without explanation, visible reason or appeal (language filter false … | [Social and chat](social-chat.md) | 26 | — |
| Low FPS, drops over time and possible memory leak (towns, camps, AMD); rising CPU and RAM | [Performance](performance.md) | 25 | #69 |
| Building from source fails (cmake, dependencies, cargo, RPi, NixOS): dependency list and clear error | [Install, launcher and connection](install-launcher-connection.md) | 24 | — |
| Durability loss is too punishing, especially for new players | [Combat, pets and NPC AI](combat.md) | 24 | #149 |
| Less hostile game start with basic resources near spawn | [World and map](world-map.md) | 21 | #127 |
| Character or NPC stuck (campfire fixing spawn, under terrain, tree, water) with no unstick | [World and map](world-map.md) | 21 | #70 |
| Install: path no longer exists, error 2502/2503, cannot choose folder | [Install, launcher and connection](install-launcher-connection.md) | 19 | — |
