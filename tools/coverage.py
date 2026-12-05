#!/usr/bin/env python3
"""How much of CUI's public API Ryuko reaches.

    python tools/coverage.py            # totals
    python tools/coverage.py --missing  # also list the functions Ryuko never calls
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "ryuko-sys" / "upstream" / "cui" / "include" / "cui" / "cui.h"
SRC = ROOT / "ryuko" / "src"
# Small C helpers in the FFI crate reach a few variadic entry points Rust cannot.
GLUE = ROOT / "ryuko-sys" / "glue"

# CUI_API <type> name(  -- the return type may hold stars and qualifiers.
DECL = re.compile(r"^CUI_API\s+.*?\b(cui_[a-z0-9_]+)\s*\(", re.MULTILINE)
USED = re.compile(r"\bsys::(cui_[a-z0-9_]+)")
GLUE_USED = re.compile(r"\b(cui_[a-z0-9_]+)\s*\(")


def main(argv: list[str]) -> int:
    declared = sorted(set(DECL.findall(HEADER.read_text(encoding="utf-8"))))
    used = set()
    for path in SRC.glob("*.rs"):
        used.update(USED.findall(path.read_text(encoding="utf-8")))
    for path in GLUE.glob("*.c"):
        used.update(GLUE_USED.findall(path.read_text(encoding="utf-8")))

    wrapped = [name for name in declared if name in used]
    missing = [name for name in declared if name not in used]
    pct = 100.0 * len(wrapped) / len(declared) if declared else 0.0

    print(f"declared in cui.h: {len(declared)}")
    print(f"reached by ryuko:    {len(wrapped)}  ({pct:.1f}%)")
    print(f"never called:      {len(missing)}")

    if "--missing" in argv:
        print()
        for name in missing:
            print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
