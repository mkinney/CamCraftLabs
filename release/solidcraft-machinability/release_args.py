"""What publish.py checks before it builds (CamCraftLabs#222): the Python it runs on, the form of
--commit and --tag, and that the tag is newer than every published release. Original script.
"""

import re
import tarfile


def bare(tag):
    return tag[1:] if tag.startswith("v") else tag


def need_tar_filters(module=tarfile):
    # snapshot() extracts with filter="data", which older Pythons do not have.
    if not hasattr(module, "data_filter"):
        raise SystemExit("publish.py needs a Python whose tarfile has extraction filters: "
                         "3.12 or later (or 3.8.17, 3.9.17, 3.10.12, 3.11.4 and later)")


def check_args(commit, tag):
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise SystemExit(f"--commit must be a full 40-character commit, not {commit!r}")
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise SystemExit(f"--tag must be a stable version tag like v1.2.3, not {tag!r}")


def version_of(tag):
    m = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", tag.strip())
    return tuple(int(x) for x in m.groups()) if m else None


def newest(tags):
    known = [t for t in tags if version_of(t)]
    return max(known, key=version_of) if known else None


def must_be_newer(tag, released):
    # The same rule as `plugin-release newer` in the release workflow, here so
    # that a wrong tag is refused before the build.
    top = newest(released)
    if top and version_of(top) >= version_of(tag):
        raise SystemExit(f"{tag} is not newer than the published release {top}: raise the version")
