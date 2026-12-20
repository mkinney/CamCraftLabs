---
issue: 708
summary: "Each plugin's Workshop About tab is its own short page, docs/workshop.md (cover, one section and one picture per feature, Install, absolute links), checked by workshop.py: listed pictures only, in the gallery's order, absolute https links; the README stays the manual and shows the listed files under their listed names; pictures may be any 4:3 size from 1200 x 900; at most 20 files; 10 tags each"
---

## CamCraftLabs#708 - Workshop listings, version 2

**Decided.** Each plugin template has `docs/workshop.md`, a page written for the SolidCraft
Workshop's About tab, and `META[...]["description"]` points at it (`workshop.DESCRIPTION`). The
page has one opening paragraph (what the plugin does, where its button is), the cover, one `##`
section per feature with exactly one picture each (its alt text is a one-sentence caption of what
is in the frame), `## Install` (the minimum SolidCraft, how to install, what the plugin asks for and
that it needs no account and sends nothing over the network), and `## More` with absolute links to
the README, the two sibling plugins and the issues. It claims no other language: SolidCraft does not
yet tell a plugin the interface language. The README stays the full manual.

`workshop.check_repo` holds the page to the Workshop's rules: it is a UTF-8 Markdown file of the
repository of at most 200 KB; it shows the listed pictures, each once and in the listed order (the
cover first, then `GALLERY`), and no other; every other link is an absolute `https://` address.
Listed pictures may be any 4:3 PNG of 1200 x 900 or larger, not only exactly 1200 x 900. A version
lists at most 20 files. Each plugin uses all 10 tags.

The README pictures that the Workshop could not show now have their listed names. Machinability's
`workshop-05`, `-07` and `-08` were byte-for-byte copies of the README's `05`, `07` and `08`, and
its cover a copy of `06`; moldability's cover was a copy of its `05`. The copies are gone: `GALLERY`
lists the README's own `05`, `07` and `08`, and both READMEs show `docs/cover.png` where they showed
`06` (machinability) and `05` (moldability). Make Parametric's cover became a copy of its
`05-applied.png` in CamCraftLabs#845 (its cover choice is kept); the same treatment applies there:
the copy is gone, `GALLERY` is `03`, `04`, `01`, `02`, and the README and the page show the cover
for the Apply step, so the Workshop does not show that picture twice. A test fails when a README shows a 4:3 picture that is
not listed. The install dialogs (`02`, `03`) are not 4:3 and not on the Workshop page; they stay
README-only.

**Why.** The Workshop listing study of 2026-12-20 compared our listings with a well-made one: a
short shop-window page with one picture per feature reads better on the Workshop than a manual
written for GitHub, and the gallery reads like the page when both have the same order. The
Workshop shows a Markdown picture only when the manifest lists its file, and resolves no relative
link, so the check catches both before a release. The publishing guide takes pictures of 1200 x
900 or larger and at most 20 files for a version.

**Dropped.**
- `GPL-2.0` in the licence list: all three plugins are Apache-2.0, so nothing needs it; it can be
  added when a plugin does.
- Listing the install dialogs in the gallery: they are not 4:3, and a dialog is not what a buyer
  looks for on the card.
- Keeping `06` and moldability's `05` as files beside the cover: the gallery would then show the
  same picture twice, or the README would show an unlisted one.
- A translated page built from catalog keys: no language but English can show yet. The page is
  plain Markdown until SolidCraft tells a plugin its language.
- New pictures: this change uses the existing ones; the shots the study recommends need a
  SolidCraft session and come in their own pull request.
- Removing Machinability's uploaded cover on the Workshop site: only the owner can do it there.

**Cost to change.** A new picture is its file, its `GALLERY` entry and its section on the page, in
the same place; the check names what is missing. Another page is a different `description` in
`META`. A rule of the check is a few lines of `check_page` and its tests in
`test_workshop_page.py`.
