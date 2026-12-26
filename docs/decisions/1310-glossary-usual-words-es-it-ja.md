---
issue: 1310
summary: "Guide-check words of es, it and ja: Italian rampa accepted from two publishers, the chip load and insert words confirmed, the controller and tavola/ponticello lists, eight rows left to the owner"
---

<!-- provenance: decision record for the glossary rows of CamCraftLabs#1310; our own text. -->

## CamCraftLabs#1310 - Italian rampa: the refused word has two publishers

**Decided.** The `rejected-senses.tsv` record that refused *rampa* for the term *ramp* (HAAS-IT-MILL-2025 p. 329) is
removed, and `it-web.tsv` gains a `high` row: *rampa*, `IT-CAM-PRO section Cicli di sgrossatura 2,5D`, agreeing with
`IT-HEIDENHAIN-TNC7-PROGRAMMING-AND-TESTING PDF p. 244`. The report `it-web.md` counts the row (`high` 30, `low` 51)
and its note names the removal. The low row *entrata in rampa* (IT-NCPROGRAM) stays as a hint.

**Why.** The book that refused the word uses *rampa* for the rise of the arc into a milled thread, a sense of its own;
it does not show that the pocket-entry sense is wrong. The two pages the web check of #1244 read do use it in the
wanted sense: the CAM-PRO page lists "Entrate ad elica o rampa" under its roughing cycles 2,5D, and the Heidenhain TNC7
manual says "creando una rampa. Con una rampa è possibile penetrare nel materiale" (PDF p. 244). One page was written
in the language and the manual is the second publisher, so the row is `high` by the rules of 1244-web-check.md. The
stored it guides already say *rampa*: 45 segments name the term and none is reported, so no guide text changes. es, ca,
gl and hr already carry *rampa* or *rampla* for the same term.

**Dropped.** Keeping the record and narrowing it: a refusal blocks the word for the term from every file while it
stands (`test_rejected_senses_never_reach_a_translator`), so the row and the record cannot stand together. Lowering the
new row to `medium` with one publisher: the second publisher is there and cited.

**Cost to change.** The record is one line in `rejected-senses.tsv`; restoring it and lowering the row would re-block
*rampa* for the term.

## CamCraftLabs#1310 - Italian chip load and insert: the words are real, the error claim is not supported

**Decided.** No row changes. *avanzamento al dente* (chip load) and *placchetta* (insert) stay `low` hints; the
enforced words stay *avanzamento per dente* (medium, IT-KOBOTOOL-3) and *inserto* (high, IT-CNOS-FAP with IT-WUERTH).

**Why.** The review of #1266 called both words errors. The Heidenhain TNC7 manual that the glossary itself cites uses
both in the wanted sense: "Avanzamento al dente" six times (FZ feed per tooth, as in "Avanzamento al dente FZ in
mm/dente"; the low row cites PDF p. 857) and *placchetta*/*placchette* six times (the low row cites PDF p. 791). A
translated manual is `low` alone by the rules of 1244-web-check.md, and no page written in the language was found for
either word, so the rows do not rise; but the error claim has no support either. The guide check reports neither term
in the stored it guides, so there is no text to redo.

**Dropped.** Raising either row to `medium`: one publisher, and the manual is a translation. Redoing guide texts:
none reports these terms.

**Cost to change.** A native reader who finds a page written in the language can raise a row; the notes keep the
history.

## CamCraftLabs#1310 - Japanese controller: the machine's NC control keeps its three words

**Decided.** The enforced words stay NC装置, 数値制御装置 and 制御装置. コントローラ is not accepted for the machine's
NC control; it stays the `low` hint the web check already gave it (JA-HEIDENHAIN-TNC7-MACHINING-CYCLES PDF p. 50).
The 31 segments below that use コントローラ or 制御器 for the machine's control are listed for redo; the two that name
a config key (`controller.haas_control`, `controller.rtcp`) are false positives of the term finder and need
`other_sense`, not a redo. **The owner may confirm or overturn this**: the only support for コントローラ is a
translated manual, and a native reader may take it.

**Why.** JA-MONOTO (monoto.co.jp/nc/, a page written in Japanese and already cited in `ja-web-sources.tsv`) uses NC装置
throughout for the machine's NC control and mentions コントローラ only for the PLC ("シーケンス制御部は、PLC
（プログラマブル・ロジック・コントローラー）の役割を果たします"). JA-MITSUBISHIELECTRIC-4 uses 数値制御装置. The
Japanese Heidenhain manual uses コントローラ 539 times for the control unit in the text extraction of 1358775-Y3.pdf,
but it is a translation of the German original, and by 1244-web-check.md a translated page is `low` alone and counts as
a second publisher only beside a page written in the language. 制御器 keeps its low row with the note "regulator or
controller in general" (TW-DEJ-2002 p. 134), a sense wider than the machine's NC unit.

**Dropped.** Raising コントローラ to `medium`: its only source is a translation, and the rule needs a page written in
the language. Changing the meaning of the term: not this issue.

**Cost to change.** Accepting コントローラ later is one row in `ja-web.tsv` with a page written in the language; the
redo list below then drops away.

Redo, コントローラ (19):

17a8cd6c68de28d7, 2070d47e269441a8, 3220f598fee7cbde, 3e0ad731d91838b5, 42dbf20a0d4bba53
43b605b6e802b6f5, 4976a2a5e2b911d4, 4f777a445e967170, 6743f81b0817b5b1, 7b02e463b306871a
905acf81978a91bf, 9c2251283e5712a8, b2437dc0a686bd92, b604ab5ca5c5dbeb, cc6e95bdf665f0cb
ccd7e78983ff28b8, f46a81e358312e94, fa83a7a88965cbe2, ff5ad28997b968e2

Redo, 制御器 (12):

3a12dc409447d4a8, 5677d89453a985c3, 698491699b80232c, 6b38dac5615ac912, 980b26c1b4458fcb
ab3c4c980dd90c3a, d838af5baea7c3ef, db06a443fae43de9, df2998311c1c52c9, e4c14db26f948e2e
ec725ae6f1ad287c, ffd83866da72b7d1

`other_sense`, config keys (2):

3f9ceee688ce7e6a, e220a317575142e5

## CamCraftLabs#1310 - Italian tavola and ponticello: the rows hold, the segments need other_sense

**Decided.** The rows stay: tavola (medium, IT-CNS-SRL) for the machine table and ponticello (high, IT-ATOOLSOFTWARE
with IT-MYLASERTOOLS) for the CAM tab. The 68 table and 26 tabs segments below need `other_sense` declared by the
translator (the answer and `--other-sense` flow of `tools/docs-i18n`), not a redo and not an edit of the memories here.

**Why.** The term meanings name the other senses: *table* is the machine table the work is mounted on, "(also a data
table or plasma table)", and *tabs* are the CAM bridges, "(also UI: page tabs)". The reported segments use the word of
the other sense: *tabella* and *tabelle utensili* for the data and tool tables, *schede* for the UI tab. The check
reports them because the enforced word of the primary sense is absent; `other_sense` is the translator's own
declaration that the term appears in another sense, and the build counts these apart.

Counts: table 68 = 54 *tabella* + 11 *tabelle utensili* and *tabelle dei …* + 3 that keep the English inside a code
literal; tabs 26 = all *schede*. The audit comment of #1310 said 65 and 26 with 64 *tabella*; the current memories
give 68 and 26 with 54 *tabella* (dedup by hash over `pilot/docs-i18n/memory` and `pilot/docs-full/memory`,
2026-12-25). The difference is the memory since #1266 and the three code-literal segments, which the check reports
because the term is found in the source even though the translation keeps the literal in English.

**Dropped.** Editing the memory files directly: `other_sense` is the translator's declaration. Lowering the rows to
hints: the rows are right for their senses.

**Cost to change.** A wrong `other_sense` entry is refused by the build, so a declaration can be corrected without
touching the glossary.

Table, *tabella* (54):

009a9a857984a21d, 063b7502208ffed3, 083e1f6d31231a11, 0a58a40c168fecd1, 0afbae78a38d8c19
21c33cd6bd24c357, 28adb0c52fe2992f, 28bfcb38ba7cd931, 294a3a8b73d59046, 2ffe1b267f7fc371
3c524ab7c55afead, 4169a5608604998c, 42dbf20a0d4bba53, 58ab325ebcd474bd, 657700ca59f7648d
6936dbc774c87484, 6b347c80fb948c44, 6cc92139deffca5e, 70a10db5577a72a2, 71ec54d06a733126
74d21f18a79d6de4, 7bf61a7f7a82594d, 7e8bdc0ddb33cd5d, 82007f5241136f55, 8855d943241e38d5
9614796f3ebdbd8a, 971421962b749439, 99d8f46847a41e22, 9c2251283e5712a8, 9fbd0d628b983b86
a8c9ae4138d2c33c, b2fe61fa92c81757, b55000f63c27fc2b, b5d1dda758b0977c, b7791ebebc0736c6
bb70bba756aad5e4, bbce0007f668a3d6, bcd67cc3aa0db394, c00c2936e9b8d223, c60b0d0ce26fee10
d15b74e1a4d5d8f4, d97a43e0028d2dc8, ddbe3116657b9a0b, dfb0e02259e2ce1e, e080901226b7e770
e0adc89de4125fa5, e124d81af214304f, e20baca51da0bcef, e4155529446921ea, e809952c012b47f3
ee7a5d5a179861ca, f4ff534856740c04, f637c02e818a03be, fe04e633ce2e499a

Table, *tabelle utensili* and data tables (11):

2090e70d600f5558, 2430f37edf53a132, 4870c2c79664bf77, 5677d89453a985c3, 5733c83bbaa4728d
617df2961a0dce7c, 922efb068cd87916, 9fd86c12979a564c, bef344557895d594, ccd7e78983ff28b8
fc0fd92fc4cf384f

Table, code literals kept in English (3):

01e9f6ff86a86dcc, 45b56d0114d76b3f, 8bd6d5d83f98388f

Tabs, *schede* (26):

0092343ca8d13007, 0341c8d4b2369a21, 0a5b76d04f78583a, 0baff560f7179a10, 0f1926506b89b6e7
0f3b136c653724b9, 1116143cb8a4571b, 287b4fe7da82fd92, 3c90b77ed14cfb5a, 4e756cf52ff053ee
51ebf73846597ecb, 536abdbf2c4da9dc, 65567c40bf659fd3, 6f5facfe4f469e1b, 76d507d7c3fe1cdc
88e02217f651d613, 90dc54b45f7999d5, a14cb8dac278add7, a92e49ea2cdc459b, ae801964461e354a
b7e723ba237c0b53, bde87d875589cf93, befd257ee7450c63, e6c1281bd20a440d, f140d80298473933
f344e896162c195c

## CamCraftLabs#1310 - The rows left to the owner

**Decided.** These rows keep their enforced words; no data changes. Each needs a source or the native reader's answer,
and the question cards of ja, es and it are full (25 each), so the answer is asked here and the issue stays open.

- **ja *post*** (term 6, accepted ポストプロセッサ, high): 598 reports; 553 translations have bare ポスト, at least
  152 are the verb (ポストする, ポスト出力), and 16 name a path, a file or the `post` tool (`assets/posts`,
  `post-merge.yml`, `POST /api/show`). The issue itself suggests a second term or a wider meaning for the verb; that
  is a change of `terms.tsv` and needs the owner. The short noun form ポスト for the post-processor also needs the
  reader.
- **it *post*** (term 6, accepted post processor and post-processore, medium): 447 reports; 441 have bare *post* and
  *il post*; 347 of the sources use *post* as a verb. Same shape as ja: the verb needs its own term or a wider
  meaning, and the shop loanword *il post* needs a source or the reader.
- **es *stepover*** (term 80, accepted paso lateral, medium): 34 reports; 25 have *anchura de fresado*, which
  ES-GERLING-1984 p. 154 gives the sense of milling width (radial engagement), a different parameter; 5 keep the UI
  label **Stepover**; 4 use another wording. Card es-80 asks the reader; its "Our word" (anchura de fresado) is stale
  beside the enforced paso lateral.
- **es *spark gap*** (term 150, accepted gap, high): 13 reports; 11 *distancia de chispa*, 2 *separación de chispa*.
  No source in the repo for the descriptive phrases; the owner or a native reader decides whether they are rows of
  their own.
- **es *start hole*** (term 112, accepted taladro de inicio, medium): 14 reports; 12 *taladro previo*. ES-GERLING-1984
  p. 118 uses *taladro previo* for a pre-drilled hole for reaming and does not show the wire EDM sense; the wire EDM
  shop word needs the reader.
- **es *mill-turn*** (term 282, accepted máquina multifunción, medium): 26 reports; 21 *torneado* with *fresado*
  (3 of them with *multitarea*), 1 *torneado* alone, 2 *fresado* alone, 2 keep *mill-turn* (a machine-type literal
  and a loanword). INTEREMPRESAS-34's
  *centro de mecanizado multitarea* is already a low row. The machine-name word needs the reader.
- **ja *setup sheet*** (term 149, accepted 加工指示書, high): 12 reports; 9 段取りシート, 3 セットアップシート. No
  source in the repo for either; the reader decides.
- **it *trunnion*** (term 127, accepted tavola a culla, medium): 13 reports; 6 *basculante*, 3 *culla* alone, 4 that
  keep *trunnion* as a loanword or rephrase (a file name, a tool description, a machine description). Card it-127 asks
  the reader between tavola a culla, tavola rotobasculante and tavola basculante.

**Why.** The guide check reports a segment when the enforced word of a term is absent from the translation. For these
rows the translations use another usual word, and whether that word is right for the sense is a question of the shop
language, which a model cannot settle from the pages that were reachable: the search engines were unreachable for this
work, and the pages already cited in the repo do not carry these words.

**Dropped.** Adding rows from model judgement alone: a hint is no source. Widening the meanings of *post* on my own:
the issue asks for the owner's answer on that shape.

**Cost to change.** Each answer is one row in the language file (or a change of `terms.tsv` for the verb), and the
reports then go away or the segments are redone; the counts above are the size of that work.

## Method

- Counts are dedup by hash over `pilot/docs-i18n/memory/<lang>/*.jsonl` and `pilot/docs-full/memory/<lang>/*.jsonl`,
  with the repo's own `Glossary.violations` of `tools/docs-i18n/glossary.py`, on 2026-12-25. They differ a little from
  the table of #1266 because the memories moved on.
- Sources were read directly on sites the repo already cites; no new web source was added beyond the two pages #1244
  had already read for *rampa*.
- The Heidenhain PDFs were read with `pdftotext` for behaviour only; no CAM vendor output, post or G-code was read.
