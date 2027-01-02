---
issue: 1610
summary: "The wire EDM page is refreshed in all 37 languages in one pull request, the last known count is made here, and the nightly notices a new CamCraft release with one issue"
---

## CamCraftLabs#1610 - refresh the guide now, and notice each release by itself

**Decided.**

- *The changed page is refreshed now, in all 37 languages in this one pull request.* Since v0.34.0 the user guide's
  wire EDM page (`agie-wire-edm.md`) changed on `main` (the round corners of a STEP solid are written as arcs; an
  opening of straight walls must be convex). `/docs/` must show 0 pages behind for the guide (Done means item 2),
  so the page is refreshed against `main` (first at `d4955b89a2`, then meaning-read across all 37 languages with
  repairs in 30 languages and rebuilt at `485ba2026f`, where `docs/user-guide` is unchanged since `d4955b89a2`), with
  the passes of `tools/docs-i18n/README.md`: `plan` gave the 2 segments of the page in every language, `apply`,
  `build` and `check` ran per language, every translation was read beside the English, and each `REPORT.md` holds
  each run as its own section. One pull request for all languages, not one per language: the change is two paragraphs
  repeated in every language, and the issue asks for all languages; 37 pull requests of the same two paragraphs would
  be work without review value. The README's one-language-per-pull-request rule stays for a full release refresh,
  where each language is a run of its own.
- *The refresh after the 0.35.0 release (Done means item 1) stays open until the release exists.* CamCraft 0.35.0
  was not out when this pull request was made (the newest release was v0.34.0, 2026-12-28); the pages cannot be
  translated from a release that has no tag. What the release will bring is known and counted: the website part
  shows 37 pages changed on `main` for the next release, two of them with a safety warning
  (`guide/multi-axis/operations-multiaxis.md` and `guide/operations/operations-3d.md`). When v0.35.0 ships, the
  notice below names it and its pages, and the refresh runs as the README describes, one language in one pull
  request, with one more full reading of every changed safety warning.
- *A new release is noticed without a person* (Done means item 3): `tools/docs-i18n/newest.py`, run by the
  nightly `docs-behind` lane after the count. It takes the release that the count compares the website with (the
  newest `vN.N.0`, so a later patch release does not hide it), once it is published. When that is newer than
  each one that `releases.d/` names, it opens one issue that names the release, its commit and the website pages
  behind for each language, and later runs bring the open issue up to date. A release that `releases.d/` already
  names opens no issue, but its open issue goes on being updated: naming it is the first step of the refresh, and
  the numbers are needed during the refresh. A closed issue is left closed, and no second one is opened for the
  same release. The script changes no code and starts nothing: the refresh stays a pull request of a person or an
  agent.
- *The last known count is made in this pull request* (`behind.py count --out tools/docs-i18n/behind.last.json`).
  The README makes it a pull request of its own after the last language, because a count made while a language is
  still behind would show that language behind; here all 37 languages land together, so the count is made here,
  and it shows 0 pages behind for the guide (site and user guide) against the current refs.
- *The glossary flags of the run are kept, with the reason, in each report.* 12 flags in 9 languages: adjectival
  senses of a noun term (`round` in ar/de/eu/ko), broken plurals or inflections the check does not count (`condition`
  and `wall` in ar, `chain` in hr), and the kept wording of unchanged sentences (nl `ruwmateriaal`, ms `Pengawal`,
  eu `Kontrolak`, gl `desprazamento`, lv `sienu`). Changing the established word of a page in one segment of one
  run would make the page less uniform, not more.

**Why.** The issue asks that the guide be up to date and that each new release be noticed by itself. The count
(`behind.py`, regenerated 2027-01-01) shows 0 behind for the guide (site against v0.34.0 and user guide against
`main` at `485ba2026f`) in every language.

**Dropped.**

- *Waiting for v0.35.0 to refresh anything.* The page would stay behind on `/docs/` for weeks; item 2 asks for 0
  behind now.
- *A separate workflow for the release notice* (as `solidcraft-newest.yml` is for SolidCraft). The `docs-behind`
  lane already clones CamCraft and makes the count the issue needs; a second workflow would clone it again. The
  step is gated to the schedule and a run by hand, so a pull request never writes an issue.
- *Closing the issue when the refresh is done.* The script does not close anything; the last language's pull
  request closes it, as the issue body says.
- *`other_sense` for the kept flags.* The senses are the glossary's own; the flags are report lines, and the
  reports name them with the reason, as the earlier runs do.

**Cost to change.** The notice is one script with tests of its plan logic; a different trigger (for example a
CamCraft release event) would move the step out of the nightly lane. The count file is regenerated by one
command. A later release refresh follows the README unchanged.
