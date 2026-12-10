"""Is the program a machine cut the reference LABS-TP1 program? (CamCraftLabs#105)

Provenance: our own tool for CamCraftLabs#105 (step 1 of #170). It compares a program
file with the program of the same post in the committed reference run
(support/testpart/reference/manifest.toml), using only the standard library.

    python3 -I support/testpart/compare.py <cut-program.nc> [--post NAME] [--max N]
      --post NAME   the shipped post (manifest name, or its program file name);
                    default: Tormach PathPilot, the post of the first real cut (#107)
      --max N       at most N differing lines are printed (default 20)

The answer is one of four, from the strictest down:
  identical            the same bytes (the same SHA-256)
  same-text            equal after line ends, trailing blanks, empty lines and lone `%`
                       tape marks are set aside (what a file transfer may change)
  same-motion          equal after comments - `( ... )` and `; ...` - are also set aside:
                       every word the control acts on is the same
  different            some word the control acts on differs; each differing line is
                       printed with its line number in both files
Exit 0 for the first three, 1 for `different`, 2 when nothing could be compared (no
file, not text, unknown or refused post, a reference file that is not the one the
manifest records). Nothing is written and nothing is sent: paste the output in the issue.
"""

import argparse
import difflib
import hashlib
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from make import slug  # noqa: E402

REFERENCE = Path(__file__).resolve().parent / "reference"
DEFAULT_POST = "Tormach PathPilot"
COMMENT_RE = re.compile(r"\([^)]*\)|;.*$")


class CompareError(Exception):
    pass


def find_post(manifest, wanted):
    """The manifest entry of one post, by its name or program file name (any case)."""
    key = wanted.strip().lower()
    for post in manifest.get("post", []):
        names = {post["name"].lower(), slug(post["name"])}
        if "program" in post:
            names |= {post["program"].lower(), Path(post["program"]).stem.lower()}
        if key in names:
            if post.get("status") != "posted":
                raise CompareError(
                    f"post {post['name']!r} has no reference program: CamCraft refused "
                    f"the part ({post.get('refused', 'no reason recorded')})"
                )
            return post
    known = ", ".join(p["name"] for p in manifest.get("post", []) if p.get("status") == "posted")
    raise CompareError(f"no shipped post {wanted!r} in the reference run; posted ones: {known}")


def reference_program(post, reference=REFERENCE):
    """The reference program bytes, refused unless they are the ones the manifest records."""
    path = reference / slug(post["name"]) / post["program"]
    try:
        data = path.read_bytes()
    except OSError as err:
        raise CompareError(f"cannot read the reference program {path.name}: {err}") from err
    if hashlib.sha256(data).hexdigest() != post["program_sha256"]:
        raise CompareError(
            f"the reference program {path.name} is not the one manifest.toml records "
            "(SHA-256 differs): restore it from git before comparing"
        )
    return data


def decode(data, label):
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError as err:
        raise CompareError(f"{label} is not UTF-8 text (byte {err.start})") from err


def text_lines(text):
    """(line number, line) without line ends, trailing blanks, empty lines or `%` marks."""
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        line = line.rstrip()
        if line and line != "%":
            out.append((n, line))
    return out


def motion_lines(lines):
    """The same lines with comments set aside; a line left empty is dropped."""
    out = []
    for n, line in lines:
        line = " ".join(COMMENT_RE.sub(" ", line).split())
        if line:
            out.append((n, line))
    return out


def differences(ref, cut):
    """The differing lines as (ref line no, ref text, cut line no, cut text); 0 = none."""
    sm = difflib.SequenceMatcher(a=[t for _, t in ref], b=[t for _, t in cut], autojunk=False)
    out = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal":
            continue
        for k in range(max(i2 - i1, j2 - j1)):
            r = ref[i1 + k] if i1 + k < i2 else (0, "")
            c = cut[j1 + k] if j1 + k < j2 else (0, "")
            out.append((r[0], r[1], c[0], c[1]))
    return out


def compare(cut_data, ref_data):
    """(verdict, differences) of a cut program against the reference program."""
    if cut_data == ref_data:
        return "identical", []
    ref = text_lines(decode(ref_data, "the reference program"))
    cut = text_lines(decode(cut_data, "the cut program"))
    if [t for _, t in ref] == [t for _, t in cut]:
        return "same-text", []
    comments = differences(ref, cut)
    ref_m, cut_m = motion_lines(ref), motion_lines(cut)
    if [t for _, t in ref_m] == [t for _, t in cut_m]:
        return "same-motion", comments
    return "different", differences(ref_m, cut_m)


def report(post, cut_name, cut_data, verdict, diffs, limit):
    lines = [
        f"post: {post['name']} ({post['file']}, {post['units']})",
        f"reference: {post['program']} sha256 {post['program_sha256']}",
        f"cut: {cut_name} sha256 {hashlib.sha256(cut_data).hexdigest()}",
        f"verdict: {verdict}",
    ]
    if diffs:
        what = "comment lines differ" if verdict == "same-motion" else "lines differ"
        lines.append(f"{len(diffs)} {what} (reference line | cut line):")
        for rn, rt, cn, ct in diffs[:limit]:
            left = f"{rn}: {rt}" if rn else "-: (none)"
            right = f"{cn}: {ct}" if cn else "-: (none)"
            lines.append(f"  {left}  |  {right}")
        if len(diffs) > limit:
            lines.append(f"  ... {len(diffs) - limit} more (raise --max to see them)")
    return "\n".join(lines)


def main(argv=None, reference=REFERENCE, out=sys.stdout, err=sys.stderr):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("program", type=Path)
    ap.add_argument("--post", default=DEFAULT_POST)
    ap.add_argument("--max", type=int, default=20)
    args = ap.parse_args(argv)
    try:
        if args.max < 1:
            raise CompareError("--max must be at least 1")
        try:
            manifest = tomllib.loads((reference / "manifest.toml").read_text())
        except (OSError, tomllib.TOMLDecodeError) as e:
            raise CompareError(f"cannot read the reference manifest: {e}") from e
        post = find_post(manifest, args.post)
        ref_data = reference_program(post, reference)
        try:
            cut_data = args.program.read_bytes()
        except OSError as e:
            raise CompareError(f"cannot read {args.program.name}: {e}") from e
        verdict, diffs = compare(cut_data, ref_data)
    except CompareError as e:
        print(f"compare: {e}", file=err)
        return 2
    print(report(post, args.program.name, cut_data, verdict, diffs, args.max), file=out)
    return 1 if verdict == "different" else 0


if __name__ == "__main__":
    sys.exit(main())
