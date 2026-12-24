# Contributing

Ferrumland is a separate project from Veloren, with its own rules. These are
the ones for this repository.

## This project uses AI

Ferrumland is made with the help of generative AI. Much of what this repository
adds to Veloren (code, texts, tests, the logo) was written with Claude, under
the direction of the project's owner. The commits made that way say so in their
last lines.

You may use AI in your contributions too, with three conditions:

- **Say it.** Name the tool in the commit message, for example with a
  `Co-Authored-By:` line, so that the history keeps it.
- **Answer for it.** You have read it, you understand it and you have tested it.
  Whoever sends a change is responsible for it, whatever tool wrote it.
- **Respect the work of others.** Do not send a copy or an imitation of
  somebody's work, whether a person or a tool made it.

You may also contribute without any AI: nobody has to use it.

### If you want to contribute to Veloren

**Veloren does not accept content made with AI.** Its rule presumes that such
content is tainted, and covers code, textures, models, sounds and music. Do not
send there anything from Ferrumland that was made with AI. What you made
yourself, without it, you can offer to them too: follow
[their guide](https://book.veloren.net).

## Work of others needs a compatible license

The code of Ferrumland is distributed under the
[GNU GPL, version 3 or later](LICENSE), and some art, music, sounds and fonts
keep a license of their own. Before you add anything that you did not make,
check that its license lets us distribute it with the game:

- **Code:** public domain, MIT, Apache 2.0, BSD of 2 or 3 clauses, LGPL, and GPL
  "2 or later" or "3 or later".
- **Pictures, models, music and sounds:** public domain or CC0, CC BY and
  CC BY-SA, besides the ones for code.
- **Fonts:** SIL OFL, besides all of the above.
- **Not accepted:** licenses that forbid commercial use (NC) or changes (ND),
  works that are only allowed in another game, and works with an unknown author
  or license.

Keep the notices that the license asks for. Add the author, the license and the
link of every picture, model, sound, song or font to
[`assets/credits.ron`](assets/credits.ron) in the same pull request.

## The license of what you send

You keep the copyright of your work. By sending it, you say that you have the
right to do so and you license it under the GPL, version 3 or later, like the
rest of the game.

## How to send a change

1. Look for an [issue](https://github.com/airvzxf/ferrumland/issues), or open
   one to talk about a big change before you write it.
2. Install [Git LFS](https://git-lfs.com) before you clone: pictures, models and
   sounds live there. The [README](README.md) explains how to build the game.
3. Before you open the pull request, run the same checks as the CI:

   ```sh
   .github/scripts/check-name.sh
   .gitlab/scripts/code-quality.sh
   .gitlab/scripts/unittest.sh
   ```

4. Write code, comments and commit messages in English.
5. If you add or change a picture, a model or a sound, attach it to the pull
   request in a zip file. Only we can add files to the server that gives them, so
   `git push` fails and says that it does not have yours. This sends the rest:

   ```sh
   GIT_LFS_SKIP_PUSH=1 git push
   ```

   The CI fails until we add them.

This repository keeps merging the work of Veloren, so put new code in new files
when you can, and do not rename the crates or the `VELOREN_*` variables. For how
the code is organized, [Veloren's book](https://book.veloren.net) still applies.
