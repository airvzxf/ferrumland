# A Ferrumland server in a container

Everything that defines the server is in this folder. The machine that runs it
only needs Podman 5 and systemd; nothing else is installed or configured there.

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
| `game-settings.ron` | Players, view distance, name and accounts |
| `process-settings.ron` | How the server closes, and its web service |
| `whitelist.ron` | The list of guests of a new server |

`up` copies four of them to `~/.config/containers/systemd/ferrumland`, where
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

## Ports

| Port | Use | Open to |
|---|---|---|
| 14004/tcp | The game | Everybody |
| 14006/udp | Lets a client ask if the server is there | Everybody |
| 14005/tcp | Metrics of the server | Only the machine itself |

## Data

`./ferrumland-server backup FILE` closes the server, saves the volume in a tar
file and starts it again. Do it before an update: a new version may change the
database, and then the old one cannot read it. To restore it on a machine without data:

```sh
podman volume create ferrumland-server
podman volume import ferrumland-server FILE
```

`down` removes the service and keeps the data.
