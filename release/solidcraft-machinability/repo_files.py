"""The plugin repository's files for one release (CamCraftLabs#222).

Writes or refreshes the public repository's working copy from the reviewed
release/solidcraft-machinability/repo/ files, sets source.toml, adds the
CHANGELOG.md section, and checks the owner's conditions on what goes public:
only the allowed files - the core every plugin repository holds plus what that
plugin's reviewed template ships - and no secret or local path in them. Each step can run
again on a copy it already prepared (a release that stopped after its push),
and then changes nothing. publish.py runs these. Original script.
"""

import os
import re
import shutil
import zlib

import example_files
import workshop

# The owner's first condition: every plugin repository holds these files.
CORE = {
    ".github/workflows/release.yml",
    "CHANGELOG.md",
    "LICENSE",
    "README.md",
    "ci/install-tools.sh",
    "source.toml",
    # CamCraftLabs#558: made for each release from the package (publish.py), never kept by hand.
    workshop.FILE,
}
# What each plugin's own template ships besides the core, by plugin id; no
# repository is asked for them. CamCraftLabs#222: the machinability README's
# screenshots and the issue forms. CamCraftLabs#431: the moldability README's
# screenshots, all or none (the template tests), taken as
# docs/moldability-plugin.md says. CamCraftLabs#558: the Workshop cover of a plugin that has one
# (workshop.COVER), then its Workshop gallery (workshop.GALLERY) and the Workshop's page
# (workshop.DESCRIPTION). A README may show the cover and the gallery under their listed names, so
# the Workshop could show them on a README page too; the install dialogs are README-only.
EXTRAS = {
    "machinability": {
        workshop.COVER,
        workshop.DESCRIPTION,
        *workshop.GALLERY["machinability"],
        ".github/ISSUE_TEMPLATE/bug.yml",
        ".github/ISSUE_TEMPLATE/config.yml",
        ".github/ISSUE_TEMPLATE/idea.yml",
        "docs/images/02-install-from-github.png",
        "docs/images/03-permission-screen.png",
    },
    "moldability": {
        workshop.COVER,
        workshop.DESCRIPTION,
        *workshop.GALLERY["moldability"],
        # CamCraftLabs#834: the issue forms.
        ".github/ISSUE_TEMPLATE/bug.yml",
        ".github/ISSUE_TEMPLATE/config.yml",
        ".github/ISSUE_TEMPLATE/idea.yml",
        "docs/images/02-install-from-github.png",
        "docs/images/03-permission-screen.png",
    },
    # CamCraftLabs#742: the headless pictures of the sample plate, and the issue forms. The cover is
    # the panel after Apply (it replaces 05-applied, of which it was a copy).
    # CamCraftLabs#708: the desk pictures of the panel; all are in the Workshop gallery too.
    "make-parametric": {
        workshop.COVER,
        workshop.DESCRIPTION,
        *workshop.GALLERY["make-parametric"],
        ".github/ISSUE_TEMPLATE/bug.yml",
        ".github/ISSUE_TEMPLATE/config.yml",
        ".github/ISSUE_TEMPLATE/idea.yml",
    },
    # CamCraftLabs#1166: the headless pictures of mkinney/nc2sc#143, and the issue forms.
    "nc2sc": {
        workshop.COVER,
        workshop.DESCRIPTION,
        *workshop.GALLERY["nc2sc"],
        ".github/ISSUE_TEMPLATE/bug.yml",
        ".github/ISSUE_TEMPLATE/config.yml",
        ".github/ISSUE_TEMPLATE/idea.yml",
    },
}
# What a plugin repository may hold: the core plus the templates' extras. A
# repository gets only its own template's files: refresh() removes the rest.
ALLOWED = CORE.union(*EXTRAS.values())
# Kept from the repository on each release: its history. Everything else is
# replaced by the reviewed copy, so a file the template drops or renames goes.
KEPT = {"CHANGELOG.md", "source.toml"}
EXECUTABLE = "ci/install-tools.sh"
# The README's install screenshots (CamCraftLabs#319: "images in the repo under docs/install/,
# small PNGs"): optional, each linked from README.md, a real PNG and at most IMAGE_MAX_BYTES.
IMAGE = re.compile(r"docs/install/[a-z0-9][a-z0-9-]*\.png")
IMAGE_MAX_BYTES = 300 * 1024
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
# The seven passes of an interlaced PNG: first column, first row, column step, row step.
ADAM7 = ((0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2))
# PNG colour type: samples in a pixel and the bit depths it may have (libpng manual, png_get_IHDR):
# grey, RGB, palette, grey + alpha, RGB + alpha.
COLOUR_TYPES = {0: (1, (1, 2, 4, 8, 16)), 2: (3, (8, 16)), 3: (1, (1, 2, 4, 8)), 4: (2, (8, 16)), 6: (4, (8, 16))}
LAST_FILTER = 4  # a row's filter type: none, sub, up, average or Paeth (libpng png.h, PNG_FILTER_VALUE_*)
# A compressed text chunk (zTXt, iTXt) is inflated before the secrets check; past this it is refused.
IMAGE_TEXT_MAX_BYTES = 1024 * 1024
README_IMAGE = re.compile(r"!\[[^\]]*\]\(([^)\s]+)")
# The owner's second condition, checked on the contents: what a token, a key or
# a local path looks like. The files come from reviewed sources; this is the
# last look before they go public.
SECRETS = [
    (re.compile(r"\bgh[pousr]_[A-Za-z0-9]{20,}"), "a GitHub token"),
    (re.compile(r"\bgithub_pat_[A-Za-z0-9_]{20,}"), "a GitHub token"),
    (re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"), "a private key"),
    (re.compile(r"\bAKIA[0-9A-Z]{16}\b"), "an AWS key"),
    (re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}"), "a Slack token"),
    (re.compile(r"(?<![\w$])(/Users/|/home/)[A-Za-z0-9._-]+"), "a local path"),
    # A Windows user folder, in any case (Windows ignores it) and with `\`, `/` or an escaped `\\`.
    # A lower-case /users/ with no drive letter is left alone: web addresses have it.
    (re.compile(r"(?i)(\\|\b[a-z]:/+)users[\\/]+[\w.-]"), "a local path"),
]


def files_of(repo):
    found = set()
    for top, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if not (top == repo and d == ".git")]
        for name in files:
            found.add(os.path.relpath(os.path.join(top, name), repo).replace(os.sep, "/"))
    return found


def refresh(repo, template, license_path):
    """Replaces everything but KEPT with the reviewed copy and the LICENSE.
    A KEPT file the repository does not have yet (a repository created empty,
    as the owner made mkinney/solidcraft-moldability for CamCraftLabs#371) is
    taken from the reviewed copy. Returns the files that were there and are not
    allowed (now removed)."""
    have = files_of(repo)
    dropped = sorted(rel for rel in have - ALLOWED - example_files.of(have) if not IMAGE.fullmatch(rel))
    for rel in KEPT - have:
        shutil.copyfile(os.path.join(template, rel), os.path.join(repo, rel))
    for rel in have - KEPT:
        os.remove(os.path.join(repo, rel))
    for top, dirs, files in os.walk(repo, topdown=False):
        if top != repo and ".git" not in os.path.relpath(top, repo).split(os.sep) and not os.listdir(top):
            os.rmdir(top)
    for rel in files_of(template) - KEPT:
        dest = os.path.join(repo, rel)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copyfile(os.path.join(template, rel), dest)
    shutil.copyfile(license_path, os.path.join(repo, "LICENSE"))
    os.chmod(os.path.join(repo, EXECUTABLE), 0o755)
    return dropped


def set_source(repo, commit, key="commit"):
    """Sets source.toml's `commit`, or its `labs_commit` (a plugin whose code is not in CamCraftLabs)."""
    path = os.path.join(repo, "source.toml")
    with open(path) as f:
        text = f.read()
    new, n = re.subn(rf'(?m)^{key} = "[0-9a-f]{{40}}"$', f'{key} = "{commit}"', text, count=1)
    if n != 1:
        raise SystemExit(f'source.toml has no `{key} = "<40 hex>"` line')
    with open(path, "w") as f:
        f.write(new)


def has_section(log, version):
    return re.search(rf"(?m)^## \[?{re.escape(version)}\]?(\s|$)", log) is not None


def section_text(log, version):
    m = re.search(rf"(?ms)^## \[?{re.escape(version)}\]?[^\n]*\n(.*?)(?=^## |\Z)", log)
    return m.group(1).strip() if m else None


def add_notes(repo, version, notes, today):
    path = os.path.join(repo, "CHANGELOG.md")
    with open(path) as f:
        log = f.read()
    if has_section(log, version):
        # Run again after a push: the same notes are already there.
        if notes is not None and section_text(log, version) != notes.strip():
            raise SystemExit(f"CHANGELOG.md already has a different section for {version}; drop --notes "
                             "or give the same text")
        return
    if not notes or not notes.strip():
        raise SystemExit(f"CHANGELOG.md has no section for {version}: give --notes <file> with what changed")
    marker = "## [Unreleased]\n"
    if marker not in log:
        raise SystemExit("CHANGELOG.md has no `## [Unreleased]` heading")
    section = f"\n## [{version}] - {today}\n\n{notes.strip()}\n"
    with open(path, "w") as f:
        f.write(log.replace(marker, marker + section, 1))


def images_of(repo):
    """The install screenshots in a repository or template folder."""
    return {rel for rel in files_of(repo) if IMAGE.fullmatch(rel)}


def check_image(repo, rel):
    """A screenshot is a real PNG, small, and carries no secret or local path in its bytes (a
    tEXt or iTXt chunk) or in its compressed text chunks once inflated (zTXt, compressed iTXt).
    What the picture shows is the maintainer's check (CamCraftLabs#319)."""
    with open(os.path.join(repo, rel), "rb") as f:
        data = f.read()
    if not data.startswith(PNG_SIGNATURE):
        raise SystemExit(f"{rel} is not a PNG file")
    if rel not in ALLOWED and len(data) > IMAGE_MAX_BYTES:  # EXTRAS names its reviewed pictures one by one
        raise SystemExit(f"{rel} is {len(data)} bytes; a screenshot must be at most {IMAGE_MAX_BYTES} "
                         "(crop it or save it with fewer colours)")
    check_chunks(rel, data)
    texts = [data.decode("latin-1")] + [t.decode("latin-1") for t in compressed_texts(rel, data)]
    for pattern, what in SECRETS:
        if any(pattern.search(text) for text in texts):
            raise SystemExit(f"{rel} looks like it holds {what}; nothing goes public until it is removed")


def check_chunks(rel, data):
    """The PNG is whole: IHDR first, then chunks with a right CRC, image data, and IEND as the last
    bytes of the file (PNG specification, "Chunk layout" and "Chunk ordering"). The signature alone,
    or a file cut off in a copy, is refused. So is a header that is not 13 bytes or has a value PNG
    does not allow, or image data that is not one whole zlib stream of the size the header gives with
    a real filter type on each row; the pixels themselves are not decoded."""
    kinds, at, header, pixels = [], len(PNG_SIGNATURE), b"", b""
    while at < len(data) and kinds[-1:] != [b"IEND"]:
        length, kind = int.from_bytes(data[at:at + 4], "big"), data[at + 4:at + 8]
        end = at + 12 + length
        if end > len(data) or zlib.crc32(data[at + 4:end - 4]) != int.from_bytes(data[end - 4:end], "big"):
            raise SystemExit(f"{rel} is a damaged or cut-off PNG; save the screenshot again")
        kinds.append(kind)
        if kind == b"IHDR":
            header = data[at + 8:end - 4]
        elif kind == b"IDAT":
            pixels += data[at + 8:end - 4]
        at = end
    if kinds[:1] != [b"IHDR"] or b"IDAT" not in kinds or kinds[-1] != b"IEND" or at != len(data):
        raise SystemExit(f"{rel} is not a whole PNG (IHDR, IDAT, then IEND at the end); save the screenshot again")
    if len(header) != 13 or not holds_picture(picture_passes(header), pixels):
        raise SystemExit(f"{rel} has no readable picture (its header or image data is broken); save the "
                         "screenshot again")


def picture_passes(header):
    """Where the rows of the picture are in its inflated image data: (start, end, bytes in a row) for
    each pass, or nothing when the IHDR header has a value PNG does not allow. A row is a filter byte
    and its pixels, filled up to a whole byte. An interlaced picture is the rows of its ADAM7 passes,
    one pass after the other; a pass that gets no pixel of a small picture has no rows."""
    width, height = int.from_bytes(header[:4], "big"), int.from_bytes(header[4:8], "big")
    depth, colour, compression, filtering, interlace = header[8:]
    samples, depths = COLOUR_TYPES.get(colour, (0, ()))
    if not (width and height) or depth not in depths or compression or filtering or interlace > 1:
        return []
    passes, at = [], 0
    for left, top, across, down in ADAM7 if interlace else ((0, 0, 1, 1),):
        columns, rows = -((left - width) // across), -((top - height) // down)  # rounded up
        if columns > 0 and rows > 0:
            row = 1 + (columns * depth * samples + 7) // 8
            passes.append((at, at + rows * row, row))
            at += rows * row
    return passes


def holds_picture(passes, packed):
    """The image data is one whole zlib stream of the size of the passes, and each row starts with a
    filter type that PNG has. It is read in parts that are thrown away, so a small file that inflates
    to a huge one does not fill the memory."""
    if not passes:
        return False
    inflate, size = zlib.decompressobj(), 0
    try:
        part = inflate.decompress(packed, IMAGE_TEXT_MAX_BYTES)
        while part:
            for start, end, row in passes:
                if end > size:
                    first = start - size if start >= size else (start - size) % row
                    if max(part[first:end - size:row], default=0) > LAST_FILTER:
                        return False
            size += len(part)
            part = inflate.decompress(inflate.unconsumed_tail, IMAGE_TEXT_MAX_BYTES)
    except zlib.error:
        return False
    return size == passes[-1][1] and inflate.eof and not inflate.unused_data


def compressed_texts(rel, data):
    """The inflated text of the PNG's zTXt chunks and compressed iTXt chunks: zlib hides a path or
    a token in them from a look at the raw bytes. A chunk that does not inflate, or inflates past
    IMAGE_TEXT_MAX_BYTES, cannot be checked, so it is refused."""
    out, at = [], len(PNG_SIGNATURE)
    while at + 8 <= len(data):
        length, kind = int.from_bytes(data[at:at + 4], "big"), data[at + 4:at + 8]
        body = data[at + 8:at + 8 + length]
        at += 12 + length
        if len(body) < length:
            break
        packed = None
        if kind == b"zTXt" and b"\0" in body:
            packed = body[body.index(b"\0") + 2:]
        elif kind == b"iTXt" and b"\0" in body:
            rest = body[body.index(b"\0") + 1:]
            if len(rest) >= 2 and rest[0] == 1:
                rest = rest[2:]
                for _ in range(2):  # the language tag and the translated keyword
                    rest = rest[rest.index(b"\0") + 1:] if b"\0" in rest else b""
                packed = rest
        if packed is None:
            continue
        try:
            inflate = zlib.decompressobj()
            text = inflate.decompress(packed, IMAGE_TEXT_MAX_BYTES)
        except zlib.error:
            raise SystemExit(f"{rel} has a compressed text chunk that does not inflate; save the screenshot "
                             "without metadata") from None
        if inflate.unconsumed_tail:
            raise SystemExit(f"{rel} has a compressed text chunk over {IMAGE_TEXT_MAX_BYTES} bytes; save the "
                             "screenshot without metadata")
        if not inflate.eof or inflate.unused_data:  # a cut-off stream, or bytes after its end
            raise SystemExit(f"{rel} has a compressed text chunk that does not inflate; save the screenshot "
                             "without metadata")
        out.append(text)
    return out


def check_readme_images(repo, images, listed=()):
    """Each picture the README shows is a screenshot of the repository, and each screenshot is shown.
    A picture that solidcraft-workshop.json lists (the cover) may be left out of the README."""
    with open(os.path.join(repo, "README.md"), encoding="utf-8") as f:
        linked = set(README_IMAGE.findall(f.read()))
    broken = sorted(link for link in linked if link not in images)
    if broken:
        raise SystemExit("README.md shows pictures that are not docs/install/ screenshots or docs/images/ "
                         f"pictures of the repository: {broken}")
    unused = sorted(images - linked - set(listed))
    if unused:
        raise SystemExit(f"screenshots that README.md does not show: {unused}")


def only_allowed(repo, tag=None):
    found = files_of(repo)
    images = {rel for rel in found if IMAGE.fullmatch(rel)}
    examples = example_files.of(found)
    extra, missing = sorted(found - ALLOWED - images - examples), sorted(CORE - found)
    if extra or missing:
        raise SystemExit(f"the plugin repository must hold the core files and only its "
                         f"template's files: extra {extra}, missing {missing}")
    images |= {rel for rel in found & ALLOWED if rel.endswith(".png")}
    shown = {rel for rel in examples if rel.endswith(".png")}  # on the page of the examples
    for rel in sorted(images | shown):
        check_image(repo, rel)
    example_files.check(repo, examples, SECRETS)
    manifest = workshop.check_repo(repo, tag)
    for rel in sorted(found - images):
        with open(os.path.join(repo, rel), encoding="utf-8", errors="replace") as f:
            for n, line in enumerate(f, 1):
                for pattern, what in SECRETS:
                    if pattern.search(line):
                        raise SystemExit(f"{rel}:{n} looks like {what}; nothing goes public until it is removed")
    check_readme_images(repo, images | shown, shown | {e["path"] for e in manifest["files"] if "path" in e})
