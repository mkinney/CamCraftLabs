"""Where the code of a released plugin comes from (CamCraftLabs#1166).

The code of most plugins is in CamCraftLabs, and one commit names everything: the code, the release
folder and the release tool. The code of the nc2sc plugin is in its own repository, so its release
has two commits: --commit, of the source repository, and --labs-commit, of CamCraftLabs, for the
release folder and the tool. The repositories are fixed in plugins.SOURCES, never an option of a
run. Both commits are full ones, and each must be on the main branch of its own repository.
Original script.
"""

import os
import re

LABS = "mkinney/CamCraftLabs"


def name_of(source):
    """`nc2sc` for mkinney/nc2sc, as the messages and the release commit write it."""
    return source.split("/")[1]


def labs_commit_of(source, commit, labs_commit):
    """The CamCraftLabs commit of a release: --commit itself for a plugin of this repository, the
    full commit of --labs-commit for one with another source."""
    if source == LABS:
        if labs_commit is not None:
            raise SystemExit("--labs-commit is only for a plugin whose code is in another repository: "
                             "--commit is the CamCraftLabs commit here")
        return commit
    if not re.fullmatch(r"[0-9a-f]{40}", labs_commit or ""):
        raise SystemExit(f"--labs-commit must be a full 40-character CamCraftLabs commit, not {labs_commit!r}: "
                         f"--commit names only the code, in {source}")
    return labs_commit


def clone_on_main(sh, source, commit, work):
    """A clone of `source`, refused when `commit` is not on its main. A commit that only a pull
    request or a fork has is not in the clone, and is refused the same way."""
    clone = os.path.join(work, "source-clone")
    sh.run(["git", "clone", "--quiet", "--no-checkout", f"https://github.com/{source}.git", clone])
    r = sh.run(["git", "-C", clone, "merge-base", "--is-ancestor", commit, "origin/main"], check=False)
    if r.returncode != 0:
        raise SystemExit(f"{commit} is not on {source} main: release only merged, reviewed code")
    return clone
