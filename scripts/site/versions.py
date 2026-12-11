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
- in a page (.html): `href` and `src` of a relative link to a .css, .js, .mjs or .wasm file of the site;
- in a script (.js, .mjs): a relative import (`from "./x.js"`, `import("./x.js")`, `import "./x.js"`),
  and the file of `fetch("x")` and `new URL("x", ...)`, when the file is in the site.
A script's hash is taken after its own imports got their versions, so a change in an imported module
changes the address of every module that imports it, up to the page. An import cycle is an error.
"""

import hashlib
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ASSETS = {".css", ".js", ".mjs", ".wasm"}
SCRIPTS = {".js", ".mjs"}
TOKEN = re.compile(r"[0-9a-f]{12}")
# A link and its optional query: group 1 the text before the quote, 2 the quote, 3 the path, 4 the query.
_REF = r"""(["'])([^"'?#:]+)(\?[^"'#]*)?\2"""
HTML_REF = re.compile(r"(\b(?:href|src)\s*=\s*)" + _REF, re.I)
JS_REF = re.compile(r"(\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|\bfetch\(\s*|\bnew URL\(\s*)" + _REF)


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


class Versions:
    def __init__(self, out: Path):
        self.out = out.resolve()
        self.tokens: dict[Path, str] = {}
        self.busy: list[Path] = []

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
            new = JS_REF.sub(lambda m: self._sub(m, f.parent, script=True), text)
            if new != text:
                f.write_text(new, encoding="utf-8")
            self.busy.pop()
        self.tokens[f] = hashlib.sha256(f.read_bytes()).hexdigest()[:12]
        return self.tokens[f]

    def _target(self, m: re.Match, base: Path, script: bool) -> Path | None:
        prefix, path = m.group(1), m.group(3)
        target = _local(base, path, self.out)
        if target is None:
            return None
        if script:
            return target if _is_import(prefix, path) else None
        return target if target.suffix in ASSETS else None

    def _sub(self, m: re.Match, base: Path, script: bool) -> str:
        target = self._target(m, base, script)
        if target is None or m.group(4):  # not ours, or already has a query: left as it is
            return m.group(0)
        q = m.group(2)
        return f"{m.group(1)}{q}{m.group(3)}?v={self.token(target)}{q}"

    def apply(self) -> int:
        """Version every link of the site. Returns the number of pages."""
        for f in sorted(self.out.rglob("*")):
            if f.is_file() and f.suffix in SCRIPTS:
                self.token(f)
        pages = sorted(self.out.rglob("*.html"))
        for page in pages:
            text = page.read_text(encoding="utf-8")
            new = HTML_REF.sub(lambda m: self._sub(m, page.parent, script=False), text)
            if new != text:
                page.write_text(new, encoding="utf-8")
        return len(pages)

    def problems(self) -> list[str]:
        """Each link that should have a version and has none, or a version that is not its file's."""
        bad = []
        for f in sorted(self.out.rglob("*")):
            script = f.suffix in SCRIPTS
            if not f.is_file() or not (script or f.suffix == ".html"):
                continue
            rx = JS_REF if script else HTML_REF
            for m in rx.finditer(f.read_text(encoding="utf-8")):
                target = self._target(m, f.parent, script)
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
