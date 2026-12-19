---
issue: 256
summary: "machinability example reports: one page per SolidCraft test part (`render --page` plus banner, title, links) and an index under `machinability/examples/`, made on every site build from the stored output of the designs (same pages as from the `.sc` designs, tested with SolidCraft), deployed with the machinability folder; the output check allows the source hosts of the machinability data in text only, and `.sc` as a file extension; the page notes why to give a SolidCraft design: parameters and fixes (CLI and MCP) work now, thread data \"coming\""
---

## CamCraftLabs#256 - machinability example reports on the evaluation site

**Decided.**

- The SolidCraft test parts (ten when this was written; the slot plate of CamCraftLabs#264 made eleven) get public report pages at `camcraft/labs/machinability/examples/`: one page per part (`machinability render <part> --page`, with the site banner, the build commit, a title, what the part is meant to show and links) and an index (score, verdict, finding count, what each part shows). They are in the `machinability` folder, so `labs-site.yml` deploys them with that page; no new item, workflow or secret.
- `scripts/site/build.sh` makes them on every site build with the CLI of that commit (`scripts/site/machinability_examples.py`), so they always follow the rules. Nothing generated is committed.
- The site build reads each part from the stored output of its design (`data/machinability/solidcraft/<name>.brep.json`); `--from-designs` reads the `.sc` designs through SolidCraft headless. A test with `MACHINABILITY_SOLIDCRAFT_TESTS=1` builds both ways and requires the same pages.
- The output check (`check_site.py`) lets a URL in the text of a page name a host of a source URL in the machinability data (`rules.json`, `materials.json`, `threads.json`): the public pages the rules cite. Links (`href`, `src`) still go to github.com only. `sc` and `solidcraft` count as file extensions, so `clean.sc` is not a host name.
- In a page the input path is replaced by the part name (title, heading, picture labels), and the inline SVG loses its namespace attribute (not needed inside HTML). The CSS selector `ul.fix` of `page.rs` becomes `.fix` (same effect; `ul.fix` read as a host name).
- Next to the file input, the machinability page says why to give a SolidCraft design: parameters (works now, in the CLI and MCP; the page reads STEP only); fixes as real SolidCraft features and thread and hole data from the design are "coming" until CamCraftLabs#264 and a design reader make them work (the owner's condition in [the issue comment of 2026-12-10](https://github.com/mkinney/CamCraftLabs/issues/256#issuecomment-7600564193)). A test keeps the note and `docs/machinability.md` saying the same. CamCraftLabs#264 (PR #287) now makes the fix a `solid.fillet` step of the design in the CLI and MCP, so item (1) says "works now" (the page still reads STEP only); thread data stays "coming".

**Why.**

- The owner asked where the reports of the SolidCraft examples can be seen (issue text). The pages are made from our own test parts and our own rules: no private data, no maintainer file.
- The source URLs are part of each finding's text (the rule's source, checked under CamCraftLabs#164 and CamCraftLabs#190). Dropping them from the public page would hide where a rule comes from; allowing every host would weaken the private-data check. Only the hosts that the reviewed data names are allowed, and only in text.
- Building at deploy time instead of committing pages keeps them in step with the rules without a second copy to update.
- CI has no SolidCraft (a desktop program), so the stored output of the designs is the input there; the comparison test shows it gives the pages the designs give.

**Dropped.**

- Committing the generated pages: they would go stale with each rule change.
- A new site item or tool entry for the examples: they belong to the machinability tool and deploy with it.
- Allowing the source hosts as links: the check keeps links on github.com.

**Cost to change.** Another part: add its design and stored output and a row to `PARTS`. Another place: change `--out` in `build.sh`, the link on the page and the URL in the docs. A design reader that keeps thread data, or CamCraftLabs#264 merged: drop the "coming" of that item from the note and the docs list, and change the test.
