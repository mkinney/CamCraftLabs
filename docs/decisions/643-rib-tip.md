---
issue: 643
summary: "MOLD-RIB-TIP: a rib's thin edge under the material's least wall is costly (our own floor: no source gives a tip), a height over 3 x the base thickness a note (LANXESS p. 23); MOLD-RIB keeps 5 x the wall (Malloy) and the disagreement is `OPEN-RIB-HEIGHT`, for the owner"
---

## CamCraftLabs#643 - Rib tip after draft, and rib height against its base

**Decided.** A new part rule, `MOLD-RIB-TIP`, for injection. The thin edge of a drafted rib below the
low end of the material's `wall` range is costly. A rib higher than 3 x its base thickness is a note
that suggests two shorter ribs. Each rib gives one finding; when both hold, the costly finding states
the height too. `MOLD-RIB` keeps its height limit of 5 x the nominal wall. The disagreement between the
two height limits is the open question `OPEN-RIB-HEIGHT` in `data/mold/rules.json`, for the owner; the
code does not settle it.

**Why.** The sources are those of the issue: LANXESS, Part and Mold Design Guide, p. 23 (draft thins a
tall rib; about 3 x the base), and Malloy, Plastic Part Design for Injection Molding (2nd ed., Hanser,
2010), p. 226 (more draft thins the tip of a given base). Neither gives a least tip, so the floor of
`MOLD-WALL` is used; that is our own choice, and the finding says so. A resin with no known wall range
gets no tip verdict, only the height note, which says that the tip is not checked.

**Pages not read.** The two pages are as the issue gives them; nobody opened them for this change. So
the rule is `source_checked: false`, each finding says "page not yet checked", and
`OPEN-RIB-TIP-PAGES` asks for the reading. The source check allows this for the rules named in
`PAGES_NOT_READ` (`crates/mold/src/rules.rs`), and refuses a listed rule that claims to be
checked. Other unchecked book rules must name an open source question that asks for their pages.

**Dropped.** Changing `MOLD-RIB`'s 5 x limit, or making the 3 x costly: that is the owner's choice. A
third measure inside `MOLD-RIB`: the tip has its own sources and its own sketch. A second finding for a
step on a rib's top that was measured with the rib under it; a step that this measure did not reach
keeps its own finding.

**Cost to change.** Local: `crates/mold/src/rib_tip.rs` and the `MOLD-RIB-TIP` row of
`data/mold/rules.json`. When the owner answers `OPEN-RIB-HEIGHT`, one of the two height limits changes.
