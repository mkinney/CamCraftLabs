<!-- provenance: report of the full docs translation run (xlate-ru-job); made by the driver, our own text. -->
# CamCraft docs in Russian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `41717ed7a4`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ru` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ru/user-guide` and `pilot/docs-full/ru/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 0 class A in 107 warning segments (0.00 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 1 | 1 | 0 | 0 / 0 (0) | 0 / 0 (0) | not run | 0 / 0 |
| site/content | 106 | 106 | 0 | 0 / 4 (4) | 0 / 1 (1) | not run | 2 / 6 |

## Glossary flags kept, with the reason

- `site/content` 03dc75ef96c37646: "pattern" here is an operation repeated in a row or circle; the Russian CAD/CAM term is "массив", while the glossary word "шаблон" means a template and would read as a posted template file, so it has the wrong technical sense. (other sense: pattern)
- `site/content` 0260eb3d1051be87: "path" here is the file path whose extension selects the format ("расширению в пути"), not the toolpath of an operation, so "траектория" would be wrong. (other sense: path)
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` c1756c39ece1e257: "Contour" occurs only in the operation name Rotary Contour inside a printed message, which stays in English. (other sense: contour)
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name Rotary Flow inside a printed message, which stays in English. (other sense: rotary)
- `site/content` 976b1d14ad728596: "Rotary" occurs only in the operation name Rotary Flow (link text), which stays in English. (other sense: rotary)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 581 uses, 461 ok, 120 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8514 uses, 7188 ok, 1306 other sense, 20 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 175195 | 168554 | 39544 | 1.11 | 4 |
| glossary | 2 | 8 | 21740 | 33990 | 4058 | 0.26 | 1 |
| read1 | 6 | 24 | 126741 | 150283 | 8144 | 1.21 | 1 |
| read2 | 6 | 24 | 115955 | 158999 | 5881 | 1.08 | 1 |
| retry | 1 | 4 | 9622 | 16978 | 1484 | 0.06 | 0 |

Wall time: 2026-12-24 13:14 PST to 2026-12-24 13:18 PST. List price is what the tokens would cost on the API; the run used a subscription.
