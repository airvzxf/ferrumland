# A Ferrumland server in containers

Everything that defines the server is in this folder. It is two services:

- `accounts`: the page where the players create their account, and what checks
  their password ([more about it](../accounts/README.md)), behind a proxy that
  adds HTTPS. The proxy also gives the [LFS files](#the-lfs-files) of this
  repository;
- `server`: the game.

## Start it

The machine needs systemd, Podman 5 with what it uses to run without root
(`passt` and `uidmap`), and `curl`. If it is not yours, also SSH and `rsync`.
Nothing else is installed there.

```sh
cd deploy

# Build the images. It needs the LFS files, and it takes a while.
./ferrumland build

# Once per machine, with sudo: two files, which are explained below.
./ferrumland prepare
loginctl enable-linger

# Start the server on this machine.
./ferrumland up
```

For another machine that you reach by SSH, add its name to every command but
`build`:

```sh
./ferrumland --host my-server prepare
./ferrumland --host my-server up
```

`up` is also how you update it: after another `build` or a change in the
settings, run it again. `./ferrumland help` lists all the commands, and with
`accounts` or `server` at the end some of them work on one service only.

With `--host`, this folder with its images goes to `~/ferrumland` on that machine,
and the commands run there. So you can also work inside it, without `--host`.

| File | What it defines |
|---|---|
| `ferrumland` | The commands |
| `*/Containerfile` | The images: how each service is compiled and what it has |
| `*/*.container`, `*.pod`, `*.volume` | The services: ports, limits, restarts, permissions, and what must survive |
| `banned-words.ron` | The words that the chat and the names refuse |
| `accounts/Caddyfile` | The proxy: the addresses, and who can use what |
| `accounts/lfs-batch.json` | What the store of LFS files answers |
| `server/game-settings.ron` | Players, view distance, who can hurt whom, name, accounts and filter of the chat |
| `server/description.ron` | The message of the day and the rules, in each language |
| `server/process-settings.ron` | How the game closes, and its web service |
| `server/whitelist.ron` | The list of guests of a new server |
| `machine/*` | The two files of `prepare` |
| `images/`, `backups/` | The images of `build`, and the copies of every night. They are not in the repository |

Outside of the folder, the machine of the server only has the copies in
`~/.config/containers/systemd`, where
[Quadlet](https://docs.podman.io/en/latest/markdown/podman-systemd.unit.5.html),
a part of Podman, turns them into systemd services, the timer of
[every night](#every-night), `ferrumland-nightly.*` in `~/.config/systemd/user`,
the volume `ferrumland-drive` if you use a [Drive](#copies-in-google-drive), and these
two files:

| File of `prepare` | Why |
|---|---|
| `/etc/sysctl.d/90-ferrumland.conf` | The accounts use the ports 80 and 443, which Linux keeps for root |
| `/etc/systemd/journald.conf.d/90-ferrumland.conf` | The logs of the machine have the addresses of the players, and the privacy notice promises to delete them within 30 days |

`down` removes the services and the timer, and `unprepare` the last two.

## The addresses

The proxy gets the certificates by itself, but the names (`auth` for the accounts
and `lfs` for the LFS files) have to lead to the machine before `up`, with the
ports 80 and 443 open. Use only A records: the game reaches the accounts of its own
machine through IPv4.

With another domain, change the one of the accounts in `accounts/Caddyfile`,
`server/ferrumland-server.container` and `server/game-settings.ron`, and delete the
part of `lfs.ferrumland.org` from `accounts/Caddyfile`: your server does not need it.
The game asks its players once if they trust accounts that are not in
`auth.ferrumland.org`.

## Who can enter

A new server is closed: only its admins and guests can enter. Make an account
admin with its name, and invite the others from the game:

```sh
./ferrumland admin my_name
```

```
/whitelist add their_name
```

**With an empty list of guests, the game lets everybody in.** The list of a new
server has a guest that nobody can be, so it does not get empty by accident.
Change the list from the game and not by hand: when the game cannot read it, it
starts with an empty one.

To let everybody in on purpose, run `./ferrumland open`. It keeps the list aside,
and `./ferrumland close` puts it back. `up` stops a game that has an empty list
when nobody ran `open`.

## Ports

| Port | Use | Open to |
|---|---|---|
| 80/tcp, 443/tcp | The accounts and the LFS files | Everybody |
| 14004/tcp | The game | Everybody |
| 14006/udp | Lets a client ask if the server is there | Everybody |
| 14005/tcp | Metrics of the game | Only the machine itself |

Many hosting providers have a firewall of their own in front of the machine.
Open all but the last one there.

## How many players

The settings, 20 players who see up to 10 chunks away, are for a machine with 2
processors. Nobody has tried more players far from each other. This is what such
a machine (AMD EPYC Milan, 8 GB of memory) did on 2026-12-23 with 20 bots far
from each other:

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
`server/game-settings.ron`. The bots are in `client/src/bin/swarm.rs`.

## The LFS files

The images, the sounds and the models of the game are in Git LFS, and whoever
clones the repository gets them from `lfs.ferrumland.org` and not from GitHub, which
gives them only up to a limit every month. The proxy does it alone: it looks in
its volume `ferrumland-lfs`, and answers what Git LFS expects.

Nobody can add files through the internet. Before you push a commit with new ones,
add them from your clone:

```sh
./ferrumland --host my-server lfs
```

It needs Git LFS and `rsync`. It sends the ones of the last commit that the store does
not have, and checks all of them there. Without this, `git push` fails and says which
files are missing.

`git push` also asks for the files that only the commits in between have, such as the
ones of a merge from Veloren. The store does not need them:

```sh
GIT_LFS_SKIP_PUSH=1 git push
```

Somebody from outside attaches the new files to the pull request. Look at them and
at their license, get the commit, and give each one to Git LFS before `lfs COMMIT`:

```sh
git fetch origin pull/NUMBER/head
git lfs clean < the-new-file.png > /dev/null
./ferrumland --host my-server lfs FETCH_HEAD
```

The files of before stay in the store, so the older commits keep working. Only the ones
in `.github/scripts/files-not-allowed.txt`, which we took out of the game because of
their license, are refused, and deleted if they were there.

The proxy gives 512 files at once, and the others wait. It does not limit how much one
person downloads, so look at the traffic that your provider counts.

The backups do not have these files. If the store is lost, fill it again from a clone
that already has them.

## Data

```sh
./ferrumland backup FILE
./ferrumland restore FILE
```

`backup` closes the two services, saves the accounts, the characters and the world
in one file, and starts them again. Do it before an update: a new version may
change the databases, and then the old one cannot read them. The file has the
names of the players and what checks their passwords, so keep it private.

`restore` replaces the data with the ones of the file. With `accounts` or `server`
at the end, only the ones of that service. What was there before stays in
`backups/`. The accounts that were deleted after the backup do not come back:
`restore` deletes them again, with their characters. It warns you when the backup is
too old to be sure of that, 14 days.

It also keeps, from the accounts that were there, the day of their last use, and which
deletions the players asked for or cancelled after the backup. If it cannot read them, it
says so and goes on. **The passwords and the recovery codes are the ones of the backup**,
also the ones that were changed when cancelling a deletion: who knew the old password
can use it again.

The file also says the commit of each image: `tar -xzOf FILE commits`. To go back
to an older version, build the images from its commit, and restore the backup of
that time.

To move the server to another machine:

1. Save the data of the old one, and stop it: `backup FILE` and `down`.
2. Make the name of the accounts, and the one of the game, lead to the new one.
3. In the new one, `prepare`, `up` and `restore FILE`, and `lfs` from a clone.

Without the machine where you build, copy the folder `~/ferrumland` from the old
one to the new one: it has the images too, except the one of the proxy, which
comes from Docker Hub.

The certificates are not in the backup, because the new machine gets its own.

### Every night

`up` leaves a timer that runs `./ferrumland nightly` at 10:00 UTC, in the middle of
the night in America. If the machine is off at that hour, it runs when it starts.
It closes the two services for about a minute, and does what the privacy notice
promises:

- it deletes the accounts whose players asked for it 14 days ago, and the ones that
  nobody used in 24 months ([more about it](../accounts/README.md#when-an-account-is-deleted));
- it deletes the characters of the deleted accounts;
- it saves a copy in `backups/`, which `restore` can read;
- it deletes from there the copies that are 13 days old, and the data that `restore`
  left, which go at 12 because they can be of any hour and may live almost a day more.

So nothing stays 30 days after a player asks for the deletion. The account goes 15.4 days
after that at most (asked for at 00:00 of the day D, and this runs at 10:00 of D + 15),
and the last copy that has it in 13 more at most. They are 28.4 days, which leaves room
for one night without this.

`backups/deleted` is the list of the accounts that were deleted in the last 15
days. Every copy has it inside, so that `restore` knows which ones must not come
back. So the uuid of an account lasts up to a month more, less than 60 days in all, as
the notice says.

`status` says when the last copy was made, and if something went wrong. The details
are in `./ferrumland logs nightly`.

### Copies in Google Drive

If the machine is lost, its copies are lost with it. With `drive on`, the ones of every
night also go to a Google Drive, as the privacy notice says that they do. They are
encrypted before they go, with a password that Google does not have.

Use a Google account only for this, and a private window of the browser with only that
account:

1. Make a client of your own, of the type "Desktop app", in the [page of Google for
   personal use](https://console.cloud.google.com/auth/overview/personal). It shows the
   secret only once.
2. In the same project, [turn on the API of
   Drive](https://console.cloud.google.com/apis/library/drive.googleapis.com).
3. On a machine with that browser and Podman, after the first `up`:

   ```sh
   ./ferrumland --host my-server drive on
   ```

It asks for the ID and the secret of the client, and for the password of the copies, or
makes one. Keep the three in a password manager: without the password nobody can read the
copies, and with another client `rclone`, which is what talks to the Drive, does not see
them. Then it shows a link to give the permission, and sends this folder and the copies
that there are. Nothing restarts.

From then on, `nightly` sends its copy when the services are back, and deletes from the
Drive the ones that are 13 days old, without leaving them in its trash. If the Drive does
not answer, `status` says it, and the copy goes the next night. The permission reaches only
the files of that client, and it is lost if nothing uses it for 6 months, or if you take it
back in the account: then, `drive on` again with the same three.

The machine has the password too, to be able to do all this alone. If somebody got into it,
they can read and delete the copies, and the next ones too: take the permission back in the account,
delete the folder `ferrumland-copies`, and run `drive on` with a new password.

Google [takes about two months](https://policies.google.com/technologies/retention) to
remove what was deleted, and up to six from its own backups. The privacy notice says it.

To start again in a new machine: `prepare`, `up`, `drive on` with the same client and
password, `drive get`, which brings the copies to `backups/`, and `restore` the newest. Do it
all in one go: the next night deletes the copies that are 13 days old, also if they are the
only ones. If you also need an older one, restore it after the newest, which knows more
deleted accounts. What happened after the last copy is lost with the machine: the accounts
that were deleted then do come back, the deletions that the players asked for are forgotten,
the ones that they cancelled go on, and nothing says which ones they are.

### Look at it from outside

A machine that is lost cannot say so. At the end of every night the server leaves one line
at <https://lfs.ferrumland.org/last-night>: when it ended, and `good`, or `bad` if `status`
had a `!`. The workflow [`server.yml`](../.github/workflows/server.yml) reads it every day,
and looks at the game and the accounts every 3 hours, as the players do. When something is
wrong it fails, and GitHub sends an e-mail to whoever changed its schedule last. It has no
key of the server: to know what is wrong, `status`.

GitHub [turns it off](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)
when a public repository has no activity in 60 days. For another server, change the names in
[`check-server.sh`](../.github/scripts/check-server.sh), and the repository in the workflow.

### Copies in another machine

Without a Drive, keep some copies in another machine of yours, and say so in the privacy
notice. It has to enter the first by SSH without typing anything:

```sh
./ferrumland --host my-server fetch
./ferrumland --host my-server fetch on
```

`fetch` brings the last 7 copies to `~/.local/state/ferrumland/my-server/`, and
`fetch on` does it every day at 11:00 UTC, until `fetch off`. It keeps only the 7
newest, and none that is 13 days old. When the copies do not come, or the server
made none, it says so on the desktop. The timer is for one server only, and it uses
this folder: if you move it, run `fetch on` again. Before you stop the server for
good, run `fetch off`, or it will complain every day.

To start again in a new machine, `prepare`, `up` and `restore` the newest copy, with the
same limits as with the Drive.

### What does not delete itself

The privacy notice promises that nothing of an account stays 30 days after its player
asks for the deletion, and what is here can break that promise. It is up to you:

- the files of `backup FILE`. **Nothing deletes them**: whoever makes one has to delete
  it before it is 13 days old, or the privacy notice is not true;
- `backups/`, after `down`, or while the machine is off. The accounts that wait to be
  deleted stay in their volume too, because only `nightly` deletes them;
- the copies in the Drive, after `drive off` or `down`, or **when the machine is lost**,
  because only `nightly` deletes them. Start again in another machine before they are 13
  days old, or delete the folder `ferrumland-copies` in the Drive and empty its trash;
- the copies in another machine, after `fetch off`, or if that machine is going to be
  off for more than 2 weeks. In that case, run `fetch off` and delete them before.
