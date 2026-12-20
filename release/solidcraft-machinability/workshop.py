"""The `solidcraft-workshop.json` of a plugin repository (CamCraftLabs#558).

The SolidCraft Workshop lists a plugin from this file at the root of the release repository's default
branch. publish.py replaces the repository's files with the reviewed ones, so the file is made here
for each release, from the package's own plugin.json, and not kept by hand: a release that dropped it
would stop the Workshop's updates. `build` makes it, `check` holds it to the rules of the Workshop's
manifest guide (tangency-labs/workshop-docs, docs/manifest.md: fields, limits, "Unrecognized key"),
`render` writes it in the layout of that guide's example. For a release by hand, from the zip that
`plugin-release package` made (docs/machinability-plugin-release.md):

    python3 -I workshop.py --repo <plugin repository folder> --zip <release zip> --tag v1.2.3

Original code.
"""

import argparse
import json
import os
import re
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FILE = "solidcraft-workshop.json"
LICENCE = "Apache-2.0"
# What the Workshop's guide allows (its field table).
LICENCES = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense", "MPL-2.0", "GPL-3.0",
            "CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0", "CC-BY-NC-4.0", "CC-BY-NC-SA-4.0", "CC-BY-ND-4.0",
            "CC-BY-NC-ND-4.0", "SolidCraft-Personal-Use"}
CATEGORIES = {"brackets", "enclosures", "tools", "organizers", "mechanical", "home", "hobby", "electronics",
              "generators", "parts", "importers", "productivity", "other"}
KEYS = ("schema", "id", "name", "kind", "version", "licence", "min_app_version", "summary", "description",
        "category", "tags", "permissions", "files")
ROLES = {"package": {".zip"}, "design": {".sc"}, "preview": {".step", ".stp", ".3mf", ".stl"},
         "image": {".png", ".jpg", ".jpeg", ".gif", ".webp"}}
FIXED = {"permissions": ("files:read", "files:write", "input_folder", "clock", "settings")}
VERSION = re.compile(r"\d+\.\d+\.\d+")
TAG = re.compile(r"[a-z0-9-]{1,30}")
ID = re.compile(r"[a-z0-9-]{1,64}")
GROUP = re.compile(r"commands:[A-Za-z0-9_.-]+")
# The cover of a card is the first picture; the file is the template's docs/cover.png.
COVER = "docs/cover.png"
# The smallest picture the Workshop takes; a larger one must have its 4:3 shape (it crops cards to 4:3).
COVER_SIZE = (1200, 900)
# The page of the Workshop's About tab: a short page written for the Workshop, with the cover first
# and then one section and one picture per feature; the README stays the full manual.
DESCRIPTION = "docs/workshop.md"
DESCRIPTION_MAX_BYTES = 200 * 1024  # the publishing guide's limit for the description file
MAX_FILES = 20  # the publishing guide's limit for the files of one version
# The gallery after the cover, in the order of the sections of DESCRIPTION, which shows each once:
# PNGs of the reviewed template, each listed when the template ships it. Machinability's and
# moldability's are their README pictures of the panel (SolidCraft 0.68.0, CamCraftLabs#708);
# make-parametric's are its panel on the sample plate, taken at a desk (CamCraftLabs#708), then the
# headless renders of that plate (CamCraftLabs#742).
GALLERY = {
    "machinability": ("docs/images/05-rated-score-and-findings.png",
                      "docs/images/07-apply-fix-result.png",
                      "docs/images/08-clean-part-no-problems.png"),
    "moldability": ("docs/images/07-undercut-marked-on-model.png",
                    "docs/images/06-draft-marked-on-model.png",
                    "docs/images/08-thin-wall-marked-on-model.png",
                    "docs/images/09-clean-part-no-problems.png"),
    "make-parametric": ("docs/images/03-scanned-rows.png",
                        "docs/images/04-rename-a-row.png",
                        "docs/images/05-applied.png",
                        "docs/images/01-plate-as-drawn.png",
                        "docs/images/02-plate-after-the-change.png"),
}


def catalog_text(crate, key):
    """A listing text that the plugin keeps in its English catalog with its other texts
    (CamCraftLabs#742: all user-visible text is in the catalog, the Workshop's too)."""
    with open(os.path.join(ROOT, "crates", crate, "locales", "en.json"), encoding="utf-8") as f:
        return json.load(f)[key]


# What the Workshop shows for each plugin. It began as the values of the first listings (owner commits
# 4a66fe4 and 3ea625e in the plugin repositories); the summaries name the checks of 0.4.0 and 0.3.0
# (CamCraftLabs#708). Change them when a release adds a kind of check. Each uses all 10 tags, with
# the words people search for (the Workshop listing study of 2026-12-20).
META = {
    "machinability": {
        "summary": "Rates how easy a part is to mill on a 3-axis mill: setups, walls, corners, holes, threads "
                   "and bent sheet, with findings on the faces and one-click fixes.",
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["machining", "cnc", "milling", "dfm", "manufacturability", "3-axis", "cam", "design-check",
                 "aluminum", "fillet"],
    },
    "moldability": {
        "summary": "Checks injection, rotational, rubber and cast parts: draft, undercuts, walls, corners, ribs, "
                   "bosses, holes, threads, snap fits, living hinges.",
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["molding", "casting", "injection-molding", "rotational-molding", "rubber", "draft", "dfm",
                 "mold-design", "parting-line", "undercut"],
    },
    "make-parametric": {
        "summary": catalog_text("make-parametric-plugin", "workshop.summary"),
        "description": DESCRIPTION,
        "category": "productivity",
        "tags": ["parameters", "parametric", "dimensions", "expressions", "cleanup", "variables", "rename",
                 "refactor", "parameter-table", "sketch"],
    },
}


def permissions_of(plugin_json):
    """The Workshop's permission list for plugin.json's `runtime.permissions`: each command group as
    `commands:<group>`, file grants as `files:read` and `files:write`, then clock, settings and
    input_folder when there. A network permission, or one that has no Workshop name, is refused."""
    granted = plugin_json.get("runtime", {}).get("permissions", {})
    known = {"command_groups", "files", "clock", "settings", "input_folder"}
    for key in granted:
        if "net" in key.lower() or "http" in key.lower():
            raise SystemExit(f"plugin.json asks for the network ({key!r}): the Workshop refuses any network permission")
        if key not in known:
            raise SystemExit(f"plugin.json permission {key!r} has no name in the Workshop's guide: "
                             "map it in release/solidcraft-machinability/workshop.py first")
    out = [f"commands:{group}" for group in granted.get("command_groups", [])]
    grants = granted.get("files", [])
    for flag in ("read", "write"):
        if any(g.get(flag) for g in grants):
            out.append(f"files:{flag}")
    out += [name for name in ("clock", "settings", "input_folder") if granted.get(name)]
    return list(dict.fromkeys(out))


def pictures_in(repo, plugin_id):
    """The Workshop pictures a repository holds, in their order: the cover, then the gallery."""
    return [rel for rel in (COVER, *GALLERY.get(plugin_id, ())) if os.path.isfile(os.path.join(repo, rel))]


def build(plugin_id, plugin_json, tag, asset, pictures=()):
    """The manifest dictionary of one release. `plugin_json` is the package's manifest (from the
    release zip), `asset` the zip's name on the release, `pictures` the repository's Workshop
    pictures (pictures_in), listed after the package: the first is the cover."""
    meta = META.get(plugin_id)
    if meta is None:
        raise SystemExit(f"no Workshop listing text for plugin {plugin_id!r}: add it to META in workshop.py")
    files = [{"asset": asset, "role": "package"}]
    files += [{"path": rel, "role": "image"} for rel in pictures]
    return {
        "schema": 1,
        "id": plugin_id,
        "name": plugin_json.get("name"),
        "kind": "plugin",
        "version": tag[1:] if tag.startswith("v") else tag,
        "licence": LICENCE,
        "min_app_version": plugin_json.get("min_host_version"),
        "summary": meta["summary"],
        "description": meta.get("description", "README.md"),
        "category": meta["category"],
        "tags": list(meta["tags"]),
        "permissions": permissions_of(plugin_json),
        "files": files,
    }


def check(manifest, tag=None):
    """The problems of a manifest against the Workshop's rules, as messages; none when it is fine.
    `tag` is the release tag: the version must be it."""
    if not isinstance(manifest, dict):
        return ["the manifest is not a JSON object"]
    bad = []
    for key in manifest:
        if key not in KEYS:
            bad.append(f'Unrecognized key: "{key}"')
    for key in ("schema", "id", "name", "kind", "version", "licence", "min_app_version", "summary", "files"):
        if key not in manifest:
            bad.append(f"{key} is missing")

    def text(key, low, high):
        value = manifest.get(key)
        if key in manifest and not (isinstance(value, str) and low <= len(value) <= high):
            bad.append(f"{key} must be {low} to {high} characters")
            return None
        return value

    if manifest.get("schema", 1) != 1 or isinstance(manifest.get("schema"), bool):
        bad.append("schema must be 1")
    value = text("id", 1, 64)
    if value is not None and not ID.fullmatch(value):
        bad.append("id is lowercase letters, digits and dashes")
    text("name", 2, 80)
    if manifest.get("kind", "plugin") != "plugin":
        bad.append("kind must be plugin")
    version = manifest.get("version")
    if "version" in manifest and not (isinstance(version, str) and VERSION.fullmatch(version)):
        bad.append("version must be major.minor.patch (no -rc suffix)")
    elif tag is not None and version != (tag[1:] if tag.startswith("v") else tag):
        bad.append(f"version {version} is not the tag {tag}")
    if "licence" in manifest and manifest["licence"] not in LICENCES:
        bad.append(f"licence {manifest['licence']!r} is not one the Workshop takes")
    low = manifest.get("min_app_version")
    if "min_app_version" in manifest and not (isinstance(low, str) and VERSION.fullmatch(low)):
        bad.append("min_app_version must be major.minor.patch")
    summary = text("summary", 4, 160)
    if summary is not None and ("\n" in summary or "\r" in summary):
        bad.append("summary is one line")
    if "description" in manifest and not (isinstance(manifest["description"], str) and manifest["description"]):
        bad.append("description is the path of a Markdown file")
    if manifest.get("category", "other") not in CATEGORIES:
        bad.append(f"category {manifest.get('category')!r} is not one the Workshop has")
    bad += check_tags(manifest.get("tags", []))
    bad += check_permissions(manifest.get("permissions", []))
    bad += check_files(manifest.get("files"), "files" in manifest)
    return bad


def check_tags(tags):
    if not isinstance(tags, list) or len(tags) > 10:
        return ["tags are a list of at most 10"]
    return [f"tag {t!r} is lowercase letters, digits and dashes, up to 30 characters"
            for t in tags if not (isinstance(t, str) and TAG.fullmatch(t))]


def check_permissions(permissions):
    if not isinstance(permissions, list):
        return ["permissions are a list"]
    bad = []
    for p in permissions:
        if not isinstance(p, str):
            bad.append(f"permission {p!r} is not text")
        elif "net" in p.lower() or "http" in p.lower():
            bad.append(f"permission {p!r} names the network: the Workshop refuses it")
        elif p not in FIXED["permissions"] and not GROUP.fullmatch(p):
            bad.append(f"permission {p!r} is not one the Workshop knows")
    return bad


def check_files(files, present):
    if not present:
        return []
    if not isinstance(files, list) or not 1 <= len(files) <= MAX_FILES:
        return [f"files are 1 to {MAX_FILES} entries"]
    bad, packages = [], 0
    for n, entry in enumerate(files):
        if not isinstance(entry, dict) or set(entry) - {"path", "asset", "role"}:
            bad.append(f"files.{n}: only path or asset, and role")
            continue
        names = [k for k in ("path", "asset") if k in entry]
        role = entry.get("role")
        if len(names) != 1 or not isinstance(entry[names[0]], str):
            bad.append(f"files.{n}: exactly one of path and asset")
            continue
        name = entry[names[0]]
        if role not in ROLES:
            bad.append(f"files.{n}: role is one of {', '.join(sorted(ROLES))}")
        elif os.path.splitext(name)[1].lower() not in ROLES[role]:
            bad.append(f"files.{n}: a {role} must be {', '.join(sorted(ROLES[role]))}")
        packages += role == "package"
        if names[0] == "path" and (name.startswith("/") or ".." in name.split("/")):
            bad.append(f"files.{n}: path is relative to the repository root, with no .. ")
    if packages != 1:
        bad.append("a plugin has exactly one package")
    return bad


def check_repo(repo, tag=None):
    """The file in a repository folder: it parses, follows the rules, and every `path` it lists is
    there (the Workshop reads it at the tag, so a missing picture would refuse the version); each
    listed picture is a 4:3 PNG of COVER_SIZE or larger; the description page follows check_page."""
    path = os.path.join(repo, FILE)
    try:
        with open(path, encoding="utf-8") as f:
            manifest = json.load(f)
    except (OSError, ValueError) as err:
        raise SystemExit(f"{FILE} is missing or not JSON: {err}") from None
    bad = check(manifest, tag)
    images = []
    for entry in manifest.get("files", []) if isinstance(manifest, dict) and isinstance(manifest.get("files"), list) else []:
        rel = entry.get("path") if isinstance(entry, dict) else None
        if isinstance(rel, str) and not os.path.isfile(os.path.join(repo, rel)):
            bad.append(f"{rel} is listed in {FILE} but is not in the repository")
        elif isinstance(rel, str) and entry.get("role") == "image":
            images.append(rel)
            if not card_sized(png_size(os.path.join(repo, rel))):
                bad.append(f"{rel} must be a 4:3 PNG of {COVER_SIZE[0]} x {COVER_SIZE[1]} or larger")
    page = manifest.get("description") if isinstance(manifest, dict) else None
    if isinstance(page, str) and page:
        bad += check_page(repo, page, images)
    if bad:
        raise SystemExit(f"{FILE} breaks the Workshop's rules: " + "; ".join(bad))
    return manifest


def card_sized(size):
    """A picture the Workshop shows whole on a 4:3 card: 4:3, and at least COVER_SIZE."""
    return size is not None and size[0] >= COVER_SIZE[0] and size[0] * 3 == size[1] * 4


# `![alt](target)` or `[text](target)`; `[name]: target`; and what cannot be matched to a listed file:
# a reference picture (`![alt][name]`, `![alt][]`, `![alt]`), HTML pictures and links, a non-https autolink.
LINK = re.compile(r"(!?)\[[^\]]*\]\(\s*<?([^)\s>]*)")
LINK_DEFINITION = re.compile(r"(?m)^ {0,3}\[[^\]^][^\]]*\]:\s*<?(\S*?)>?(?:\s|$)")
UNCHECKED = re.compile(r"!\[[^\]]*\](?!\()|<img\b|<a\b|<http://", re.IGNORECASE)


def check_page(repo, page, images):
    """The description page: a Markdown file of the repository of at most DESCRIPTION_MAX_BYTES that
    shows the listed pictures (`images`), in order, and no other (the Workshop shows only listed ones);
    every other link is absolute https:// (the Workshop resolves no relative one)."""
    path = os.path.join(repo, page)
    if page.startswith("/") or ".." in page.split("/") or not page.endswith(".md"):
        return [f"description {page!r} is not a Markdown file of the repository"]
    if not os.path.isfile(path):
        return [f"description {page} is not in the repository"]
    if os.path.getsize(path) > DESCRIPTION_MAX_BYTES:
        return [f"description {page} is over {DESCRIPTION_MAX_BYTES // 1024} KB"]
    try:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    except UnicodeDecodeError:
        return [f"description {page} is not UTF-8 text"]
    found = LINK.findall(text)
    bad, shown = [], [target for bang, target in found if bang]
    for target in shown:
        if target not in images:
            bad.append(f"{page} shows {target or 'an empty picture'}, which {FILE} does not list "
                       "(the Workshop shows only listed pictures)")
    for target in [target for bang, target in found if not bang] + LINK_DEFINITION.findall(text):
        if not target.startswith("https://"):
            bad.append(f"{page} links {target or 'nothing'}: the Workshop needs an absolute https:// link")
    bad += [f"{page} has {m!r}: write a picture as ![caption](listed file) and a link as [text](https://...)"
            for m in UNCHECKED.findall(text)]
    if not bad and shown != images:
        bad.append(f"{page} shows the pictures {shown}; {FILE} lists {images}: show each listed picture "
                   "once, in the listed order (the cover first)")
    return bad


def png_size(path):
    """(width, height) from a PNG's IHDR, or None."""
    with open(path, "rb") as f:
        head = f.read(24)
    if len(head) < 24 or not head.startswith(b"\x89PNG\r\n\x1a\n") or head[12:16] != b"IHDR":
        return None
    return int.from_bytes(head[16:20], "big"), int.from_bytes(head[20:24], "big")


def render(manifest):
    """The file's text, in the layout of the guide's example: one field a line, lists of text in one
    line, each `files` entry in one line."""
    def one(value):
        if isinstance(value, dict):
            return "{ " + ", ".join(f"{json.dumps(k)}: {json.dumps(v)}" for k, v in value.items()) + " }"
        return json.dumps(value)

    lines = []
    for key, value in manifest.items():
        if key == "files":
            lines.append('  "files": [\n' + ",\n".join("    " + one(e) for e in value) + "\n  ]")
        else:
            lines.append(f"  {json.dumps(key)}: " + (f"[{', '.join(one(v) for v in value)}]"
                                                      if isinstance(value, list) else one(value)))
    return "{\n" + ",\n".join(lines) + "\n}\n"


def write(repo, manifest):
    with open(os.path.join(repo, FILE), "w", encoding="utf-8") as f:
        f.write(render(manifest))


def plugin_json_of(zip_path):
    with zipfile.ZipFile(zip_path) as z:
        try:
            return json.loads(z.read("plugin.json"))
        except (KeyError, ValueError) as err:
            raise SystemExit(f"the zip has no readable plugin.json: {err}") from None


def write_for(repo, plugin_id, zip_path, asset, tag):
    """Writes the file for one release from the plugin.json inside the release zip: the files of the
    repository are replaced by the reviewed ones, so it is made again for each release. The cover and
    the gallery are listed when the reviewed template ships them."""
    plugin_json = plugin_json_of(zip_path)
    write(repo, build(plugin_id, plugin_json, tag, asset, pictures_in(repo, plugin_id)))


def main(argv):
    """The file for a release by hand: written into the repository folder, then checked there."""
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--repo", required=True, help="the plugin repository's folder")
    p.add_argument("--zip", required=True, help="the release zip that `plugin-release package` made for the tag")
    p.add_argument("--tag", required=True, help="the release tag, v1.2.3")
    a = p.parse_args(argv)
    plugin_json = plugin_json_of(a.zip)
    if f"v{plugin_json.get('version')}" != a.tag:
        raise SystemExit(f"the zip is version {plugin_json.get('version')}, not the tag {a.tag}: package it again")
    write_for(a.repo, plugin_json.get("id"), a.zip, os.path.basename(a.zip), a.tag)
    check_repo(a.repo, a.tag)
    print(f"{FILE} written and checked for {a.tag}")


if __name__ == "__main__":
    main(sys.argv[1:])
