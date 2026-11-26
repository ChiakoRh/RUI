#!/usr/bin/env python3
"""Run the example binaries and check the screenshots they write.

    python tools/screenshots.py           # run every example, then check
    python tools/screenshots.py --check   # only check that the files exist
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHOTS = ROOT / "assets" / "screenshots"

# hello opens a window, so it is not here.
BINS = ["snapshot", "layout", "canvas", "more", "charts", "content", "chrome", "viz"]


def main(argv: list[str]) -> int:
    check_only = "--check" in argv
    missing: list[Path] = []

    for name in BINS:
        png = SHOTS / f"rui-{name}.png"
        if not check_only:
            run = subprocess.run(
                ["cargo", "run", "-q", "-p", "rui-examples", "--bin", name],
                cwd=ROOT,
            )
            if run.returncode != 0:
                print(f"FAIL {name}: exit {run.returncode}")
                missing.append(png)
                continue
        if not png.exists():
            print(f"MISSING {png.relative_to(ROOT)}")
            missing.append(png)
        else:
            print(f"ok {png.relative_to(ROOT)}  {png.stat().st_size} bytes")

    if missing:
        print(f"\n{len(missing)} screenshot(s) missing")
        return 1
    print(f"\n{len(BINS)} screenshots present")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
