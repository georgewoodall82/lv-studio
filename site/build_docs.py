#!/usr/bin/env python3
"""Build the documentation pages for the GitHub Pages site.

Renders docs/*.md into site/docs/*.html inside the website's own layout (nav,
footer, theme toggle, sidebar and "On this page" contents). Also copies
docs/screenshots to site/screenshots so the pages can show them.

    python3 site/build_docs.py

Needs python-markdown (`python3 -m pip install markdown==3.7`). The Deploy site
workflow runs this before publishing; site/docs and site/screenshots are
generated and not committed.
"""

from __future__ import annotations

import html
import posixpath
import re
import shutil
import sys
from pathlib import Path

try:
    import markdown
except ImportError:  # pragma: no cover - the error message is the point
    sys.exit("build_docs.py needs python-markdown: python3 -m pip install markdown==3.7")

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
DOCS = ROOT / "docs"
OUT = SITE / "docs"
SITE_URL = "https://georgewoodall82.github.io/lv-studio"
REPO = "https://github.com/georgewoodall82/lv-studio"
BLOB = f"{REPO}/blob/main/"
TREE = f"{REPO}/tree/main/"

# (source markdown, output html, sidebar label, <title>, meta description)
PAGES = [
    ("README.md", "index.html", "Overview", "Documentation",
     "The LV Studio documentation: getting started, Home Assistant links, export targets, MCP reference and more."),
    ("GETTING_STARTED.md", "getting-started.html", "Getting started", "Getting started",
     "Install LV Studio, create a project, build a thermostat screen, simulate it and export the code."),
    ("HOME_ASSISTANT.md", "home-assistant.html", "Home Assistant", "Home Assistant",
     "Connect an LV Studio panel to Home Assistant: sensors, sliders, on/off switches, thermostats and button taps."),
    ("EXPORT_TARGETS.md", "export-targets.html", "Export targets", "Export targets",
     "What the C, MicroPython, CircuitPython and ESPHome exports write, and what maps."),
    ("MCP.md", "mcp.html", "MCP reference", "MCP reference",
     "Every tool, resource and prompt of the LV Studio MCP server for AI agents."),
    ("PROJECT_FORMAT.md", "project-format.html", "Project format", "Project format",
     "The .lvstudio JSON format: screens, widgets, styles, variables, animations, assets and Home Assistant links."),
    ("WEB.md", "web.html", "In the browser", "In the browser",
     "The web build of LV Studio: what works, how files go in and out, and how it is hosted."),
    ("BUILDING.md", "building.html", "Building from source", "Building from source",
     "Build LV Studio from source on Linux, macOS or Windows, run the tests and build the installers."),
]
BY_MD = {"docs/" + md: out for md, out, *_ in PAGES}

# Anchors that exist on the main website page (site/index.html)
SITE_ANCHORS = {"top", "why", "screens", "features", "widgets", "export", "ai", "install"}


def slug(value: str, separator: str) -> str:
    """Heading ids that match GitHub's for the headings used in docs/."""
    value = re.sub(r"<[^>]+>", "", value).replace("`", "")
    value = re.sub(r"[^\w\s-]", "", value).strip().lower()
    return re.sub(r"[-\s]+", separator, value)


ALERT_TITLES = {"NOTE": "Note", "TIP": "Tip", "IMPORTANT": "Important", "WARNING": "Warning", "CAUTION": "Caution"}
ALERT_P = re.compile(r"<p>\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*(.*?)</p>", re.S)
BLOCKQUOTE_ALERTS = re.compile(r'<blockquote>\s*((?:<aside class="callout[^>]*">.*?</aside>\s*)+)</blockquote>', re.S)
FIGURE_CAPTION = re.compile(r"<p><em>(.*?)</em></p>", re.S)
CODE_BLOCK = re.compile(r"<pre><code([^>]*)>(.*?)</code></pre>", re.S)
LINK = re.compile(r'(<a\b[^>]*?\bhref=")([^"]+)(")', re.I)
IMG = re.compile(r'(<img\b[^>]*?\bsrc=")([^"]+)(")', re.I)
INLINE_CODE = re.compile(r"<code>([^<]*)</code>")
TABLE = re.compile(r'<div class="table-wrap"><table>(.*?)</table></div>', re.S)


def wrap_inline_code(body: str) -> str:
    """Let inline code wrap after dots and underscores (input_number.set_value) instead of mid-word."""
    def repl(m: re.Match) -> str:
        inner = re.sub(r"([._])", r"\1<wbr>", m.group(1))
        return f"<code>{inner}</code>"
    return INLINE_CODE.sub(repl, body)


def classify_tables(body: str) -> str:
    """Tables with more columns get a minimum width on phones and scroll instead of crushing."""
    def repl(m: re.Match) -> str:
        inner = m.group(1)
        cols = inner.count("<th>")
        cls = " wide" if cols >= 4 else (" mid" if cols == 3 else "")
        return f'<div class="table-wrap"><table class="{cls.strip()}">{inner}</table></div>' if cls else m.group(0)
    return TABLE.sub(repl, body)


def site_href(repo_path: str, anchor: str) -> str:
    """Where a relative markdown link should go on the website."""
    if repo_path in BY_MD:
        return BY_MD[repo_path] + ("#" + anchor if anchor else "")
    if repo_path == "README.md":
        if anchor in SITE_ANCHORS:
            return "../index.html#" + anchor
        if anchor:
            return BLOB + "README.md#" + anchor
        return "../index.html"
    target = ROOT / repo_path
    base = TREE if target.is_dir() else BLOB
    return base + repo_path + ("#" + anchor if anchor else "")


def rewrite_href(href: str) -> str:
    if href.startswith(("http://", "https://", "mailto:", "#", "//")):
        return href
    path, _, anchor = href.partition("#")
    if not path:
        return "#" + anchor
    repo_path = posixpath.normpath(posixpath.join("docs", path))
    if repo_path.startswith("../"):
        return href
    return site_href(repo_path, anchor)


def rewrite_src(src: str) -> str:
    if src.startswith(("http://", "https://", "data:", "//")):
        return src
    repo_path = posixpath.normpath(posixpath.join("docs", src))
    if repo_path.startswith("docs/screenshots/"):
        return "../screenshots/" + repo_path[len("docs/screenshots/"):]
    return src


def toc_html(tokens: list[dict]) -> str:
    sections: list[tuple[dict, list[dict]]] = []
    for t in tokens:
        if t["level"] == 2:
            sections.append((t, []))
        elif t["level"] == 3 and sections:
            sections[-1][1].append(t)
        for c in t.get("children", []):
            if c["level"] == 3 and sections:
                sections[-1][1].append(c)
    if not sections:
        return ""
    parts = ['<ul class="toc-list">']
    for head, subs in sections:
        parts.append(f'<li><a href="#{head["id"]}">{head["html"]}</a>')
        if subs:
            parts.append("<ul>")
            for s in subs:
                parts.append(f'<li><a href="#{s["id"]}">{s["html"]}</a></li>')
            parts.append("</ul>")
        parts.append("</li>")
    parts.append("</ul>")
    return "\n".join(parts)


def render_markdown(text: str) -> tuple[str, str]:
    md = markdown.Markdown(
        extensions=["extra", "toc", "sane_lists"],
        extension_configs={"toc": {"toc_depth": "2-3", "slugify": slug}},
    )
    body = md.convert(text)
    toc = toc_html(getattr(md, "toc_tokens", []))

    # GitHub-style alerts ("> [!NOTE]") become callouts
    def alert(m: re.Match) -> str:
        kind = m.group(1)
        return (f'<aside class="callout callout-{kind.lower()}">'
                f'<p class="callout-title">{ALERT_TITLES[kind]}</p>'
                f'<p>{m.group(2).strip()}</p></aside>')

    body = ALERT_P.sub(alert, body)
    body = BLOCKQUOTE_ALERTS.sub(r"\1", body)
    body = FIGURE_CAPTION.sub(r'<p class="figcap"><em>\1</em></p>', body)
    body = body.replace("<table>", '<div class="table-wrap"><table>').replace("</table>", "</table></div>")
    body = CODE_BLOCK.sub(
        lambda m: ('<div class="cmd doc-cmd"><pre><code' + m.group(1) + ">" + m.group(2)
                   + '</code></pre><button class="copy" aria-label="Copy code">'
                   '<svg><use href="#i-copy"/></svg></button></div>'),
        body,
    )
    body = LINK.sub(lambda m: m.group(1) + rewrite_href(m.group(2)) + m.group(3), body)
    body = IMG.sub(lambda m: m.group(1) + rewrite_src(m.group(2)) + m.group(3), body)
    body = wrap_inline_code(body)
    body = classify_tables(body)
    return body, toc


TEMPLATE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{page_title} · LV Studio docs</title>
<meta name="description" content="{desc}">
<link rel="canonical" href="{site_url}/docs/{out}">
<meta name="theme-color" content="#0a0b0d">
<link rel="icon" href="../assets/favicon.svg" type="image/svg+xml">
<meta property="og:type" content="article">
<meta property="og:title" content="{page_title} · LV Studio docs">
<meta property="og:description" content="{desc}">
<meta property="og:url" content="{site_url}/docs/{out}">
<script>
  try {{ var t = localStorage.getItem("lvs-theme"); if (t === "light" || t === "dark") document.documentElement.setAttribute("data-theme", t); }} catch (e) {{}}
</script>
<link rel="preload" href="../assets/fonts/inter.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="../assets/css/style.css">
<link rel="stylesheet" href="../assets/css/docs.css">
</head>
<body>
<a class="skip" href="#main">Skip to content</a>

<svg width="0" height="0" style="position:absolute" aria-hidden="true">
  <defs>
    <symbol id="i-copy" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/></symbol>
    <symbol id="i-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></symbol>
    <symbol id="i-github" viewBox="0 0 24 24" fill="currentColor"><path d="M12 .5A11.5 11.5 0 0 0 8.4 22.9c.6.1.8-.3.8-.6v-2c-3.2.7-3.9-1.5-3.9-1.5-.5-1.3-1.3-1.7-1.3-1.7-1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.7 1.3 3.4 1 .1-.8.4-1.3.7-1.6-2.6-.3-5.3-1.3-5.3-5.7 0-1.3.5-2.3 1.2-3.1-.1-.3-.5-1.5.1-3.1 0 0 1-.3 3.2 1.2a11 11 0 0 1 5.8 0c2.2-1.5 3.2-1.2 3.2-1.2.6 1.6.2 2.8.1 3.1.7.8 1.2 1.8 1.2 3.1 0 4.4-2.7 5.4-5.3 5.7.4.4.8 1.1.8 2.2v3.3c0 .3.2.7.8.6A11.5 11.5 0 0 0 12 .5Z"/></symbol>
    <symbol id="i-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></symbol>
    <symbol id="i-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"/></symbol>
  </defs>
</svg>

<header class="nav" id="nav">
  <div class="wrap nav-in">
    <a class="brand" href="../index.html" aria-label="LV Studio home">
      <svg viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="8" fill="#f2a33a"/><path d="M8.5 8.5v15h6.5" fill="none" stroke="#1b1306" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/><path d="m16.5 8.5 3.8 15 3.8-15" fill="none" stroke="#1b1306" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/></svg>
      <span><span class="lv">LV</span> Studio</span>
    </a>
    <nav class="links" aria-label="Sections">
      <a href="../index.html#why">Why</a>
      <a href="../index.html#screens">Examples</a>
      <a href="../index.html#features">Features</a>
      <a href="../index.html#export">Export</a>
      <a href="../index.html#ai">AI agents</a>
      <a href="index.html" class="on" aria-current="true">Docs</a>
      <a href="../index.html#install">Install</a>
    </nav>
    <div class="nav-r">
      <button class="icon-btn" id="theme" aria-label="Toggle light and dark theme" title="Toggle theme">
        <svg class="theme-moon"><use href="#i-moon"/></svg><svg class="theme-sun"><use href="#i-sun"/></svg>
      </button>
      <a class="btn sm" href="{repo}"><svg><use href="#i-github"/></svg>GitHub</a>
    </div>
  </div>
</header>

<main id="main">
  <div class="wrap doc-layout">
    <aside class="doc-side">
      <div class="side-block">
        <div class="side-title">Documentation</div>
        <nav class="doc-list" aria-label="Documentation pages">
{nav}
        </nav>
      </div>
      {toc_block}
    </aside>
    <article class="doc">
{body}
      <div class="doc-foot">
        <a class="doc-edit" href="{repo}/edit/main/docs/{md}"><svg><use href="#i-github"/></svg>Edit this page on GitHub</a>
        <nav class="pager" aria-label="Previous and next documentation pages">
{pager}
        </nav>
      </div>
    </article>
  </div>
</main>

<footer>
  <div class="wrap foot">
    <div>
      <a class="brand" href="../index.html"><span><span class="lv">LV</span> Studio</span></a>
      <p style="margin:12px 0 0;max-width:36ch">A visual UI designer for LVGL 9. Built with Rust, egui and LVGL.</p>
    </div>
    <div class="foot-cols">
      <div><h4>Docs</h4><ul>
        <li><a href="index.html">Documentation</a></li>
        <li><a href="getting-started.html">Getting started</a></li>
        <li><a href="home-assistant.html">Home Assistant</a></li>
        <li><a href="export-targets.html">Export targets</a></li>
      </ul></div>
      <div><h4>Reference</h4><ul>
        <li><a href="mcp.html">MCP reference</a></li>
        <li><a href="project-format.html">Project format</a></li>
        <li><a href="web.html">In the browser</a></li>
        <li><a href="building.html">Building from source</a></li>
      </ul></div>
      <div><h4>Project</h4><ul>
        <li><a href="{repo}">Source on GitHub</a></li>
        <li><a href="{repo}/releases/latest">Latest release</a></li>
        <li><a href="{repo}/issues">Issues</a></li>
        <li><a href="{repo}/blob/main/LICENSE">MIT license</a></li>
      </ul></div>
    </div>
  </div>
</footer>

<script src="../assets/js/main.js"></script>
</body>
</html>
"""


def render_page(index: int, body: str, toc: str) -> str:
    md_file, out_file, label, title, desc = PAGES[index]
    nav_rows = []
    for i, (_, out, nav_label, _, _) in enumerate(PAGES):
        current = ' aria-current="page"' if i == index else ""
        nav_rows.append(f'          <a href="{out}"{current}>{nav_label}</a>')
    pager = []
    if index > 0:
        _, prev_out, prev_label, _, _ = PAGES[index - 1]
        pager.append(f'          <a class="prev" href="{prev_out}"><span>Previous</span><b>{prev_label}</b></a>')
    else:
        pager.append('          <span aria-hidden="true"></span>')
    if index + 1 < len(PAGES):
        _, next_out, next_label, _, _ = PAGES[index + 1]
        pager.append(f'          <a class="next" href="{next_out}"><span>Next</span><b>{next_label}</b></a>')
    toc_block = ""
    if toc:
        toc_block = f'<div class="side-block toc">\n        <div class="side-title">On this page</div>\n        <nav class="doc-toc" aria-label="On this page">\n{toc}\n        </nav>\n      </div>'
    return TEMPLATE.format(
        site_url=SITE_URL, repo=REPO, page_title=html.escape(title), desc=html.escape(desc, quote=True),
        out=out_file, md=md_file, nav="\n".join(nav_rows), toc_block=toc_block, body=body.strip(),
        pager="\n".join(pager),
    )


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.html"):
        old.unlink()
    shots = DOCS / "screenshots"
    if shots.is_dir():
        dest = SITE / "screenshots"
        if dest.exists():
            shutil.rmtree(dest)
        shutil.copytree(shots, dest)
    for i, (md_file, out_file, *_rest) in enumerate(PAGES):
        source = DOCS / md_file
        body, toc = render_markdown(source.read_text(encoding="utf-8"))
        (OUT / out_file).write_text(render_page(i, body, toc), encoding="utf-8")
    print(f"built {len(PAGES)} docs pages in {OUT.relative_to(ROOT)}/")


if __name__ == "__main__":
    main()
