---
issue: 307
summary: "the install-dialog screenshots are the v0.2.0 shots under `docs/install/`; the entries have the issue's names, except `fix` (\"Fix sharp corners\", because it rounds every corner by default; the owner's call on that name is open, so the PR is `Refs`); the panel buttons keep **Fix chosen** and **Fix all like chosen**; the guide holds the words the dialog cannot, pinned by a test"
---

## CamCraftLabs#307 - the install-dialog screenshots and the entry names

**Decided.**

1. **Screenshots.** The install-dialog screenshots are the two cropped screens taken on 2026-12-11
   in SolidCraft 0.61.0 from the v0.2.0 release zip, the zip the release workflow builds with
   `release/solidcraft-machinability/build-package.sh` and `plugin-release package`. They are under
   `docs/install/`: the top of the confirmation screen (the summary), and the same screen scrolled
   to what it asks for and the first entries. They show an update from 0.1.0, not a first install,
   and the 11 commands of 0.2.0; today's list, which is longer, is `manifest::COMMANDS`.
2. **Entry names.** The entries have the names of the issue's list: "Rate this design", "Show a
   finding", "Settings", "Fix the chosen row" (`fix-row`), "Fix all like this" (`fix-like`) and
   "Fix all sharp corners". One differs: `fix` is "Fix sharp corners", where the issue's list read
   in entry order has "Fix this corner". That one is the PR author's choice, not an owner decision.
   It stays open on CamCraftLabs#307 for the owner, so the PR is `Refs #307`.
3. **Panel buttons.** The buttons of `fix-row` and `fix-like` keep the words **Fix chosen** and
   **Fix all like chosen** (CamCraftLabs#309). A button and its entry's name are separate fields.
4. **The guide** quotes the summary word for word and gives the work folder's reason, a suggested
   folder and the **Install from URL…** path (that line's wording is decided in
   [307-install-from-url-line.md](307-install-from-url-line.md)). `tests/install_dialog.rs` pins
   items 2 to 4.

**Why.** (1) The issue asks for a screenshot of the new dialog built from that zip, and these are
that. The lines that an update adds are SolidCraft's, and the summary, the folder name and the
ribbon tab are the same today. (2) `fix` opens a dialog whose default is every sharp corner, as
[a later comment on CamCraftLabs#309](https://github.com/mkinney/CamCraftLabs/issues/309#issuecomment-7604368998)
asks of the ribbon button (item d), so "Fix this corner" would say the wrong thing about a command
that changes the design. (3) The guide, the release README, its screenshots and CamCraftLabs#461
all name the buttons by those words.

**Dropped.** A rendered mock of the dialog: it is not a screenshot of the real one. "Fix this
corner" for `fix`, for the reason above. New button words: they would make the release
screenshots wrong and gain nothing, because the install dialog shows entry ids, not names.

**Cost to change.** A newer screenshot replaces the images in `docs/install/`. A name is one string
in `manifest::ENTRIES` and one cell of the guide's entries table; `tests/install_dialog.rs` fails
at each place that was missed.
