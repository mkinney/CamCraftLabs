---
issue: 768
summary: "Conservative local Markdown literal comparison before translation review"
---

## CamCraftLabs#768 - Translation literal check

**Decided.** Supply a read-only local checker for fenced blocks, inline code,
link destinations and numeric strings. Compare multisets, retaining duplicate
counts and exact spelling. Unsupported syntax exits 2, distinct from a detected
change (1) and matching protected literals (0).

**Why.** Translation of machining documentation can alter commands or dimensions.
A small usable comparison helps a reviewer catch literal changes without sending
documents to a model or publishing them. A match is explicitly not an approval:
units, prose, glossary choices and associations between numbers and objects still
need review. The supported subset and omissions are in the tool documentation.

**Dropped.** Calling regex extraction a full Markdown parser or making a literal
match a publication gate. Neither is justified. No dependency, translation memory
schema, model provider or CamCraft publishing policy is chosen here.

**Cost to change.** A dialect-aware parser can replace extraction while preserving
the documented exit meanings. A later segment tool must define its own exchange
format and per-segment invariants; this checker stores no translation records.
