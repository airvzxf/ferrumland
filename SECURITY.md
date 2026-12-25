# Security

## Report a problem

Do not open an issue for a security problem: everybody can read it. Send a
[private report](https://github.com/airvzxf/ferrumland/security/advisories/new)
instead, which only the owner of the project sees. If you have no GitHub account,
write to `ferrumland.game@gmail.com`.

Say what somebody could do with it, the steps to repeat it, and the commit you
looked at. This is a small project, so the answer may take some days. Please do
not publish the problem before it is fixed.

## What it covers

- The game and its server, the accounts ([`accounts`](accounts)) and what starts
  them ([`deploy`](deploy)), as they are in the last commit of `main`. There are
  no older versions with fixes.
- The servers of the project: `auth.ferrumland.org`, `play.ferrumland.org` and
  `lfs.ferrumland.org`.

Look for problems on your own machine, where [`deploy`](deploy) starts the same
services, and not on the servers of the project: they are small, and other people
play there.

## Problems that come from Veloren

Most of the code is the work of [Veloren](https://gitlab.com/veloren/veloren). If
the problem is there too, say so in the report, so that they can hear about it
before it is public.
