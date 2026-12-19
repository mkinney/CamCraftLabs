---
issue: 307
summary: "the guide's Install from URL line names every SolidCraft build the plugin supports (0.52.0 and later) as offering the form, and sources the Mac App Store exception from the host's own code; a test pins both"
---

## CamCraftLabs#307 - the Install from URL line: every supported build, and the sourced Mac App Store exception

**Decided.** The guide's Install step names **Install from URL…** as sitting beside **Install
plugin…** on the same Preferences › Plugins page (the release repository's README made it the
main path then; since CamCraftLabs#319 it gives it after the zip steps), states that every SolidCraft build this plugin supports offers the form (0.52.0 and
later), and gives the Mac App Store exception with its source: that build installs from a `.zip`
the user picks only, because App Review guideline 2.5.2 bars downloading code that adds features
(SolidCraft `crates/ui-egui/src/plugin_install.rs`, `from_addresses()`, issue #26091). The
previous line's "Newer SolidCraft builds (0.61.0, the build the release screenshots use)" gate and
its unsourced "the Mac App Store build refuses a URL install" clause are gone. A test pins the
guide's 0.52.0 minimum and its citation of `from_addresses()`, so the line cannot drift back to
an unsourced claim.

**Why.** The #407 independent review flagged both halves of the old line: the 0.61.0 gate
disagrees with the repository's own sources (the release README makes URL install the main path
with no version gate above the plugin's own minimum; `crates/plugin-release/src/lib.rs` cites
SolidCraft's docs for the URL-install rules; this issue's 2026-12-11 decision file says the 0.60.2
screen already opens from the URL form), and nothing in the repository sourced the App Store
clause. Reading the host settles both: URL install landed in SolidCraft 0.52.0 (commit
36589483e8, "Plugins: install GitHub release packages from repository URLs", the first tag that
contains it), and the host source states the Mac App Store build (`mas` feature, issue #26091)
refuses a URL install because App Review guideline 2.5.2 bars downloading code that adds
features. The plugin's own minimum, 0.60.2, is later than 0.52.0, so every build the plugin
supports offers the form except the App Store one.

**Dropped.** Keeping the 0.61.0 gate (false: the form is older than every build the plugin
supports); dropping the App Store clause altogether (the review offered that, but the host source
states it and users of the App Store build need to know why the form is missing there); naming a
pin tag that moves with releases (the guide keeps one concrete example, `@v0.2.2`, the current
release, and the README's pattern is the same); a separate issue for the wording (the line is one
sentence of one guide step).

**Cost to change.** A later SolidCraft that drops the URL form, or a different App Store rule,
needs the line reworded and the two test pins updated; the claim lives in the guide step, the
decision file and `tests/install_dialog.rs`, nowhere else.
