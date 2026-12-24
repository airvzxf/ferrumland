# The accounts of Ferrumland

The service that keeps the accounts of the players, and the web page where they
create and manage them.

The protocol, and the design of the service, come from the
[auth server of Veloren](https://gitlab.com/veloren/auth), so the game uses it
with the same client (`authc`). The difference is that here the game cannot
create accounts: people do it only on the page, which also lets them change the
password, recover the account with a code, and delete it.

Like the rest of the game, it is under the [GNU GPL](../LICENSE), version 3 or
later.

The recovery code is shown only once, so if the browser sends the form of a new
account or of a recovery twice, the second answer gives a new code instead of an
error, for 10 minutes.

## Run it

```sh
cargo run -p ferrumland-accounts -- serve --data /var/lib/ferrumland-accounts
```

It listens on `127.0.0.1:19253`; `--listen` changes it. The folder of `--data`
holds everything that must survive: the database `accounts.db`, and the files
that SQLite puts next to it.

`--banned-words FILE` refuses the names that contain one of those words. It is
the same file that the game server uses: a list of strings in RON, in lower case.

### The proxy

The service speaks HTTP without encryption, so on the internet it needs a proxy
that adds HTTPS. The limits count by address, and the service believes the
header `X-Real-IP` only when the connection comes from the same machine. So the
proxy has to:

- run on the same machine, and reach the service through a loopback address;
- close `/verify`, `/uuid_to_username` and `/username_to_uuid` to everybody but
  the game server: they have no limit, because that server makes the calls of all
  its players from one address;
- **overwrite** `X-Real-IP` with the address of the caller. If it lets the header
  of the caller through, anybody can escape the limits. If it does not send it,
  everybody shares the limit of one address.

| What | Limit |
|---|---|
| Calls that check a password or a recovery code | 15 in 15 minutes per address |
| Attempts to create an account | 30 in 15 minutes per address |
| New accounts | 3 a day per address, 200 a day in total |

An IPv6 address counts by its /64, and also by its /48, which can have 4 times as
many. The counts are in memory: they start again with the service.

## Commands for the owner

They need the same `--data`, and work while the service runs.

| Command | What it does |
|---|---|
| `rename NAME NEW_NAME` | Changes an offensive name. The characters stay. Only this command can give a name that looks official, such as `Ferrumland` |
| `delete NAME` | Deletes an account, as its player can do on the page |
| `deleted` | Prints the uuids of the deleted accounts, one per line |
| `deleted --clear UUID...` | Removes them from that list |
| `deleted --add UUID...` | Puts them in that list and, if a restored backup brought their accounts back, deletes them again |

There is no command to give an account back to who lost the password and the
recovery code: without an e-mail, nobody can prove whose it is.

When an account is deleted, only its uuid and the time of the deletion stay, in
the list of `deleted`. The page promises that its characters go away within 30
days: delete them from the game, and then clear the list. `ferrumland nightly`, in
[`deploy`](../deploy/README.md), does it every night.

## Tests

```sh
cargo test -p ferrumland-accounts
```

`tests/game.rs` proves that the page and the client of the game agree on the
passwords. If it fails after a merge from Veloren, look first at `net_prehash`.
