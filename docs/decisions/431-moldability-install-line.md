---
issue: 431
summary: "the moldability README's install section carries the Mac App Store exception with its source and the template test pins it (the moldability guide has no Install section, so the README stands where the machinability guide stands); the guide's picture section names the build the seven pictures need; the pictures and the README's picture lines stay for a desk session, so the PR says Refs #431"
---

## CamCraftLabs#431 - the moldability README's install line and the pictures' build

**Decided.** The moldability README's install section names the Mac App Store build as the one
build without the **Install from URL…** form, with the same sourced words as the machinability
guide (App Review guideline 2.5.2, SolidCraft's `from_addresses()`, issue #26091, the form since
0.52.0), and `crates/plugin-release/tests/template.rs` pins those words; the test's comment no
longer claims every supported build has the form. The guide's "README screenshots" section names
the build the pictures need (one with the URL form; not the Mac App Store build) and the
machinability set's 1400-pixel width. The seven pictures, the README's picture lines, the by-eye
privacy check and the next `publish.py` run stay out of this PR, which says `Refs #431` and lists
them as what remains.

**Why.** The review of the #476 PR left two open NITs on this issue's files: the test comment's
"every SolidCraft build the plugin supports" is false (CamCraftLabs#307 names the Mac App Store
exception), and the moldability README does not mention the exception although #307's reason
(users of the App Store build need to know why the form is missing there) applies to it. Unlike
machinability, whose guide carries an Install section with the sourced exception, the moldability
guide sends all install words to the README, so the README is the only place the exception can
stand. The pictures need the SolidCraft window opened by a job that has a screen (the issue's own
rule; a background job crashed SolidCraft twice on 2026-12-11), which no background worker may
do, and headless SolidCraft shows no native panel or dialog (`ui.screenshot` needs a presented
frame; a headless session has no native panel host), so the pictures and the README text that
must ship with them cannot fit this PR.

**Dropped.** Leaving the comment's claim as it stands (false per #307). Putting the exception only
in the moldability guide (the guide has no Install section; the words would sit away from the
button they explain). Editing the machinability README too (its guide carries the exception, and
that README belongs to CamCraftLabs#319 and its open PR). Taking the pictures with
`solidcraft-cli snapshot` renders or headless `ui.render` (the issue asks for the plugin's panel
and dialogs in SolidCraft itself, which headless rendering does not show). A desk-session brief
file in this repository (the briefs are the owner's dispatch, kept off the repository).

**Cost to change.** The README's words go public with the next `publish.py --plugin moldability`
run; the test pins the four strings, so a rewording fails the test until the test and the README
change together. If SolidCraft changes the App Store behaviour, the sentence, the pin and the
machinability guide's line change together (#307's pin).
