#!/usr/bin/env python3
"""Stamp the content version of the shared chrome onto every reference to it.

`chrome/chrome.css` and `chrome/chrome.js` are served from fixed URLs because
five pages load them by path. A fixed URL with no cache policy lets a browser
keep its old copy after a deploy: on 2026-12-15 the new home page rendered
with the previous `chrome.css`, and the header and the footer lost every rule
the revamp had added. Each reference carries `?v=<hash>` now, so a change to
either file gives every page a URL no browser has seen.

The stamp is the first ten hex digits of SHA-256 over `chrome.css` followed
by `chrome.js`. The two move together on purpose: the script's panel
breakpoint has to match the stylesheet's, so one of them alone is never the
right version.

`src/main.rs` pins the same stamp with the same digest, so `cargo test` fails
on a stale one as well. Change the digest here and there together.

Usage:
    python3 scripts/stamp_chrome.py          # rewrite the five references
    python3 scripts/stamp_chrome.py --check  # fail if any is out of date
"""

from __future__ import annotations

import argparse
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Hashed in this order.
ASSETS = ("chrome/chrome.css", "chrome/chrome.js")
STAMP_LEN = 10

# Every file that links the chrome by URL. Each carries one stylesheet
# reference and one script reference, no more and no fewer.
TARGETS = (
    "index.html",
    "stats/index.html",
    "src/root-files/download/index.html",
    "src/root-files/404.html",
    "scripts/upload-prerelease.sh",
)

# `href="/chrome.css"` and `src="/chrome.js"`, bare or already stamped. The
# attribute and the leading slash anchor it: the Trunk copy links
# (`href="chrome/chrome.css"`) and the prerelease script's own
# `grep -q "chrome.css"` check are not references and must stay as they are.
REFERENCE = re.compile(r'(href|src)="/chrome\.(css|js)(?:\?v=[0-9a-f]+)?"')


def stamp() -> str:
    """Ten hex digits of SHA-256 over the two chrome files, css first."""
    digest = hashlib.sha256()
    for asset in ASSETS:
        digest.update((ROOT / asset).read_bytes())
    return digest.hexdigest()[:STAMP_LEN]


def render(source: str, version: str) -> str:
    """The file as it should be: every chrome reference at `version`."""
    found: list[str] = []

    def swap(match: re.Match[str]) -> str:
        found.append(match.group(2))
        return f'{match.group(1)}="/chrome.{match.group(2)}?v={version}"'

    out = REFERENCE.sub(swap, source)
    if sorted(found) != ["css", "js"]:
        raise SystemExit(
            f"stamp_chrome: expected one /chrome.css and one /chrome.js reference, "
            f"found {found or 'none'}"
        )
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description="Stamp the chrome content version on every reference.")
    parser.add_argument("--check", action="store_true", help="verify without writing")
    args = parser.parse_args()

    version = stamp()
    stale = 0
    for name in TARGETS:
        target = ROOT / name
        if not target.is_file():
            print(f"stamp_chrome: missing {name}", file=sys.stderr)
            return 1
        current = target.read_bytes().decode("utf-8")
        try:
            wanted = render(current, version)
        except SystemExit as err:
            print(f"stamp_chrome: {name}: {err}", file=sys.stderr)
            return 1
        if wanted == current:
            print(f"stamp_chrome: {name} up to date")
            continue
        if args.check:
            stale += 1
            print(
                f"stamp_chrome: {name} is out of date, run: python3 scripts/stamp_chrome.py",
                file=sys.stderr,
            )
            continue
        target.write_bytes(wanted.encode("utf-8"))
        print(f"stamp_chrome: stamped {name} at {version}")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main())
