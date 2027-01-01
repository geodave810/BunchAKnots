#!/usr/bin/env python3
"""Writes THIRD-PARTY-NOTICES.txt: the licenses of everything in the downloads.

Run it after changing a dependency (a change to Cargo.lock):

    python tools/notices.py

It needs cargo, git and internet access. Cargo says which libraries go into
each download. Each one's license comes from its own package, or from its
project on GitHub if the package has none. It stops if it can't find one.
The program's tests check that the file matches Cargo.lock.
"""
import html, json, os, re, subprocess, sys, tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "THIRD-PARTY-NOTICES.txt")
RELEASES = {
    "Windows": ["x86_64-pc-windows-msvc"],
    "Mac": ["aarch64-apple-darwin", "x86_64-apple-darwin"],
    "Linux": ["x86_64-unknown-linux-gnu"],
    "Web": ["wasm32-unknown-unknown"],
}
# Packages without a license file, by their project: where it is, and what to take.
PROJECTS = {
    "AccessKit/accesskit": {"MIT": ["LICENSE-MIT", "LICENSE.chromium"], "Apache-2.0": ["LICENSE-APACHE", "LICENSE.chromium"]},
    "odilia-app/atspi": {"MIT": ["LICENSE-MIT.txt"]},
    "madsmtm/objc2": {"MIT": ["LICENSE-MIT.txt"]},
    "DoumanAsh/clipboard-win": {"BSL-1.0": ["LICENSE"]},
    "emilk/egui": {"MIT": ["LICENSE-MIT"]},
    "aclysma/profiling": {"MIT": ["LICENSE-MIT"]},
    "dbus2/zbus": {"MIT": ["LICENSE-MIT"]},
    "trunk-rs/trunk": {"MIT": ["LICENSE-MIT"]},
    "gimli-rs/addr2line": {"MIT": ["LICENSE-MIT"]},
    "gimli-rs/object": {"MIT": ["LICENSE-MIT"]},
    "jonas-schievink/adler": {"MIT": ["LICENSE-MIT"]},
    "Frommi/miniz_oxide": {"MIT": ["LICENSE-MIT.md"]},
}
# License files that are further down in a package, for parts of it.
INSIDE = {
    "tracing-core": ["src/spin/LICENSE"],
    "wayland-protocols": ["protocols/COPYING"],
    "wayland-protocols-plasma": ["plasma-wayland-protocols/COPYING.LIB"],
}
# Parts of Rust's standard library that are in a finished program, and where to
# look for the ones that Rust's own notices leave out.
STD_AT = {"addr2line": "gimli-rs/addr2line", "object": "gimli-rs/object",
          "adler2": "jonas-schievink/adler", "miniz_oxide": "Frommi/miniz_oxide"}
STD = ["addr2line", "adler2", "cfg-if", "dlmalloc", "foldhash", "gimli", "hashbrown", "libc",
       "memchr", "miniz_oxide", "object", "rustc-demangle"]
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""
LINE = "=" * 78


def run(*args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        lines = f.read().replace("\r\n", "\n").replace("\f", "\n").lstrip("\ufeff").split("\n")
    return "\n".join(l.rstrip() for l in lines).strip("\n") + "\n"


def kind(text):
    """Which license a file holds, as far as choosing one goes."""
    flat = " ".join(text.split())
    if "Apache License" in flat and "Version 2.0" in flat and len(flat) > 5000:
        return "Apache-2.0"
    if "to any person obtaining a copy of this software and" in flat:
        return "MIT"
    return "other"


def choose(expr):
    """The license that's relied on, where there's a choice."""
    if " AND " not in expr:
        options = [o.strip(" ()") for o in re.split(r" OR |/", expr)]
        for want in ["MIT", "Zlib", "BSD-3-Clause", "BSD-2-Clause", "ISC"]:
            if want in options:
                return want
        return options[0]
    return expr


GRANT = re.compile(r"Permission is hereby granted|Redistribution and use in|Permission to use, copy"
                   r"|conditions of distribution|END OF W3C LICENSE|Rich Felker", re.I)


def inside(folder):
    """The license notices in comments in a library's source, and who else it names."""
    grants, names = [], []
    for at, _, files in sorted(os.walk(os.path.join(folder, "src"))):
        for f in sorted(files):
            if not f.endswith(".rs"):
                continue
            text = read(os.path.join(at, f))
            for m in re.finditer(r"/\*.*?\*/|(?:^[ \t]*//[^\n]*\n)+", text, re.S | re.M):
                c = m[0].strip().removesuffix("*/")
                c = "\n".join(re.sub(r"^\s*(?:/?\*+!? ?|//[/!]? ?)+", "", l).rstrip() for l in c.split("\n")).strip()
                if GRANT.search(c):
                    grants.append(c + "\n")
                else:
                    names += [l.strip() for l in c.split("\n")
                              if re.match(r"\s*copyright (\(c\)|©|\d)", l, re.I) and len(l) < 120]
    return grants, sorted({re.sub(r"(\. See the COPYRIGHT|\. All rights reserved).*", "", n, flags=re.I).rstrip(".") for n in names})


class Projects:
    def __init__(self):
        self.dir = tempfile.mkdtemp()

    def files(self, url, license):
        name = re.sub(r".*github\.com/([^/]+/[^/]+?)(\.git)?(/.*)?$", r"\1", url or "")
        if name not in PROJECTS or license not in PROJECTS[name]:
            return None
        at = os.path.join(self.dir, name.replace("/", "_"))
        if not os.path.exists(at):
            run("git", "clone", "-q", "--depth", "1", f"https://github.com/{name}", at)
        return [read(os.path.join(at, f)) for f in PROJECTS[name][license]]


def main():
    meta = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    packages = {(p["name"], p["version"]): p for p in meta["packages"]}
    ours = {p["name"] for p in meta["packages"] if p["source"] is None}
    where = {}
    for release, targets in RELEASES.items():
        for t in targets:
            tree = run("cargo", "tree", "--locked", "-p", "knots-app", "--target", t,
                       "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}")
            for m in re.finditer(r"^(\S+) v(\S+)", tree, re.M):
                if m[1] not in ours:
                    where.setdefault((m[1], m[2]), []).append(release)
    where = {k: [r for r in RELEASES if r in v] for k, v in where.items()}

    projects, texts, used, problems = Projects(), {}, {}, []
    within, named = {}, {}
    for key in sorted(where):
        p = packages[key]
        folder = os.path.dirname(p["manifest_path"])
        license = choose(p["license"] or "")
        used[key] = license
        found = {f: read(os.path.join(folder, f)) for f in sorted(os.listdir(folder))
                 if re.match(r"(?i)(licen[sc]e|copying|copyright|notice|unlicense)", f)
                 and os.path.isfile(os.path.join(folder, f))}
        if key[0] == "epaint_default_fonts":
            take = projects.files(p["repository"], "MIT")
        elif license == "MIT":
            # Its MIT license, and anything else that isn't the other choice.
            take = [t for f, t in found.items() if kind(t) == "MIT"]
            take += [t for f, t in found.items() if re.match(r"(?i)notice|.*third", f)]
        elif " AND " in license:
            take = list(found.values())
        else:
            want = "Apache-2.0" if license.startswith("Apache") else "other"
            take = [t for f, t in found.items() if kind(t) == want or re.match(r"(?i)notice", f)]
        take = take or projects.files(p["repository"], license)
        if not take and license == "MIT" and p["authors"]:
            # Nothing anywhere but the license's name: the usual words, and who wrote it.
            people = ", ".join(re.sub(r" <.*?>", "", a) for a in p["authors"])
            take = [f"Copyright (c) {people}\n\n{MIT}"]
            print("no license file, so the usual MIT text:", key)
        if not take:
            problems.append(f"{key}: {p['license']} {list(found)}")
            continue
        take += [read(os.path.join(folder, f)) for f in INSIDE.get(key[0], [])]
        for r_, _, files in os.walk(folder):
            at = os.path.relpath(r_, folder).replace(os.sep, "/")
            for f in files:
                if at != "." and re.match(r"(?i)(licen[sc]e|copying)(\.|$)", f) and not f.endswith(".rs") \
                        and f"{at}/{f}" not in INSIDE.get(key[0], []):
                    problems.append(f"{key}: look at {at}/{f}, and add it to INSIDE")
        grants, people = inside(folder)
        if key[0].startswith("wayland-protocols-") and key[0] != "wayland-protocols-plasma":
            # These are made from protocol files that each have a notice of their own.
            for r_, _, files in sorted(os.walk(folder)):
                for f in sorted(files):
                    if f.endswith(".xml"):
                        m = re.search(r"<copyright>(.*?)</copyright>", read(os.path.join(r_, f)), re.S)
                        words = re.sub(r"<!\[CDATA\[|\]\]>", "", m[1])
                        grants.append("\n".join(l.strip() for l in words.strip().split("\n")) + "\n")
        have = " ".join(" ".join(t.split()) for t in take)
        for g in grants:
            if " ".join(g.split()) not in have and not (key[0] in ("pxfm", "moxcms") and "Radzivon" in g):
                within.setdefault(" ".join(g.split()), [g, set()])[1].add(f"{key[0]} {key[1]}")
        for n in people:
            if n not in have:
                named.setdefault(n, set()).add(key[0])
        for t in take:
            texts.setdefault(" ".join(t.split()), [t, []])[1].append(key)
    if problems:
        sys.exit("No license text found for:\n" + "\n".join(problems))

    o = []
    o.append(f"""THIRD-PARTY NOTICES FOR BUNCH-A-KNOTS
{LINE}

Bunch-a-Knots itself is under the MIT License; see LICENSE. It's built with the
work of many other people, listed here with their licenses. This one file covers
the Windows, Mac, Linux and web downloads. Part 1 says what is in each.

  1. What is in each download
  2. Fonts
  3. Rust's standard library
  4. Pictures
  5. License texts of the libraries
  6. Notices inside the libraries' source
  7. Used to build the program, but not in any download

Where a library offers a choice of licenses, the one named here is the one that
is relied on. This file is written by tools/notices.py.


{LINE}
1. WHAT IS IN EACH DOWNLOAD
{LINE}
""")
    for r in RELEASES:
        o.append(f"{r}: {sum(r in v for v in where.values())} libraries, the fonts, and Rust's standard library")
    o.append("\nW = Windows, M = Mac, L = Linux, B = web browser\n")
    for key, rel in sorted(where.items()):
        marks = "".join(c if r in rel else "-" for r, c in zip(RELEASES, "WMLB"))
        more = ", and see the note below" if key[0] == "wayland-protocols-plasma" or key[0] in ("wayland-protocols-misc", "sctk-adwaita") else ""
        o.append(f"  {marks}  {key[0]} {key[1]}  ({used[key]}{more})")
    o.append("""
A note on the Linux download: wayland-protocols-plasma is under the MIT License,
but it's made from descriptions written by KDE. The window library (winit) uses
one of them, blur.xml, in its code for blurring what's behind a window:

    SPDX-FileCopyrightText: 2015 Martin Gräßlin
    SPDX-FileCopyrightText: 2015 Marco Martin
    SPDX-License-Identifier: LGPL-2.1-or-later

That part is under the GNU Lesser General Public License, version 2.1 or later;
the text is in part 5. You may change that part and build the program again with
it. Everything needed is public:

    Bunch-a-Knots, with its list of exact versions (Cargo.lock):
        https://github.com/geodave810/BunchAKnots
    wayland-protocols-plasma: https://crates.io/crates/wayland-protocols-plasma
    KDE's descriptions: https://github.com/KDE/plasma-wayland-protocols

In the same way, server-decoration.xml in wayland-protocols-misc is under the
LGPL 2.1 or later (SPDX-FileCopyrightText: 2015 Martin Gräßlin). The program
doesn't use it. Its source: https://crates.io/crates/wayland-protocols-misc

sctk-adwaita, which draws the window's frame on some Linux desktops, is under
the MIT License. Its author writes that one piece of it, for placing the
pointer, is modeled on snui and so "technically" under the Mozilla Public
License 2.0 (https://mozilla.org/MPL/2.0/). The source of both is public:
    https://crates.io/crates/sctk-adwaita
    https://gitlab.com/snakedye/snui

The web version's page also holds a few lines of script written by Trunk and
wasm-bindgen, the tools that build it. Both are under the MIT License; their
notices are in part 5.
""")

    fonts = os.path.join(next(os.path.dirname(p["manifest_path"]) for k, p in packages.items()
                              if k[0] == "epaint_default_fonts"), "fonts")
    o.append(f"""
{LINE}
2. FONTS (in every download)
{LINE}

These come with egui, the library that draws the window. They're included as
they are, unchanged, and stay under their own licenses.

  Ubuntu Light       Copyright 2011 Canonical Ltd.
                     Ubuntu Font Licence 1.0
  Noto Emoji         Copyright 2013 Google Inc.
                     SIL Open Font License 1.1
  Hack               Copyright 2018 Source Foundry Authors, and
                     Copyright 2003 Bitstream, Inc.
                     MIT License and Bitstream Vera License
  emoji-icon-font    Copyright 2014 John Slegers
                     MIT License
""")
    known = {"UFL.txt", "OFL.txt", "Hack-Regular.txt", "emoji-icon-font-mit-license.txt",
             "Ubuntu-Light.ttf", "NotoEmoji-Regular.ttf", "Hack-Regular.ttf", "emoji-icon-font.ttf"}
    if set(os.listdir(fonts)) != known:
        sys.exit(f"The fonts have changed: {sorted(os.listdir(fonts))}. Bring part 2 up to date.")
    for name, f in [("Ubuntu Light", "UFL.txt"), ("Noto Emoji", "OFL.txt"), ("Hack", "Hack-Regular.txt"),
                    ("emoji-icon-font", "emoji-icon-font-mit-license.txt")]:
        o.append(f"---- {name} ----\n\n{read(os.path.join(fonts, f))}")

    doc = os.path.join(run("rustc", "--print", "sysroot").strip(), "share", "doc", "rust")
    page = open(os.path.join(doc, "COPYRIGHT-library.html"), encoding="utf-8").read()
    o.append(f"""
{LINE}
3. RUST'S STANDARD LIBRARY (in every download)
{LINE}

Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org).
Used under the MIT License:

{MIT}
Its tables of characters come from Unicode, under the Unicode License v3, which
is in part 5. Its compiler-builtins holds code from LLVM (Apache License 2.0
with the LLVM exception) and from musl's libm (MIT License, copyright 2005-2020
Rich Felker and others).

It includes these libraries. All are used under the MIT License unless it says
otherwise. Which of them are in a program depends on the computer it's for.
""")
    for name in STD:
        m = re.search(rf"<h3>[^<]*\b{re.escape(name)}-(\d[^<]*)</h3>(.*?)(?=<h3>|</body>)", page, re.S)
        if not m and name in STD_AT:
            text = projects.files(f"https://github.com/{STD_AT[name]}", "MIT")[0]
            o.append(f"  {name}: MIT License")
            o += [f"      {l.strip()}" for l in text.split("\n") if re.match(r"\s*copyright (\(c\)|©|\d)", l, re.I)]
            continue
        if not m:
            sys.exit(f"{name} isn't among the standard library's notices any more.")
        # Every copyright line that's given for it.
        plain = html.unescape(re.sub(r"<[^>]+>", "\n", m[2]))
        lines = {" ".join(l.split()) for l in plain.split("\n")}
        mine = sorted(l for l in lines if re.match(r"(?i)copyright (\(c\)|©|\d)", l) and "[yyyy]" not in l and len(l) < 120)
        note = "Zlib License; its text is in part 5" if name == "foldhash" else "MIT License"
        o.append(f"  {name}: {note}")
        o += [f"      {l}" for l in mine]
    o.append("")

    beads = len([f for f in os.listdir(os.path.join(ROOT, "knots-app", "beads")) if f.endswith(".png")])
    o.append(f"""
{LINE}
4. PICTURES
{LINE}

The {beads} stone beads are photographs from Bunch-a-Beads. Copyright © 2013–2027
David Bunch. All rights reserved. They aren't under the program's MIT License.

The program's icon is drawn by the program itself. The wall hanging
patterns are made by the program's own code, and use no pictures.


{LINE}
5. LICENSE TEXTS OF THE LIBRARIES
{LINE}
""")
    for t in projects.files("https://github.com/trunk-rs/trunk", "MIT"):
        texts.setdefault(" ".join(t.split()), [t, []])[1].append(("Trunk", "(web page script)"))
    for t, keys in sorted(texts.values(), key=lambda v: v[1][0]):
        o.append("-" * 78)
        line = ""
        for k in keys:
            word = f"{k[0]} {k[1]}" + ("," if k != keys[-1] else "")
            if len(line) + len(word) > 76:
                o.append(line.rstrip())
                line = ""
            line += word + " "
        o += [line.rstrip(), "-" * 78, "", t]

    o.append(f"""{LINE}
6. NOTICES INSIDE THE LIBRARIES' SOURCE
{LINE}

Some libraries hold pieces that came from somewhere else, with a notice in the
source itself. This software is based in part on the work of the Independent
JPEG Group.
""")
    for g, keys in sorted(within.values(), key=lambda v: sorted(v[1])[0]):
        o += ["-" * 78, "in " + ", ".join(sorted(keys)), "-" * 78, "", g]
    o += ["-" * 78, "Also named in the source, under the license of the library:", "-" * 78, ""]
    o += [f"  {n}  [{', '.join(sorted(k))}]" for n, k in sorted(named.items())]
    o.append(f"""

{LINE}
7. USED TO BUILD THE PROGRAM, BUT NOT IN ANY DOWNLOAD
{LINE}

These are named in Cargo.lock, but only help to build or test the program, or
are for other kinds of computers.
""")
    lock = open(os.path.join(ROOT, "Cargo.lock"), encoding="utf-8").read()
    for m in re.finditer(r'name = "([^"]+)"\nversion = "([^"]+)"', lock):
        if (m[1], m[2]) not in where and m[1] not in ours:
            o.append(f"  ----  {m[1]} {m[2]}")
    with open(OUT, "w", encoding="utf-8-sig", newline="\n") as f:
        f.write("\n".join(o) + "\n")
    print(f"{len(where)} libraries, {len(texts)} license texts, {os.path.getsize(OUT) // 1024} KB")


main()
