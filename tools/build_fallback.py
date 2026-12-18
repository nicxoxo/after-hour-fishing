#!/usr/bin/env python3
"""Generate fallback.html from the texts in src/content.rs.

The game and the plain HTML page then show the same content: edit the texts
in src/content.rs (or, later, the Markdown files) and re-run this script.
"""

import html
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "src" / "content.rs"
OUTPUT = ROOT / "fallback.html"

LANGUAGES = [("en", "English"), ("es", "Español"), ("ca", "Català")]
SECTIONS = ["About", "Cv", "Projects", "Contact"]

TEMPLATE = """<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>After Hour Fishing - Portfolio</title>
    <meta name="description" content="Portfolio of Nicolás Merayo Martos: about, CV, projects and contact." />
    <style>
      body {{
        margin: 0 auto;
        max-width: 46rem;
        padding: 1.5rem;
        font-family: system-ui, sans-serif;
        line-height: 1.5;
      }}
      header nav {{
        display: flex;
        flex-wrap: wrap;
        gap: 0.75rem;
      }}
      article {{
        border-top: 1px solid currentColor;
        padding-top: 0.5rem;
        margin-top: 1rem;
      }}
      footer {{
        border-top: 1px solid currentColor;
        margin-top: 2rem;
        padding-top: 0.5rem;
        font-size: 0.9rem;
      }}
    </style>
  </head>
  <body>
    <header>
      <h1>After Hour Fishing</h1>
      <nav aria-label="Languages">
{language_links}
      </nav>
      <p><a href="index.html">3D version</a></p>
    </header>

    <main>
{sections}
    </main>

    <footer>
      <!-- TODO(owner credit): keep this credit visible on the site. -->
      <p>
        Fisherman model: CC Attribution. Author, source and license details
        pending (see <code>docs/QUESTIONS.md</code>).
      </p>
    </footer>
  </body>
</html>
"""


def module(source: str, code: str) -> str:
    match = re.search(rf"mod {code} \{{(.*?)\n\}}", source, re.DOTALL)
    if not match:
        raise SystemExit(f"language module {code!r} not found in {CONTENT}")
    return match.group(1)


def const(block: str, name: str) -> str:
    raw = re.search(rf'const {name}: &str = r#"(.*?)"#;', block, re.DOTALL)
    if raw:
        return raw.group(1)
    plain = re.search(rf'const {name}: &str = "(.*?)";', block)
    if plain:
        return plain.group(1)
    raise SystemExit(f"constant {name!r} not found")


def title(block: str, section: str) -> str:
    match = re.search(
        rf'Section::{section} => SectionText \{{\s*title: "(.*?)",', block
    )
    if not match:
        raise SystemExit(f"title of {section!r} not found")
    return match.group(1)


def paragraphs(text: str) -> str:
    blocks = text.split("\n\n")
    return "\n        ".join(
        "<p>"
        + html.escape(block, quote=False).replace("\n", "<br />\n          ")
        + "</p>"
        for block in blocks
    )


def main() -> None:
    source = CONTENT.read_text(encoding="utf-8")
    sections = []
    for code, label in LANGUAGES:
        block = module(source, code)
        sections.append(f'      <section id="{code}" lang="{code}">')
        sections.append(f"        <h2>{label}</h2>")
        sections.append(
            "        <p><strong>{}</strong> {}</p>".format(
                html.escape(const(block, "WELCOME_TITLE"), quote=False),
                html.escape(const(block, "WELCOME_INTRO"), quote=False),
            )
        )
        for section in SECTIONS:
            key = section.lower()
            sections.append(f'        <article id="{code}-{key}">')
            sections.append(f"          <h3>{html.escape(title(block, section))}</h3>")
            sections.append(f"          {paragraphs(const(block, section.upper()))}")
            sections.append("        </article>")
        sections.append("      </section>")

    language_links = "\n".join(
        f'        <a href="#{code}" hreflang="{code}">{label}</a>'
        for code, label in LANGUAGES
    )
    OUTPUT.write_text(
        TEMPLATE.format(
            language_links=language_links, sections="\n".join(sections)
        ),
        encoding="utf-8",
    )
    print(f"wrote {OUTPUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
