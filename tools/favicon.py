#!/usr/bin/env python3
"""Draw the favicon: the letter R as outlines, so no font has to load.

    python tools/favicon.py

The glyph comes from Yu Gothic, the same face as the wordmark, and is written
as a path into `assets/ryuko-favicon.svg`.
"""

from pathlib import Path

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
FONT = Path(r"C:\Windows\Fonts\YuGothB.ttc")
SIZE = 64
BOX = 12.0  # the glyph sits in a 40x40 square, inset by this


def main() -> int:
    font = TTFont(FONT, fontNumber=0)
    cmap = font.getBestCmap()
    name = cmap[ord("R")]
    glyphs = font.getGlyphSet()
    glyph = glyphs[name]

    pen = SVGPathPen(glyphs)
    glyph.draw(pen)
    d = pen.getCommands()

    bounds = BoundsPen(glyphs)
    glyph.draw(bounds)
    x0, y0, x1, y1 = bounds.bounds
    scale = (SIZE - BOX * 2) / max(x1 - x0, y1 - y0)
    tx = (SIZE - (x1 - x0) * scale) / 2 - x0 * scale
    ty = (SIZE + (y1 - y0) * scale) / 2 + y0 * scale

    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}">'
        f'<title>Ryuko</title>'
        f'<rect width="{SIZE}" height="{SIZE}" rx="14" fill="#111213"/>'
        f'<path d="{d}" fill="#f5f5f5" transform="translate({tx:.2f} {ty:.2f}) scale({scale:.5f} {-scale:.5f})"/>'
        f"</svg>\n"
    )
    out = ROOT / "assets" / "ryuko-favicon.svg"
    out.write_text(svg, encoding="utf-8")
    print(f"wrote {out.relative_to(ROOT)}  {len(svg)} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
