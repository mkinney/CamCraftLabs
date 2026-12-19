---
issue: 40
summary: "Support status and help asks: stored stage checked against the data, six ask types with four required fields, message script that only prints, offers kept in their own issue, generated pick-list forms with free text and candidates, machine capabilities mapped to features, materials on every tier row"
---

## CamCraftLabs#40 - support status, help asks, pick lists, machine capabilities and materials

Builds on CamCraftLabs#39 (support tiers, merged). Usage and files: [`docs/support-status.md`](../support-status.md). It includes the three additions that the owner made to the issue on 2026-12-06 (pick lists with free text, machine type and capabilities, materials tested).

### One status row for each post; the stage is stored and checked against the data

**Decided.** `data/support/status.toml` has one `[[status]]` row for each of the 28 shipped posts (stage, `missing`, `open_issues`, last update, release) and the `[[ask]]` rows. The stage is stored, and a test computes it from the data (`software-checks.toml` and the current reports) and fails when they differ. The items that the data shows (no accepted report, no machine file, no golden program, no nc-lint result, no read-back result) must be in `missing`; a person adds the rest.

**Why.** The issue wants the record in `status.toml`. A stage that only a person keeps would drift from the reports; one that is only computed would not be the record the issue describes. Stored plus checked gives both, and it is the same pattern as the post hash of CamCraftLabs#39.

**Dropped.** A stage computed on the page only (nothing to review in a PR). A separate stored status for each machine file and each feature: the page derives them (the machine shows its post's stage; each feature shows the evidence of its reports), which needs no second record that could disagree. The stage `read-back on a simulator` is reached only by a report with evidence `simulator`: the rs274 read-back of the pilot is an independent interpreter, not a simulator of a control, so no post is at that stage by it.

**Cost to change.** Low. A new stage is one list entry and one line in `computed_stage`.

### Asks: six types, four required fields, a baseline written from the data

**Decided.** An ask has a type (`air-cut`, `measured-part`, `control-check`, `machine-data`, `manual-pages`, `review`), plain words for the person (`who`), and four required fields (`we_send`, `we_need`, `time`, `safety`). A test refuses an empty field, a cutting ask whose safety note does not name the air cut, an address or a link in an ask, and an unknown capability or material. Every post has at least one ask. The first set of 105 asks was written from the data, in our own words, by class of post (milling, lathe, wire EDM, sinker EDM, plasma, laser): `control-check` where the post has golden programs, `air-cut` and `measured-part` (3-axis, aluminium 6061) where a machine file uses the post, `review` for every post, `machine-data` for a post with no machine file or an EDM, and `manual-pages` for eight named controls where the owner's own examples (condition codes) apply. An ask can name a machine, control, capability and material, so a material gap can be asked for. No ask names a person.

**Why.** The issue lists the types and the four fields. The safety rule ("air cuts first; feed override low; never a first run on a part that matters") is the one rule a test can check by text. An ask holds no address or link because the sender adds how to reply; this keeps the public data free of contact details.

**Dropped.** Asks for every machine file (68 rows of near-copies; the ask names one machine as an example). Asks that quote a figure from a manual (manual text is not committed). Open issues found by searching the issue trackers for each post: `open_issues` lists only what is known to name a post (CamCraftLabs#26 for Grbl 1.1), and stays empty elsewhere. This is the item of the issue that is least complete; a person fills it as issues are filed.

**Cost to change.** Low. The asks are data.

### The message script prints; the owner sends by hand

**Decided.** `support/ask_message.py <ask id>` prints one message built from the ask, and `--list` lists the open asks. It imports no network or mail module (a test checks the source), keeps no address, and adds a sentence that other CAM products' output is not wanted.

**Why.** The issue says it never sends anything itself.

**Dropped.** A "send" option, a Discord webhook (a credential and an outward-facing action), a per-person message (needs the private list).

**Cost to change.** Low.

### "I can help": an issue form, read by a script, kept nowhere else

**Decided.** `help-offer.yml` collects the machine, control, ask types, material, and how to reach the person (reply on the issue, or through the Discord server) with an optional handle. `support/help_intake.py` reads the issue body and prints the open asks that fit (the control or the machine's post, the ask type, the capability and the material). The offer is stored nowhere in the repository. Only an unknown machine becomes a candidate row, with the issue number and no handle.

**Why.** The issue says "stored only as a handle; no e-mail or address", and that the list of known people stays private. The offer in its own issue is the record, and the person who made it controls that issue. A copy in a public data file would be a public list of people and their machines.

**Dropped.** An `offers.toml` file (a public list of handles and machines). Automatic matching and messaging (the owner decides whom to ask).

**Cost to change.** Low.

### Pick lists: generated forms, `Vendor | Model` entries, "Other (type it)" everywhere

**Decided.** `support/gen_form.py` writes both forms from the data files. Vendors and models come from CamCraft's machine files (`machines.toml`, generated by `support/gen_machines.py` with `git show`, from CamCraft commit `7cf7b86ffbaf`); controls are the post names and the ncfacts control ids (a post name wins when an id differs only in case); capabilities and materials come from `capabilities.toml` and `materials.toml`. A test compares each committed form with what the script makes, so a form cannot be older than its lists. The model list holds `Vendor | Model` entries, and the script refuses a model of another vendor. Each list has "Other (type it)" and a text field, and a typed entry never fails the form.

**Why.** A GitHub form takes fixed lists, and cannot make one list depend on another. The prefix keeps the model list readable (about 70 entries) and lets the script check the pair. Most machine files say vendor `Camcraft` (the author of the file), so the maker is taken from the start of the file name (Tormach, Haas, Sienci, ...), with `Generic` for the example machines; the table is in the generator and a test pins three cases. The forms are regenerated when the lists change, as the issue asks (a test fails when the template is older).

**Dropped.** A hand-written template (it drifts). A dependent model list (GitHub forms cannot). Reading the lists from CamCraft `main` at CI time (CI would go red when CamCraft adds a machine, with no change in Labs; the same reason as the post list of CamCraftLabs#39). One older machine file without a `general` section is not listed (the file names it in a header comment).

**Cost to change.** Low. Re-run the two generators.

### Unknown entries become candidates; a person accepts or merges

**Decided.** When a report or an offer types a machine or a control, `intake.py` and `help_intake.py` print the nearest known names (difflib on names with case and punctuation removed, so "Tormach PCNC 770M" finds "Tormach 770M") and, with `--write`, add the machine to `data/support/candidates.toml`: vendor, model, control, type, capabilities, status and the issues that name it. The same vendor, model and control (case and punctuation ignored) is one row, and one issue counts once. A person marks a candidate `accepted` or `merged` (with `merged_into`). The page lists open candidates by number of requests ("most requested machines that we do not support yet") and in the machine table.

**Why.** The issue wants to see which machines users have that we do not support yet, and a spelling variant must not make a second row. Listing the issues (public references) instead of a counter makes a double run harmless.

**Dropped.** A counter field (a re-run counts twice). Fuzzy merging without a person (a wrong merge hides a machine). A candidate for an unknown material (materials are only recorded in the report row as `other: <text>`).

**Cost to change.** Low.

### Machine type and capabilities: from the machine file, only what it shows

**Decided.** Each machine row has a type (the issue's list: mill VMC and HMC, router, lathe, mill-turn, swiss, wire EDM, sinker EDM, plasma, laser, waterjet; the file kind `mill` is read as VMC because the file cannot tell) and capabilities derived from the file: 3-axis, wire taper (U and V), C axis, B axis, rigid tapping, flood/mist/air, through-spindle coolant, automatic tool changer (more than one tool). Max rpm and the X/Y/Z lengths are stored as numbers, not capabilities. What a file cannot show (a rotary axis A: indexing or simultaneous) is listed under `unconfirmed`, and a reporter confirms it. A reporter's capabilities that differ from the file are printed as a candidate change to the machine file and never applied. A test requires each capability to map to one feature of CamCraft#5162's list or to say `no_test_yet`; the page shows "no test yet" for those.

**Why.** The issue says to pre-fill from the machine file and let the user confirm. A guess (calling every rotary a 4th axis) would look like a fact on the page.

**Dropped.** A stored tier or stage for each capability: the page computes a capability's tier from the rows of its feature (the capability to feature map is the one the issue asks for), per material. A per-capability stage waits until a capability has its own rows. Capabilities for tool probes and work probes are not read from the machine files (they do not show them); reporters tick them.

**Cost to change.** Low to medium. More derivations are added in `derive()` with a test each.

### Materials: on every tier row, per material on the page

**Decided.** A report row has `materials` (a list of `family: grade` entries from `materials.toml`, or `other: <text>`), optional `machine_type` and `capabilities`. A row with a tier other than Pending needs at least one material (rule `material-needed`). `tiers_by_material` applies the worse-tier rule within one material, and the page shows each capability's tier with the materials behind it and the families that are not tested. The material filter takes a family or a grade. The "feeds and speeds class" and the link to the audit (CamCraftLabs#19) are not built.

**Why.** A tier on one material does not prove another (the issue). The overall tier of a feature in `tier_for` still gives the worse tier across rows, as in CamCraftLabs#39, so nothing that was decided there changes; the per-material view is added beside it.

**Dropped.** One tier for each material in the data (it is computed). The feeds and speeds class (optional in the issue; no consumer yet). Thickness for EDM, plasma, laser and waterjet as a field (it goes in the notes, as the form says).

**Cost to change.** Low.

### Generated and data files are longer than 400 lines

**Decided.** The 400-line limit of AGENTS.md is kept for source files (all new Python files are under 400 lines). The two generated forms (379 and 468 lines), `machines.toml` and `status.toml` follow the length of their data.

**Why.** Splitting a generated list or a data table to meet a line count would make them harder to check.

**Cost to change.** None.

### Not done

**Decided.** The issue is complete as written except these items, named so that nobody reads them as done: `open_issues` is filled only where an issue is known to name a post; the feeds and speeds class and the link to the audit (CamCraftLabs#19) are not built; no real report or offer exists in the data (the first ones come from real people through the forms); the page is local and not published.

## Review fixes (round 1)

- **Known machine, typed control.** Not a candidate. A candidate is a machine that is not on the list; `check_candidates` rejects a known one, so the scripts do not register it, and print a note instead. Both scripts now check the candidates text with `check_candidates` before they return it, so a write cannot make the data fail its own rules. The cost: a retrofit control on a known machine is not counted on the page; a person reads the note.
- **Offer form, material.** "Other (type it)" is removed from "Material I can cut"; the offer has no free-text field, and the value would have filtered out every ask that names a material.
- **Stage from a Borked report.** `computed_stage` lets a Borked report with `measured-part` evidence raise the stage to "measured part". This is intended: a part was cut, and the stage says how far testing went, not whether it worked.
