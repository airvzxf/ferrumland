#!/usr/bin/env python3
"""Writes the licenses of the libraries that are inside the programs.

third-party-licenses.py TARGETS FEATURES OUT

TARGETS has a comma between one and the next.

Most of them ask for their text to go with every copy of the program. The texts
come from the source of each library, which cargo has already downloaded.
"""

import collections
import json
import pathlib
import re
import subprocess
import sys

NAMES = re.compile(r"^(licen[sc]es?|copying|copyright|notice|unlicense)([-._].*)?$", re.I)
NOT_TEXT = re.compile(r"\.(rs|py|cfg|json|toml|ya?ml|sh|html?|png|svg)$", re.I)


def cargo(*args):
    return subprocess.run(["cargo", *args], check=True, stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout


def texts(folder):
    """Some libraries bring the source of others, each one with its license."""
    for path in sorted(folder.rglob("*")):
        inside = path.relative_to(folder).parts
        if len(inside) > 5 or not NAMES.match(path.name) or NOT_TEXT.search(path.name) or not path.is_file():
            continue
        text = path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
        if text:
            yield "/".join(inside[:-1]), text


def main():
    targets, features, out = sys.argv[1:]
    used = set()
    for target in targets.split(","):
        tree = cargo(
            "tree", "--locked", "--target", target, "--no-default-features", "--features", features,
            "--package", "veloren-voxygen", "--package", "veloren-server-cli",
            "--edges", "normal", "--prefix", "none", "--format", "{p}",
        )  # fmt: skip
        used |= set(re.findall(r"^(\S+) v(\S+)", tree, re.M))
    packages = json.loads(cargo("metadata", "--locked", "--format-version", "1"))["packages"]

    by_text, without = collections.defaultdict(set), []
    for package in packages:
        name, version = package["name"], package["version"]
        # The ones without a source are part of this repository.
        if (name, version) not in used or not package["source"]:
            continue
        found = False
        folder = pathlib.Path(package["manifest_path"]).parent
        # In a git repository with several libraries, the license is above them.
        if package["source"].startswith("git+") and not any(texts(folder)):
            folder = folder.parent
        for inside, text in texts(folder):
            by_text[text].add(f"{name} {version}" + (f" ({inside})" if inside else ""))
            found = True
        if not found:
            link = package["repository"] or package["homepage"]
            if not link and package["source"].startswith("git+"):
                link = package["source"].removeprefix("git+").split("?")[0].split("#")[0]
            link = link or f"https://crates.io/crates/{name}"
            authors = ", ".join(re.sub(r"\s*<[^>]*>", "", author) for author in package["authors"])
            by = f", by {authors}" if authors else ""
            without.append(f"{name} {version}: {package['license'] or 'see its page'}{by}, {link}")

    if len(by_text) < 50:
        sys.exit(f"Only {len(by_text)} licenses found: something is wrong.")
    line = "=" * 80
    with open(out, "w", encoding="utf-8", newline="\n") as file:
        file.write("Ferrumland is under the GNU GPL 3 or later: see LICENSE.\n")
        file.write("Its programs have these libraries inside, each one under its own license.\n\n")
        file.write("The standard library of Rust: MIT or Apache-2.0, https://github.com/rust-lang/rust\n")
        file.write("These do not bring the text of their license. The usual ones are further down:\n\n")
        file.writelines(f"  {entry}\n" for entry in sorted(without))
        for text, owners in sorted(by_text.items(), key=lambda item: sorted(item[1])):
            file.write(f"\n{line}\n{', '.join(sorted(owners))}\n{line}\n\n{text}\n")
    print(f"{len(used)} packages, {len(by_text)} texts, {len(without)} without one")


if __name__ == "__main__":
    main()
