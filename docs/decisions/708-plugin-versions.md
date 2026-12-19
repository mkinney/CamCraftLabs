---
issue: 708
summary: "Machinability 0.4.0 and Moldability 0.3.0 (minor: new checks); the Workshop summaries and the plugin READMEs name the current checks; 0.3.0 and 0.2.0 are not published, so the owner publishes them first or gives both changelog sections as notes"
---

## CamCraftLabs#708 - Machinability 0.4.0 and Moldability 0.3.0

**Decided.** Machinability goes from 0.3.0 to 0.4.0 and Moldability from 0.2.0 to 0.3.0: minor steps,
because both add checks. The `[Unreleased]` changelog sections become the new versions, dated
2026-12-19. They hold what merged after the version change of #660 (`2b4a8027`). Lines are added for
MACH-CBORE (#640) and MACH-HARDEN (#617) in 0.4.0. The line for MOLD-TEXT (#620) goes into Moldability
0.2.0, because `2b4a8027` already has that check.

The Workshop summaries (`META` in `release/solidcraft-machinability/workshop.py`) and both plugin
READMEs name the current kinds of check. Until now they were the owner's first listings. Moldability
also gets the tags `rotational-molding` and `rubber`.

The plugins ask for no SolidCraft command or permission that v0.2.3 and v0.1.1 did not ask for, so the
update does not ask for approval again.

**Why.** `publish.py` refuses a tag that is not the manifest's version, and a changelog section is the
release's notes, so it lists only what is new in that version.

**Open for the owner.** On 2026-12-19 the newest published releases are v0.2.3 and v0.1.1: 0.3.0 and
0.2.0 are not published. Either publish them first from `2b4a8027`, or give `publish.py --notes` both
sections for the new release. With only the new section, users would not read about the checks of
0.3.0 and 0.2.0.

**Not done here.** The pictures still show Machinability 0.2.2 and Moldability 0.1.0, and the READMEs
say so. New ones need SolidCraft's window.
