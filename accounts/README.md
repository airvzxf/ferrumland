# The accounts of Ferrumland

The service that keeps the accounts of the players, and the web page where they
create and manage them.

The protocol, and the design of the service, come from the
[auth server of Veloren](https://gitlab.com/veloren/auth), so the game uses it
with the same client (`authc`). The difference is that here the game cannot
create accounts: people do it only on the page, which also lets them change the
password, recover the account with a code, and [delete it](#when-an-account-is-deleted).

Like the rest of the game, it is under the [GNU GPL](../LICENSE), version 3 or
later.

The recovery code is shown only once, so if the browser sends twice a form that
gives one, the second answer gives a new code instead of an error, for 10 minutes.

## When an account is deleted

Who has the password of somebody could destroy the account for ever, so a
deletion that is asked for on the page is final only after 14 days: asked for on
January 1 (UTC), at any hour, it can be cancelled until the end of January 15.
Meanwhile:

- nobody can enter the game with the account, change its password or recover it, but
  its name is still taken, and the game still finds it for its bans;
- the page `/keep` cancels the deletion, with the password or the recovery code. It
  always asks for a new password, because somebody else may know the old one. The
  code is used up, so there is a new one; with the password there is none, because
  whoever stole the password would get it. So after cancelling with the password, the
  recovery code of before still works, and the page says to use the code if possible;
- who asks for the deletion again sees the same date.

The page and the game say that an account waits only to who writes the right password
or code.

An account that nobody uses in 24 months (730 days) is deleted too. Creating it,
entering the game, changing the password, recovering it and cancelling its deletion
count as use, and only the day of the last one is kept. The names that look official,
such as `Ferrumland`, are free of this, because only the owner can give them and the
admin may not play.

Nothing of this happens by itself: the command `delete-due`, below, deletes the
accounts whose time has come.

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
| `delete NAME` | Deletes an account at once, without the 14 days. It is for offensive names and test accounts, and never because somebody asks for it in writing: nothing that we keep proves whose an account is |
| `delete-due` | Deletes the accounts that waited 14 days for it, and the ones that nobody used in 24 months. The log says how many |
| `dates` | Prints a line for each account: its uuid, the day of its last use (from 1970-01-01), `1` if it waits to be deleted or `0`, and when that was asked for or cancelled (in Unix seconds). `-` is nothing |
| `dates --merge` | Reads those lines, and gives to each account that exists the newest dates. For a restored backup |
| `deleted` | Prints the uuids of the deleted accounts, one per line |
| `deleted --clear UUID...` | Removes them from that list |
| `deleted --add UUID...` | Puts them in that list and, if a restored backup brought their accounts back, deletes them again |

There is no command to give an account back to who lost the password and the
recovery code: without an e-mail, nobody can prove whose it is.

When an account is deleted, only its uuid and the time of the deletion stay, in
the list of `deleted`. The page promises that its characters go away with it: delete
them from the game, and then clear the list. `ferrumland nightly`, in
[`deploy`](../deploy/README.md), does it every night, after `delete-due`.

A restored backup has the passwords and the codes of that day, also the ones that
were changed to cancel a deletion: who knew the old one can use it again.

## Tests

```sh
cargo test -p ferrumland-accounts
```

`tests/game.rs` proves that the page and the client of the game agree on the
passwords. If it fails after a merge from Veloren, look first at `net_prehash`.
