"""Version the CSS, JavaScript and WebAssembly links of the built site (CamCraftLabs#329).

Provenance: our own design.

    python3 -I scripts/site/versions.py OUT            add ?v=<hash> to each link (build.sh runs it)
    python3 -I scripts/site/versions.py --check OUT    exit 1 if a link has no version or a stale one

The server keeps CSS, JS and WebAssembly for 30 days under a fixed name. After a deploy a browser
could then run the new HTML with the old style sheet or script (#329: the theme buttons "did
nothing" until a hard reload). So every link to such a file gets the file's content hash as a query,
`style.css?v=1a2b3c4d5e6f`: a changed file has a new address, an unchanged file keeps its address and
its long cache. The pages themselves are sent with "no-cache" (the `htaccess` file beside this script).

What gets a version:
- in a page (.html): `href` and `src` of a relative link to a file of ASSETS (.css, .js, .wasm ...);
- in a script (.js, .mjs), and in a page's inline <script> without src: a relative import
  (`from "./x.js"`, `import("./x.js")`, `import "./x.js"`), and the file of `fetch("x")` and
  `new URL("x", ...)`, when the file is in the site.
A script's hash is taken after its own imports got their versions, so a change in an imported module
changes the address of every module that imports it, up to the page. An import cycle is an error.

An import and `new URL("x", import.meta.url)` resolve from the script's folder, but a browser resolves
`fetch("x")` from the page that runs the script. So a relative `fetch` in a script that a page in
another folder loads (directly or through imports) is an error: write `new URL("x", import.meta.url)`.
"""

import hashlib
import re
import sys
from pathlib import Path
from urllib.parse import unquote

# .bin: the parts of the design reader's engine (crates/machinability-sc/pack.mjs, CamCraftLabs#430).
ASSETS = {".css", ".js", ".mjs", ".wasm", ".bin"}
SCRIPTS = {".js", ".mjs"}
TOKEN = re.compile(r"[0-9a-f]{12}")
# A link and its optional query: group 1 the text before the quote, 2 the quote, 3 the path, 4 the query.
_REF = r"""(["'])([^"'?#:]+)(\?[^"'#]*)?\2"""
HTML_REF = re.compile(r"(\b(?:href|src)\s*=\s*)" + _REF, re.I)
JS_REF = re.compile(r"(\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\bfetch\(\s*|\bnew URL\(\s*)" + _REF)
# An inline script of a page: group 1 the open tag, 2 the code, 3 the close tag.
INLINE = re.compile(r"(<script\b(?![^>]*\bsrc\s*=)[^>]*>)(.*?)(</script\s*>)", re.I | re.S)
# A type= that is not JavaScript (for example application/json or importmap): that script is data.
JS_TYPE = re.compile(r"""\stype\s*=\s*(?!["']?(?:module|text/javascript)\b)""", re.I)


class VersionError(Exception):
    pass


def _local(base: Path, path: str, out: Path) -> Path | None:
    """The site file that a relative link names, or None (not relative, missing, or outside OUT)."""
    if path.startswith("/") or not path:
        return None
    target = (base / unquote(path)).resolve()
    try:
        target.relative_to(out)
    except ValueError:
        return None
    return target if target.is_file() else None


def _is_import(prefix: str, path: str) -> bool:
    """A module import must name ./ or ../ (a bare name is a package, not a file of the site)."""
    return not prefix.lstrip().startswith(("from", "import")) or path.startswith(("./", "../"))


def _is_fetch(prefix: str) -> bool:
    return prefix.lstrip().startswith("fetch")


def inline_scripts(page_text: str) -> list[re.Match]:
    """The inline scripts of a page that run as JavaScript (no src; no type, or module or JavaScript)."""
    return [m for m in INLINE.finditer(page_text) if not JS_TYPE.search(m.group(1))]


class Versions:
    def __init__(self, out: Path):
        self.out = out.resolve()
        self.tokens: dict[Path, str] = {}
        self.busy: list[Path] = []
        self._loaders: dict[Path, set[Path]] | None = None

    def _rel(self, p: Path) -> str:
        return p.relative_to(self.out).as_posix() or "."

    def _imports(self, code: str, base: Path) -> list[Path]:
        """The scripts of the site that CODE imports (resolved from BASE)."""
        out = []
        for m in JS_REF.finditer(code):
            if m.group(1).lstrip().startswith(("from", "import")) and m.group(3).startswith(("./", "../")):
                t = _local(base, m.group(3), self.out)
                if t is not None and t.suffix in SCRIPTS:
                    out.append(t)
        return out

    def loaders(self) -> dict[Path, set[Path]]:
        """For each script, the folders of the pages that run it, directly or through imports."""
        if self._loaders is None:
            self._loaders = {}
            for page in sorted(self.out.rglob("*.html")):
                text = page.read_text(encoding="utf-8")
                todo = [t for m in HTML_REF.finditer(text) if (t := _local(page.parent, m.group(3), self.out)) and t.suffix in SCRIPTS]
                for m in inline_scripts(text):
                    todo += self._imports(m.group(2), page.parent)
                seen: set[Path] = set()
                while todo:
                    s = todo.pop()
                    if s not in seen:
                        seen.add(s)
                        self._loaders.setdefault(s, set()).add(page.parent)
                        todo += self._imports(s.read_text(encoding="utf-8"), s.parent)
        return self._loaders

    def _check_fetch(self, owner: Path, path: str) -> None:
        """A relative fetch in a script that a page in another folder runs names a file of that page's
        folder, not of the script's: refuse it rather than version the wrong file or none."""
        away = sorted(p for p in self.loaders().get(owner, set()) if p != owner.parent)
        if away and any(_local(b, path, self.out) for b in [owner.parent, *away]):
            raise VersionError(
                f'{self._rel(owner)}: fetch("{path}") resolves from the page in {self._rel(away[0])}/, '
                f'not from the script\'s folder: write new URL("{path}", import.meta.url)'
            )

    def token(self, f: Path) -> str:
        """The version of a file: the first 12 hex digits of the SHA-256 of its (rewritten) bytes."""
        if f in self.tokens:
            return self.tokens[f]
        if f in self.busy:
            chain = " -> ".join(p.relative_to(self.out).as_posix() for p in [*self.busy[self.busy.index(f):], f])
            raise VersionError(f"import cycle: {chain}")
        if f.suffix in SCRIPTS:
            self.busy.append(f)
            text = f.read_text(encoding="utf-8")
            new = JS_REF.sub(lambda m: self._sub(m, f.parent, script=True, owner=f), text)
            if new != text:
                f.write_text(new, encoding="utf-8")
            self.busy.pop()
        self.tokens[f] = hashlib.sha256(f.read_bytes()).hexdigest()[:12]
        return self.tokens[f]

    def _target(self, m: re.Match, base: Path, script: bool, owner: Path | None = None) -> Path | None:
        """The site file that link M names, or None. OWNER: the script file the link is in (None for a
        page and for a page's inline script, which resolve every link from the page)."""
        prefix, path = m.group(1), m.group(3)
        if script and owner is not None and _is_fetch(prefix):
            self._check_fetch(owner, path)
        target = _local(base, path, self.out)
        if target is None:
            return None
        if script:
            return target if _is_import(prefix, path) else None
        return target if target.suffix in ASSETS else None

    def _sub(self, m: re.Match, base: Path, script: bool, owner: Path | None = None) -> str:
        target = self._target(m, base, script, owner)
        if target is None or m.group(4):  # not ours, or already has a query: left as it is
            return m.group(0)
        q = m.group(2)
        return f"{m.group(1)}{q}{m.group(3)}?v={self.token(target)}{q}"

    def _page(self, page: Path) -> str:
        """The page with its inline scripts and then its own links versioned."""
        base = page.parent

        def inline(m: re.Match) -> str:
            if JS_TYPE.search(m.group(1)):
                return m.group(0)
            code = JS_REF.sub(lambda r: self._sub(r, base, script=True), m.group(2))
            return m.group(1) + code + m.group(3)

        text = INLINE.sub(inline, page.read_text(encoding="utf-8"))
        return HTML_REF.sub(lambda m: self._sub(m, base, script=False), text)

    def apply(self) -> int:
        """Version every link of the site. Returns the number of pages."""
        for f in sorted(self.out.rglob("*")):
            if f.is_file() and f.suffix in SCRIPTS:
                self.token(f)
        pages = sorted(self.out.rglob("*.html"))
        for page in pages:
            new = self._page(page)
            if new != page.read_text(encoding="utf-8"):
                page.write_text(new, encoding="utf-8")
        return len(pages)

    def problems(self) -> list[str]:
        """Each link that should have a version and has none, or a version that is not its file's,
        and each fetch in a script that resolves from another folder's page."""
        bad = []
        for f in sorted(self.out.rglob("*")):
            script = f.suffix in SCRIPTS
            if not f.is_file() or not (script or f.suffix == ".html"):
                continue
            text = f.read_text(encoding="utf-8")
            # (match, is a script link, the script file it is in)
            links = [(m, True, f) for m in JS_REF.finditer(text)] if script else [
                *((m, False, None) for m in HTML_REF.finditer(text)),
                *((m, True, None) for s in inline_scripts(text) for m in JS_REF.finditer(s.group(2))),
            ]
            for m, js, owner in links:
                try:
                    target = self._target(m, f.parent, js, owner)
                except VersionError as e:
                    bad.append(str(e))
                    continue
                if target is None:
                    continue
                want = f"?v={hashlib.sha256(target.read_bytes()).hexdigest()[:12]}"
                if m.group(4) != want:
                    got = m.group(4) or "no version"
                    bad.append(f"{f.relative_to(self.out)}: {m.group(3)}: {got}, want {want}")
        return bad


def main(argv: list[str]) -> int:
    check = argv[:1] == ["--check"]
    args = argv[1:] if check else argv
    if len(args) != 1 or not Path(args[0]).is_dir():
        print(__doc__, file=sys.stderr)
        return 2
    v = Versions(Path(args[0]))
    if check:
        bad = v.problems()
        for b in bad:
            print(f"versions: {b}", file=sys.stderr)
        print(f"versions: {'FAILED, ' + str(len(bad)) + ' link(s)' if bad else 'ok'}")
        return 1 if bad else 0
    try:
        n = v.apply()
    except VersionError as e:
        print(f"versions: {e}", file=sys.stderr)
        return 1
    print(f"versions: {n} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
