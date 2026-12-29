#!/usr/bin/env python3
"""Draws the logo of Ferrumland, an iron island made of voxels, and writes every
picture that the game and the README use.

Run it from anywhere. It needs `rsvg-convert` (librsvg) and `magick` (ImageMagick).
"""

import math
import os
import pathlib
import random
import struct
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent.parent
VOXYGEN = REPO / "assets/voxygen"

DARK, IRON, SNOW = (54, 63, 76), (84, 97, 113), (222, 231, 238)
GRASS = (92, 146, 100)
EMBERS = [(255, 196, 112), (255, 160, 62), (246, 124, 34)]
OUTLINE = "#171c23"

# How much light the top, left and right faces of a voxel get.
LIGHT = (1.16, 0.92, 0.66)
GLOW = (1.06, 1.0, 0.88)


def mix(a, b, t):
    return tuple(p + (q - p) * t for p, q in zip(a, b))


def shade(color, light):
    return "#%02x%02x%02x" % tuple(min(255, round(c * light)) for c in color)


def island():
    """The whole island, for 48 pixels and more: {(x, y, z): (color, glows)}.
    x goes right and down, y goes left and down, z goes up."""
    rnd = random.Random(11)
    voxels = {}
    radii = [0.7, 1.2, 1.7, 2.3, 2.9, 3.5, 4.1, 4.6, 5.1, 5.5, 5.8]
    ground = len(radii) - 1
    for z, radius in enumerate(radii):
        for x in range(-7, 8):
            for y in range(-7, 8):
                if math.hypot(x, y) > radius + rnd.uniform(-0.4, 0.3):
                    continue
                if z < ground - 1 and rnd.random() < 0.13:
                    voxels[x, y, z] = (EMBERS[int(rnd.random() * len(EMBERS))], True)
                    continue
                base = GRASS if z == ground else mix(DARK, IRON, z / ground)
                # Two tones only, so that neighbours of the same one join.
                tone = 0.05 if rnd.random() > 0.65 else 0
                voxels[x, y, z] = (mix(base, (255, 255, 255), tone), False)
    for x in range(-5, 2):
        for y in range(-5, 2):
            if math.hypot(x, y) > 5.4:
                continue
            far, near = sorted((abs(x + 2), abs(y + 2)), reverse=True)
            height = round(6.6 - 1.7 * far - 0.5 * near + rnd.uniform(-0.3, 0.3))
            for z in range(height):
                voxels[x, y, ground + 1 + z] = (mix(IRON, SNOW, max(0, (z - 1) / 5)), False)
    for place, ember in (((1, 1, 2), 1), ((2, 3, 6), 2), ((0, 4, 7), 0)):
        voxels[place] = (EMBERS[ember], True)
    return voxels


def small_island():
    """The same island with a few big voxels, for 16 and 32 pixels."""
    voxels = {}
    radii = [0.5, 0.5, 1.1, 1.5, 2.3]
    ground = len(radii) - 1
    for z, radius in enumerate(radii):
        for x in range(-2, 3):
            for y in range(-2, 3):
                if math.hypot(x, y) <= radius:
                    voxels[x, y, z] = (GRASS if z == ground else mix(DARK, IRON, 0.5 + z / 8), False)
    for x in range(-2, 1):
        for y in range(-2, 1):
            voxels[x, y, ground + 1] = (mix(IRON, SNOW, 0.15), False)
    voxels[-1, -1, ground + 2] = (SNOW, False)
    voxels[1, 1, 3] = (EMBERS[1], True)
    voxels[0, 0, 1] = (EMBERS[2], True)
    return voxels


def visible_triangles(voxels):
    """Which color each triangle of the isometric grid shows. A point of the grid
    is (x - y, x + y - 2z)."""
    seen = {}
    for x, y, z in sorted(voxels, key=sum):
        color, glows = voxels[x, y, z]
        a, b = x - y, x + y - 2 * z
        back, right, front, left = (a, b - 2), (a + 1, b - 1), (a, b), (a - 1, b - 1)
        low_right, low_front, low_left = (a + 1, b + 1), (a, b + 2), (a - 1, b + 1)
        top, left_side, right_side = (shade(color, f) for f in (GLOW if glows else LIGHT))
        for triangle, fill in (
            ((back, left, front), top),
            ((back, right, front), top),
            ((left, front, low_left), left_side),
            ((front, low_left, low_front), left_side),
            ((front, right, low_right), right_side),
            ((front, low_front, low_right), right_side),
        ):
            seen[frozenset(triangle)] = fill
    return seen


def outlines(triangles):
    """The closed lines around a group of triangles."""
    edges = {}
    for triangle in triangles:
        p, q, r = triangle
        for edge in (frozenset((p, q)), frozenset((q, r)), frozenset((r, p))):
            edges[edge] = edges.get(edge, 0) + 1
    links = {}
    for edge in sorted((sorted(e) for e, times in edges.items() if times == 1)):
        for p, q in (edge, edge[::-1]):
            links.setdefault(p, []).append(q)
    while links:
        start = min(links)
        line, here = [start], start
        while True:
            after = links[here].pop(0)
            links[after].remove(here)
            for p in (here, after):
                if not links[p]:
                    del links[p]
            if after == start:
                break
            line.append(after)
            here = after
        yield [
            p
            for i, p in enumerate(line)
            if (p[0] - line[i - 1][0]) * (line[(i + 1) % len(line)][1] - p[1])
            != (p[1] - line[i - 1][1]) * (line[(i + 1) % len(line)][0] - p[0])
        ]


class Drawing:
    """The island as SVG paths, in a box of its own size."""

    def __init__(self, voxels):
        seen = visible_triangles(voxels)
        points = {p for triangle in seen for p in triangle}
        self.x0 = min(a for a, _ in points)
        self.y0 = min(b for _, b in points)
        self.unit = 10 * math.cos(math.radians(30))
        self.width = (max(a for a, _ in points) - self.x0) * self.unit
        self.height = (max(b for _, b in points) - self.y0) * 5
        self.silhouette = self.path(seen)
        groups = {}
        for triangle, fill in seen.items():
            groups.setdefault(fill, []).append(triangle)
        # The thin line of the same color hides the seam between two groups.
        self.body = "".join(
            f'<path fill="{fill}" stroke="{fill}" d="{self.path(group)}"/>\n'
            for fill, group in sorted(groups.items())
        )

    def path(self, triangles):
        return "".join(
            "M" + "L".join(f"{(a - self.x0) * self.unit:.2f} {(b - self.y0) * 5}" for a, b in line) + "Z"
            for line in outlines(triangles)
        )

    def fitted(self, x, y, width, height, border=0.0):
        """The island in the middle of a rectangle, as big as it fits."""
        scale = min(width / self.width, height / self.height)
        dx = x + (width - self.width * scale) / 2
        dy = y + (height - self.height * scale) / 2
        edge = ""
        if border:
            edge = (
                f'<path fill="{OUTLINE}" stroke="{OUTLINE}" stroke-width="{2 * border / scale:.2f}" '
                f'stroke-linejoin="round" d="{self.silhouette}"/>\n'
            )
        return (
            f'<g transform="translate({dx:.3f} {dy:.3f}) scale({scale:.4f})">\n{edge}'
            f'<g fill-rule="evenodd" stroke-width=".3" stroke-linejoin="round">\n{self.body}</g></g>\n'
        )


def svg(width, height, content):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}">\n{content}</svg>\n'


def icon(drawing, margin=8):
    return svg(256, 256, drawing.fitted(margin, margin, 256 - 2 * margin, 256 - 2 * margin))


def tile(drawing):
    """With a background, for places that cut the picture into a circle."""
    return svg(
        256,
        256,
        '<defs><radialGradient id="sky" cy=".42" r=".7"><stop offset="0" stop-color="#b9cad6"/>'
        '<stop offset="1" stop-color="#5f7688"/></radialGradient></defs>'
        '<rect width="256" height="256" fill="url(#sky)"/>\n' + drawing.fitted(40, 30, 176, 196),
    )


def menu_logo(drawing):
    """The island over the name, readable on any background of the main menu."""
    text = (
        'x="230" y="{y}" font-family="Metamorphous" font-size="70" text-anchor="middle"'
        ' stroke-linejoin="round"'
    )
    name = (
        f'<text {text.format(y=305)} fill="{OUTLINE}" stroke="{OUTLINE}" stroke-width="9">Ferrumland</text>\n'
        f'<text {text.format(y=305)} fill="url(#steel)">Ferrumland</text>\n'
    )
    return svg(
        460,
        330,
        '<defs><linearGradient id="steel" x2="0" y2="1"><stop offset=".25" stop-color="#f4f8fb"/>'
        '<stop offset=".85" stop-color="#a9b8c5"/></linearGradient></defs>\n'
        + drawing.fitted(6, 6, 448, 232, border=3.5)
        + name,
    )


def render(source, width, target):
    """Draws 8 times bigger and shrinks, to have clean borders."""
    big = subprocess.run(
        ["rsvg-convert", "-w", str(width * 8)], input=source.encode(), stdout=subprocess.PIPE, check=True
    ).stdout
    subprocess.run(
        ["magick", "png:-", "-filter", "Box", "-resize", "12.5%", "-strip", "-depth", "8", f"PNG32:{target}"],
        input=big,
        check=True,
    )


def write_ico(pictures, target):
    """The biggest picture goes as PNG, which `magick` would store uncompressed."""
    *small, big = pictures
    subprocess.run(["magick", *small, target], check=True)
    old, png = target.read_bytes(), big.read_bytes()
    end = 6 + 16 * len(small)
    head = bytearray(old[:end])
    struct.pack_into("<H", head, 4, len(pictures))
    for i in range(len(small)):
        at = 6 + 16 * i + 12
        struct.pack_into("<I", head, at, struct.unpack_from("<I", head, at)[0] + 16)
    # A size of 0 means 256.
    entry = struct.pack("<4B2H2I", 0, 0, 0, 0, 1, 32, len(png), len(old) + 16)
    target.write_bytes(head + entry + old[end:] + png)


def write_icns(pictures, target):
    """The icon of macOS: a header and the PNG files, each one after its name and its length."""
    names = {32: b"ic11", 64: b"ic12", 128: b"ic07", 256: b"ic08", 512: b"ic09"}
    parts = b""
    for size, picture in pictures.items():
        png = picture.read_bytes()
        parts += names[size] + struct.pack(">I", len(png) + 8) + png
    target.write_bytes(b"icns" + struct.pack(">I", len(parts) + 8) + parts)


def main():
    if not (VOXYGEN / "font/Metamorphous-Regular.ttf").read_bytes().startswith(b"\0\1\0\0"):
        sys.exit("The font of the name is not here. Run `git lfs pull` first.")

    # Where the pictures that are not part of the repository go, if wanted.
    extra = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
    whole, small = Drawing(island()), Drawing(small_island())
    (HERE / "island.svg").write_text(icon(whole))
    (HERE / "island-small.svg").write_text(icon(small))

    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        # The font of the name is the one in the repository.
        (tmp / "fonts.conf").write_text(
            f"<fontconfig><dir>{VOXYGEN / 'font'}</dir><cachedir>{tmp / 'cache'}</cachedir></fontconfig>"
        )
        os.environ["FONTCONFIG_FILE"] = str(tmp / "fonts.conf")

        render(icon(whole), 256, VOXYGEN / "org.ferrumland.ferrumland.png")
        render(menu_logo(whole), 690, VOXYGEN / "element/v_logo.png")

        sizes = []
        for size in (16, 32, 48, 64, 256):
            sizes.append(tmp / f"{size}.png")
            render(icon(small, 4) if size < 48 else icon(whole), size, sizes[-1])
        write_ico(sizes, VOXYGEN / "logo.ico")

        pictures = {}
        for size in (32, 64, 128, 256, 512):
            pictures[size] = tmp / f"mac-{size}.png"
            render(icon(small, 12) if size < 48 else icon(whole, 20), size, pictures[size])
        write_icns(pictures, HERE / "island.icns")

        if extra:
            extra.mkdir(parents=True, exist_ok=True)
            render(tile(whole), 1024, extra / "logo.png")


if __name__ == "__main__":
    main()
