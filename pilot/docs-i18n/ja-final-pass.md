<!-- provenance: record of the Japanese final pass of the user-guide pilot (CamCraftLabs#922); our own text. -->
# Japanese pilot: how it was made, and the final pass

**Machine translation, not natively reviewed.** Every ja page carries the banner and the notice that no native speaker
has read it. No native review of the glossary terms either: the ja rows of `data/glossary` are the IATE/TERMIUM,
book, SolidCraft, product, vendor and agent passes of #593/#756, not a review of this pilot.

## Passes

1. **Draft:** the `grok` CLI (model `grok-4.7`) answered the job files of tools/docs-i18n for CamCraft
   `docs/user-guide` at `1a74f4d42a`, the pilot's 8 pages, 451 segments in 7 jobs. The issue names a Gemini or Grok
   model; the Gemini CLI cannot run from this agent's sandbox (it fails with EPERM on its own credential file, and
   the sv/nl pilots report Google refusing it), so the draft ran on Grok; the claim comment notes this and the owner
   may object — a Gemini re-draft can replace `memory/ja` before merge. `apply` checked and stored the answers:
   451 records, 0 refusals, 0 glossary violations (two answers first lost the `#` of an issue number; the space
   before the token was restored and they were accepted).
2. **Meaning review:** the local open model (Ollama `qwen3.8`, thinking off) read every segment against the English
   (numbers, lost or added facts, untranslated text). It caught seeded faults in a test before the run (a reversed
   number, an added sentence, an appended English sentence). It raised 1 flag.
3. **Page review:** the same model read whole pages against the glossary (term consistency, fluency). It raised
   59 flags, 22 of them on real points and 37 self-resolved entries where it listed a glossary term and
   concluded "Correct" itself.
4. **Final pass (the agent `labs-q922-qwen4`):** each flag agreed, disagreed or partly, with a reason (table below);
   the agreed and partly-agreed corrections, the five further segments of the same kinds the page review had missed,
   and every `check` fault were corrected. The corrections went through the tool: the segment was opened again (its
   memory line deleted), the corrected text was an answer to `plan`/`apply` with the same token and number checks as
   a draft, and `model` of such a segment is `grok-4.7, labs-q922-qwen4 final pass`; `reviewed` stays `no`.
   16 segments were corrected (11 from the flags, 5 found by the sweep of the pages).

The pilot pages are built at the pilot's commit `1a74f4d42a` (as zh-CN, de, fr and ro). One `check` fault — a bold
section reference that did not give its translated heading — was found by `check` right after the draft and fixed
through the tool before the reviews (`model` as above).

## Result

| | before the final pass | after |
|---|---:|---:|
| Flags of passes 2 and 3 | 60 flags (1 meaning, 59 page) | 14 agreed, 1 partly, 45 disagreed |
| Changed code, link, number or structure; page errors | 1 (a section reference not matching its heading, fixed before the reviews) | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 0 | **0** |

The ja check at the pilot commit: 745 glossary uses, 644 with a glossary word, 101 declared another sense,
**0 violations**. Nothing is left to explain for ja. (The regenerated `check.json` also refreshes the de and fr
numbers: the glossary review of #756 merged after the ro pilot regenerated the report, so de and fr report a few
more violations than the tables of the README. That drift is older than this pilot; the sv and nl pilots note the
same.)

## The threading hole (the one real argument of the pass)

The review model asked for *ねじ穴* (a threaded or tapped hole) for the wire EDM *threading hole* three times (M1,
P02, P05). The English says "a **predrilled** 2 mm threading hole": the wire is threaded through a hole that is
drilled beforehand, it is not tapped, and *ねじ穴* would tell the reader to tap it. The glossary's enforced word for
`threading` is *ねじ切り* (cutting a screw thread, TW-DEJ-2002 p. 59; FANUC-B-63944JA-2 p. 49), which is the other
sense; the draft declared the wire sense another sense wherever the check looks for it (13 segments of the agie
page for `threading`, 4 of the brother page for `thread`) and kept one family: *結線穴* (the hole),
*結線点* (the point), *結線します* (the verb) — 14 uses of 結線 on the two wire pages. *結線* properly means
connecting wires, so it is not settled either; the draft's word is consistent and the check passes, and the term is
proposal 1 of [ja-glossary-proposals.md](ja-glossary-proposals.md) for someone who reads Japanese. The ro (*înfilare*),
sv (*träda*) and nl (*inrijgen*) pilots made the same call for their languages.

## The 60 flags

Verdicts of the final pass; "reason" is its one line. The agreed and partly-agreed ones are stored in the memory
(16 segments corrected; the disagreed ones keep the draft text). The 37 vendor-fixtures entries the review model
resolved itself ("... Correct.") are one row at the end; they are not flags.

| # | page | segment | verdict | reason |
|---:|---|---|---|---|
| M1 | agie‑wire‑edm | `14caa2c8` | disagree | The hole is predrilled, the wire is threaded through it, not tapped; *ねじ穴* would be wrong. The glossary's *ねじ切り* is the screw-thread sense; the draft declared another sense and kept *結線穴* (proposal 1). |
| P01 | agie‑wire‑edm | `02431646` | disagree | The glossary enforces entry→*アプローチ* and exit→*後退* (both SIEMENS-SHOPTURN-JA p. 660); *アプローチ点*/*後退点* follow it, and the pair's asymmetry is the glossary's. |
| P02 | agie‑wire‑edm | `14caa2c8` | disagree | As M1: *ねじ穴* is a tapped hole; the wire goes through a predrilled hole. |
| P03 | agie‑wire‑edm | `dd74d35f` | agree | *カーフ* is not a Japanese machining word (it reads "calf"); every other pilot language uses a cut-or-slit word (zh 割缝, de Schnittfuge, fr saignée, ro tăietura). It becomes *溝*, the slot the wire cuts (proposal 2). |
| P04 | agie‑wire‑edm | `a45a6149` | partly | *放電ステップ* is right (EDM is 放電加工), but the page was not consistent: this segment had *浸食ステップ* while four others had *放電ステップ*. It becomes *放電ステップ*. |
| P05 | agie‑wire‑edm | `14caa2c8` | disagree | As M1. |
| P06 | agie‑wire‑edm | `dd74d35f` | agree | As P03: *カーフ* becomes *溝*. |
| P07 | solidcraft‑camcraft‑mcp | `a8737a61` | agree | The schemas are the MCP tools' schemas, not a cutting tool's; *工具* becomes *ツール*, declared another sense (proposal 3). |
| P08 | solidcraft‑camcraft‑mcp | `76c0545b` | agree | The client's tool listing lists MCP tools; *工具一覧* becomes *ツール一覧* (proposal 3). |
| P09 | solidcraft‑camcraft‑mcp | `76c0545b` | agree | The names in code are the tools the servers publish; *工具* becomes *ツール* (proposal 3). |
| P10 | solidcraft‑camcraft‑mcp | `2e53bdcd` | agree | The table header names MCP tools (execute, measure); *工具* becomes *ツール* (proposal 3). |
| P11 | solidcraft‑camcraft‑mcp | `f901c328` | agree | The registry holds MCP tools; *工具レジストリ* becomes *ツールレジストリ* (proposal 3). |
| P12 | solidcraft‑camcraft‑mcp | `f901c328` | agree | The model-link tool is an MCP tool; *モデルリンク工具* becomes *モデルリンクツール* (proposal 3). |
| P13 | solidcraft‑camcraft‑mcp | `f901c328` | agree | The generated reference is of MCP tools; *工具リファレンス* becomes *ツールリファレンス* (proposal 3). |
| P14 | solidcraft‑camcraft‑mcp | `514ab5f0` | agree | The image-returning tools are MCP tools; *工具* becomes *ツール* (proposal 3). |
| P15 | themes | `962e6132` | agree | The hint is of the app's controls, not of the CNC unit; *制御装置ヒント* becomes *操作ヒント*, declared another sense (proposal 4). |
| P16 | themes | `881a4621` | agree | The corner radius is of app controls; *制御装置* becomes *コントロール*, declared another sense (proposal 4). |
| P17 | themes | `4166ef8c` | disagree | The glossary enforces flutes→*刃数* (high, SIEMENS-SHOPMILL-TM-JA p. 29; SIEMENS-SHOPTURN-JA p. 878). *（刃数）* stays. |
| P18 | themes | `40dc0c75` | disagree | The glossary enforces tool library→*工具管理* (SIEMENS-SHOPTURN-JA p. 677). *工具管理* stays. |
| P19 | vendor‑fixtures | `be18c3b1` | agree | *インサート* is the glossary word for a cutting insert (TW-DEJ-2002 p. 38); the parenthetical translates the verb "insert". It becomes *（ライブラリから挿入）*, declared another sense. |
| P20 | vendor‑fixtures | `43515523` | agree | The Align WCS controls are app controls on Setup > Origin; *制御装置* becomes *コントロール*, declared another sense (proposal 4). |
| P22 | vendor‑fixtures | `30a8b03c` | disagree | *オカレンス* stays: *配置* is already the word for "placements" in the same segment, and two English words must not share one Japanese word; the glossary has no row. A question for the native reader (proposal 5). |
| P57 | vendor‑fixtures | `d54931d4` | disagree | The section lists caveats to know (jaw opening, hole grid, clearances), not machine stroke limits; *制約* stays with `limits` declared another sense. The glossary's *制限*/*ストロークリミット* are machine limits. |
| — | vendor‑fixtures | P21, P23–P59 (except P57) | disagree, no action | 37 entries where the review model listed a glossary term and concluded "Correct" itself; not flags. |

The five corrections the page review had missed, found by the sweep of the built pages, are the same kinds:
`49dfc594`, `85f15729`, `b9ceeb6c` (two places), `6ceb46b9` — MCP tools, *工具* becomes *ツール*;
`a445a7849` — "approval controls" of the external client are app controls, *承認用制御装置* becomes *承認用
コントロール* (the *制御装置* of the machine later in the same segment stays).

## Sources of the terms used or changed

From the book, termbase, SolidCraft and vendor passes in `data/glossary` (ids in `book-sources.tsv`). "No source":
neither the glossary's books nor the termbases has the word in this sense.

| Term | Japanese in the pages | Source |
|---|---|---|
| setup | 段取り | SIEMENS-SHOPMILL-TM-JA p. 36 (medium); セットアップ (high, SolidCraft locale) for the app sense |
| cut | 切削 | FANUC-B-63944JA-2 p. 56; TW-DEJ-2002 p. 47 (high) |
| wire | ワイヤ | TW-DEJ-2002 p. 32 (medium) |
| contour | 輪郭 | TW-DEJ-2002 p. 77; SIEMENS-SHOPTURN-JA p. 471 (high) |
| zero | ゼロ (declared another sense in "zero erosion steps") | 原点/ゼロ点 are the reference-point senses |
| offset | オフセット | TW-DEJ-2002 p. 149; FANUC-B-63944JA p. 239 (high) |
| WCS | ワーク座標系 | FANUC-B-63944JA p. 195 (high) |
| control (CNC unit) | 制御装置 | SIEMENS-840D-PGF-JA-2018 p. 74 (medium) |
| control (app) | コントロール, 操作 | no source (proposal 4) |
| tool (cutting) | 工具 | FANUC-B-63944JA-1 p. 30; SIEMENS-SHOPTURN-JA p. 552 (high) |
| tool (MCP) | ツール | no source (proposal 3) |
| threading (wire) | 結線穴, 結線点, 結線します | no source (proposal 1); *ねじ切り* (TW-DEJ-2002 p. 59) is the screw-thread sense |
| kerf | 溝 | no source (proposal 2) |
| erosion (step) | 放電ステップ | no source; 放電加工 is the standard word for EDM |
| entry | アプローチ | SIEMENS-SHOPTURN-JA p. 660 (medium) |
| exit | 後退 | SIEMENS-SHOPTURN-JA p. 660 (medium) |
| insert (verb) | 挿入 | no source (the glossary's *インサート*, TW-DEJ-2002 p. 38, is the cutting insert) |
| limits (caveats) | 制約 | no source; the glossary's *制限*/*ストロークリミット* are machine limits |
| flutes | 刃数 | SIEMENS-SHOPMILL-TM-JA p. 29; SIEMENS-SHOPTURN-JA p. 878 (high) |
| tool library | 工具管理 | SIEMENS-SHOPTURN-JA p. 677 (medium) |
| plate | プレート | TW-DEJ-2002 p. 3 (high) |
| vise | 万力 | TW-DEJ-2002 p. 122 (high) |
| fixture | 治具 | TW-DEJ-2002 p. 38 (high) |
| pocket | ポケット | SIEMENS-SHOPMILL-TM-JA p. 70 (high) |
| face | 面 | TW-DEJ-2002 p. 1 (medium); SolidCraft locale (high) |
| dimension | 寸法 | TW-DEJ-2002 p. 63 (high) |
| occurrences | オカレンス | no source (proposal 5) |

## For the native reader

- The five proposals of [ja-glossary-proposals.md](ja-glossary-proposals.md) are **not applied**; the rows of
  `data/glossary` stay as they are until someone who reads Japanese decides.
- *結線穴* for the wire threading hole (proposal 1) and *オカレンス* for occurrences (proposal 5) are the two words
  the pages keep that no source settles; both are consistent across the pages.
- No page was read by a native speaker; the notice on every page says so.
