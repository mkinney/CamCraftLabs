<!-- provenance: record of the Romanian final pass of the user-guide pilot (CamCraftLabs#883); our own text. -->
# Romanian pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every ro page carries the banner and the notice that no native speaker
has read it. Native review of the glossary terms only: `data/glossary/ro-review.tsv` (2026-12-17).

## Passes

1. **Draft:** a Gemini model (`gemini-4-hydrogen-high`) answered the job files of tools/docs-i18n for CamCraft
   `docs/user-guide` at `15430b2b83`, 9 pages (the pilot's 8 and `probe.md`). `apply` checked and stored the answers.
2. **Meaning review:** a local open model read each segment against the English (numbers, lost or added facts,
   untranslated text).
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency).
   Passes 2 and 3 flagged 94 segments.
4. **Final pass (Claude Opus 5.5):** each flag agreed or disagreed with a reason (table below); the agreed ones,
   the glossary and every `check` fault corrected. The corrections went through the tool: the segment was opened
   again and the corrected text was an answer to `apply`, with the same token and number checks as a draft.
   `model` of such a segment is `gemini-4-hydrogen-high, claude-opus-5-5 final pass`; `reviewed` stays `no`.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as zh-CN, de and fr). All their segments are in the
memory, so nothing is translated for that commit alone; `memory/ro/probe.jsonl` is for a later run.

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 94 segments | 44 agreed, 15 partly, 35 disagreed |
| Changed code, link, number or structure; page errors | 3 (section references not matching their headings) | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (at `15430b2b83`) | 25 | 21 |
| Glossary violations (pilot commit `1a74f4d42a`) | | 21 |

Most disagreements are on three points where the review model was wrong for Romanian or for wire EDM: it took the wire
threading hole for a tapped hole (*filetare*), a trim (a skim pass) for a cut back to an intersection, and several
correct Romanian agreements (neuter plurals, *al cărei*, *ale cărui*, genitive *inferioare*) for errors.

### The 21 remaining violations

| Term | Segments | Why it stands |
|---|---|---|
| `face` | `b4419e56`, `dd74d35f`, `ee913ef8`, `9bb4417f`, `7d7cf728`, `d1a7359d`, `8b46a375`, `cc2777d4` | a glossary word in a plural or case form the check does not match (*fețe*, *feței*, *suprafețele frontale*) |
| `dimension` | `b4419e56`, `fbd5ef41`, `6ceb46b9` | *cotele*, *cote* (plural of *cotă*) |
| `control` | `cb966ab6`, `ba4a2a7b`, `9708b171` | *comenzii CNC* (genitive of *comandă CNC*) |
| `tab` | `ccac00ce`, `50df7041`, `806a8a44`, `288fc903`, `ec72a5e7` | *file*, *filei* (plural and genitive of *filă*) |
| `axis` | `01c660d7` | *axe* (plural of *axă*) |
| `blind` | `187069b5` | a blind pocket: the glossary has only *gaură înfundată* (a hole); the de and zh-CN pilots list the same segment |

All 20 form cases and the blind pocket are item 9 and item 6 of [ro-glossary-proposals.md](ro-glossary-proposals.md).

## Sources of the terms used or changed

From the book pass and the native review in `data/glossary` (ids in `book-sources.tsv`). "No source": neither the
glossary's books nor the native review has the word in this sense.

| Term | Romanian in the pages | Source |
|---|---|---|
| setup | amplasare | native review 2026-12-17 (`ro-review.tsv`); the glossary marks it as the word to use |
| placement, locate | poziționare | no source |
| fixture | dispozitiv de prindere | native review (correct); RO-VOICU-1989 pp. 78-79 for *prindere* (clamping) |
| tool (cutting) | sculă | RO-VOICU-1989 pp. 14-15; HEIDENHAIN-TNC640-ISO-RO p. 130; native review |
| tool (MCP) | instrument | no source (proposal 1) |
| threading (wire) | înfilare, a înfila sârma | no source (proposal 2); *filetare* (screw thread): RO-BELCIN-2011 p. 62 |
| trim (wire EDM) | tăiere de finisare | no source (proposal 3); *finisare* (finishing pass): glossary book row |
| job | lucrare | no source |
| piece (Agie object) | piesă | EURLEX-2023-1230-RO p. L 165/64 (*piesă de prelucrat*) |
| punch | poanson | no source (an agent row only) |
| slug | miez | no source |
| catcher | colector | no source |
| joint | îmbinare | RO-BELCIN-2011 p. 319 |
| flute | canal elicoidal | RO-VOICU-1989 pp. 32-33; native review (correct) |
| face | față a suprafeței; suprafață frontală | native review; RO-BELCIN-2011 p. 29 |
| control | comandă CNC; sistem de control | native review; HEIDENHAIN-TNC640-ISO-RO p. 109 |
| table | masa mașinii | RO-VOICU-1989 pp. 88-89; native review |
| axis | axă | RO-BELCIN-2011 p. 29 |
| cut | tăietură; așchiere | HEIDENHAIN-TNC640-CYC-RO p. 503; RO-BELCIN-2011 p. 5 |
| dimension | cotă | RO-NEGOMIREANU-1984 pp. 12-13 |
| blind | gaură înfundată; buzunar înfundat | RO-BELCIN-2011 p. 133 (hole); no source for the pocket |
| air (cut) | așchiere în gol; *în gol* for plain air | HEIDENHAIN-TNC640-CYC-RO p. 687 |
| offset | offset | HEIDENHAIN-TNC640-CYC-RO p. 622 (proposal 8) |
| tab (window) | filă | native review |
| wire | sârmă | native review |
| feature | caracteristică | no source |
| patch | porțiune de suprafață (patch) | no source |

## Each flag of passes 2 and 3

Decision per segment (a segment can have flags of both passes); "partly": some of the flag taken, the rest not.

| # | Page | Segment | Flags | Decision | Why |
|---:|---|---|---|---|---|
| 0 | agie-wire-edm | `a45a6149cc010c47` | meaning/added, page/term | partly | wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense); "etape" -> "pași" for one word on the page |
| 1 | agie-wire-edm | `dd3c71d2e0f3bb8c` | meaning/added, page/term | partly | wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense); the reference now matches its heading ("Post-procesați o tăiere deschisă dreaptă") |
| 2 | agie-wire-edm | `456c9322df9052c4` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 3 | agie-wire-edm | `80bbe0b8de544f71` | meaning/added, page/term | disagree | wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense) |
| 4 | agie-wire-edm | `5cd494914b771bc2` | meaning/term, page/term | partly | now "Tăiere de finisare 1", as in the text; "finisare" itself is right in wire EDM |
| 5 | agie-wire-edm | `2a39f3123768db5a` | meaning/term, page/term | partly | as row 4 |
| 6 | agie-wire-edm | `ee148111ecc61446` | meaning/term, page/term | partly | as row 4 |
| 7 | agie-wire-edm | `e263c60921781f3c` | meaning/added, page/term | disagree | wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense) |
| 8 | agie-wire-edm | `ae977f0019338907` | meaning/term | agree | "piesa", the word of the rest of the page |
| 9 | agie-wire-edm | `86323e0129a74a35` | meaning/meaning | agree | as row 8 |
| 10 | agie-wire-edm | `83a8dd307228ff65` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 11 | agie-wire-edm | `44f71002b3c6d8d0` | meaning/grammar, page/grammar | agree | "ale a două" is wrong; now "inclusiv între două poansoane" |
| 12 | agie-wire-edm | `2175b17b72b9872a` | meaning/meaning, page/term | partly | catcher is not a clamping support: now "colector"; wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense) |
| 13 | agie-wire-edm | `d4d746e382b0c9e6` | meaning/grammar | agree | preposition repeated |
| 14 | agie-wire-edm | `e1c2bcf4a9734251` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 15 | agie-wire-edm | `a476556490e7cdb4` | meaning/term | disagree | "poanson" is the Romanian die-and-punch word; "ștanțare" is the process |
| 16 | agie-wire-edm | `26e68809d98b3139` | meaning/meaning | agree | a joint is not a point |
| 17 | agie-wire-edm | `294b0ef024ecd0a0` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 18 | agie-wire-edm | `2983be527c323159` | meaning/added | agree | as row 16 |
| 19 | agie-wire-edm | `b932145603bfeca5` | meaning/number, page/number | partly | "în limita a" fixed; the number check keeps "2,048" as written, so the thousands comma stays (reported as a tool question); the count is also written in words, "2,048 (două mii patruzeci și opt)", so that a reader does not take it for 2.048 |
| 20 | agie-wire-edm | `8f0ce782ccb99d58` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 21 | agie-wire-edm | `85791cf4a8324cc6` | meaning/term, page/term | partly | bold reference and link text now match their headings; wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense) |
| 22 | agie-wire-edm | `3573202677212b23` | page/term | partly | reference matches the heading (heading now "Grupați poansoanele capturate"); "fețe ale suprafeței" kept: the reviewer's glossary word; "filele" kept: tabs was declared another sense |
| 23 | agie-wire-edm | `187069b579a311ee` | page/grammar | agree | plural verb; the gloss dropped |
| 24 | agie-wire-edm | `5ae587d257605dcb` | page/fluency | agree | now "nu activează" |
| 25 | agie-wire-edm | `2c427be828a44350` | page/term | agree | heading now "Post-procesați ..." like the other Post headings |
| 26 | agie-wire-edm | `c578256a19f741f1` | page/term | agree | "Sistemul de control", the page's word |
| 27 | agie-wire-edm | `03cb4ac104951699` | page/term | agree | job = "lucrare" on the whole page |
| 28 | agie-wire-edm | `5224f8775d5a7123` | page/term | agree | as row 27 |
| 29 | agie-wire-edm | `edee54a7a29195e4` | page/term | agree | as row 27 |
| 30 | agie-wire-edm | `c3a7830bf48d2110` | page/term | agree | as row 27 |
| 31 | agie-wire-edm | `c6cf6f259b778554` | page/term | agree | as row 27 |
| 32 | agie-wire-edm | `40e6ff305951e1a1` | page/term | agree | as row 27 |
| 33 | agie-wire-edm | `cab65056f564a26a` | page/fluency | agree | "activată", as earlier on the page |
| 34 | agie-wire-edm | `57c35e52728112d1` | page/fluency | agree | calque and doubled "pentru" |
| 35 | agie-wire-edm | `51cacb1080e91381` | page/term | partly | slug = "miez" as on the page; "nu programează"; wire EDM: a trim is a finishing (skim) cut after the main cut, so "tăiere de finisare" says what it is; the glossary has trim only as a hint (the CAD sense) |
| 36 | brother-hs70a-first-test | `cae5baa755c200b0` | meaning/grammar, page/grammar | partly | "scrise" is right (neuter plural takes the feminine form); "nu după un sistem de control" taken |
| 37 | brother-hs70a-first-test | `46f6997fa553b4f2` | meaning/term | disagree | EDM removes no chips: "viteza de tăiere" is the EDM cutting rate; "așchiere" would be wrong |
| 38 | brother-hs70a-first-test | `e76696f36be046eb` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 39 | brother-hs70a-first-test | `9990ab6675bc5f66` | meaning/term | disagree | wire EDM: the threading hole is the start hole the wire is threaded through, not a tapped hole; "a înfila" is to thread (a needle, a wire) |
| 40 | brother-hs70a-first-test | `2649cfb3d4021a74` | meaning/grammar | disagree | "Comanda CNC" is the definite form of the glossary word; nothing to fix |
| 41 | brother-hs70a-first-test | `26a02ece3fe1ab30` | meaning/grammar, page/grammar | agree | articles added |
| 42 | brother-hs70a-first-test | `38878ab5d746d43f` | meaning/term, page/term | disagree | "înfilează" is the right present of "a înfila" |
| 43 | brother-hs70a-first-test | `bc276a65892755ae` | page/fluency | agree | "punctul zero al piesei" |
| 44 | brother-hs70a-first-test | `4b244e171561a9d3` | page/fluency | agree | calque |
| 45 | brother-hs70a-first-test | `97f6ff83b2eecb46` | page/fluency | agree | "folosind formularul" |
| 46 | contour-whole-model | `e888dd4147b7edc9` | meaning/untranslated | disagree | "line" is the Romanian adjective "lin" (gentle), not English |
| 47 | contour-whole-model | `eb7c2f71eaea8011` | meaning/term, page/term | agree | flute = "canal elicoidal" (native review: correct) |
| 48 | contour-whole-model | `5afdb394c1d8057f` | meaning/meaning, page/meaning | agree | "by name" rendered as a note that says so; the English is ambiguous (see the de pilot notes) |
| 49 | contour-whole-model | `13b9e1beb25202cf` | page/term | agree | the operation name stays "2D Contour" (declared as another sense of contour) |
| 50 | probe | `07d7ea0e958097eb` | meaning/untranslated, page/fluency | partly | word order taken; "Probe (palpator)" kept: the app name plus the glossary word |
| 51 | probe | `4a0a39f78a8544ad` | meaning/meaning | agree | "le numește" |
| 52 | solidcraft-camcraft-mcp | `2e53bdcd0740867b` | meaning/term, page/term | disagree | an MCP tool is a software command, not a cutting tool: "instrument"; glossary change proposed |
| 53 | solidcraft-camcraft-mcp | `f92855f84ac8181f` | meaning/meaning | agree | "nominal" said the wrong thing: now "și îl numește în mesaj" |
| 54 | solidcraft-camcraft-mcp | `ff3a92d3f2ef69ed` | meaning/grammar | disagree | "ale cărui sume" is right: "ale" agrees with "sume", "cărui" with "cache" |
| 55 | solidcraft-camcraft-mcp | `341a0aa6d0eaccc5` | meaning/term, page/term | agree | "caracteristici", the word of the page |
| 56 | solidcraft-camcraft-mcp | `f99626a561f26920` | page/term | agree | the name "AI Chat" stays |
| 57 | solidcraft-camcraft-mcp | `76c0545b1afaf194` | page/term | disagree | an MCP tool is a software command, not a cutting tool: "instrument"; glossary change proposed |
| 58 | solidcraft-camcraft-mcp | `49dfc5949d4f3637` | page/term | disagree | an MCP tool is a software command, not a cutting tool: "instrument"; glossary change proposed |
| 59 | solidcraft-camcraft-mcp | `94bb5b58a0ea04bb` | page/fluency | agree | "data ultimei modificări" |
| 60 | solidcraft-camcraft-mcp | `7d7cf728d7193e8f` | page/term | partly | "petic" replaced by "porțiune de suprafață (patch)" |
| 61 | solidcraft-camcraft-mcp | `a445a7849eb98ecd` | page/grammar | agree | "pot cere confirmare" |
| 62 | start-options | `e0f66aec6e1f04d4` | meaning/meaning | disagree | a description of what the option does: the program prints and closes ("se închide") is right |
| 63 | start-options | `4b9a4878130d0c4a` | meaning/meaning | disagree | as row 62 |
| 64 | start-options | `5698cee557f8e51c` | meaning/grammar | disagree | "al cărei nume" is right: "al" agrees with "nume", "cărei" with "placa" |
| 65 | start-options | `823425fd217ea06f` | meaning/meaning, page/meaning | agree | "Interval de inactivitate"; "ai legăturii UI" |
| 66 | start-options | `928f00af345d8eaf` | page/fluency | agree | "se poate scrie ca" |
| 67 | start-options | `140bedbf9c3f6d56` | page/grammar | disagree | "niciuna" agrees with the feminine column nouns (valoare, variabilă) |
| 68 | start-options | `d40cc671c60a2e3e` | page/fluency | agree | "modelul de exemplu" |
| 69 | start-options | `970b27048ef14da1` | page/grammar | agree | "Cât de mult" |
| 70 | themes | `32bec2cd861f459a` | meaning/grammar, page/grammar | agree | "le omite" reads better |
| 71 | themes | `c6ba85c7adab40af` | meaning/number | disagree | generic: the ground of windows and panels; the plural is natural |
| 72 | themes | `acf38072be837c28` | meaning/grammar | agree | noun repeated |
| 73 | themes | `962e6132cab0f120` | meaning/term | disagree | not a CNC control: the hint shows the view controls; the term was declared another sense |
| 74 | themes | `ec6f8f22c0eb3664` | meaning/meaning | disagree | unsure what the English means (diamond pins or diamond markers); left as is and asked in the reviewer sheet |
| 75 | themes | `bc1d861d71f2bf81` | meaning/meaning | partly | the relation was off, but the proposed fix too: now "Corpul portsculei în previzualizarea unei scule sau a unei portscule" |
| 76 | themes | `0d00903fff2f31bf` | meaning/meaning | disagree | the draft says what the English says; the proposed fix splits it wrongly |
| 77 | themes | `44f58fb6968c4069` | meaning/meaning | disagree | as row 76 |
| 78 | themes | `de7b3f9c2d905318` | meaning/meaning | disagree | "Pick hint text" is a hint text, not an instruction |
| 79 | themes | `1d654797e653283c` | meaning/grammar, page/grammar | disagree | "vedere cromatică" (colour vision) is one noun phrase; "cromatică" agrees with "vedere" |
| 80 | themes | `2998fb58d40621e5` | meaning/term | disagree | corner radius is only a hint in the glossary; "raza de colț" is fine |
| 81 | themes | `789502c2a09352b0` | meaning/grammar, page/grammar | disagree | "inferioare" is the genitive of "inferioară", agreeing with "benzii" |
| 82 | themes | `dddacceb1e4511cb` | page/term | agree | "navigator", the page's word |
| 83 | themes | `ec72a5e77982d090` | page/grammar | disagree | "o notează pe fiecare" agrees with "fiecare" (setare) |
| 84 | vendor-fixtures | `97cba51346756af5` | meaning/meaning | disagree | STEP is the file format, not a step |
| 85 | vendor-fixtures | `60099b342c077b31` | meaning/grammar, page/grammar | partly | "publică" is the right plural ("publicează" is wrong); "să îl rotiți" taken |
| 86 | vendor-fixtures | `30a8b03c0f449bee` | page/fluency | agree | second verb added |
| 87 | work-origin | `ad0fb9ef517178c7` | meaning/other | disagree | "Pagina WCS" is not an app label; translating it is fine |
| 88 | work-origin | `81e360a8104b9a96` | meaning/meaning | disagree | the list is "fie ...; fie ..." (the line above opens with "fie"): right |
| 89 | work-origin | `c7fade81899dc8ed` | page/term | agree | "setați prin atingere"; also "în gol" for "in the air" (not the air-cut term, declared) |
| 90 | work-origin | `137640405f465aa3` | page/term | agree | one word for setup; now "amplasare", the native reviewer's term |
| 91 | work-origin | `03bd26b90dc23b8b` | page/term | agree | as row 90 |
| 92 | work-origin | `60da027b5ed8b3f6` | page/grammar | agree | "rămâne gri" |
| 93 | work-origin | `993b7436a9ff6f8f` | page/fluency | agree | footer and quarter turns |

## Meaning check after the merge (2026-12-22)

All 451 segments were read again against the English, for changed meaning only, by a Claude agent that had no part in
the passes above. 19 segments were corrected. The ones that touch an instruction:

- Agie: a catcher alone still lets the offcut move. The page could be read as "only a catcher lets it move".
- Fixtures: check the clearance on all sides (*distanța de siguranță*); the page named only the safe height.
- Fixtures: the model is no more accurate than the file of the vendor; the page had lost the "only".

The corrected segments have `claude-opus-5-6 review fix` in `model`; `reviewed` stays `no`. The check now reports 20 glossary
violations. No longer reported: `dd74d35f` (face). `data/glossary` is unchanged. This is not a native review.
