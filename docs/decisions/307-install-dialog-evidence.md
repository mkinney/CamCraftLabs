## CamCraftLabs#307 - the install-dialog screenshot evidence, and what stays open for the owner

**Decided.** The PR carries as its install-dialog screenshot the two cropped screens the owner's
session took on 2026-12-11 in SolidCraft 0.61.0 from the v0.2.0 release zip - the zip the release
workflow builds with `release/solidcraft-machinability/build-package.sh` and `plugin-release
package` - committed under `docs/install/` with their provenance: the top of the confirmation
screen (the summary) and the same screen scrolled to what it asks for and the entries and
placement. The guide now quotes the summary word for word and names the **Install from URL…**
path of newer SolidCraft builds, and a test pins that quote, the work folder's reason and the
suggested folder, so the words the dialog cannot hold cannot drift from the guide. The
fresh-install variant of the screen and the `fix`/`fix-row` entry-label call against the issue's
list stay the owner's: the PR says `Refs #307` and lists both as what remains.

**Why.** The confirmation screen opens only from the native file picker, a dropped zip, or the
**Install from URL…** form (SolidCraft 0.60.2 `crates/ui-egui/src/plugin_install.rs`, read in
#311; the 0.61.0 URL form lands on the same screen, as the owner's screenshots show), and this
agent's sandbox has no desktop control: the control channel needs the app already running in the
owner's session, and launching and clicking through the owner's CAD app is the owner's action, as
#311, #317 and #320 each concluded. The owner's own shots are of the zip this repository's
tooling builds, show every word the plugin sets (the summary, `work-folder-for-step-export`, the
commands count, the entries and their placement line), and carry no private path: the owner's
shot notes say so and the images show none. The guide quote and the folder reason are pinned by
test because they are the only places those words can live.

**Dropped.** Driving SolidCraft through its control channel from this session (the app is not
running, the clicks would happen in the owner's session, and the best result is the same update
variant the owner already took); a rendered mock of the dialog (not a screenshot of the real
one); `Fixes #307` on the PR (the label call and a fresh-install shot are not the worker's to
settle, and a merge would close the issue with them open); committing the screenshots without
their provenance and version.

**Cost to change.** A fresh-install screenshot replaces the two images in `docs/install/` and the
links in the PR body. The owner's call on the labels changes the `fix` and `fix-row` titles in
`manifest::ENTRIES`, the `fix-row` text in `FIX_BUTTONS` if the issue's wording is taken, and the
two rows of the guide's entries table; `tests/install_dialog.rs` shows every place that was
missed. Dropping the images from the repository again is a delete plus a reworded PR body.
