#!/usr/bin/env python3
"""Write the component, guide and reference pages.

    python tools/site.py                # write web/*.html
    python tools/site.py --check        # fail if a page is out of date
    python tools/site.py --base URL     # also write sitemap.xml and robots.txt

The catalog in `web/catalog.json` says which widgets have a demo; `docs/reference.md`
supplies the signature and the doc comment, so nothing is written twice.
"""

import html
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "web"
IMAGES = WEB / "images"
DOCS = ROOT / "docs"
SHOTS = ROOT / "assets" / "screenshots"
LOGOS = ["favicon.svg", "ryuko-mark-dark.svg", "ryuko-mark-light.svg"]

esc = html.escape

SHELL = """<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#121212">
<title>{title}</title>
<meta name="description" content="{desc}">
<link rel="icon" href="images/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="cui/tokens.css">
<link rel="stylesheet" href="cui/components.css">
<link rel="stylesheet" href="site.css">
</head>
<body>

<header class="nav">
  <div class="wrap nav-inner">
    <a class="brand" href="index.html">
      <img src="images/ryuko-mark-dark.svg" width="22" height="22" alt="">
      <span>Ryuko</span>
    </a>
    <nav class="nav-links">
      <a href="components.html">Components</a>
      <a href="guide-getting-started.html">Guide</a>
      <a href="reference.html">Reference</a>
      <a href="https://github.com/ChiakoRh/Ryuko">GitHub</a>
    </nav>
  </div>
</header>

<main>
<div class="wrap prose">
{body}
</div>
</main>

<footer class="footer">
  <div class="wrap footer-inner">
    <p class="text-3 small">MIT. Built on <a href="https://github.com/yappologistic/CUI">CUI</a>
    by yappologistic, pinned at 6864776.</p>
    <p class="text-3 small">
      <a href="https://github.com/ChiakoRh/Ryuko/blob/main/README.md">README</a> &middot;
      <a href="reference.html">Reference</a> &middot;
      <a href="https://github.com/ChiakoRh/Ryuko">GitHub</a>
    </p>
  </div>
</footer>

</body>
</html>
"""


def page(title: str, desc: str, body: str) -> str:
    desc = " ".join(desc.split())
    if len(desc) > 180:
        desc = desc[:177].rsplit(" ", 1)[0] + "."
    return SHELL.format(title=esc(title), desc=esc(desc), body=body)


def anchor(title: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")


def link(target: str) -> str:
    """Repo links point at GitHub; the site ships only `web/`."""
    if not target.startswith("../"):
        return target.replace(".md", ".html")
    path = target[3:]
    kind = "blob" if "." in path.rsplit("/", 1)[-1] else "tree"
    return f"https://github.com/ChiakoRh/Ryuko/{kind}/main/{path}"


def inline(text: str) -> str:
    text = esc(text)
    text = re.sub(r"`([^`]+)`", r"<code>\1</code>", text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", text)
    return re.sub(
        r"\[([^\]]+)\]\(([^)]+)\)",
        lambda m: f'<a href="{link(m.group(2))}">{m.group(1)}</a>',
        text,
    )


def markdown(text: str) -> str:
    """The subset the docs use: headings, lists, tables, fences, inline marks."""
    out: list[str] = []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("```"):
            body = []
            i += 1
            while i < len(lines) and not lines[i].startswith("```"):
                body.append(lines[i])
                i += 1
            out.append(f'<pre class="code"><code>{esc(chr(10).join(body))}</code></pre>')
            i += 1
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append([cell.strip() for cell in lines[i].strip().strip("|").split("|")])
                i += 1
            head, *body = [row for row in rows if not set("".join(row)) <= set("-: ")]
            cells = "".join(f"<th>{inline(cell)}</th>" for cell in head)
            out.append(f"<table><thead><tr>{cells}</tr></thead><tbody>")
            for row in body:
                cells = "".join(f"<td>{inline(cell)}</td>" for cell in row)
                out.append(f"<tr>{cells}</tr>")
            out.append("</tbody></table>")
        elif line.startswith("#"):
            level = len(line) - len(line.lstrip("#"))
            title = line[level:].strip()
            out.append(f'<h{level} id="{anchor(title)}">{inline(title)}</h{level}>')
            i += 1
        elif line.startswith("- "):
            out.append("<ul>")
            while i < len(lines) and lines[i].startswith("- "):
                out.append(f"<li>{inline(lines[i][2:].strip())}</li>")
                i += 1
            out.append("</ul>")
        elif line.strip():
            para = []
            while i < len(lines) and lines[i].strip() and not lines[i].startswith(
                ("#", "- ", "```", "|")
            ):
                para.append(lines[i].strip())
                i += 1
            out.append(f"<p>{inline(' '.join(para))}</p>")
        else:
            i += 1
    return "\n".join(out)


def reference() -> dict[str, tuple[str, str]]:
    """`Ui::button` -> (signature, doc) for every entry in docs/reference.md."""
    text = (DOCS / "reference.md").read_text(encoding="utf-8")
    found = re.findall(
        r"### `([^`]+)`\n```rust\n(.*?)\n```\n(.*?)(?=\n### `|\n## |\Z)", text, re.S
    )
    return {name: (sig, " ".join(doc.split())) for name, sig, doc in found}


def catalog() -> list[dict]:
    return json.loads((WEB / "catalog.json").read_text(encoding="utf-8"))


def copy_images(demos: list[dict]) -> tuple[int, list[str]]:
    """Puts every image the site uses inside web/, so the folder deploys alone."""
    IMAGES.mkdir(exist_ok=True)
    sources = [SHOTS / f"{demo['id']}.png" for demo in demos]
    sources += sorted(SHOTS.glob("ryuko-*.png"))
    sources += [ROOT / "assets" / name for name in LOGOS]
    copied, stale = 0, []
    for source in sources:
        target = IMAGES / source.name
        data = source.read_bytes()
        if not target.exists() or target.read_bytes() != data:
            stale.append(target.name)
            if "--check" not in sys.argv:
                target.write_bytes(data)
                copied += 1
    return copied, stale


def components_page(demos: list[dict], ref: dict) -> str:
    groups: dict[str, list[dict]] = {}
    for demo in demos:
        groups.setdefault(demo["group"], []).append(demo)

    body = [
        "<h1>Components</h1>",
        '<p class="lead">Every widget below is drawn by CUI and wrapped by Ryuko. '
        "Each image is a real frame from the <code>gallery</code> binary, not a mockup.</p>",
    ]
    for group, items in groups.items():
        body.append(f"<h2>{esc(group)}</h2>")
        body.append('<div class="cards">')
        for item in items:
            sig, doc = ref.get(f"Ui::{item['fn']}", ("", ""))
            summary = doc.split(".")[0] if doc else item["title"]
            body.append(
                f'<a href="c-{item["id"]}.html">'
                f'<img src="images/{item["id"]}.png" alt="{esc(item["title"])}" loading="lazy">'
                f"<span>{esc(item['title'])}</span>"
                f"<small>{esc(summary)}</small></a>"
            )
        body.append("</div>")
    return page(
        "Components - Ryuko",
        "Every CUI widget Ryuko wraps, with a real rendered frame for each.",
        "\n".join(body),
    )


def widget_page(demo: dict, ref: dict) -> str:
    sig, doc = ref.get(f"Ui::{demo['fn']}", ("", ""))
    tags = "".join(f'<span class="tag">{esc(tag)}</span>' for tag in demo["tags"])
    link = anchor("Ui::" + demo["fn"])
    body = [
        f'<p class="crumb"><a href="components.html">Components</a> / {esc(demo["group"])}</p>',
        f"<h1>{esc(demo['title'])}</h1>",
        f"<p>{esc(doc or demo['title'])}</p>",
        f'<p class="tags">{tags}</p>',
        f'<figure class="shot"><img src="images/{demo["id"]}.png" '
        f'alt="{esc(demo["title"])} rendered by Ryuko">'
        f"<figcaption>Rendered headlessly by <code>gallery {demo['id']}</code> at 2x.</figcaption></figure>",
        "<h2>Signature</h2>",
        f'<pre class="code"><code>{esc(sig)}</code></pre>',
        "<h2>Example</h2>",
        f'<pre class="code"><code>{esc(example(demo))}</code></pre>',
        "<p>Every option type has <code>Default</code>, so "
        "<code>Default::default()</code> means CUI's defaults.</p>",
        f'<p><a href="reference.html#{link}">All methods on <code>Ui</code></a></p>',
    ]
    return page(
        f"{demo['title']} - Ryuko",
        doc or f"{demo['title']}, a CUI widget wrapped by Ryuko.",
        "\n".join(body),
    )


def example(demo: dict) -> str:
    """The call the gallery makes, so the page shows the code that drew it."""
    gallery = (ROOT / "examples" / "src" / "gallery.rs").read_text(encoding="utf-8")
    start = gallery.find(f'"{demo["id"]}" =>')
    if start < 0:
        return f"ui.{demo['fn']}(..);"
    # Every arm starts at eight spaces; the next one ends this block.
    rest = gallery[start + 1 :]
    match = re.search(r"\n {8}(?:\"|_)", rest)
    block = rest[: match.start()] if match else rest
    lines = block.splitlines()[1:]
    lines = [line for line in lines if line.strip()]
    if lines:
        indent = min(len(line) - len(line.lstrip()) for line in lines)
        lines = [line[indent:] for line in lines]
    # Drop the arm's closing brace, which belongs to the match.
    while lines and lines[-1].strip() in ("}", "};"):
        lines.pop()
    return "\n".join(lines)


def guide_pages() -> list[tuple[str, str]]:
    pages = []
    for path in sorted(DOCS.glob("*.md")):
        if path.stem == "reference":
            continue
        name = f"guide-{path.stem}.html"
        text = path.read_text(encoding="utf-8")
        title = text.splitlines()[0].lstrip("# ").strip()
        pages.append((name, page(f"{title} - Ryuko", title, markdown(text))))
    reference_text = (DOCS / "reference.md").read_text(encoding="utf-8")
    pages.append(
        (
            "reference.html",
            page(
                "Function reference - Ryuko",
                "Every public Ryuko method, generated from its doc comment.",
                markdown(reference_text),
            ),
        )
    )
    return pages


def sitemap(pages: list[str], base: str) -> tuple[str, str]:
    base = base.rstrip("/") + "/"
    urls = "".join(f"<url><loc>{esc(base + name)}</loc></url>" for name in pages)
    xml = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
        f"{urls}</urlset>\n"
    )
    robots = f"User-agent: *\nAllow: /\nSitemap: {base}sitemap.xml\n"
    return xml, robots


def main(argv: list[str]) -> int:
    base = ""
    if "--base" in argv:
        base = argv[argv.index("--base") + 1]

    demos = catalog()
    ref = reference()
    copied, stale_images = copy_images(demos)
    files: list[tuple[str, str]] = [("components.html", components_page(demos, ref))]
    files += [(f"c-{demo['id']}.html", widget_page(demo, ref)) for demo in demos]
    files += guide_pages()

    stale = list(stale_images)
    for name, text in files:
        path = WEB / name
        if "--check" in argv:
            current = path.read_text(encoding="utf-8") if path.exists() else ""
            if current != text:
                stale.append(name)
        else:
            path.write_text(text, encoding="utf-8", newline="\n")

    if base:
        xml, robots = sitemap([name for name, _ in files], base)
        if "--check" in argv:
            for name, text in (("sitemap.xml", xml), ("robots.txt", robots)):
                current = (WEB / name).read_text(encoding="utf-8") if (WEB / name).exists() else ""
                if current != text:
                    stale.append(name)
        else:
            (WEB / "sitemap.xml").write_text(xml, encoding="utf-8", newline="\n")
            (WEB / "robots.txt").write_text(robots, encoding="utf-8", newline="\n")

    if "--check" in argv:
        if stale:
            print(f"{len(stale)} page(s) out of date; run tools/site.py")
            for name in stale[:10]:
                print(f"  {name}")
            return 1
        print("site is up to date")
        return 0

    print(f"wrote {len(files)} page(s) and {copied} image(s) to web/")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
