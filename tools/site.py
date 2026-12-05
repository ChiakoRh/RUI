#!/usr/bin/env python3
"""Build the site: one catalog blob for the SPA, the shell page, and the images.

    python tools/site.py

`web/site/catalog.js` is the single list the page reads: components, their demos,
the generated function reference and the guides. `web/site/index.html` is the shell
around it. The design is CUI's own docs site; the content is Ryuko's.
"""

import json
import hashlib
import re
import shutil
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "web" / "site"
CATALOG = ROOT / "web" / "catalog.json"
DOCS = ROOT / "docs"
SHOTS = ROOT / "assets" / "screenshots"
GALLERY = ROOT / "examples" / "src" / "gallery.rs"
GITHUB = "https://github.com/ChiakoRh/Ryuko"


def esc(text: str) -> str:
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


def anchor(title: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")


def link(target: str) -> str:
    """Repo links point at GitHub; the site ships only `web/`."""
    if not target.startswith("../"):
        return target.replace(".md", ".html")
    path = target[3:]
    kind = "blob" if "." in path.rsplit("/", 1)[-1] else "tree"
    return f"{GITHUB}/{kind}/main/{path}"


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


def plain(html: str) -> str:
    """Summary text: the HTML the docs carry, without the tags."""
    text = re.sub(r"<[^>]+>", "", html)
    return " ".join(text.split())


def reference() -> tuple[dict[str, tuple[str, str, int]], list[dict]]:
    """Every `Ui::button` entry, and the sections the reference page shows."""
    text = (DOCS / "reference.md").read_text(encoding="utf-8")
    lines = text.splitlines()
    sections: list[dict] = []
    found: dict[str, tuple[str, str, int]] = {}
    cur: dict | None = None
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("## "):
            title = line[3:].strip().strip("`")
            cur = {"title": title, "header": "ryuko/src", "guide": None, "id": anchor(title), "fns": []}
            sections.append(cur)
            i += 1
        elif line.startswith("### ") and cur is not None:
            name = line[4:].strip().strip("`")
            i += 1
            sig = ""
            if i < len(lines) and lines[i].startswith("```"):
                i += 1
                body = []
                while i < len(lines) and not lines[i].startswith("```"):
                    body.append(lines[i])
                    i += 1
                sig = "\n".join(body)
                i += 1
            doc = []
            while i < len(lines) and not lines[i].startswith(("### ", "## ")):
                doc.append(lines[i])
                i += 1
            doc_html = inline(" ".join(d.strip() for d in doc if d.strip()))
            cur["fns"].append({"name": name, "sig": sig, "doc": doc_html, "line": i, "opts": None, "page": None})
            found[name] = (sig, doc_html, i)
        else:
            i += 1
    return found, sections


def png_size(path: Path) -> tuple[int, int]:
    try:
        head = path.read_bytes()[:24]
    except OSError:
        return (0, 0)
    if head[:8] != b"\x89PNG\r\n\x1a\n":
        return (0, 0)
    return struct.unpack(">II", head[16:24])


def gallery_arms() -> dict[str, tuple[int, str]]:
    """Each demo's Rust arm in `examples/src/gallery.rs`: (line, code)."""
    text = GALLERY.read_text(encoding="utf-8")
    lines = text.splitlines()
    arms: dict[str, tuple[int, str]] = {}
    for i, line in enumerate(lines):
        m = re.match(r'\s*"([a-z0-9-]+)" => \{', line)
        if not m:
            continue
        depth = 0
        quote = ""
        escaped = False
        end = i
        for j in range(i, len(lines)):
            row = lines[j]
            k = 0
            while k < len(row):
                ch = row[k]
                if quote:
                    if escaped:
                        escaped = False
                    elif ch == "\\":
                        escaped = True
                    elif ch == quote:
                        quote = ""
                    k += 1
                    continue
                if ch == "/" and k + 1 < len(row) and row[k + 1] == "/":
                    break
                if ch in "\"'":
                    quote = ch
                elif ch == "{":
                    depth += 1
                elif ch == "}":
                    depth -= 1
                    if depth == 0:
                        end = j
                        break
                k += 1
            if end == j and depth == 0:
                break
        body = lines[i : end + 1]
        body[0] = re.sub(r'^\s*"[a-z0-9-]+" => ', "", body[0])
        code = "\n".join("    " + row[4:] if row.startswith("    ") else row for row in body)
        arms[m.group(1)] = (i + 1, code)
    return arms


def guides() -> list[dict]:
    out = []
    for path in sorted(DOCS.glob("*.md")):
        if path.name == "reference.md":
            continue
        text = path.read_text(encoding="utf-8")
        title = next((l[2:].strip() for l in text.splitlines() if l.startswith("# ")), path.stem)
        parts = re.split(r"^## ", text, flags=re.M)
        intro = parts[0].split("\n", 1)[1].strip() if "\n" in parts[0] else ""
        sections = []
        for part in parts[1:]:
            head, _, body = part.partition("\n")
            sections.append({"title": head.strip(), "id": anchor(head), "line": 0, "html": markdown(body)})
        out.append(
            {
                "id": path.stem,
                "title": title,
                "file": f"docs/{path.name}",
                "intro": markdown(intro),
                "lede": plain(markdown(intro)),
                "sections": sections,
            }
        )
    return out


def build_catalog() -> dict:
    demos = json.loads(CATALOG.read_text(encoding="utf-8"))
    ref, ref_sections = reference()
    arms = gallery_arms()

    groups: dict[str, list[str]] = {}
    for demo in demos:
        groups.setdefault(demo["group"], []).append(demo["id"])

    items: dict[str, dict] = {}
    scenes: dict[str, dict] = {}
    shots: list[str] = []
    for demo in demos:
        did = demo["id"]
        name = f"Ui::{demo['fn']}"
        sig, doc, _ = ref.get(name, ("", "", 0))
        summary = plain(doc).split(". ")[0].strip()
        if summary and not summary.endswith("."):
            summary += "."
        if not summary:
            summary = f"{demo['title']}, drawn by CUI."
        line, code = arms.get(did, (1, ""))
        light = SHOTS / f"{did}.png"
        dark = SHOTS / f"{did}-dark.png"
        w, h = png_size(light if light.exists() else dark)
        scenes[did] = {
            "file": "examples/src/gallery.rs",
            "line": line,
            "source": code,
            "w": max(1, w // 2),
            "h": max(1, h // 2),
            "dark_only": False,
        }
        # both themes are pre-rendered, so the card can swap without a reload
        for suffix in ("", "-dark"):
            if (SHOTS / f"{did}{suffix}.png").exists():
                shots.append(f"components/{did}{suffix}")
        related = [other for other in groups[demo["group"]] if other != did][:4]
        html = ""
        if sig:
            html = f'<pre class="code"><code>{esc(sig)}</code></pre><p>{doc}</p>'
        items[did] = {
            "id": did,
            "title": demo["title"],
            "category": anchor(demo["group"]),
            "summary": summary,
            "doc": {"file": "examples/src/gallery.rs", "line": line, "group": None},
            "html": html,
            "scenes": [did],
            "images": [],
            "apis": [name],
            "options": [],
            "types": [],
            "keyboard": [],
            "related": related,
        }

    categories = [
        {"id": anchor(group), "title": group, "items": ids} for group, ids in groups.items()
    ]

    showcase_ids = [i for i in ("data-grid", "command-palette", "node-editor", "inspector", "line-chart", "terminal") if i in items]
    showcase = [
        {"id": i, "title": items[i]["title"], "summary": items[i]["summary"], "scenes": [i]}
        for i in showcase_ids
    ]

    return {
        "version": "0.3.0",
        "reference": ref_sections,
        "categories": categories,
        "items": items,
        "showcase": showcase,
        "accents": [],
        "apps": [],
        "scenes": scenes,
        "unlisted": [],
        "guides": guides(),
        "changelog": {"lede": "", "releases": []},
        "shots": shots,
    }


SHELL = """<!doctype html>
<html lang="en" data-theme="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Ryuko: a safe Rust API for CUI</title>
<meta name="description" content="Ryuko wraps CUI, a native UI library in C99, in a safe Rust API: {count} components with typed option builders, no unsafe in the public surface, and the C engine vendored untouched.">
<link rel="canonical" href="https://chiakorh.github.io/Ryuko/">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Ryuko">
<meta property="og:title" content="Ryuko: a safe Rust API for CUI">
<meta property="og:description" content="A safe Rust API over CUI, a native UI library in C99. {count} components, typed options, no unsafe in the public surface.">
<meta property="og:url" content="https://chiakorh.github.io/Ryuko/">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="img/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="style.css?v={version}">
<link rel="stylesheet" href="responsive.css?v={version}">
<script>
  document.documentElement.classList.add('js');
  try {{
    const s = JSON.parse(localStorage.getItem('cui-web-settings') || '{{}}');
    const m = s.theme || 'system';
    const dark = m === 'dark' || (m === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  }} catch (e) {{}}
</script>
<script src="catalog.js?v={version}"></script>
</head>
<body>
<header class="topbar">
  <a class="brand" href="#/">
    {mark}
    <span class="brand-name">Ryuko</span>
    <span class="brand-kana">{kana}</span>
  </a>
  <nav class="topnav" id="topnav">
    <a href="#/" data-nav="home">Overview</a>
    <a href="#/guide/getting-started" data-nav="guide">Guide</a>
    <a href="#/components" data-nav="components">Components</a>
    <a href="#/showcase" data-nav="showcase">Showcase</a>
    <a href="#/reference" data-nav="reference">Reference</a>
  </nav>
  <div class="spacer"></div>
  <button class="search-trigger" id="search-open" aria-label="Search">
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
    <span>Search…</span><kbd>Ctrl K</kbd>
  </button>
  <a class="icon-btn" href="https://github.com/ChiakoRh/Ryuko" target="_blank" rel="noreferrer" aria-label="Source code" title="Source code">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"/><path d="M9 18c-4.51 2-5-2-7-2"/></svg>
  </a>
  <button class="icon-btn" id="theme-toggle" aria-label="Switch theme"></button>
  <button class="icon-btn" id="settings-open" aria-label="Settings" aria-haspopup="dialog">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/></svg>
  </button>
</header>
<div class="layout">
  <aside class="sidebar" id="sidebar">
    <div class="sidebar-head">
      <div class="filter-wrap">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
        <input class="filter" id="filter" type="search" placeholder="Filter" aria-label="Filter the sidebar" autocomplete="off">
      </div>
    </div>
    <nav class="nav" id="nav" aria-label="Sections"></nav>
  </aside>
  <main class="main" id="main"><div class="page static">
    <h1>Ryuko: a safe Rust API for CUI</h1>
    <p>{count} components from CUI, wrapped in Rust with typed option builders and container closures. The C engine is vendored untouched, so the same code draws on Windows, macOS and Linux. This site needs JavaScript for its pages; the text of every page is here without it:</p>
    <ul>
      <li><a href="{github}/blob/main/docs/getting-started.md">Getting started</a></li>
      <li><a href="{github}/blob/main/docs/reference.md">Function reference</a></li>
      <li><a href="{github}">Source on GitHub</a></li>
    </ul>
  </div></main>
</div>
<div class="toast-host" id="toasts" aria-live="polite"></div>
<script type="module" src="js/app.js?v={version}"></script>
<script type="module" src="js/responsive.js?v={version}"></script>
</body>
</html>
"""


def copy_images(cat: dict) -> int:
    """Every image the site uses lives under web/, so the folder deploys alone."""
    out = WEB / "images" / "components"
    out.mkdir(parents=True, exist_ok=True)
    copied = 0
    for name in cat["scenes"]:
        for suffix in ("", "-dark"):
            src = SHOTS / f"{name}{suffix}.png"
            if src.exists():
                shutil.copy2(src, out / f"{name}{suffix}.png")
                copied += 1
    for extra in SHOTS.glob("ryuko-*.png"):
        shutil.copy2(extra, WEB / "images" / extra.name)
        copied += 1
    # the hero art: dither.js turns it into dots in the browser, as CUI does
    art = ROOT / "assets" / "ryuko-matoi.jpg"
    if art.exists():
        shutil.copy2(art, WEB / "images" / art.name)
        copied += 1
    (WEB / "img").mkdir(exist_ok=True)
    for name in ("ryuko-mark.svg", "ryuko-kana.svg"):
        src = ROOT / "assets" / name
        if src.exists():
            shutil.copy2(src, WEB / "img" / name)
    icon = ROOT / "assets" / "favicon.svg"
    if icon.exists():
        shutil.copy2(icon, WEB / "img" / "favicon.svg")
        shutil.copy2(icon, WEB / "images" / "favicon.svg")
    return copied


def asset_version(version: str) -> str:
    """One token for every static file the shell loads, so a deploy never mixes
    an old module with a new one. Changes only when a file changes."""
    digest = hashlib.sha256()
    files = [WEB / "catalog.js", WEB / "style.css", WEB / "responsive.css"]
    files += sorted((WEB / "js").glob("*.js"))
    for path in files:
        digest.update(path.name.encode("utf-8"))
        digest.update(path.read_bytes())
    return f"{version}-{digest.hexdigest()[:8]}"


def main(argv: list[str]) -> int:
    cat = build_catalog()
    blob = json.dumps(cat, ensure_ascii=False, separators=(",", ":"))
    (WEB / "catalog.js").write_text(
        "// generated by tools/site.py, do not edit\nwindow.RYUKO_CATALOG = " + blob + ";\n",
        encoding="utf-8",
    )

    mark = (ROOT / "assets" / "ryuko-mark.svg").read_text(encoding="utf-8").strip()
    mark = mark.replace("<svg ", '<svg class="brand-mark" aria-hidden="true" focusable="false" ', 1)
    kana = (ROOT / "assets" / "ryuko-kana.svg").read_text(encoding="utf-8").strip()
    kana = kana.replace("<svg ", '<svg class="brand-kana-svg" aria-hidden="true" focusable="false" ', 1)

    count = len(cat["items"])
    assets = asset_version(cat["version"])
    (WEB / "index.html").write_text(
        SHELL.format(count=count, mark=mark, kana=kana, github=GITHUB, version=assets),
        encoding="utf-8",
    )

    copied = copy_images(cat)
    print(f"catalog: {count} components, {len(cat['guides'])} guide(s), "
          f"{sum(len(s['fns']) for s in cat['reference'])} functions")
    print(f"images: {copied} copied")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
