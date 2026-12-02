#!/usr/bin/env python3
"""Run the example binaries and check the screenshots they write.

    python tools/screenshots.py           # run every example, then check
    python tools/screenshots.py --check   # only check that the files exist
    python tools/screenshots.py button    # only the catalog demos named

The catalog demos come from `web/catalog.json` and render through the `gallery`
binary, one widget per image, at 2x.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHOTS = ROOT / "assets" / "screenshots"
CATALOG = ROOT / "web" / "catalog.json"

# hello opens a window, so it is not here.
BINS = ["snapshot", "layout", "canvas", "more", "charts", "content", "chrome", "viz"]


def catalog() -> list[dict]:
    return json.loads(CATALOG.read_text(encoding="utf-8"))


def main(argv: list[str]) -> int:
    check_only = "--check" in argv
    only = [arg for arg in argv if not arg.startswith("-")]
    missing: list[Path] = []

    for name in BINS:
        png = SHOTS / f"ryuko-{name}.png"
        if not check_only:
            run = subprocess.run(
                ["cargo", "run", "-q", "-p", "ryuko-examples", "--bin", name],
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

    demos = [demo for demo in catalog() if not only or demo["id"] in only]
    for demo in demos:
        # the site shows each demo in both themes: light, then the -dark pair
        for theme in ("light", "dark"):
            suffix = "-dark" if theme == "dark" else ""
            png = SHOTS / f"{demo['id']}{suffix}.png"
            if not check_only:
                run = subprocess.run(
                    [
                        "cargo", "run", "-q", "-p", "ryuko-examples", "--bin", "gallery",
                        "--", demo["id"], str(png), "--scale", "2", "--theme", theme,
                    ],
                    cwd=ROOT,
                )
                if run.returncode != 0:
                    print(f"FAIL {demo['id']} ({theme}): exit {run.returncode}")
                    missing.append(png)
                    continue
            if not png.exists():
                print(f"MISSING {png.relative_to(ROOT)}")
                missing.append(png)
            else:
                print(f"ok {png.relative_to(ROOT)}  {png.stat().st_size} bytes")

    total = len(BINS) + len(demos) * 2
    if missing:
        print(f"\n{len(missing)} of {total} screenshot(s) missing")
        return 1
    print(f"\n{total} screenshots present")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
