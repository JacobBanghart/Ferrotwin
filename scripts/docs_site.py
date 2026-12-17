"""The docs site's pages, staged for mdBook (scripts/docs-site runs it).

    python3 -I scripts/docs_site.py stage <repo> <out>    book/ and the pages SUMMARY.md lists, in <out>
    python3 -I scripts/docs_site.py finish <book-html>    edit links fixed; every link and anchor checked

Pages keep their repository paths (README.md, docs/reference/…), so a link between two of them is
the same on GitHub and on the site. A link to anything else in the repository (a spike, a crate's
source, CONTRIBUTING.md) becomes its page on GitHub; a picture a page shows is copied beside it.
A link to nothing is an error, as is a docs/reference/ page SUMMARY.md doesn't list. In the built
site, every relative link must reach a file, and its #anchor a heading there.
"""

import html.parser
import posixpath
import re
import shutil
import sys
import urllib.parse
from pathlib import Path

REPOSITORY = "https://github.com/JacobBanghart/ferrotwin"
INLINE = re.compile(r"(!?)\[((?:[^\[\]]|\[[^\]]*\])*)\]\(([^()\s]+)((?:\s+\"[^\"]*\")?)\)")
# A link reference definition; not a footnote (`[^1]: …`).
DEFINITION = re.compile(r"^(\s{0,3}\[(?!\^)[^\]]+\]:\s*)(\S+)(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")
CODE_SPAN = re.compile(r"(`+)(?:(?!\1).)*?\1")


def stage(root: Path, out: Path) -> list[str]:
    errors: list[str] = []
    summary = (root / "book/SUMMARY.md").read_text()
    pages = re.findall(r"\]\(([^)]+\.md)\)", summary)
    book = set(pages)
    for page in sorted((root / "docs/reference").glob("*.md")):
        rel = page.relative_to(root).as_posix()
        if rel not in book:
            errors.append(f"book/SUMMARY.md: {rel} isn't listed (each reference page is on the site)")
    if out.exists():
        shutil.rmtree(out)
    src = out / "src"
    src.mkdir(parents=True)
    shutil.copy(root / "book/book.toml", out / "book.toml")
    shutil.copy(root / "book/SUMMARY.md", src / "SUMMARY.md")
    for page in pages:
        text = (root / page).read_text()
        lines = []
        fenced = False
        for number, line in enumerate(text.split("\n"), 1):
            if FENCE.match(line):
                fenced = not fenced
            elif not fenced:
                line = links(root, src, book, page, number, line, errors)
            lines.append(line)
        target = src / page
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("\n".join(lines))
    return errors


def links(root, src, book, page, number, line, errors):
    """The line with each link outside code spans made to work on the site."""

    def fix(target, image):
        if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target) or target.startswith("#"):
            return target
        bare = target[1:-1] if target.startswith("<") and target.endswith(">") else target
        path, _, fragment = bare.partition("#")
        fragment = "#" + fragment if fragment else ""
        path, _, query = path.partition("?")
        resolved = posixpath.normpath(posixpath.join(posixpath.dirname(page), urllib.parse.unquote(path)))
        if resolved.startswith("../"):
            errors.append(f"{page}:{number}: {target} is outside the repository")
            return target
        on_disk = root / resolved
        if not on_disk.exists():
            errors.append(f"{page}:{number}: {target} doesn't exist ({resolved})")
            return target
        if resolved in book:
            # mdBook makes README.md its directory's index page.
            if posixpath.basename(resolved) == "README.md":
                return posixpath.join(posixpath.dirname(path), "index.md") + fragment
            return path + fragment
        if image and on_disk.is_file():
            (src / resolved).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(on_disk, src / resolved)
            return target
        kind = "tree" if on_disk.is_dir() else "blob"
        query = "?" + query if query else ""
        return f"{REPOSITORY}/{kind}/main/{resolved}{query}{fragment}"

    def inline(m):
        return f"{m[1]}[{m[2]}]({fix(m[3], m[1] == '!')}{m[4]})"

    definition = DEFINITION.match(line)
    if definition and not line.lstrip().startswith("[!"):
        return definition[1] + fix(definition[2], False) + definition[3]
    # A link that starts inside a code span is code; a code span inside a link's text isn't.
    spans = [(s.start(), s.end()) for s in CODE_SPAN.finditer(line)]
    out = []
    last = 0
    for m in INLINE.finditer(line):
        if any(start <= m.start() < end for start, end in spans):
            continue
        out.append(line[last:m.start()])
        out.append(inline(m))
        last = m.end()
    out.append(line[last:])
    return "".join(out)


class Page(html.parser.HTMLParser):
    """A built page's links and the anchors it has."""

    def __init__(self):
        super().__init__()
        self.links = []
        self.ids = set()

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name in ("href", "src") and value:
                self.links.append(value)
            elif name in ("id", "name") and value:
                self.ids.add(value)


# mdBook's own pages: the whole book in one, the sidebar, the 404.
GENERATED = {"print.html", "toc.html", "404.html"}


def finish(book: Path) -> list[str]:
    errors = []
    pages = {}
    for path in sorted(book.rglob("*.html")):
        text = path.read_text()
        # mdBook's edit links name the staged src/ folder; the repository has none.
        fixed = text.replace("/edit/main/src/", "/edit/main/")
        if fixed != text:
            path.write_text(fixed)
        page = Page()
        page.feed(fixed)
        pages[path.resolve()] = page
    for path, page in pages.items():
        if path.name in GENERATED and path.parent == book.resolve():
            continue
        for link in page.links:
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", link) or link.startswith("//"):
                continue
            target_path, _, fragment = link.partition("#")
            target_path = urllib.parse.unquote(target_path.split("?")[0])
            if not target_path:
                target = path
            elif target_path.startswith("/"):
                target = book.resolve() / target_path.lstrip("/").removeprefix("ferrotwin/")
            else:
                target = (path.parent / target_path).resolve()
            if target.is_dir():
                target = target / "index.html"
            if not target.exists():
                errors.append(f"{path.relative_to(book.resolve())}: {link} doesn't exist")
            elif fragment and target in pages and urllib.parse.unquote(fragment) not in pages[target].ids:
                errors.append(f"{path.relative_to(book.resolve())}: {link}: no #{fragment} there")
    return errors


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "stage":
        errors = stage(Path(sys.argv[2]), Path(sys.argv[3]))
    elif len(sys.argv) == 3 and sys.argv[1] == "finish":
        errors = finish(Path(sys.argv[2]))
    else:
        sys.exit(__doc__)
    for error in errors:
        print(f"docs-site: {error}", file=sys.stderr)
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
