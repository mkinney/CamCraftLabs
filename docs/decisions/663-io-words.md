---
issue: 663
summary: "Post checker: require each block's I/O words from LinuxCNC M62–M68 and PathPilot M64/M65 facts; expose I/O coverage and cited error findings"
---

## CamCraftLabs#663 - Required words of I/O blocks

**Decided.** Add the `io-words` binding rule and finding id. `words` lists address letters;
all must occur in the block, unless `any: true` allows one of them. The new `io-words` report
category, displayed as "I/O words (M62 to M68)", is covered only by controls with these bindings.
Each rule cites its own code's checked-in `requires_word` fact. Missing words are errors.

**Why.** LinuxCNC Documentation 2.9.7, pp. 982–984, requires P on M62–M65, either P or E
on M66, and both E and Q on M67/M68. Tormach Knowledge Base: Programming - 1100MX, p. 21,
requires P on M64/M65. These page-checked facts already exist in `data/ncfacts`; the checker
previously accepted missing selectors and output values. Bindings are verified against those
facts by the existing citation tests. Our code and this description are original.

**Dropped.** Carrying selectors or values from earlier blocks, requiring both selectors on M66,
and applying LinuxCNC rules to another control without its own fact. No channel range is fixed
here: LinuxCNC's channel counts depend on its configuration. This rule checks presence only;
M66 selector exclusivity and timeout constraints, HAL wiring and queued execution are separate.
Expressions, calls, conditional blocks and malformed words keep the existing not-checked behavior.

**Cost to change.** The rule and category add serialized enum variants. Consumers must accept
the new category and check id. Existing bindings need no migration; `any` defaults to false.
The code uses the existing dependencies. Fold-in remains the CamCraft test-tooling plan in
[663-post-checker.md](663-post-checker.md); no GPL/LGPL code is linked or vendored.
