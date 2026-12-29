# The logo

An island of iron that floats, made of voxels: grey blue iron, green grass and
orange embers. [`island.svg`](island.svg) is the logo, and
[`island-small.svg`](island-small.svg) is a simpler version for 16 and 32
pixels.

Do not edit the pictures: change [`draw.py`](draw.py) and run it. It writes
these two files and the ones that the game and its builds use:

| File | Where it is seen |
|------|------------------|
| `assets/voxygen/element/v_logo.png` | Main menu |
| `assets/voxygen/logo.ico` | Icon of the Windows executable |
| `assets/voxygen/org.ferrumland.ferrumland.png` | Icon on Linux desktops |
| `docs/logo/island.icns` | Icon of the application on macOS |

```sh
python3 docs/logo/draw.py              # the pictures above
python3 docs/logo/draw.py some/folder  # also logo.png, with a background, for Discord
```

It needs `rsvg-convert` (librsvg) and `magick` (ImageMagick). The name is written
with the font Metamorphous, which is in `assets/voxygen/font` (OFL license).

Discord does not take its pictures from the game. The owner of the application
uploads them in the developer portal, under Rich Presence, with these names:
`logo` (the one above), `bg_1` and `bg_9` (from `assets/voxygen/background`) and
`character_screen` (a picture of that screen).

The logo has the license of the rest of the game, GPL 3 or later.
