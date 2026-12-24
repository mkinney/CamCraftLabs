"""Markdown to HTML for the translated docs pages of the Labs site (CamCraftLabs#768).

Provenance: our own code, after the block and inline rules of the CommonMark spec (0.31) and the
GitHub table extension, cut down to what the pages of pilot/docs-i18n and pilot/scbook use.

Every text is escaped. No raw HTML of a page reaches the output: `<a id="x"></a>` (the anchors that
tools/docs-i18n writes) becomes an id, a block of `<img>` or `<video>` tags becomes a note with links
to the official files (MEDIA), and any other tag is shown as text. Links and pictures go through the
caller's `link` and `media`, which say where they point.
"""

from __future__ import annotations

import re
from html import escape, unescape

from docs_inline import ANCHOR, Inline, Link, Media, attr

FENCE = re.compile(r"^( {0,3})(`{3,}|~{3,})[ \t]*([^`\s]*)[^`]*$")
ATX = re.compile(r"^ {0,3}(#{1,6})(?:[ \t]+(.*?))?(?:[ \t]+#+)?[ \t]*$")
HR = re.compile(r"^ {0,3}([-*_])(?:[ \t]*\1){2,}[ \t]*$")
ITEM = re.compile(r"^( {0,3})([-*+]|\d{1,9}[.)])(?=[ \t]|$)")
QUOTE = re.compile(r"^ {0,3}> ?")
TABLE_SEP = re.compile(r"^ {0,3}\|?[ \t]*:?-+:?[ \t]*(\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$")
HTML_BLOCK = re.compile(r"^ {0,3}(?:</?[A-Za-z][A-Za-z0-9-]*(?=[\s/>]|$)|<!--)")
COMMENT = re.compile(r"<!--.*?-->", re.S)
TAG = re.compile(r"<(img|video)\b([^>]*)>", re.I)
ATTR = re.compile(r'\b(src|alt|aria-label)\s*=\s*"([^"]*)"', re.I)

def slug(text: str) -> str:
    """The id that GitHub gives a heading (the rule of tools/docs-i18n checks.slug)."""
    text = re.sub(r"[`*]|\]\([^)]*\)|\[", "", text).strip().lower()
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


class Renderer(Inline):
    """One page; `link` and `media` as for Inline. `ids`: the ids of its headings and anchors; `title`: its
    first level-1 heading as plain text."""

    def __init__(self, link: Link, media: Media):
        super().__init__(link, media)
        self.title = ""

    def render(self, text: str) -> str:
        lines = text.replace("\r\n", "\n").expandtabs(4).split("\n")
        return self.blocks(lines, tight=False)

    def blocks(self, lines: list[str], tight: bool) -> str:
        out, i = [], 0
        while i < len(lines):
            line = lines[i]
            if not line.strip():
                i += 1
                continue
            for kind in (self._fence, self._heading, self._hr, self._quote, self._list, self._table,
                         self._html, self._indented):
                done = kind(lines, i)
                if done:
                    html, i = done
                    out.append(html)
                    break
            else:
                html, i = self._paragraph(lines, i, tight)
                out.append(html)
        return "\n".join(out)

    def _fence(self, lines, i):
        m = FENCE.match(lines[i])
        if not m:
            return None
        indent, mark, info = len(m.group(1)), m.group(2), m.group(3)
        body, j = [], i + 1
        while j < len(lines):
            close = re.match(r"^ {0,3}(%s{%d,})[ \t]*$" % (re.escape(mark[0]), len(mark)), lines[j])
            if close:
                j += 1
                break
            body.append(re.sub(r"^ {0,%d}" % indent, "", lines[j]))
            j += 1
        lang = f' class="language-{attr(info)}"' if re.fullmatch(r"[\w+-]+", info) else ""
        code = escape("\n".join(body) + ("\n" if body else ""), quote=False)
        return f"<pre><code{lang}>{code}</code></pre>", j

    def _indented(self, lines, i):
        if not lines[i].startswith("    "):
            return None
        body, j = [], i
        while j < len(lines) and (lines[j].startswith("    ") or not lines[j].strip()):
            body.append(lines[j][4:])
            j += 1
        while body and not body[-1].strip():
            body.pop()
        return "<pre><code>%s</code></pre>" % escape("\n".join(body) + "\n", quote=False), j

    def _heading(self, lines, i):
        m = ATX.match(lines[i])
        if not m:
            return None
        level, text = len(m.group(1)), (m.group(2) or "").strip()
        base, n = slug(text), 0
        anchor = base
        while anchor in self.ids:
            n += 1
            anchor = f"{base}-{n}"
        self.ids.append(anchor)
        if level == 1 and not self.title:
            self.title = re.sub(r"\s+", " ", self._plain(text))
        return f'<h{level} id="{attr(anchor)}">{self.inline(text)}</h{level}>', i + 1

    def _hr(self, lines, i):
        return ("<hr>", i + 1) if HR.match(lines[i]) else None

    def _quote(self, lines, i):
        if not QUOTE.match(lines[i]):
            return None
        body, j = [], i
        while j < len(lines) and QUOTE.match(lines[j]):
            body.append(QUOTE.sub("", lines[j], count=1))
            j += 1
        return "<blockquote>\n%s\n</blockquote>" % self.blocks(body, tight=False), j

    def _list(self, lines, i):
        m = ITEM.match(lines[i])
        if not m or HR.match(lines[i]):
            return None
        ordered = m.group(2)[-1] in ".)"
        kind = m.group(2)[-1]
        start = int(m.group(2)[:-1]) if ordered else 1
        items, j, loose = [], i, False
        while j < len(lines):
            m = ITEM.match(lines[j])
            if not m or HR.match(lines[j]) or m.group(2)[-1] != kind:
                break
            lead = len(m.group(1)) + len(m.group(2))
            rest = lines[j][lead:]
            spaces = len(rest) - len(rest.lstrip(" "))
            if not rest.strip() or spaces > 4:  # an empty first line, or indented code after the marker
                width, first = lead + 1, rest[1:]
            else:
                width, first = lead + spaces, rest[spaces:]
            body, j = [first], j + 1
            while j < len(lines):
                line = lines[j]
                if not line.strip():
                    body.append("")
                elif line.startswith(" " * width):
                    body.append(line[width:])
                elif body[-1].strip() and not self._starts_block(line):
                    body.append(line.strip())  # a lazy line of the item's paragraph
                else:
                    break
                j += 1
            while body and not body[-1].strip():
                body.pop()
                nxt = ITEM.match(lines[j]) if j < len(lines) else None
                loose = loose or bool(nxt and nxt.group(2)[-1] == kind)
            if any(not b.strip() for b in body) and self._has_gap(body):
                loose = True
            items.append(body)
            while j < len(lines) and not lines[j].strip():
                j += 1
            if j < len(lines) and not ITEM.match(lines[j]):
                break
        # Blank lines that end the list are not the list's own.
        tag = "ol" if ordered else "ul"
        first = f' start="{start}"' if ordered and start != 1 else ""
        html = "".join(f"<li>{self.blocks(body, tight=not loose)}</li>\n" for body in items)
        return f"<{tag}{first}>\n{html}</{tag}>", j

    def _has_gap(self, body: list[str]) -> bool:
        """A blank line between two blocks of an item, outside a fenced code block."""
        inside = False
        for k, line in enumerate(body):
            if FENCE.match(line) or (inside and re.match(r"^ {0,3}(`{3,}|~{3,})\s*$", line)):
                inside = not inside
            elif not line.strip() and not inside and 0 < k < len(body) - 1:
                return True
        return False

    def _table(self, lines, i):
        if "|" not in lines[i] or i + 1 >= len(lines) or not TABLE_SEP.match(lines[i + 1]) or "-" not in lines[i + 1]:
            return None
        head = self._cells(lines[i])
        aligns = []
        for c in self._cells(lines[i + 1]):
            c = c.strip()
            aligns.append("center" if c.startswith(":") and c.endswith(":") else "right" if c.endswith(":")
                          else "left" if c.startswith(":") else "")
        if len(aligns) != len(head):
            return None
        rows, j = [], i + 2
        while j < len(lines) and lines[j].strip() and "|" in lines[j]:
            rows.append(self._cells(lines[j]))
            j += 1

        def row(cells, tag):
            cells = (cells + [""] * len(aligns))[: len(aligns)]
            starts = [f'<{tag} class="al-{a}">' if a else f"<{tag}>" for a in aligns]
            return "<tr>" + "".join(f"{start}{self.inline(c.strip())}</{tag}>"
                                    for c, start in zip(cells, starts)) + "</tr>"

        body = "\n".join(row(r, "td") for r in rows)
        return (f'<div class="docs-table"><table><thead>{row(head, "th")}</thead>\n<tbody>\n{body}\n'
                "</tbody></table></div>"), j

    @staticmethod
    def _cells(line: str) -> list[str]:
        """The cells of a table row: split at each `|` that is not escaped and not in a code span."""
        s = line.strip()
        s = s[1:] if s.startswith("|") else s
        s = s[:-1] if s.endswith("|") and not s.endswith("\\|") else s
        cells, cur, k, code = [], "", 0, 0
        while k < len(s):
            c = s[k]
            if c == "\\" and k + 1 < len(s) and s[k + 1] == "|":
                cur += "|" if code else "\\|"
                k += 2
                continue
            if c == "`":
                run = len(re.match(r"`+", s[k:]).group(0))
                code = 0 if code == run else (run if not code else code)
                cur += "`" * run
                k += run
                continue
            if c == "|" and not code:
                cells.append(cur)
                cur = ""
            else:
                cur += c
            k += 1
        return cells + [cur]

    def _html(self, lines, i):
        if not HTML_BLOCK.match(lines[i]):
            return None
        j = next((k for k in range(i, len(lines)) if not lines[k].strip()), len(lines))
        if lines[i].lstrip().startswith("<!--"):  # a comment block ends at the line with `-->`, not at a blank line
            j = next((k + 1 for k in range(i, len(lines)) if "-->" in lines[k]), j)
        text = COMMENT.sub("", "\n".join(lines[i:j])).strip()  # a comment is no content
        if not text:
            return "", j
        if ANCHOR.fullmatch(text.strip()):
            name = ANCHOR.fullmatch(text.strip()).group(1)
            self.ids.append(name)
            return f'<span id="{attr(name)}"></span>', j
        tags = TAG.findall(text)
        rest = TAG.sub("", re.sub(r"</video>", "", text, flags=re.I)).strip()
        if tags and not rest:
            notes = []
            for name, attrs in tags:
                found = {k.lower(): unescape(v) for k, v in ATTR.findall(attrs)}
                alt = found.get("alt") or found.get("aria-label", "")
                notes.append("<p>%s</p>" % self.media(found.get("src", ""), alt))
            return "\n".join(notes), j
        return f"<p>{escape(text, quote=False)}</p>", j  # any other HTML: shown as text

    def _starts_block(self, line: str) -> bool:
        return bool(ATX.match(line) or FENCE.match(line) or QUOTE.match(line) or HR.match(line)
                    or HTML_BLOCK.match(line) or ITEM.match(line))

    def _paragraph(self, lines, i, tight):
        body, j = [lines[i].strip()], i + 1
        while j < len(lines) and lines[j].strip() and not self._starts_block(lines[j]):
            body.append(lines[j].strip())
            j += 1
        if j < len(lines) and ITEM.match(lines[j]) and not HR.match(lines[j]):
            m = ITEM.match(lines[j])
            if m.group(2)[-1] in ".)" and m.group(2)[:-1] != "1":  # only a list that starts at 1 cuts a paragraph
                body.append(lines[j].strip())
                j += 1
        html = self.inline("\n".join(body), hard="\n".join(lines[i:j]))
        return (html if tight else f"<p>{html}</p>"), j
