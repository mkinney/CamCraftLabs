<!-- provenance: record of the Dutch final pass of the user-guide pilot (CamCraftLabs#921); our own text. -->
# Dutch pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every nl page carries the banner and the notice that no native speaker
has read it. No native review of the glossary terms yet; the nl rows of `data/glossary` come from IATE, TERMIUM,
the book pass and the product catalogue.

Since 2026-12-24 a native Dutch CAM user has answered on nine terms (`data/glossary/nl-review.tsv`), and the pages follow
those answers: [the report of the full guide](../docs-full/nl/REPORT.md#answers-of-a-native-reader-2026-12-24). The text below is from before.

## Passes

1. **Draft:** the `grok` CLI (model `grok-4.7`) answered the job files of tools/docs-i18n for CamCraft
   `docs/user-guide` at `15430b2b83`, 9 pages (the pilot's 8 and `probe.md`), 474 segments. The issue names a Gemini
   or Grok model; the Gemini CLI on the machine that did the work is refused by Google ("IneligibleTierError ... no
   longer supported"), so the draft ran on Grok, about $3.3 for the 7 recorded calls. The claim comment on the issue
   notes this; the owner may object. `apply` checked and stored the answers.
2. **Meaning review:** the local open model (Ollama `qwen3.8`) read each segment against the English (numbers, lost
   or added facts, untranslated text).
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency).
   Passes 2 and 3 raised 68 flags on 61 segments.
4. **First decisions (the agent `labs-q921-qwen4`):** each flag agreed or disagreed with a reason (table below); the
   agreed ones, the glossary and every `check` fault corrected. The corrections went through the tool: the segment
   was opened again and the corrected text was an answer to `apply`, with the same token and number checks as a
   draft. `model` of such a segment is `grok-4.7, labs-q921-qwen4 final pass`; `reviewed` stays `no`.
5. **Claude final pass (Claude Opus 5.5):** read all 61 flagged segments against the English and decided each flag
   again. The raw notes of passes 2 and 3 are not in this repository, so the pass read the kind of each flag and what
   the table says of it. The result is in [Claude final pass](#claude-final-pass). Its corrections went through
   `plan` and `apply` too; `model` of such a segment is `grok-4.7, claude-opus-5-5 final pass`; `reviewed` stays `no`.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as zh-CN, de, fr, ro and ja). All their segments are in the
memory, so nothing is translated for that commit alone; the translated `probe.md` is left out: it waits
for native sign-off, as CamCraftLabs#921 says.

## Result

| | before the first decisions | after the Claude final pass |
|---|---:|---:|
| Flags of passes 2 and 3 | 68 flags on 61 segments | 17 agreed, 6 partly, 38 disagreed |
| Changed code, link, number or structure; page errors | 3 (section references not matching their headings, fixed in the draft answers) | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 1 | 4 |

The violations went from 1 to 4 because the first decisions deliberately kept three words the glossary does not have
(two plate compounds and the English tab name *Wire Contour*); each is explained below and proposed in
[nl-glossary-proposals.md](nl-glossary-proposals.md). Most disagreements are on two points where the review model
was wrong for Dutch or for wire EDM: it took the wire threading hole for a tapped hole (*schroefdraadgat*), and it
asked for *correctie* where the glossary's *lengtecorrectie* is tool length only, not the wire path offset.

### The 4 remaining violations

| Term | Segment | Why it stands |
|---|---|---|
| `path` | `3573202677212b23` | *banen* is the plural of *baan*, the glossary word (HEIDENHAIN-TNC640-CYC-NL p. 60); the check does not match the vowel change (proposal 7) |
| `wire` | `334b29570a1aead2` | *Wire Contour* is kept English as the app's tab name; the check sees the English word, as it does for the other kept labels (**Geometry**, **Edges**) |
| `plate` | `334b29570a1aead2` | *schrootplaat* (scrap plate) is the word of this page; the glossary has only *dikke plaat* (proposal 1) |
| `plate` | `8dd7a1c2813b92ca` | *opspanplaat* (fixture plate) is the word of this page; the glossary has only *dikke plaat* (proposal 1) |

## Claude final pass

**Flags.** All 61 decisions of the table stand: 17 agree, 6 partly, 38 disagree. Two reasons need a remark:

- Row 31: *broodtekst* is not a calque. It is the normal Dutch typographer's word for body copy. *Hoofdtekst* stays
  because Dutch office programs use it for a body text style.
- Row 24: *beitelhouder* is the holder of a turning tool, and this segment has a drill. The final pass kept the
  glossary word; the review of the pull request had it changed. Now this segment and seven labels of the themes page
  say *gereedschapshouder*, with `holder` declared another sense (proposal 8).

**Meaning check in the review (2026-12-22).** All 451 segments were read again against the English, for changed
meaning only. 17 segments were corrected. The ones that touch an instruction:

- Agie: a catcher alone still lets the offcut move. The page could be read as "only a catcher lets it move".
- Agie: there is no pause before the separation cut (*scheidingssnede*) that frees the piece.
- Brother: press [HOLD] when a nozzle comes near a clamp (*in de buurt van*), not when it reaches one.
- Brother: the operator severs the wire (*doorknippen*); *draad snijden* is cutting a screw thread.
- A datum is a *referentiepunt*; the glossary word *referentie-oppervlakte* is a surface (declared another sense).

**Corrections.** The flags missed real faults in the same segments. 22 segments were corrected: 15 flagged ones and 7
others with the same fault.

| Segment | Was | Now | Why |
|---|---|---|---|
| `e66ce275` | *Het voert geen vlakdraaien uit op het materiaal en geen frees op de buitenkant* | *Het vlakt het ruwmateriaal niet en freest de buitenkant ervan niet* | *vlakdraaien* is facing on a lathe, as the glossary row itself notes; this is a mill. "geen frees" says "no cutter". `face` is declared another sense (proposal 9). Also *onbewerkt stuk* for the blank, and the order of "inspect, then approve" |
| `e263c609`, `ae977f00` | *stop en niet snijden* | *stop dan en snijd niet* | the warning mixed an imperative with an infinitive; also *geen rijnummer*, *als er één afwijkt* |
| `b5270006` | *Laat ... tussen elke wand* | *Laat ... over tussen elke wand* | the verb *overlaten* lacked its second part (the fault of row 6) |
| `32bec2cd` | *neemt elk van deze kleuren ... de waarde* | *krijgt elk ... de waarde* | *neemt* also needs *over* here |
| `046a547c` | *het profiel en de scheidingsvolgorde* | *de volgorde van profiel en scheiding* | the English is the sequence of the two, not the profile |
| `35732026`, `6e541e77`, `b362be68`, `20ecf552` | *vastgelegd*, *vastlegging* | *opgevangen*, *opvang* | a captured punch is caught when it comes free; *vastleggen* is to record or fix. The page already used *opvang* for the slug |
| `8ba0b3ab`, `4bafae25`, `294b0ef0`, `342e0e9c`, `c3a7830b` | *ingang* | *insteek* | one word for the wire entry on the page |
| `a45a6149`, `5ae587d2` | *koud matrijzenstaal* | *koudwerkmatrijzenstaal* | it is steel for cold work, not steel that is cold |
| `80bbe0b8`, `dd3c71d2` | *voorbeeld van de besturing* | *preview van de besturing* | *voorbeeld* reads as "example"; the page has *preview* (row 34) |
| `cae5baa7` | *hoe het programma veilig te controleren ... en wat te rapporteren* | *hoe het programma veilig wordt gecontroleerd ... en wat er gemeld moet worden* | an English construction |
| `448ae1b8` | *het gouden* | *het referentiebestand* | "golden" is a reference file here, not gold |
| `d54931d4` | *Te kennen beperkingen* | *Beperkingen die u moet kennen* | the first correction was still stiff |

**After the pass.** A review of the PR found one more fault of the same kind as rows 9 and 14, which no flag named: the
Brother page asked the tester to report the *lengtecorrectie* (a tool length) where the English means the wire offset.
Segment `3631bbb0` now has *draadoffset*, declared another sense. `model` is `grok-4.7, claude-opus-5-6 review fix`.

**Left for a native reader.** The Agie page has both *opgave* and *job* for a job (proposal 10).

## Sources of the terms used or changed

From the book pass and the termbase pass in `data/glossary` (ids in `book-sources.tsv`). "No source": neither the
glossary's books nor the termbases has the word in this sense.

| Term | Dutch in the pages | Source |
|---|---|---|
| setup | opspanning | NL-INDPROD-5E p. 13 (high) |
| holder (of a drill, or of any tool in a preview) | gereedschapshouder | no source (proposal 8); *beitelhouder* (MARKOV-1984 p. 327, high) is the holder of a turning tool |
| vise | bankschroef | MARKOV-1984 p. 344 (high); the termbase row is *machine-bankschroef* (IATE 1629183) |
| WCS | coördinatenstelsel | MARKOV-1984 p. 75 (medium) |
| work origin | werkoorsprong | no row; the page's word (origin: *oorsprong*, IATE 1425865) |
| feed | voedingssnelheid | IATE 1558465 (high) |
| wire | draad | IATE 1211429 (high) |
| table | opspantafel | IATE 1627345 (high) |
| plate | dikke plaat | IATE 789462 (medium); *schrootplaat*, *opspanplaat* on their pages (proposal 1) |
| fixture | werkstukhouder | IATE 1629148 (medium) |
| threading (wire) | inrijgen, inrijggat, inrijgpunt | no source (proposal 3); *draadsnijden* (IATE 1218084) and *schroefdraadsnijden* (MARKOV-1984 p. 324) are thread cutting |
| control | besturing | HEIDENHAIN-TNC640-ISO-NL p. 110 (medium) |
| offset (wire, path) | offset, draadoffset, baanoffset | no source for this sense (proposal 2); *lengtecorrectie*, *gereedschapslengtecorrectie* (SIEMENS-840D-PGA-NL-2012 pp. 448, 504) are tool length only |
| path | baan | HEIDENHAIN-TNC640-CYC-NL p. 60 (high) |
| pocket | kamer | HEIDENHAIN-TNC7-SETUP-NL p. 680 (high) |
| air (cut) | lege snede | HEIDENHAIN-TNC640-CYC-NL p. 696 (medium); *lucht* for plain air: no source |
| cut | snede | MARKOV-1984 p. 83 (high) |
| workpiece | werkstuk | MARKOV-1984 p. 350 (high); IATE 1629525 |
| piece (Agie object) | stuk | no row; the pages use *stuk* |
| stock | ruwmateriaal | the row is *materiaal* (IATE 1629528, low); the pages say *ruwmateriaal* |
| origin | oorsprong | IATE 1425865 (medium) |
| slug | prop | no source; the agent hint is *uitvalstuk* (agent-doubt) (proposal 4) |
| post | post (kept English) | no source found in the book pass (proposal 6) |
| trim | trim (kept English) | no source found; the SolidCraft UI has *Trimmen* (CAD sense) (proposal 6) |
| punch | pons (Brother page); stempel (Agie page) | agent rows only (nl-products-agent: *stempel*; *ponsen* is the verb) |

## Each flag of passes 2 and 3

Decision per segment (a segment can have flags of both passes); "partly": some of the flag taken, the rest not.

| # | Page | Segment | Flags | Decision | Why |
|---:|---|---|---|---|---|
| 0 | agie-wire-edm | `187069b5` | meaning/meaning,number | partly | the redundancy taken: *van 20 mm dik* -> *van 20 mm* (the thickness is already in *dikte*); *dikke plaat* stays, the glossary word for plate |
| 1 | agie-wire-edm | `b5270006` | meaning/meaning, page/term | disagree | *dikke plaat* is the glossary word for plate (IATE 789462); the reviewer's *plaat* would drop it (proposal 1); the offset and trim flags as the offset group (proposal 2) and proposal 6 |
| 2 | agie-wire-edm | `7daa0afa` | meaning/meaning | disagree | a die opening is the opening in the die; *matrijsopening* is the Dutch compound for it, as the English compound |
| 3 | agie-wire-edm | `5a35deb0` | meaning/meaning | disagree | *dikke plaat* is the glossary word for plate (IATE 789462); the reviewer's *plaat* would drop it (proposal 1) |
| 4 | agie-wire-edm | `6a13437b` | meaning/untranslated | disagree | the flag is factually wrong: the segment reads *Matrijsopening uit een DXF-keten van lijnen en bogen*; nothing is left in English |
| 5 | agie-wire-edm | `8ba0b3ab` | meaning/meaning, page/term | partly | *steekt in bij* -> *gaat ... binnen*, as in `456c9322df9052c4`; the inrijggat flag refused (the threading group below) |
| 6 | agie-wire-edm | `2a0fcda7` | meaning/meaning | partly | the sentence lacked its verb: *Laat minstens 0.4 mm ... over*; *het materiaal* -> *het ruwmateriaal* for the stock; *dikke plaat* stays (glossary) |
| 7 | agie-wire-edm | `8f0ce782` | meaning/meaning | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 8 | brother-hs70a-first-test | `b2e1eda3` | meaning/meaning, page/term | agree | the 0.165 mm offset is the wire path offset (radius plus spark gap), not a tool-length correction: now *De offset van 0.165 mm*, declared another sense |
| 9 | brother-hs70a-first-test | `cb966ab6` | meaning/meaning, page/term | agree | wire and control offset are path offsets, not length corrections: *draadoffset* and the loanword *offset*; *zero* kept |
| 10 | brother-hs70a-first-test | `2e431e81` | meaning/meaning | agree | a path offset is not *lengtecorrectie van de baan*: now *baanoffset*, declared another sense |
| 11 | brother-hs70a-first-test | `334b2957` | meaning/meaning | agree | *Wire Contour* stays English as the app's tab name (the page keeps **Geometry**, **Edges**); *schrootplaat* instead of the literal *dikke plaat van schroot* (the plate violation stands, below) |
| 12 | brother-hs70a-first-test | `ce308a00` | meaning/untranslated | agree | *voor hoe* is a calque of *for how*: now *voor de manier waarop* |
| 13 | brother-hs70a-first-test | `ea2929e5` | meaning/meaning | disagree | *dikke plaat* is the glossary word for plate (IATE 789462); the reviewer's *plaat* would drop it (proposal 1) |
| 14 | brother-hs70a-first-test | `9708b171` | meaning/meaning | agree | as `b2e1eda323d3746f`: the control's wire offset is now *draadoffset van de besturing* |
| 15 | themes | `40dc0c75` | meaning/meaning | agree | a thumbnail in the library, not of the library: *een miniatuur in de bibliotheek* |
| 16 | themes | `1d654797` | meaning/number | disagree | the rules allow a Dutch gloss in parentheses after an English UI term; *(onbekend token)* is that gloss; the number is unchanged |
| 17 | vendor-fixtures | `60099b34` | meaning/meaning | partly | *modular vises* is plural and without an article: *modulaire bankschroeven* (MARKOV-1984 p. 344); the rest of the sentence stood |
| 18 | vendor-fixtures | `8cbfda86` | meaning/meaning, page/term | disagree | *dikke plaat* is the glossary word for plate (IATE 789462); the reviewer's *plaat* would drop it (proposal 1) |
| 19 | vendor-fixtures | `d54931d4` | meaning/meaning | agree | *Beperkingen om te weten* was a literal calque of *Limits to know*: the heading is now *Te kennen beperkingen*; no reference pointed to the old heading |
| 20 | vendor-fixtures | `8dd7a1c2` | meaning/untranslated,meaning | agree | a fixture plate is not a *dikke plaat*; the page's own word is *opspanplaat*, now used in all three places (the plate violation stands, below) |
| 21 | vendor-fixtures | `6bb8bd6a` | meaning/meaning | disagree | the flag note describes *in the air above the part*; that text is in work-origin `c7fade81899dc8ed`, not in this vendor-fixtures segment; nothing to change here |
| 22 | brother-hs70a-first-test | `45aaacba` | meaning/untranslated | disagree | the flag is factually wrong: *Option* is translated, *Optie* |
| 23 | solidcraft-camcraft-mcp | `e66ce275` | meaning/meaning | disagree | *dikke plaat* is the glossary word for plate (IATE 789462); the reviewer's *plaat* would drop it (proposal 1) |
| 24 | solidcraft-camcraft-mcp | `d40cdfbd` | meaning/number,meaning | partly | *feeds* -> *voedingssnelheden* (IATE 1558465, high); *coördinatenstelsel* stays: the glossary word (MARKOV-1984 p. 75); *beitelhouder* became *gereedschapshouder* in the review |
| 25 | solidcraft-camcraft-mcp | `ae5df8bf` | meaning/ | disagree | an empty flag: no note, no content |
| 26 | solidcraft-camcraft-mcp | `fe7ba3a7` | meaning/meaning | disagree | *stale path* is ambiguous English (a toolpath no longer current, or a file path); *verouderde baan* keeps the page's word for path (HEIDENHAIN-TNC640-CYC-NL p. 60); noted for a native reader |
| 27 | solidcraft-camcraft-mcp | `d1a7359d` | meaning/meaning | disagree | *post* is the standard loanword in Dutch CAM speech and the page uses it consistently (proposal 6) |
| 28 | solidcraft-camcraft-mcp | `a445a784` | meaning/meaning | agree | a compound noun takes a hyphen: *live-vensterpoort*; *poort* (gate) keeps the meaning |
| 29 | solidcraft-camcraft-mcp | `514ab5f0` | meaning/meaning | disagree | *poort* is gate, as in *live-vensterpoort* (`a445a7849eb98ecd`); *privacypoort* keeps the gate meaning |
| 30 | themes | `32bec2cd` | page/grammar | agree | the comma split the subordinate clause from its verb: removed |
| 31 | themes | `751f5ed0` | page/fluency | agree | *Broodtekst* (bread text) is a calque; the theme category `text` is the body text: *Hoofdtekst* |
| 32 | themes | `66c271c6` | page/fluency | agree | the flag note speaks of a cutter and does not match this segment; the page keeps the loanword *de hover* (`viewport_hover`), so *Hover-vulling* instead of *Zweefvulling* |
| 33 | agie-wire-edm | `e85cc854` | page/grammar | agree | the notice had *ze* (plural) agreeing with *pagina* (singular): now *deze ... deze* |
| 34 | agie-wire-edm | `a45a6149` | page/term | agree | the *wire-center preview* is not a *draadhartvoorbeeld* (draadhart is the lead screw): *De preview van de draadmiddenlijn* |
| 35 | agie-wire-edm | `35732026` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense; *banen* is the plural of *baan*: the check does not match the vowel change (proposal 7) |
| 36 | agie-wire-edm | `80bbe0b8` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense |
| 37 | agie-wire-edm | `b4419e56` | page/term | partly | *wire-centre* is not *draadhart* (lead screw): *deze offsets van de draadmiddenlijn*; the offsets->correctie flag refused: the glossary offset is the tool-length correction (siemens-840d-pga-nl-2012 pp. 448, 504); a wire edm offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense |
| 38 | agie-wire-edm | `ab9f6b22` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense |
| 39 | agie-wire-edm | `e263c609` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense |
| 40 | agie-wire-edm | `ae977f00` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense |
| 41 | agie-wire-edm | `046a547c` | page/term | disagree | the glossary offset is the tool-length correction (SIEMENS-840D-PGA-NL-2012 pp. 448, 504); a wire EDM offset is the path offset of the wire; the page keeps the loanword *offset*, declared another sense; the note mixes up segment numbers |
| 42 | agie-wire-edm | `14caa2c8` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 43 | agie-wire-edm | `456c9322` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 44 | agie-wire-edm | `869a79f6` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 45 | agie-wire-edm | `7aa09452` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 46 | agie-wire-edm | `83a8dd30` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 47 | agie-wire-edm | `0e95d0d3` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 48 | agie-wire-edm | `b362be68` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 49 | agie-wire-edm | `4bafae25` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 50 | agie-wire-edm | `e1c2bcf4` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 51 | agie-wire-edm | `5224f877` | page/term | disagree | wire threading is not a screw thread: *schroefdraadgat* would say a tapped hole; the wire is threaded through the start hole (*inrijggat*, *inrijgpunt*); the glossary threading (*draadsnijden*, IATE 1218084) is thread cutting, declared another sense here; ro kept *înfilare* (ro-final-pass row 2) |
| 52 | work-origin | `c7fade81` | page/term, page/fluency | agree | *in the air above the part* is a place, not the air-cut term: *in de lucht boven het stuk*; the air term declared another sense (ro: *în gol*) |
| 53 | work-origin | `d57619ef` | page/term | disagree | the segment says *the origin*, not *work origin*; the glossary has origin -> *oorsprong* (IATE 1425865); the page uses *werkoorsprong* for *work origin* |
| 54 | work-origin | `03bd26b9` | page/meaning | disagree | the note itself concludes the Dutch is right (*acceptable*, *This is fine*); no change |
| 55 | brother-hs70a-first-test | `6c7dc2c7` | page/term | disagree | the note finds no glossary row for *post*; the page keeps the shop loanword *post* consistently (proposal 6) |
| 56 | brother-hs70a-first-test | `cae5baa7` | page/term | agree | a *running control* is an operating control, not a rotating one: *werkende besturing* |
| 57 | brother-hs70a-first-test | `a0b8c867` | page/term | disagree | the note itself says *No flag.*; the page is consistent |
| 58 | brother-hs70a-first-test | `448ae1b8` | page/term | disagree | the note concludes *Pons* is acceptable; *pons* is the Dutch word for the punch (the agent row has *stempel* for the tool, *ponsen* for the verb) |
| 59 | brother-hs70a-first-test | `0f2c382e` | page/grammar, page/term | disagree | the notes conclude the terms are fine (*okay*, *fine*); no change |
| 60 | brother-hs70a-first-test | `dd7da52e` | page/term | disagree | *prop* for the slug is consistent on the page; the glossary has only the agent hint *uitvalstuk* (agent-doubt, not enforced); a question for a native reader (proposal 4) |

**Compared with the other languages (2026-12-22).** The segments that went wrong in two or more of the seven languages were
read once more here. 3 more were corrected: the exact file read, "refuses a file by name", the wire guides. "2,048" is now also in words, because a comma is the decimal mark.
