<!-- provenance: report of the full docs translation run (xlate-tr-job); made by the driver, our own text. -->
# CamCraft docs in Turkish: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `106a0237c2`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/tr` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/tr/user-guide` and `pilot/docs-full/tr/site` (`build --target labs`).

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
| site/content | 162 | 162 | 0 | 2 / 4 (6) | 0 / 2 (2) | not run | 0 / 5 |

## Glossary flags kept, with the reason

- `site/content` 17f557becad2a143: "Stock" here is the on-screen label of a row in the Operations menu (next to Setup and Origin), not the raw block itself; app labels stay in English. (other sense: stock)
- `site/content` c1756c39ece1e257: All nine terms occur only inside quoted messages that the program prints, and these must stay in English; the text outside the quotes contains none of them. (other sense: axis, rotary, contour, stepdown, stock, part, cut, radial, tool)
- `site/content` 413ecf4c7f074361: The translation already uses the glossary word as a verb: "bu duruşla dalar" is the finite form of dalmak (dalma), and it correctly says that the tool plunges in the leaned pose.
- `site/content` 345e1c2066069800: "Undercut" occurs only in the operation name Slot Undercut, which stays in English; "serbest kesme" means a turned relief groove, the wrong sense for this milling operation. (other sense: undercut)
- `site/content` a428e6e71e738254: "Cuts" is a verb here (the width that the cone cuts), correctly translated as "kestiği"; the glossary word "kesim" is the noun for one cutting action. (other sense: cut)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 444 uses, 337 ok, 107 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6876 uses, 5958 ok, 917 other sense, 1 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 8 | 40 | 277339 | 411197 | 77433 | 1.92 | 7 |
| glossary | 3 | 12 | 20676 | 43686 | 1632 | 0.21 | 0 |
| read1 | 8 | 32 | 178265 | 212424 | 13680 | 1.74 | 2 |
| read2 | 8 | 32 | 168259 | 221163 | 12485 | 1.64 | 2 |
| retry | 1 | 4 | 5776 | 14144 | 472 | 0.03 | 0 |

Wall time: 2026-12-25 08:33 PST to 2026-12-25 08:38 PST. List price is what the tokens would cost on the API; the run used a subscription.
