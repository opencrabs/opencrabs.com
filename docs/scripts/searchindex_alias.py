#!/usr/bin/env python3
# Write a stable alias for the mdbook search index.
#
# mdbook serves the search index at a content-hashed name (searchindex-<hash>.js)
# that changes on every rebuild, so an agent cannot hardcode the URL: it would
# have to fetch a page first, parse the path out of the HTML, then follow it.
# The alias is the same index as pure JSON at a fixed name (searchindex.json),
# generated from the hashed file on every build so the two can never drift:
# whatever the book serves, the alias carries.
#
# The hashed file wraps the index in JS so the browser can import it:
#   window.search = Object.assign(window.search, JSON.parse('<json>'));
# The JSON sits inside a JS single-quoted string, so single quotes and
# backslashes are escaped and must be unescaped before json.loads sees them.
# The unescaped payload is validated with json.loads before it is written or
# accepted: a wrong unwrap fails loudly instead of shipping a broken alias.

import json
import re
import sys
from pathlib import Path

DOCS = Path(__file__).resolve().parent.parent
BOOK = DOCS / "book"
ALIAS = BOOK / "searchindex.json"
PREFIX = "window.search = Object.assign(window.search, JSON.parse('"
SUFFIX = "'));"


def fail(msg: str) -> "None":
    print(f"searchindex_alias: {msg}", file=sys.stderr)
    sys.exit(1)


def index_payload() -> str:
    hashed = sorted(BOOK.glob("searchindex-*.js"))
    if len(hashed) != 1:
        fail(f"expected exactly one hashed search index in {BOOK}, found {len(hashed)}")
    raw = hashed[0].read_text(encoding="utf-8")
    if not (raw.startswith(PREFIX) and raw.endswith(SUFFIX)):
        fail(f"unexpected wrapper in {hashed[0].name}, update the extractor")
    inner = raw[len(PREFIX):-len(SUFFIX)]
    payload = re.sub(r"\\(.)", r"\1", inner, flags=re.S)
    json.loads(payload)
    return payload


def main() -> int:
    payload = index_payload()
    if "--check" in sys.argv[1:]:
        if not ALIAS.exists():
            fail("searchindex.json is missing, run: python3 docs/scripts/searchindex_alias.py")
        if ALIAS.read_text(encoding="utf-8") != payload:
            fail("searchindex.json is stale, run: python3 docs/scripts/searchindex_alias.py")
        print("ok: searchindex.json matches the hashed search index")
        return 0
    ALIAS.write_text(payload, encoding="utf-8")
    print(f"ok: wrote {ALIAS.relative_to(DOCS)} ({ALIAS.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
