"""Check repository-local Markdown links and anchors without network access.

Supports inline destinations, reference definitions, GitHub-style ATX/Setext
headings, explicit HTML anchors, and line anchors in source files. Not a full
Markdown parser; code fences, inline code, and external URLs are not checked.
"""

from functools import cache
from html import unescape
from pathlib import Path
import re
from unicodedata import category
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[2]
DESTINATION = r"(?P<url><[^>\n]+>|(?:[^\s()]+|\([^\s()]*\))+?)"
INLINE_LINK = re.compile(r"(?<!\\)\]\(\s*" + DESTINATION + r"(?:\s+[\"'][^\n]*?[\"'])?\s*\)")
REFERENCE = re.compile(r"^ {0,3}\[[^\]]+\]:\s*" + DESTINATION + r"(?=\s|$)")
HTML_LINK = re.compile(r'<(?:a|img)\b[^>]*?\s(?:href|src)=["\']([^"\']*)["\']', re.I)
HTML_ANCHOR = re.compile(r'<[^>]+?\s(?:id|name)=["\']([^"\']*)["\']', re.I)
FENCE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")
ATX = re.compile(r"^ {0,3}#{1,6}[ \t]+(.+?)(?:[ \t]+#+)?[ \t]*$")
SETEXT = re.compile(r"^ {0,3}(?:=+|-+)[ \t]*$")
CODE = re.compile(r"(`+).*?\1(?!`)")
LINE_ANCHOR = re.compile(r"L([1-9][0-9]*)(?:-L([1-9][0-9]*))?")


@cache
def markdown_lines(path):
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"<!--.*?-->", lambda match: "\n" * match[0].count("\n"), text, flags=re.S)
    lines = []
    fence = None
    for line in text.splitlines():
        marker = FENCE.match(line)
        if fence:
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= len(fence) and not marker[2].strip():
                fence = None
            lines.append("")
        elif marker:
            fence = marker[1]
            lines.append("")
        else:
            lines.append(line)
    return lines


@cache
def anchors(path):
    headings = set()
    explicit = set()
    previous = ""
    for line in markdown_lines(path):
        explicit.update(unescape(anchor) for anchor in HTML_ANCHOR.findall(line))
        atx = ATX.match(line)
        title = atx[1] if atx else previous if SETEXT.fullmatch(line) else ""
        if title.strip():
            title = INLINE_LINK.sub("", title)
            title = re.sub(r"<[^>]+>", "", unescape(title)).strip().lower()
            slug = "".join(
                "-" if char.isspace() else char
                for char in title
                if char.isspace() or char in "-_" or category(char)[0] in "LMN"
            )
            if slug:
                candidate, number = slug, 0
                while candidate in headings:
                    number += 1
                    candidate = f"{slug}-{number}"
                headings.add(candidate)
        previous = "" if atx or SETEXT.fullmatch(line) else line
    return headings | explicit


@cache
def line_count(path):
    with path.open("rb") as source:
        return sum(1 for _ in source)


def problem_with(source, destination):
    destination = unescape(destination.removeprefix("<").removesuffix(">"))
    try:
        url = urlsplit(destination)
    except ValueError:
        return "malformed link"
    if url.scheme or url.netloc:
        return None
    path = unquote(url.path)
    target = source
    if path:
        base = ROOT if path.startswith("/") else source.parent
        target = (base / path.lstrip("/")).resolve()
    if not target.is_relative_to(ROOT):
        return "link points outside the repository"
    if not target.exists():
        return "target does not exist"
    if not url.fragment or target.is_dir():
        return None
    fragment = unquote(url.fragment)
    if target.suffix.lower() == ".md":
        return None if fragment in anchors(target) else "Markdown anchor does not exist"
    anchor = LINE_ANCHOR.fullmatch(fragment)
    if anchor:
        first = int(anchor[1])
        last = int(anchor[2] or anchor[1])
        return None if first <= last <= line_count(target) else "source line anchor does not exist"
    return None


def main():
    sources = sorted({
        *ROOT.glob("*.md"),
        *ROOT.glob("docs/**/*.md"),
        *ROOT.glob(".github/ISSUE_TEMPLATE/**/*.md"),
        *ROOT.glob(".github/ISSUE_TEMPLATE/**/*.yml"),
        *ROOT.glob(".github/ISSUE_TEMPLATE/**/*.yaml"),
        *ROOT.glob(".github/pull_request_template.md"),
    })
    checked, failures = 0, 0
    for source in sources:
        for number, line in enumerate(markdown_lines(source), 1):
            line = CODE.sub("", line)
            destinations = [match["url"] for match in INLINE_LINK.finditer(line)]
            reference = REFERENCE.match(line)
            if reference:
                destinations.append(reference["url"])
            destinations.extend(HTML_LINK.findall(line))
            for destination in destinations:
                checked += 1
                problem = problem_with(source, destination)
                if problem:
                    failures += 1
                    print(f"{source.relative_to(ROOT)}:{number}: {problem}: {destination}")
    print(f"Checked {checked} link destinations in {len(sources)} documentation files; {failures} broken.")
    return int(failures != 0)


if __name__ == "__main__":
    raise SystemExit(main())
