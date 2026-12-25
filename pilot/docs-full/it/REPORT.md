<!-- provenance: report of the full docs translation run (xlate-it-job); made by the driver, our own text. -->
# CamCraft docs in Italian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `97e7fdadf5`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/it` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/it/user-guide` and `pilot/docs-full/it/site` (`build --target labs`).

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
| site/content | 106 | 106 | 0 | 2 / 7 (9) | 0 / 1 (1) | not run | 2 / 12 |

## Glossary flags kept, with the reason

- `site/content` be7e701d74710dfd: Here 'clamp' is a machine clamping function switched by an M code (M10/M11), not a strap clamp set by hand on the work; 'brida' would name the wrong device, 'bloccaggio' is right. (other sense: clamp)
- `site/content` c2c8f0ebf34e30a2: Here 'peck' is one single step of the canned cycle, not the drilling method; 'foratura profonda universale' names a whole cycle, so 'in ogni incremento di foratura' is right. (other sense: peck)
- `site/content` fa5dcdbbfd4c8096: "Contour" occurs only in the operation name Rotary Contour, which stays in English. (other sense: contour)
- `site/content` c1756c39ece1e257: "Rotary" and "Contour" occur only in the operation names Rotary Parallel and Rotary Contour, inside messages the program prints; both stay in English. (other sense: rotary, contour)
- `site/content` 60ad8d0c4eb91139: "Rotary" occurs only in the operation name Rotary Flow, inside a message the program prints; it stays in English. (other sense: rotary)
- `site/content` 976b1d14ad728596: "Rotary" occurs only in the operation name Rotary Flow, used as link text; it stays in English. (other sense: rotary)
- `site/content` aabcdda6ae53210c: Every flagged term occurs only inside straight-quoted messages that the program prints, which must stay in English; the only prose, 'Common refusals', is translated. 'section' is also the app's Geometry section, not a section cut. (other sense: section, ball-nose, end mill, tool, corner radius, stock to leave, part, axial, stepdown, setup, plunge)
- `site/content` 66a414d2fa797547: 'tool' occurs only inside the straight-quoted message that the program prints, which must stay in English; the prose around it has no 'tool' to translate. (other sense: tool)
- `site/content` 2a42cfaaaad54f5a: The plate here is a fixture or base plate that carries the part, not plate stock; 'lamiera grossa' would be wrong and 'piastra' is right. (other sense: plate)
- `site/content` 2aa76d08b931e040: 'to clamp' is a verb here (grip the stock), not the clamp device; 'serrare' is right and 'brida' would name a device the English does not mention. (other sense: clamp)
- `site/content` d4b6e1d80a527b4c: 'Fit' is the app function that places the fixture against the stock, not a mechanical fit between mating parts; 'accoppiamento' would be wrong. (other sense: fit)
- `site/content` fcaaf87feca23ed7: 'fit' is a verb here (run the app's fit function again), not a mechanical fit between mating parts; 'accoppiamento' would be wrong. (other sense: fit)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 666 uses, 505 ok, 161 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 9419 uses, 7953 ok, 1463 other sense, 3 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 6 | 24 | 183067 | 169631 | 46343 | 1.21 | 4 |
| glossary | 4 | 16 | 34509 | 63314 | 3803 | 0.36 | 1 |
| read1 | 6 | 28 | 132311 | 213145 | 11914 | 1.34 | 2 |
| read2 | 6 | 24 | 117189 | 160305 | 5797 | 1.09 | 1 |

Wall time: 2026-12-24 12:56 PST to 2026-12-24 12:59 PST. List price is what the tokens would cost on the API; the run used a subscription.
