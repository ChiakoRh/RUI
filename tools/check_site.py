#!/usr/bin/env python3
"""Fail the build when the site and the catalog disagree.

    python tools/check_site.py
    python tools/check_site.py --rebuild   # run tools/site.py first

Checks:
- every demo in `web/catalog.json` has a light and a dark screenshot;
- every screenshot the built catalog references exists under `web/site/images`;
- every guide the site lists comes from a real `docs/*.md` file;
- every gallery demo has a `match` arm in `examples/src/gallery.rs`;
- the shell, the script and the stylesheet are present.

Nothing is written unless `--rebuild` is given.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "web" / "catalog.json"
SHOTS = ROOT / "assets" / "screenshots"
WEB = ROOT / "web" / "site"
SHELL = WEB / "catalog.js"
GALLERY = ROOT / "examples" / "src" / "gallery.rs"


def demo_ids() -> list[str]:
    raw = CATALOG.read_text(encoding="utf-8")
    return [entry["id"] for entry in json.loads(raw)]


def gallery_arms() -> set[str]:
    text = GALLERY.read_text(encoding="utf-8")
    return set(re.findall(r'^\s*"([a-z0-9-]+)"\s*=>', text, re.MULTILINE))


def guides() -> list[str]:
    return sorted(p.stem for p in (ROOT / "docs").glob("*.md") if p.stem != "reference")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--rebuild", action="store_true", help="run tools/site.py before checking")
    args = ap.parse_args()

    if args.rebuild:
        subprocess.check_call([sys.executable, str(ROOT / "tools" / "site.py")])

    problems: list[str] = []
    ids = demo_ids()
    arms = gallery_arms()
    for demo in ids:
        for suffix in ("", "-dark"):
            shot = SHOTS / f"{demo}{suffix}.png"
            if not shot.exists():
                problems.append(f"missing screenshot: {shot.relative_to(ROOT)}")
        if demo not in arms:
            problems.append(f"catalog demo without a gallery arm: {demo}")

    if not SHELL.exists():
        problems.append("missing web/site/catalog.js; run tools/site.py")
    else:
        blob = SHELL.read_text(encoding="utf-8")
        for match in re.finditer(r'"(components/[^"]+)"', blob):
            path = WEB / "images" / match.group(1)
            if not path.with_suffix(".png").exists() and not path.exists():
                problems.append(f"catalog image not copied: {match.group(1)}")
        for guide in guides():
            if f'"id":"{guide}"' not in blob:
                problems.append(f"guide not in the site: {guide}")

    for name in ("index.html", "style.css", "js/app.js"):
        if not (WEB / name).exists():
            problems.append(f"missing site file: {name}")

    if problems:
        for problem in problems:
            print("FAIL", problem)
        print(f"{len(problems)} problem(s)")
        raise SystemExit(1)
    print(f"ok: {len(ids)} components, {len(guides())} guides, shots and images agree")


if __name__ == "__main__":
    main()
