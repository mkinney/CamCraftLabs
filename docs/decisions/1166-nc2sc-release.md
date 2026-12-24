---
issue: 1166
summary: "The nc2sc plugin is released with the tools of the other plugins, from two commits: the code from mkinney/nc2sc and the release folder from CamCraftLabs, each a full commit on its own main; both repositories are fixed in the code; nothing is published by this"
---

## CamCraftLabs#1166 - The nc2sc plugin: its release and its source repository

**Decided.**

- **One more source repository, for one plugin.** `plugins.py` has `SOURCES = {"nc2sc": "mkinney/nc2sc"}`. The code of every other plugin comes from CamCraftLabs, as before. No option of `publish.py` or `rehearse.py` names a repository.
- **Two commits, both checked.** `--commit` is the nc2sc commit that is built. `--labs-commit` is the CamCraftLabs commit with the release folder and the release tool. Each must be a full commit on the `main` of its own repository. `publish.py` checks nc2sc's in a fresh clone, so a commit that only a pull request or a fork has is refused.
- **The release workflow makes the same check again.** It names the two repositories itself, refuses a `source.toml` that names another one or a commit that is not a full one, and runs `merge-base --is-ancestor` on both before it builds. `release/release_rules.py` allows the second checkout in this workflow only; a plugin of CamCraftLabs that checks out nc2sc fails.
- **The rehearsal in CI checks nc2sc's `main` too.** Only the CamCraftLabs commit, the pull request's own, is not checked to be on `main`. The nc2sc commit is pinned in the workflow, so that a change in nc2sc does not turn this repository's CI red.
- **What goes public:** the release workflow, the tool install script, `source.toml`, the README, the changelog, the licence, the issue forms, the Workshop page and file, and the four pictures of mkinney/nc2sc#143. The pictures are renders of nc2sc's public examples. The permission list is empty.
- **The issue form keeps the clean-room rule:** it says first that no Autodesk-made G-code, `.cps` file or probing macro may be attached.
- **Nothing is published by this change.**

**Why.** The rule of [CamCraftLabs#376](376-release-from-main.md) is that only merged, reviewed code is released. With a second repository, the rule has to hold for both halves: a reviewed plugin built by an unreviewed script would be no better than the reverse.

The release repository's name is the owner's answer on [mkinney/nc2sc#22](https://github.com/mkinney/nc2sc/issues/22#issuecomment-7872278777).

**Dropped.**

- *One commit, with the CamCraftLabs half taken from the head of `main`.* The same tag could then be built by two different scripts, and `source.toml` would not say by which.
- *The release folder and the tools in nc2sc.* A second copy of `publish.py`, the packager and their tests would drift from this one.
- *The repository as an option of `publish.py`.* A typing error, or an edited `source.toml`, could then release other code.
- *nc2sc as a git dependency or submodule here.* Each nc2sc release would need a change of our lock file, and nc2sc already depends on crates of this repository.

**Cost to change.** Another plugin with its own repository is one line in `SOURCES`, one in `release_rules.py` (`OTHER_SOURCES`) and a release folder with this workflow. Moving nc2sc's code here takes both lines out, and the workflow of the other plugins replaces this one.
