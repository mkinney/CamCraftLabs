"""Which translated docs pages are behind their English page: the notice on the page and the numbers (CamCraftLabs#1491).

Provenance: our own code. tools/docs-i18n/behind.py makes the count (what it compares and why is there); docs_site.py and
docs_full.py read its file here and put the notice on the pages, docs_start.py the numbers on /docs/ and /docs/guide/.

    python3 -I scripts/site/docs_behind.py OUT FILE

checks the built site OUT against the count FILE: each page that is behind has its notice, in its language and with a
link to the English page, and no other page has one. Exit 0 when all is right, 1 otherwise, 2 for bad arguments.

The words are in the translation memory (pilot/docs-full/memory/<lang>/behind.jsonl), machine translated and not reviewed
like the notice of the page; a language without them gets the English words.
"""

from __future__ import annotations

import json
import re
import sys
from functools import lru_cache
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_md  # noqa: E402

FORMAT = 2  # of the file, as in tools/docs-i18n/behind.py
LINK = "[English page]({{url}})"
# State of a page -> its notice; the keys of the translations in the memory.
WORDS = {
    "text": f"The {LINK} has changed since this translation was made.",
    "safety": (f"Safety warnings on the {LINK} have changed since this translation was made: read them there before you "
               "run the machine."),
}
GONE = "This page is no longer in the [English documentation]({{url}})."
PART = {"docs/book/src": "book", **{p.root: name for name, p in fl.PARTS.items()}}  # folder of the English pages -> part
NOTICE = re.compile(r'<p class="docs-behind(?: docs-behind-safety)?" ')
CSS = """
.docs-behind{border-inline-start:4px solid #b06d00;padding:.4rem .8rem;margin:0 0 .8rem}
.docs-behind-safety{border:2px solid #b06d00;border-inline-start-width:12px;font-size:1.1rem;font-weight:700}
.docs-behind-about{font-size:14px;margin:.4rem 0}
html[data-labs-page] .docs-behind{border-color:var(--labs-note-border)}
"""


@lru_cache(maxsize=None)
def words(state: str, lang: str, root: Path = dl.ROOT) -> tuple[str, str]:
    """(the notice, its language)."""
    text = dl.native_texts(root, fl.PARTS["site"], [lang], WORDS[state], (r"\]\(\{\{url\}\}\)",)).get(lang)
    return (text, lang) if text else (WORDS[state], "en")


class Behind:
    """A count of tools/docs-i18n/behind.py. Without one (DATA None) no page has a notice and no list has numbers."""

    def __init__(self, data: dict | None = None):
        self.data = data

    @classmethod
    def read(cls, file: Path | None) -> Behind:
        if file is None:
            return cls()
        try:
            data = json.loads(file.read_text(encoding="utf-8"))
            if data["format"] != FORMAT or not re.fullmatch(r"\d{4}-\d\d-\d\d", data["counted"]):
                raise ValueError("another format")
            for name in PART.values():
                part = data["parts"][name]
                if not isinstance(part["shown"], str) or not all(
                        isinstance(s["changed"], dict) and isinstance(s["date"], str)
                        and isinstance(s.get("pages"), list) and all(isinstance(pg, str) for pg in s["pages"])
                        and set(s["changed"]) <= set(s["pages"]) for s in part["sources"].values()):
                    raise ValueError(f"no count of {name}")
        except (ValueError, KeyError, TypeError, AttributeError) as e:
            raise dl.DocsError(f"{file.name}: not a count of tools/docs-i18n/behind.py ({e})") from e
        return cls(data)

    def state(self, root: str, path: str, commit: str) -> str | None:
        """`text`, `safety`, `gone` or "" of the page PATH below ROOT that was translated from COMMIT; None when it is not
        known: the count can be older than the translation, or older than the page itself."""
        source = self.data["parts"][PART[root]]["sources"].get(commit) if self.data else None
        if source is None or path not in source["pages"]:
            return None  # a page the count never compared is not up to date, never "not behind"
        return source["changed"].get(path, "")

    def notice(self, pg, commit: str) -> str:
        """The line for the top of the page PG (docs_lib.Page or docs_full_lib.FullPage)."""
        p = pg.project
        state = self.state(p.root, pg.path, commit)
        if not state:
            return ""
        if state == "gone":
            text, lang, url = GONE, "en", p.home
        else:
            text, lang = words(state, pg.lang)
            shown = self.data["parts"][PART[p.root]]["shown"]
            # The very text that was compared: for CamCraft's website the one of the release, not of `main`.
            url = p.official(pg.path).replace("/blob/main/", f"/blob/{shown}/", 1)
        html = docs_md.Renderer(lambda u: u, dl.media_html).inline(text.replace("{{url}}", url))
        more = " docs-behind-safety" if state == "safety" else ""
        return f'<p class="docs-behind{more}" role="note" lang="{lang}">{html}</p>'

    def amount(self, pages: list[tuple[str, str, str]]) -> str:
        """The numbers of one language. PAGES: (root, path, source commit) of each of its pages."""
        if not self.data:
            return ""
        states = [self.state(*page) for page in pages]
        dates = [self.data["parts"][PART[root]]["sources"][c]["date"] for (root, _, c), s in zip(pages, states) if s is not None]
        if None in states:
            return "changes in English not counted yet"
        n, safety = sum(map(bool, states)), states.count("safety")
        return (f"{n} of {len(pages)} pages behind" + (f", {safety} with a changed safety warning" if safety else "")
                + f"; English of {min(dates)}")

    def about(self, *parts: str) -> str:
        """What "behind" means and against what it was counted, for the lists that have the numbers."""
        if not self.data:
            return ""
        names = {"site": "CamCraft's website", "user-guide": "its user guide", "book": "the SolidCraft book"}
        shown = " and ".join(f"{names[p]} (<code>{escape(self.data['parts'][p]['shown'])}</code>)" for p in parts)
        return (f'<p class="docs-behind-about">Behind: the English page has changed since the translation. Counted on '
                f"{self.data['counted']} against what readers see of {shown}.</p>")


def note(amount: str) -> str:
    """AMOUNT as a small line below the name of a language."""
    return f'<span class="docs-note" lang="en">{amount}</span>' if amount else ""


def errors(out: Path, behind: Behind) -> list[str]:
    """What the built site says that the count does not, and the other way round."""
    pages = [(pg, pg.commit) for pg in guide_pages()]
    pages += [(pg, dl.source_commit(dl.ROOT, pg.project)) for pg in dl.collect(dl.ROOT, (dl.SOLIDCRAFT,))]
    errs = []
    for pg, commit in pages:
        text, want = (out / pg.site / "index.html").read_text(encoding="utf-8"), behind.notice(pg, commit)
        if len(NOTICE.findall(text)) != bool(want) or want not in text:
            errs.append(f"{pg.site}: the notice is not the one of the count ({behind.state(pg.project.root, pg.path, commit)!r})")
    for site in (dl.SITE, fl.SITE):
        if behind.about("site", "user-guide") not in (out / site / "index.html").read_text(encoding="utf-8"):
            errs.append(f"{site}: it does not say when the pages were counted")
    return errs


def guide_pages() -> list[fl.FullPage]:
    pages = fl.collect(dl.ROOT)
    fl.parse_all(pages, dl.ROOT)
    return pages


def main(argv: list[str]) -> int:
    if len(argv) != 2 or not Path(argv[0]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    try:
        errs = errors(Path(argv[0]), Behind.read(Path(argv[1])))
    except (dl.DocsError, OSError) as e:
        errs = [str(e)]
    for e in errs:
        print(f"docs_behind: {e}", file=sys.stderr)
    print(f"docs_behind: {'FAILED, ' + str(len(errs)) + ' problem(s)' if errs else 'ok'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
