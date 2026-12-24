# A Ferrumland server in a container

Everything that defines the server is in this folder. The machine that runs it
needs systemd, Podman 5 with what it uses to run without root (`passt` and
`uidmap`), and SSH if it is another machine. Nothing else is installed there.

```sh
cd deploy/server

# Build the image. It needs the LFS files, and it takes a while.
./ferrumland-server build

# Start the server on this machine...
./ferrumland-server up
# ...or on another one that you reach by SSH.
./ferrumland-server --host my-server up
```

`up` is also how you update it: after another `build` or a change in the
settings, run it again. The image goes from your machine to the other one
through SSH, without any registry in between.

| File | What it defines |
|---|---|
| `Containerfile` | The image: how the server is compiled and which assets it has |
| `ferrumland-server.container` | The service: ports, limits, restarts and permissions |
| `ferrumland-server.volume` | The volume with everything that must survive |
| `game-settings.ron` | Players, view distance, name, accounts and filter of the chat |
| `description.ron` | The message of the day and the rules, in each language |
| `../banned-words.ron` | The words that the chat and the names refuse |
| `process-settings.ron` | How the server closes, and its web service |
| `whitelist.ron` | The list of guests of a new server |

`up` copies all but the first and the last to `~/.config/containers/systemd/ferrumland`, where
[Quadlet](https://docs.podman.io/en/latest/markdown/podman-systemd.unit.5.html),
a part of Podman, turns them into a systemd service. To start it with the
machine, its user needs `loginctl enable-linger` once.

## Who can enter

A new server is closed: only its admins and guests can enter. Make yourself an
admin with the name of your account, and invite the others from the game:

```sh
./ferrumland-server admin my_name
```

```
/whitelist add their_name
```

**With an empty list of guests, the game lets everybody in.** The list of a new
server has a guest that nobody can be, so it does not get empty by accident.
Change the list from the game and not by hand: when the game cannot read it, it
starts with an empty one.

To let everybody in on purpose, run `./ferrumland-server open`. It keeps the list
aside, and `./ferrumland-server close` puts it back. `up` stops a server that has
an empty list when nobody ran `open`.

## Ports

| Port | Use | Open to |
|---|---|---|
| 14004/tcp | The game | Everybody |
| 14006/udp | Lets a client ask if the server is there | Everybody |
| 14005/tcp | Metrics of the server | Only the machine itself |

Many hosting providers have a firewall of their own in front of the machine.
Open the first two ports there, for IPv4 and IPv6.

## How many players

The settings, 20 players who see up to 10 chunks away, are for a machine with 2
processors. Nobody has tried more players far from each other. This is what such a machine (AMD EPYC Milan, 8 GB of memory) did on
2026-12-23 with 20 bots far from each other:

| 20 bots, view distance 10 | Average tick | 99 % of the ticks | Processors | Memory |
|---|---|---|---|---|
| All arrive in new land at once | up to 15 ms | under 24 ms | up to 1.4 | 1.7 GB |
| Still, with their land loaded | 9 ms | under 16 ms | 0.5 | 1.7 GB |
| All walk through new land | up to 10 ms | under 24 ms | up to 1.3 | 1.7 GB |

The game runs at 30 ticks per second, so it slows down when a tick takes more
than 33 ms. Real players ask for more than these bots, which neither fight nor
visit towns: read the table as the best case, and look at `status` while people
play.

What runs out first is not the tick but the land. With 2 processors the game
creates it with only one, about 50 chunks per second, and a player who walks
through new land needs 2 × distance × 0.28 of them per second. So about 8
players can explore different places at once with a view distance of 10, and
only 4 with 20. With more, nothing slows down, but they see less far until they
stop: the 20 bots that walked had about half of their land. Players who are
together share it.

With another machine, change `max_players` and `max_view_distance` in
`game-settings.ron`. The bots are in `client/src/bin/swarm.rs`.

## Data

`./ferrumland-server backup FILE` closes the server, saves the volume in a tar
file and starts it again. Do it before an update: a new version may change the
database, and then the old one cannot read it. To restore it on a machine without data:

```sh
podman volume create ferrumland-server
podman volume import ferrumland-server FILE
```

An old copy never goes on top of newer data: remove the volume first, with `down`
and `podman volume rm ferrumland-server`. To go back to an older version, build
the image from its commit and restore the copy of that time.

`down` removes the service and keeps the data.
