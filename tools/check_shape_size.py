#!/usr/bin/env python3
"""Check that a build's executables stay inside their size ceiling.

    python tools/check_shape_size.py target/release/hello.exe
    python tools/check_shape_size.py --ceiling 3072 target/release/*.exe

Prints every file, the ceiling and the headroom, and exits non-zero when one is
over. Use it after `cargo build --release -p ryuko-examples` to catch a blob that
crept into the widget layer. On Windows the binaries end in `.exe`; elsewhere
the same names have no extension.
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

DEFAULT_CEILING_KIB = 4096


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("binaries", nargs="+", type=Path, help="the executables to weigh")
    ap.add_argument("--ceiling", type=int, default=DEFAULT_CEILING_KIB, help="the ceiling in KiB")
    args = ap.parse_args()

    ceiling = args.ceiling * 1024
    failed = False
    for path in args.binaries:
        if not path.exists():
            print(f"MISSING {path}")
            failed = True
            continue
        size = path.stat().st_size
        headroom = ceiling - size
        verdict = "ok" if size <= ceiling else "OVER"
        print(f"{verdict:>4}  {path.name}: {size} bytes, {headroom:+} against {ceiling}")
        failed |= size > ceiling
    if failed:
        print("FAIL: a binary is over its size ceiling")
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
