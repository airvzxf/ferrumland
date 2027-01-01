<p align="center">
  <img src="docs/logo/island.svg" width="180" alt="Logo of Ferrumland: a floating island of iron with a snowy peak and embers in the rock">
</p>

# Ferrumland

Ferrumland is a multiplayer voxel RPG set in a vast fantasy world, written in
Rust. Its site is [ferrumland.org](https://ferrumland.org), and its players talk on
[Discord](https://ferrumland.org/discord).

## Based on Veloren

Ferrumland is a modified version of [Veloren](https://veloren.net), the game
created by its community of volunteers. Almost everything here is their work:
the engine, the world, the art, the music and the translations. The original
project lives at <https://gitlab.com/veloren/veloren>.

The changes began on 2026-09-23, and the history of this repository shows each
one. Ferrumland keeps merging the new work of Veloren.

Ferrumland is a separate project: the Veloren team does not make it or answer
for it. Please report problems with this game
[here](https://github.com/airvzxf/ferrumland/issues), not to them.

## Download

The builds for Windows, macOS and Linux are in the
[latest release](https://github.com/airvzxf/ferrumland/releases/latest), with how to
open them the first time.

They keep your settings and saves in your own data folder:

| System | Folder |
|--------|--------|
| Windows | `%APPDATA%\ferrumland\ferrumland\data\userdata` |
| macOS | `~/Library/Application Support/org.ferrumland.ferrumland/userdata` |
| Linux | `~/.local/share/ferrumland/userdata` |

## Build and play

To compile the game you need
[Git LFS](https://git-lfs.com), [rustup](https://rustup.rs) and the
[system libraries that Veloren lists](https://book.veloren.net/contributors/development-tools.html).
The right version of Rust installs itself from the `rust-toolchain` file.

```sh
git lfs install
git clone https://github.com/airvzxf/ferrumland.git
cd ferrumland

# The game, which also plays alone, without a server
cargo run --release --bin veloren-voxygen

# A server
cargo run --release --bin veloren-server-cli
```

The images, the sounds and the models come from `lfs.ferrumland.org`, but only when
the remote is called `origin`, as `git clone` does. To use another name, add it to
the command: `-o NAME -c remote.NAME.lfsurl=https://lfs.ferrumland.org`.

That server only has the files that the game uses since December 2026. For an older
commit, ask Veloren for them:

```sh
GIT_LFS_SKIP_SMUDGE=1 git checkout COMMIT
git -c remote.origin.lfsurl=https://gitlab.com/veloren/veloren.git/info/lfs lfs pull
```

To leave a server running, on this machine or on another one,
[`deploy`](deploy) starts it, with its accounts, in Podman containers.

The programs, the crates and the `VELOREN_*` variables keep their original
names, so that the changes from Veloren merge cleanly. For the same reason, most
of [Veloren's book](https://book.veloren.net) also applies here.

Run like this, the game keeps your settings and saves in the folder `userdata`,
in the root of the repository. A program that you move out of the repository
keeps them next to itself. A build made with `VELOREN_USERDATA_STRATEGY=system`,
like the ones to download, uses your own data folder.

To use another folder, set the variable `VELOREN_USERDATA` when you start the
game. Veloren reads the same variable, so do not set it for your whole session.
Unless you do, the two games share no files and can be installed side by side.

Versions of the two games do not mix: play on a server built from this
repository. Online accounts are Ferrumland's own, from `auth.ferrumland.org`; an
account of Veloren does not work there.

Our server, `play.ferrumland.org`, is open to everybody: create an account in
[auth.ferrumland.org](https://auth.ferrumland.org), and choose Multiplayer in the
game. It has [rules](https://auth.ferrumland.org/rules), and it closes for about a
minute every day at 10:00 UTC. It runs the
[latest release](https://github.com/airvzxf/ferrumland/releases/latest), so a newer
commit may not be able to enter.

If Discord is open, it shows that you are playing and where. You can turn that
off in the game, in Settings → Networking.

## Contributing

[`CONTRIBUTING.md`](CONTRIBUTING.md) has the rules. In short: this project is
made with the help of AI and says so, and anything made by others needs a
license that lets us distribute it.

To report a security problem, follow [`SECURITY.md`](SECURITY.md) and not the
issues, which everybody can read.

## Ideas from players

[`docs/player-ideas`](docs/player-ideas) has the catalogue of ideas and problems
that players of Veloren have raised, and how far this game covers each one.

## License

Copyright © the contributors to Veloren and the contributors to Ferrumland.

Ferrumland is free software under the
[GNU General Public License](LICENSE), version 3 or later, like Veloren. It
comes with no warranty.

Some music, sounds, fonts and art have authors and licenses of their own:
[`assets/credits.ron`](assets/credits.ron) lists them, and the game shows them
in its credits.
