"""The inline part of the Markdown of the translated docs pages (CamCraftLabs#768); docs_md.py has the blocks.

Provenance: our own code, after the inline rules of the CommonMark spec (0.31): backslash escapes, code
spans, autolinks, links, images and emphasis. Every text is escaped; of raw HTML only `<a id="x"></a>`
becomes an id, any other tag is text.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from html import escape

ANCHOR = re.compile(r'<a id="([A-Za-z0-9_-]+)"></a>')
AUTOLINK = re.compile(r"<(https?://[^\s<>]+)>")
PUNCT = set("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~")
DEST = re.compile(r"\(\s*(<[^>\n]*>|(?:[^\s()\\]|\\.|\([^\s()]*\))*)(?:\s+\"[^\"]*\")?\s*\)")

Link = Callable[[str], "str | None"]
Media = Callable[[str, str], str]


def attr(value: str) -> str:
    return escape(value, quote=True)


class Inline:
    """`link(url)`: the href for a link, or None to show the text alone. `media(src, alt)`: the inline HTML
    that stands for a picture or a video. `ids`: the ids that the text gives (anchors)."""

    def __init__(self, link: Link, media: Media):
        self.link, self.media = link, media
        self.ids: list[str] = []

    def _plain(self, text: str) -> str:
        """The text of a heading without its marks (for the page title)."""
        text = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", text)
        return re.sub(r"[`*]|\\(?=[%s])" % re.escape("".join(PUNCT)), "", text).strip()

    def inline(self, s: str, hard: str = "") -> str:
        if hard:
            s = "\n".join(line.rstrip() + ("\x00" if re.search(r"\S {2,}$", line) else "")
                          for line in hard.split("\n")).strip()
            s = re.sub(r"(?m)^[ \t]+", "", s)
        out, i, n = [], 0, len(s)
        while i < n:
            c = s[i]
            if c == "\x00":
                out.append("<br>")
                i += 1
            elif c == "\\" and i + 1 < n and s[i + 1] == "\n":
                out.append("<br>\n")
                i += 2
            elif c == "\\" and i + 1 < n and s[i + 1] in PUNCT:
                out.append(escape(s[i + 1]))
                i += 2
            elif c == "`":
                run = re.match(r"`+", s[i:]).group(0)
                close = re.compile(r"(?<!`)%s(?!`)" % run).search(s, i + len(run))
                if close:
                    code = s[i + len(run):close.start()].replace("\n", " ")
                    if code.startswith(" ") and code.endswith(" ") and code.strip():
                        code = code[1:-1]
                    out.append(f"<code>{escape(code, quote=False)}</code>")
                    i = close.end()
                else:
                    out.append(run)
                    i += len(run)
            elif c == "<":
                i = self._angle(s, i, out)
            elif c == "!" and s.startswith("[", i + 1):
                i = self._link(s, i + 1, out, image=True)
            elif c == "[":
                i = self._link(s, i, out, image=False)
            elif c in "*_":
                i = self._emphasis(s, i, out)
            else:
                k = i + 1
                while k < n and s[k] not in "\x00\\`<![*_":
                    k += 1
                out.append(escape(s[i:k], quote=False))
                i = k
        return "".join(out)

    def _angle(self, s, i, out):
        m = AUTOLINK.match(s, i)
        if m:
            out.append(self._a(m.group(1), escape(m.group(1), quote=False)))
            return m.end()
        m = ANCHOR.match(s, i)
        if m:
            self.ids.append(m.group(1))
            out.append(f'<span id="{attr(m.group(1))}"></span>')
            return m.end()
        out.append("&lt;")
        return i + 1

    def _a(self, url: str, text_html: str) -> str:
        href = self.link(url)
        return text_html if href is None else f'<a href="{attr(href)}">{text_html}</a>'

    def _link(self, s, i, out, image):
        """`[text](dest "title")` at s[i] == "["; else the bracket is text."""
        depth, k = 0, i
        while k < len(s):
            if s[k] == "\\":
                k += 2
                continue
            if s[k] == "`":
                run = re.match(r"`+", s[k:]).group(0)
                end = s.find(run, k + len(run))
                k = end + len(run) if end >= 0 else k + len(run)
                continue
            depth += {"[": 1, "]": -1}.get(s[k], 0)
            if depth == 0:
                break
            k += 1
        m = DEST.match(s, k + 1) if k < len(s) else None
        if not m:
            out.append("!" + "[" if image else "[")
            return i + 1
        dest = m.group(1).strip("<>")
        dest = re.sub(r"\\([%s])" % re.escape("".join(PUNCT)), r"\1", dest)
        label = s[i + 1:k]
        if image:
            out.append(self.media(dest, self._plain(label)))
        else:
            out.append(self._a(dest, self.inline(label)))
        return m.end()

    def _emphasis(self, s, i, out):
        c = s[i]
        run = len(re.match(r"\%s+" % c, s[i:]).group(0))
        before = s[i - 1] if i else " "
        after = s[i + run] if i + run < len(s) else " "
        opens = not after.isspace() and (c == "*" or not before.isalnum())
        if not opens or run > 3:
            out.append(escape(c * run))
            return i + run
        k = i + run
        while k < len(s):
            if s[k] == "`":
                close = re.match(r"`+", s[k:]).group(0)
                end = s.find(close, k + len(close))
                k = end + len(close) if end >= 0 else k + len(close)
                continue
            if s[k] == "\\":
                k += 2
                continue
            if s[k] == c:
                got = len(re.match(r"\%s+" % c, s[k:]).group(0))
                nxt = s[k + got] if k + got < len(s) else " "
                # `**a****b**`, bold after bold with no space (Chinese and Japanese pages): the end and a new start.
                pair = c == "*" and run == 2 and got == 4 and not nxt.isspace()
                if (got == run or pair) and not s[k - 1].isspace() and (c == "*" or not nxt.isalnum()):
                    inner = self.inline(s[i + run:k])
                    out.append({1: f"<em>{inner}</em>", 2: f"<strong>{inner}</strong>",
                                3: f"<em><strong>{inner}</strong></em>"}[run])
                    return k + run
                k += got
                continue
            k += 1
        out.append(escape(c * run))
        return i + run
