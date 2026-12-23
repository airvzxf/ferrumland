# Ferrumland

Ferrumland is a multiplayer voxel RPG set in a vast fantasy world, written in
Rust.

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

## Build and play

There are no builds to download yet. To compile the game you need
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

The programs, the crates and the `VELOREN_*` variables keep their original
names, so that the changes from Veloren merge cleanly. For the same reason, most
of [Veloren's book](https://book.veloren.net) also applies here.

Versions of the two games do not mix: play on a server built from this
repository. Online accounts are still those of Veloren (`auth.veloren.net`),
because Ferrumland has no account server of its own yet.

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
