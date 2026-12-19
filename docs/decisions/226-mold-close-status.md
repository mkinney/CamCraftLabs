---
issue: 226
summary: "mold design (proposed, owner to confirm): the research issue closes; each ask of the issue and its three comments mapped to the research file, the eight proposed sub-issues linked to CamCraftLabs#231 to CamCraftLabs#238, and each open point of section 10 given the sub-issue that carries it; the default machine stays the owner's choice and no sub-issue tracks it yet"
---

## CamCraftLabs#226 - close the research issue; the tool is built under its eight sub-issues

**Proposed (owner to confirm).** No owner comment records this choice yet. CamCraftLabs#226 closes through this PR (`Fixes #226`). Its own work, the research step, is on `main` in [226-mold-research.md](226-mold-research.md) (PR CamCraftLabs#230). The tool that the research describes is built under the eight sub-issues filed on the repository, each with `Parent: CamCraftLabs#226` and its own "Done means". This file links each proposed sub-issue of section 8 of the research file to its filed number, and gives each open point of section 10 the sub-issue that carries it, so nothing of CamCraftLabs#226 is left without an open issue, except open point 5 (the default machine), which is the owner's choice and has no issue yet.

**What CamCraftLabs#226 asks, and where it is.**

| Asked in CamCraftLabs#226 | Where it is |
|---|---|
| Research first, no code until the research decision is merged ("Research first", issue body) | [226-mold-research.md](226-mold-research.md), merged with PR CamCraftLabs#230 |
| Rule list, each rule with numbers and sources (books by title, edition, printed page; web pages by title, publisher, URL, date read) | research file section 2 (2.1 part checks, 2.2 injection mold pieces, 2.3 casting, resin and epoxy), section 9 (books and data sheets) |
| Machine table, each value with its source | research file section 4 |
| Material table (PP, HDPE, LDPE, PS, ABS; aluminium, zinc, bronze, pewter) | research file sections 5.1 and 5.2 |
| Recommended tool shape, reusing the machinability pieces | research file sections 1 and 7 |
| Split into sub-issues | research file section 8; filed as CamCraftLabs#231 to CamCraftLabs#238 (table below) |
| Scope comment: metal casting molds, Zamak by gravity from a kiln, epoxy molds and resin casting, a process table row each, the process as a tool input ([comment](https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584091973)) | research file section 3 (process table), section 2.3, section 5.3; the process input in section 1 item 2 |
| Main-goal comment: the tool creates the mold; how each piece is built in SolidCraft and which SolidCraft features are missing ([comment](https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584145841)) | research file section 1 items 1 and 3, section 6 (6.1 commands, 6.2 each mold piece, 6.3 missing features) |
| Research-note comment: Xometry first, then Protolabs, Fictiv, Hubs ([comment](https://github.com/mkinney/CamCraftLabs/issues/226#issuecomment-7584349150)) | research file section 2.4 |

**Section 8 of the research file, as filed.**

| Section 8 item | Filed as |
|---|---|
| 1. rule table and data files with their sources | CamCraftLabs#231 |
| 2. part checks for injection | CamCraftLabs#232 |
| 3. shot, clamp and machine fit | CamCraftLabs#233 |
| 4. two-plate injection mold with a flat parting plane | CamCraftLabs#234 |
| 5. gravity casting molds | CamCraftLabs#235 |
| 6. silicone and epoxy molds | CamCraftLabs#236 |
| 7. page and picture | CamCraftLabs#237 |
| 8. SolidCraft features the mold tool needs | CamCraftLabs#238 |

**Section 10 of the research file: where each open point is carried.**

| Open point | Carried by | How |
|---|---|---|
| 1. pages read from page images, editions not confirmed | CamCraftLabs#231 | its "Done means" re-checks those pages from the text before `source_checked` is set |
| 2. no book number for minimum text and feature size | CamCraftLabs#231 | open source questions go into the data as not checked |
| 3. no flow-length source for hand and air machines | CamCraftLabs#231, CamCraftLabs#233 | not checked in the data; MOLD-FLOW warns, it does not compute (research file section 10 item 3) |
| 4. no pressure limit or shot life for cast epoxy | CamCraftLabs#236 | the epoxy limits are findings, with the unknowns said as unknown |
| 5. the default machine of `machines.json` | none yet | an owner choice; the research file names it as one, and this PR does not choose it. None of CamCraftLabs#231 to CamCraftLabs#238 mentions it; the owner picks it or names the issue that carries it |
| 6. Zamak by gravity: pour temperature, preheat, minimum wall, a silicone rated above its melting point | CamCraftLabs#235, CamCraftLabs#236 | CamCraftLabs#235 fills the gaps from a cited source or reports them as not known; CamCraftLabs#236 refuses Zamak into silicone until a rated silicone is cited |
| 7. pewter into silicone: margin and pour temperature per alloy | CamCraftLabs#231 | not checked in the data; the row passes only a pour below the rating (research file section 3) |
| 8. sources not read yet (Unger, Olmsted and Davis, Dubois and Pribble; Beaumont not in the library) | CamCraftLabs#231 | they can add pages to rows of the data later; no rule waits on them |

**Why.** The issue body makes the research decision "this issue's first pull request" and asks it for "the split into sub-issues". The split was filed as CamCraftLabs#231 to CamCraftLabs#238, each naming CamCraftLabs#226 as its parent and holding its own "Done means", and work on them has started in their own PRs (CamCraftLabs#248 for CamCraftLabs#231). Building the tool again under CamCraftLabs#226 would do the same work twice. With this file, every item of CamCraftLabs#226 is either on `main` or in an open sub-issue, except the default machine (open point 5), which waits for the owner.

**Dropped.** (a) Build the whole `mold` crate in this PR: it duplicates eight open issues that already have "Done means" and one open PR, and the AGENTS.md rule "work one tool through to usable" is kept by those issues. (b) Keep CamCraftLabs#226 open until the eight sub-issues close: the parent then tracks nothing that a sub-issue does not. (c) Edit section 8 and 10 of `226-mold-research.md` in place: [README.md](README.md) keeps one file per PR and lets only a review fix of the same PR edit it.

**Cost to change.** Low. Reopen CamCraftLabs#226, or move an open point to another sub-issue and edit the tables here.
