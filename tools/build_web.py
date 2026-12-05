#!/usr/bin/env python3
"""Build the live preview module and copy it into the site.

    python tools/build_web.py

The crate in web/preview is a cdylib: ryuko-sys compiles CUI with clang for
wasm32, and the Rust module supplies the scene table. The result is one small
.wasm file that web/site/js/preview.js loads; components without a scene keep
their PNG shot.

Requirements: clang and wasm-ld on PATH, and the Rust wasm target:

    rustup target add wasm32-unknown-unknown
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATE = ROOT / "web" / "preview"
WASM = CRATE / "target" / "wasm32-unknown-unknown" / "release" / "ryuko_preview.wasm"
OUT = ROOT / "web" / "site" / "wasm" / "ryuko-preview.wasm"


def main() -> int:
    for tool in ("cargo", "clang", "wasm-ld"):
        if shutil.which(tool) is None:
            print(f"missing {tool} on PATH", file=sys.stderr)
            return 1

    command = [
        "cargo", "build",
        "--manifest-path", str(CRATE / "Cargo.toml"),
        "--target", "wasm32-unknown-unknown",
        "--release",
    ]
    print(" ".join(command))
    result = subprocess.run(command, cwd=ROOT)
    if result.returncode != 0:
        return result.returncode

    OUT.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(WASM, OUT)
    print(f"wrote {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
