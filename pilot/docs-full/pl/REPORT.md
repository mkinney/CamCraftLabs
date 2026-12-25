<!-- provenance: report of the full docs translation run (xlate-pl-job); made by the driver, our own text. -->
# CamCraft docs in Polish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/pl` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/pl/user-guide` and `pilot/docs-full/pl/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 164 warning segments (0.00 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 2 | 2 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 162 | 162 | 0 | 3 / 2 (5) | 0 / 2 (2) | not run | 0 / 1 |

## Glossary flags kept, with the reason

- `site/content` 0954e768dd96158f: "cut it as a plain Slot" and "a larger tool ... cuts it" use cut as a verb (to machine the channel), not the noun for one pass; "wykonaj" and "wytnie" are right, "przejście" would be wrong. (other sense: cut)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 545 uses, 454 ok, 91 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7797 uses, 6520 ok, 1269 other sense, 8 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 8 | 32 | 253800 | 244599 | 64818 | 1.69 | 6 |
| glossary | 1 | 4 | 5462 | 13366 | 250 | 0.05 | 0 |
| read1 | 8 | 32 | 176829 | 212462 | 12206 | 1.70 | 2 |
| read2 | 8 | 32 | 165963 | 221198 | 9998 | 1.57 | 1 |

Wall time: 2026-12-25 07:23 PST to 2026-12-25 07:26 PST. List price is what the tokens would cost on the API; the run used a subscription.
