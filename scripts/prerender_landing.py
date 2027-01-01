#!/usr/bin/env python3
"""Prerender the landing body so crawlers that never run WASM can read it.

The landing is a Leptos CSR app: `mount_to_body` appends the interactive page
to an empty <body>, so every retriever that does not execute JavaScript saw a
document with a title and nothing else. This writes a static shell between the
prerender markers in index.html, and main.rs removes that shell before it
mounts, so a human still gets the wasm page and nothing renders twice.

Single source of truth, no copy drift:
  * section copy comes from locales/en.json, the same file the components read
  * the install command and the testimonial quotes are parsed out of main.rs
  * the header and footer are the generated chrome blocks already committed in
    src/root-files/download/index.html, which the chrome crate owns and the
    landing tests byte-compare
  * the FAQ section is rendered from the FAQPage JSON-LD in index.html head, so
    the structured data and the visible text cannot disagree

Usage:
  python3 scripts/prerender_landing.py            # write the shell
  python3 scripts/prerender_landing.py --check    # fail if the shell is stale
"""

from __future__ import annotations

import html
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INDEX = ROOT / "index.html"
MAIN = ROOT / "src" / "main.rs"
EN = ROOT / "locales" / "en.json"
CHROME_PAGE = ROOT / "src" / "root-files" / "download" / "index.html"

START = "<!-- prerender:start -->"
END = "<!-- prerender:end -->"
SHELL_ID = "prerender-shell"

NAV_START, NAV_END = "<!-- chrome:nav -->", "<!-- /chrome:nav -->"
FOOTER_START, FOOTER_END = "<!-- chrome:footer -->", "<!-- /chrome:footer -->"


def die(msg: str) -> None:
    raise SystemExit(f"prerender: {msg}")


def block(text: str, start: str, end: str, what: str) -> str:
    if start not in text or end not in text:
        die(f"{what}: markers {start!r} / {end!r} not found")
    return text.split(start, 1)[1].split(end, 1)[0]


def chrome_blocks() -> tuple[str, str]:
    page = CHROME_PAGE.read_text(encoding="utf-8")
    nav = block(page, NAV_START, NAV_END, "download page nav")
    footer = block(page, FOOTER_START, FOOTER_END, "download page footer")
    return f"{NAV_START}{nav}{NAV_END}", f"{FOOTER_START}{footer}{FOOTER_END}"


def rust_literals(source: str, pattern: str, count: int, what: str) -> list[str]:
    found = re.findall(pattern, source)
    if len(found) != count:
        die(f"{what}: expected {count} literals, parsed {len(found)}")
    return found


def install_command(source: str) -> tuple[str, str, str]:
    head = rust_literals(source, r'const INSTALL_HEAD: &str = "([^"]+)";', 1, "INSTALL_HEAD")[0]
    tail = rust_literals(source, r'const INSTALL_TAIL: &str = "([^"]+)";', 1, "INSTALL_TAIL")[0]
    full = rust_literals(source, r'const INSTALL_COMMAND: &str = "([^"]+)";', 1, "INSTALL_COMMAND")[0]
    return full, head, tail


def testimonials(source: str) -> list[tuple[str, str, str]]:
    body = block(source, "let quotes = [", "];", "testimonial quotes")
    lits = rust_literals(body, r'"([^"]*)"', 9, "testimonial quotes")
    return [(lits[i], lits[i + 1], lits[i + 2]) for i in range(0, 9, 3)]


def integration_lists(source: str) -> list[str]:
    comp = block(source, "fn Integrations() -> impl IntoView {", "// ── Testimonials", "Integrations")
    return rust_literals(comp, r'<p>"([^"]+)"</p>', 3, "integration lists")


def faq_from_jsonld(page: str) -> list[tuple[str, str]]:
    for raw in re.findall(r'<script type="application/ld\+json">(.*?)</script>', page, re.S):
        data = json.loads(raw)
        if data.get("@type") == "FAQPage":
            return [
                (q["name"], q["acceptedAnswer"]["text"])
                for q in data["mainEntity"]
            ]
    die("no FAQPage JSON-LD in index.html, the visible FAQ is rendered from it")


def e(value: str) -> str:
    return html.escape(value, quote=True)


def install_box(full: str, head: str, tail: str, t: dict[str, str]) -> str:
    return (
        '<div class="install-command">'
        f'<code><span class="install-prompt" aria-hidden="true">$</span>{e(head)} '
        f'<span class="install-tail">{e(tail)}</span></code>'
        f'<button type="button" class="install-copy" data-copy="{e(full)}" '
        f'aria-label="{e(t["copy_install_aria"])}">{e(t["copy_install"])}</button>'
        "</div>"
    )


def copy_script(t: dict[str, str]) -> str:
    """The shell is the whole page when the wasm never arrives, so its Copy
    button has to work on its own. The listener lives inside the shell and goes
    away with it the moment main.rs mounts the app."""
    return (
        "<script>(function () {\n"
        f'  var shell = document.getElementById("{SHELL_ID}");\n'
        "  if (!shell) return;\n"
        '  shell.addEventListener("click", function (event) {\n'
        '    var button = event.target.closest("[data-copy]");\n'
        "    if (!button) return;\n"
        '    if (navigator.clipboard) navigator.clipboard.writeText(button.getAttribute("data-copy"));\n'
        f'    button.textContent = {json.dumps(t["copy_installed"])};\n'
        "  });\n"
        "})();</script>"
    )


def sections(t: dict[str, str], source: str, page: str) -> str:
    full, head, tail = install_command(source)
    quotes = testimonials(source)
    channels, models, tools = integration_lists(source)
    faq = faq_from_jsonld(page)

    out: list[str] = []
    a = out.append

    # Hero
    a('<section class="hero hero-product"><div class="container hero-layout"><div class="hero-copy">')
    a('<p class="hero-kicker"><img src="public/opencrabs-logo.png" alt="" />'
      f'<span>{e(t["hero_kicker"])}</span></p>')
    a(f'<h1><span>{e(t["hero_title"])}</span>'
      f'<span class="hero-title-accent">{e(t["hero_title_accent"])}</span></h1>')
    a(f'<p class="hero-description">{e(t["hero_description"])}</p>')
    a('<div class="hero-cta">'
      f'<a href="/download/" class="btn-primary">{e(t["cta_get_started"])}</a>'
      f'<a href="#workflow" class="btn-secondary">{e(t["cta_workflow"])}</a></div>')
    a(install_box(full, head, tail, t))
    a(f'<p class="hero-note">{e(t["hero_note"])}</p>')
    a('</div><figure class="hero-product-shot"><div class="product-window">'
      '<div class="product-window-bar"><span class="window-dots" aria-hidden="true"><i></i><i></i><i></i></span>'
      '<span class="product-window-title">OpenCrabs / agent session</span>'
      f'<span class="product-local">{e(t["product_local"])}</span></div>'
      f'<img src="public/opencrabs-agent-at-work.png" alt="{e(t["hero_product_alt"])}" width="1600" height="801" />'
      f'</div><figcaption><span>{e(t["hero_product_label"])}</span>'
      f'<p>{e(t["hero_product_caption"])}</p></figcaption></figure></div></section>')

    # Workflow
    a('<section id="workflow" class="workflow"><div class="container"><header class="section-heading">'
      f'<p class="section-kicker">{e(t["workflow_kicker"])}</p><h2>{e(t["workflow_title"])}</h2>'
      f'<p>{e(t["workflow_lead"])}</p></header><div class="workflow-steps">')
    for num, key in (("01", "ask"), ("02", "work"), ("03", "approve"), ("04", "continue")):
        a(f'<article class="workflow-step"><span class="step-number">{num}</span>'
          f'<h3>{e(t[f"workflow_{key}_title"])}</h3><p>{e(t[f"workflow_{key}_body"])}</p></article>')
    a("</div></div></section>")

    # Features
    a('<section id="features" class="capabilities"><div class="container">'
      '<header class="section-heading section-heading-wide">'
      f'<p class="section-kicker">{e(t["capabilities_kicker"])}</p><h2>{e(t["capabilities_title"])}</h2>'
      f'<p>{e(t["capabilities_lead"])}</p></header>')
    a('<article class="capability-story"><div class="capability-copy"><span class="capability-number">01</span>'
      f'<h3>{e(t["capability_surfaces_title"])}</h3><p>{e(t["capability_surfaces_body"])}</p></div>'
      f'<div class="surface-map" aria-label="{e(t["surfaces_map_label"])}">'
      "<span>TERMINAL</span><span>DESKTOP</span><span>CHAT</span>"
      f'<small>{e(t["surfaces_map_note"])}</small></div></article>')
    a('<article class="capability-story capability-reverse"><figure class="capability-screenshot">'
      f'<img src="public/opencrabs-sessions.png" alt="{e(t["capability_sessions_alt"])}" '
      'width="1400" height="684" loading="lazy" />'
      f'<figcaption>{e(t["capability_sessions_caption"])}</figcaption></figure>'
      '<div class="capability-copy"><span class="capability-number">02</span>'
      f'<h3>{e(t["capability_work_title"])}</h3><p>{e(t["capability_work_body"])}</p></div></article>')
    a('<article class="capability-story capability-control"><div class="capability-copy">'
      '<span class="capability-number">03</span>'
      f'<h3>{e(t["capability_control_title"])}</h3><p>{e(t["capability_control_body"])}</p></div>'
      '<div class="control-list">')
    for label, value in (("local", "local"), ("provider", "provider"), ("approval", "approval")):
        a(f'<div><span>{e(t[f"control_{label}_label"])}</span>'
          f'<strong>{e(t[f"control_{value}_value"])}</strong></div>')
    a("</div></article></div></section>")

    # Integrations
    a('<section id="integrations" class="integrations"><div class="container integrations-layout">'
      '<header class="section-heading">'
      f'<p class="section-kicker">{e(t["integrations_kicker"])}</p><h2>{e(t["integrations_title"])}</h2>'
      f'<p>{e(t["integrations_lead"])}</p>'
      '<a href="https://docs.opencrabs.com/channels/overview.html" target="_blank" rel="noopener" '
      f'class="text-link">{e(t["view_integrations"])}<span aria-hidden="true"> ↗</span></a></header>'
      '<div class="integration-index">')
    for key, body in (("integration_channels", channels), ("integration_models", models), ("integration_tools", tools)):
        a(f'<div class="integration-group"><h3>{e(t[key])}</h3><p>{e(body)}</p></div>')
    a("</div></div></section>")

    # Testimonials
    a('<section id="testimonials" class="testimonials proof"><div class="container">'
      '<header class="section-heading proof-heading"><div>'
      f'<p class="section-kicker">{e(t["proof_kicker"])}</p><h2>{e(t["sec_testimonials"])}</h2></div>'
      '<a href="https://docs.opencrabs.com/user-stories.html" target="_blank" rel="noopener" '
      f'class="text-link">{e(t["stories_cta"])}<span aria-hidden="true"> ↗</span></a></header>'
      '<div class="testimonials-grid">')
    for quote, author, link in quotes:
        a(f'<blockquote class="testimonial-card"><p>“{e(quote)}”</p><footer>'
          f'<a class="testimonial-author" href="{e(link)}" target="_blank" rel="noopener">{e(author)}</a>'
          "</footer></blockquote>")
    a("</div></div></section>")

    # Quick start
    a('<section id="quickstart" class="quickstart"><div class="container quickstart-layout">'
      '<div class="quickstart-copy">'
      f'<p class="section-kicker">{e(t["install_kicker"])}</p><h2>{e(t["install_title"])}</h2>'
      f'<p>{e(t["install_body"])}</p></div><div class="quickstart-action">')
    a(install_box(full, head, tail, t))
    a(f'<p class="quickstart-platform">{e(t["qs_platform"])}</p><div class="quickstart-links">'
      f'<a href="/download/" class="btn-primary">{e(t["cta_get_started"])}</a>'
      '<a href="https://docs.opencrabs.com/getting-started/installation.html" target="_blank" '
      f'rel="noopener" class="text-link">{e(t["install_options"])}<span aria-hidden="true"> ↗</span></a>'
      "</div></div></div></section>")

    # FAQ, rendered from the FAQPage JSON-LD so markup and visible text agree
    a('<section id="faq" class="faq"><div class="container"><header class="section-heading">'
      '<p class="section-kicker">FAQ</p><h2>Free, open source, Rust: the questions people ask</h2>'
      '</header><div class="faq-list">')
    for question, answer in faq:
        a(f'<article class="faq-item"><h3>{e(question)}</h3><p>{e(answer)}</p></article>')
    a("</div></div></section>")

    # Closing
    a('<section id="community" class="closing"><div class="container closing-layout">'
      '<div class="closing-copy">'
      f'<p class="section-kicker">{e(t["sec_community"])}</p><h2>{e(t["closing_title"])}</h2>'
      f'<p>{e(t["closing_body"])}</p></div><div class="closing-actions">'
      f'<a href="/download/" class="btn-primary">{e(t["cta_get_started"])}</a>'
      f'<nav class="closing-links" aria-label="{e(t["sec_community"])}">'
      f'<a href="https://github.com/opencrabs/opencrabs" target="_blank" rel="noopener">{e(t["footer_github"])}</a>'
      f'<a href="https://docs.opencrabs.com" target="_blank" rel="noopener">{e(t["footer_docs"])}</a>'
      f'<a href="https://t.me/opencrabs" target="_blank" rel="noopener">{e(t["footer_telegram"])}</a>'
      f'<a href="https://discord.gg/dJwCRawb6h" target="_blank" rel="noopener">{e(t["footer_discord"])}</a>'
      "</nav></div></div></section>")

    return "".join(out)


def render_shell() -> str:
    page = INDEX.read_text(encoding="utf-8")
    source = MAIN.read_text(encoding="utf-8")
    t = json.loads(EN.read_text(encoding="utf-8"))
    nav, footer = chrome_blocks()
    body = sections(t, source, page)
    return (
        f'{START}\n<div id="{SHELL_ID}">\n{nav}\n{body}\n{footer}\n{copy_script(t)}\n</div>\n{END}'
    )


def main() -> int:
    check = "--check" in sys.argv
    page = INDEX.read_text(encoding="utf-8")
    if START not in page or END not in page:
        die(f"index.html has no prerender markers, add {START} and {END} inside <body>")
    shell = render_shell()
    before, rest = page.split(START, 1)
    _, after = rest.split(END, 1)
    updated = before + shell + after
    if check:
        if updated != page:
            print("prerender: the static shell in index.html is stale, "
                  "run: python3 scripts/prerender_landing.py", file=sys.stderr)
            return 1
        text = re.sub(r"<[^>]+>", " ", block(page, START, END, "prerender shell"))
        words = len(text.split())
        if words < 200:
            print(f"prerender: the shell carries only {words} words, crawlers need the copy",
                  file=sys.stderr)
            return 1
        print(f"prerender: shell is current, {words} words of crawlable copy")
        return 0
    if updated == page:
        print("prerender: shell already current")
        return 0
    INDEX.write_text(updated, encoding="utf-8")
    print(f"prerender: wrote the static shell into {INDEX.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())