#!/usr/bin/env python3
"""Regenerate ryuko/src/icons.rs from CUI's cui_icons.h.

    python tools/icons.py           # rewrite the file
    python tools/icons.py --check   # fail if the file is out of date
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "ryuko-sys" / "upstream" / "cui" / "include" / "cui" / "cui_icons.h"
OUT = ROOT / "ryuko" / "src" / "icons.rs"

DEFINE = re.compile(r'^#define CUI_ICON_([A-Z0-9_]+)\s+"((?:\\x[0-9a-fA-F]{2})+)')

HEAD = (
    "//! CUI's Lucide icon glyphs, generated from `cui_icons.h`.\n"
    "//! Pass one as an icon name, for example `icons::ROCKET`.\n"
    "\n"
)


def glyph(escapes: str) -> str:
    """CUI stores a UTF-8 private-use codepoint as \\x escapes; Rust wants the codepoint."""
    raw = bytes(int(pair, 16) for pair in re.findall(r"\\x([0-9a-fA-F]{2})", escapes))
    return raw.decode("utf-8")


def render() -> str:
    icons = []
    for line in HEADER.read_text(encoding="utf-8").splitlines():
        match = DEFINE.match(line)
        if match:
            icons.append((match.group(1), glyph(match.group(2))))
    # The existing file sorts `_` before letters, so `CHEVRON_UP` precedes `CHEVRONS_LEFT`.
    icons.sort(key=lambda item: item[0].replace("_", " "))
    body = "".join(f'pub const {name}: &str = "\\u{{{ord(ch):04x}}}";\n' for name, ch in icons)
    return HEAD + body


def main(argv: list[str]) -> int:
    wanted = render()
    current = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
    if "--check" in argv:
        if wanted != current:
            print(f"{OUT.relative_to(ROOT)} is out of date; run tools/icons.py")
            return 1
        print(f"{OUT.relative_to(ROOT)} is up to date")
        return 0
    if wanted == current:
        print(f"{OUT.relative_to(ROOT)} unchanged")
        return 0
    OUT.write_text(wanted, encoding="utf-8", newline="\n")
    print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
