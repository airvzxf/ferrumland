#!/usr/bin/env python3
"""Writes the licenses of the libraries that are inside the programs.

third-party-licenses.py TARGETS FEATURES OUT

TARGETS has a comma between one and the next.

Most of them ask for their text to go with every copy of the program. The texts
come from the source of each library, which cargo has already downloaded.

It fails if a library has a license that is not in ACCEPTED.
"""

import collections
import html
import json
import pathlib
import re
import subprocess
import sys

NAMES = re.compile(r"^(licen[sc]es?|copying|copyright|notice|unlicense)([-._].*)?$", re.I)
NOT_TEXT = re.compile(r"\.(rs|py|cfg|json|toml|ya?ml|sh|html?|png|svg)$", re.I)

# The licenses that a program under the GPL 3 can have inside, and words that
# are only in the text of each one.
ACCEPTED = {
    "Apache-2.0": "TERMS AND CONDITIONS FOR USE, REPRODUCTION",
    "Apache-2.0 WITH LLVM-exception": "LLVM Exceptions to the Apache 2.0 License",
    "BSD-2-Clause": "Redistributions in binary form must reproduce",
    "BSD-3-Clause": "Neither the name",
    "BSL-1.0": "Boost Software License",
    "CC0-1.0": "CC0 1.0 Universal",
    "ISC": "Permission to use, copy, modify, and",
    "MIT": "Permission is hereby granted, free of charge",
    "MPL-2.0": "Mozilla Public License Version 2.0",
    "Unicode-3.0": "UNICODE LICENSE V3",
    "Unlicense": "released into the public domain",
    "Zlib": "This software is provided 'as-is'",
}
# They do not say their license to cargo. Read by hand: the GPL 3, of Veloren.
READ_BY_HAND = {"auth-common", "authc"}


def output(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, encoding="utf-8").stdout


def cargo(*args):
    return output("cargo", *args)


def licenses(expression):
    """The ones that we choose from "MIT OR (Apache-2.0 AND ISC)", or nothing if we cannot accept it."""
    words = re.findall(r"[()]|[^()\s]+(?: WITH [^()\s]+)?", expression.replace("/", " OR "))

    def either():
        found = both()
        while words and words[0] == "OR":
            words.pop(0)
            other = both()
            found = found or other
        return found

    def both():
        found = one()
        while words and words[0] == "AND":
            words.pop(0)
            other = one()
            found = found | other if found and other else set()
        return found

    def one():
        word = words.pop(0)
        if word == "(":
            found = either()
            words.pop(0)
            return found
        return {word} & ACCEPTED.keys()

    return either()


def standard_library():
    """The notices of the part of Rust that goes inside every program."""
    page = pathlib.Path(output("rustc", "--print", "sysroot").strip(), "share/doc/rust/COPYRIGHT-library.html")
    text = html.unescape(re.sub(r"<[^>]+>", "", page.read_text(encoding="utf-8")))
    return re.sub(r"\s*\n\s*\n\s*", "\n\n", text.replace("\r\n", "\n")).strip()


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

    by_text, without, chosen, refused = collections.defaultdict(set), [], set(), []
    for package in packages:
        name, version = package["name"], package["version"]
        # The ones without a source are part of this repository.
        if (name, version) not in used or not package["source"]:
            continue
        accepted = licenses(package["license"]) if package["license"] else set()
        if not accepted and name not in READ_BY_HAND:
            refused.append(f"{name} {version}: {package['license']}")
        found = False
        folder = pathlib.Path(package["manifest_path"]).parent
        # In a git repository with several libraries, the license is above them.
        if package["source"].startswith("git+") and not any(texts(folder)):
            folder = folder.parent
        for inside, text in texts(folder):
            by_text[text].add(f"{name} {version}" + (f" ({inside})" if inside else ""))
            found = True
        if not found:
            chosen |= accepted
            link = package["repository"] or package["homepage"]
            if not link and package["source"].startswith("git+"):
                link = package["source"].removeprefix("git+").split("?")[0].split("#")[0]
            link = link or f"https://crates.io/crates/{name}"
            authors = ", ".join(re.sub(r"\s*<[^>]*>", "", author) for author in package["authors"])
            by = f", by {authors}" if authors else ""
            without.append(f"{name} {version}: {package['license'] or 'see its page'}{by}, {link}")

    if refused:
        sys.exit("Is the license of these libraries compatible with the GPL 3?\n" + "\n".join(refused))
    if len(by_text) < 50:
        sys.exit(f"Only {len(by_text)} licenses found: something is wrong.")
    everything = " ".join("\n".join(by_text).split())
    for name in sorted(chosen):
        if ACCEPTED[name] not in everything:
            sys.exit(f"Some libraries do not bring their license, {name}, and no other one does.")
    line = "=" * 80
    with open(out, "w", encoding="utf-8", newline="\n") as file:
        file.write("Ferrumland is under the GNU GPL 3 or later: see LICENSE.\n")
        file.write("Its programs have these libraries inside, each one under its own license.\n\n")
        file.write("The source of each one is in https://crates.io, or in the page that Cargo.lock says, in\n")
        file.write("the source of Ferrumland. The standard library of Rust is at the end.\n\n")
        file.write("These do not bring the text of their license. The usual ones are further down:\n\n")
        file.writelines(f"  {entry}\n" for entry in sorted(without))
        for text, owners in sorted(by_text.items(), key=lambda item: sorted(item[1])):
            file.write(f"\n{line}\n{', '.join(sorted(owners))}\n{line}\n\n{text}\n")
        file.write(f"\n{line}\nThe standard library of Rust, https://github.com/rust-lang/rust\n{line}\n\n")
        file.write(f"{standard_library()}\n")
    print(f"{len(used)} packages, {len(by_text)} texts, {len(without)} without one")


if __name__ == "__main__":
    main()
