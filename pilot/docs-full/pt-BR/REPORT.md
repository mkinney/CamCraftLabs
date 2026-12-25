<!-- provenance: report of the full docs translation run (xlate-pt-BR-job); made by the driver, our own text. -->
# CamCraft docs in Brazilian Portuguese (pt-BR): full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `c39e07785e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/pt-BR` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/pt-BR/user-guide` and `pilot/docs-full/pt-BR/site` (`build --target labs`).
- Tag: the tool and the glossary name this language `pt`, so the page folders inside `pilot/docs-full/pt-BR/` are `pt/`; the memory is `pilot/docs-full/memory/pt-BR`.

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
| site/content | 162 | 162 | 0 | 1 / 3 (4) | 0 / 2 (2) | not run | 1 / 7 |

## Glossary flags kept, with the reason

- `site/content` c2c8f0ebf34e30a2: peck: here it is one single step of any canned drilling cycle; the glossary phrase names a whole operation (deep drilling with chip breaking), so 'through each peck' would become 'through each deep drilling' and be limited to chip-break cycles. 'avanço parcial (peck)' says the step correctly. (other sense: peck)
- `site/content` d3423c63f5d71f87: "Drill" here is the name of the app's axial drilling operation, not the cutting tool; "broca" means only the tool, so "operação Drill" / "furação axial" is correct. (other sense: drill)
- `site/content` 562e2eecf1c172bf: control: view controls are app buttons, not the CNC control unit (comando); toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: control, toolpath)
- `site/content` 431198094b55e5aa: toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: toolpath)
- `site/content` fc525398b4161e0e: toolpath: regional: pt-BR, Brazil says 'trajetória da ferramenta', 'utensílio' is European Portuguese. (other sense: toolpath)
- `site/content` a3392a6353cc5082: mesh: regional: pt-BR, Brazil says 'malha' for an STL mesh, 'grelha' is European Portuguese; weld: a verb for merging mesh vertices ('solda vértices'), not a metal joint (soldadura). (other sense: mesh, weld)
- `site/content` afe5d654f83ad546: "plate" here is the fixture base plate that holds pins, bolts and nuts, not flat stock or a flat part; "chapa grossa" (thick sheet stock) would be the wrong sense, and "placa de base da fixação" is correct. (other sense: plate)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 634 uses, 487 ok, 147 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 8510 uses, 6795 ok, 1715 other sense, 0 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 8 | 34 | 254856 | 259557 | 63648 | 1.68 | 6 |
| glossary | 5 | 20 | 33394 | 70962 | 3326 | 0.35 | 0 |
| read1 | 8 | 32 | 172562 | 210100 | 10327 | 1.63 | 2 |
| read2 | 8 | 32 | 162922 | 218813 | 9486 | 1.54 | 2 |
| retry | 5 | 20 | 63098 | 95319 | 11994 | 0.38 | 1 |

Wall time: 2026-12-25 07:39 PST to 2026-12-25 07:44 PST. List price is what the tokens would cost on the API; the run used a subscription.
