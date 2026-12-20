---
issue: 742
summary: "Make Parametric's release repository is mkinney/solidcraft-make-parametric (`updates`, `publish.py --plugin make-parametric`); Workshop file with no permissions and its summary in the language catalog; cover and two pictures of the sample plate drawn headless in CI after a real Apply, panel pictures left for a desk session; `rehearse.py` runs the release steps on an unmerged commit and refuses every write, `publish.py` keeps its main-only rule; one SVG icon for SolidCraft's ribbon, none for the Workshop"
---

## CamCraftLabs#742 - Make Parametric: release repository, Workshop listing and pictures

**Decided.** Make Parametric is released from
[mkinney/solidcraft-make-parametric](https://github.com/mkinney/solidcraft-make-parametric), which
now exists, so this replaces the open point of `742-make-parametric-release.md`: `plugin.json` names
it in `updates`, and `publish.py --plugin make-parametric` fills it with the files of
`release/solidcraft-make-parametric/repo/`. `source.toml` keeps the all-zero commit until the
release sets it.

The Workshop file is generated like the other two (CamCraftLabs#558), with an empty permission list.
Its summary is in the plugin's language catalog, because CamCraftLabs#742 asks for all
user-visible text there, the Workshop's too.

What goes public as pictures: a cover and two pictures of the plugin's own sample plate, drawn by
SolidCraft headless in CI after a real Scan and Apply. No private part, no logo, no window.

`rehearse.py` runs the release steps on a commit that is not merged. It is a separate script, so
`publish.py` keeps its one rule without an exception: it releases only a commit of `main`. The
rehearsal refuses every `gh` and `git` command that is not on a short list of reads, has no `--go`,
and its report says that the commit was not checked to be on `main`.

**Why.** The panel cannot be drawn headless, and a plugin without an `image` entry has no cover on
the Workshop. The before and after picture shows what the plugin is for. Its README and caption say
that it shows the part and not the panel.

**Decided: an icon for SolidCraft, none for the Workshop.** The Workshop refuses an `icon` key and
takes no SVG, and the other two plugins ship no icon (SolidCraft shows its generic one), so there
was no style or PNG size of theirs to follow. This plugin ships one SVG, named by
`x-solidcraft-icon` on its entries, drawn to SolidCraft's icon rules (its `docs/plugins.md`, "Icons
and pictures", and its icon style guide, v0.67.0): the standard cube, our own drawing, with an
equals sign on the face that changes.

**Dropped.** A `--rehearse` flag in `publish.py`: a flag that skips the main check next to `--go` is
one mistake away from a release of unreviewed code. Drawing the second plate from a hand-written
design: it would not show that the plugin works. The 0.1.0 section in the release repository's
changelog template: the release adds it with its date, and a test keeps the template without one so
that a tag pushed too early is refused; the text waits in the crate's `CHANGELOG.md`.

**Cost to change.** Panel pictures from a desk session are new files in the template plus their
names in `EXTRAS`, `GALLERY` and `template.rs` (list in `docs/make-parametric-plugin.md`).
