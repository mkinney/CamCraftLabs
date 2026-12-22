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
4. **First decisions (the agent `labs-q922-qwen4`):** each flag agreed, disagreed or partly, with a reason (table below);
   the agreed and partly-agreed corrections, the five further segments of the same kinds the page review had missed,
   and every `check` fault were corrected. The corrections went through the tool: the segment was opened again (its
   memory line deleted), the corrected text was an answer to `plan`/`apply` with the same token and number checks as
   a draft, and `model` of such a segment is `grok-4.7, labs-q922-qwen4 final pass`; `reviewed` stays `no`.
   16 segments were corrected (11 from the flags, 5 found by the sweep of the pages).
5. **Claude final pass (Claude Opus 5.5):** read all 451 segments against the English and decided each flag again. The
   raw notes of passes 2 and 3 are not in this repository, so the pass read what the table says of each flag. The
   result is in [Claude final pass](#claude-final-pass). Its corrections went through `plan` and `apply` too; `model`
   of such a segment is `grok-4.7, claude-opus-5-5 final pass`; `reviewed` stays `no`.

The pilot pages are built at the pilot's commit `1a74f4d42a` (as zh-CN, de, fr and ro). One `check` fault — a bold
section reference that did not give its translated heading — was found by `check` right after the draft and fixed
through the tool before the reviews (`model` as above).

## Result

| | before the first decisions | after the Claude final pass |
|---|---:|---:|
| Flags of passes 2 and 3 | 60 flags (1 meaning, 59 page) | 16 agreed, 1 partly, 43 disagreed |
| Changed code, link, number or structure; page errors | 1 (a section reference not matching its heading, fixed before the reviews) | **0** |
| Segments left in English | 0 | 0 |
| Glossary violations (pilot commit `1a74f4d42a`) | 0 | **0** |

The ja check at the pilot commit: 744 glossary uses, 636 with a glossary word, 108 declared another sense,
**0 violations**. Nothing is left to explain for ja. (The regenerated `check.json` also refreshes the de and fr
numbers: the glossary review of #756 merged after the ro pilot regenerated the report, so de and fr report a few
more violations than the tables of the README. That drift is older than this pilot; the sv and nl pilots note the
same.)

## Claude final pass

**Flags.** 58 of the 60 decisions stand. Two change from disagree to agree:

- P17: *刃数* is the **number** of flutes. The segment names the part of the tool that cuts, so it is *刃*.
- P18: *工具管理* is the tool management screen of a CNC control. The segment is about CamCraft's own tool library,
  so it is *工具ライブラリ*. Another segment of the same page already said *ライブラリサムネイル*.

**Corrections.** The flags missed real faults. 56 segments were corrected, 11 of them already in the flag table or its
sweep.

| Segment | Was | Now | Why |
|---|---|---|---|
| `4bafae25`, `e1c2bcf4`, `294b0ef0`, `5a35deb0`, `8f0ce782` | *ワイヤ通し穴* | *結線穴* | the page had two words for the threading hole; the first decisions called it consistent |
| `134a8cbf`, `5a35deb0` | *次の加工条件が適用されます* | *次の条件が適用されます* | rules for the drawing, not a cutting condition |
| `94bb5b58` | *インポートの仕上げを待ち* | *インポートの完了を待ち* | *仕上げ* is a finishing cut |
| `c578256a` | *ストロークを交互にします* | *進行方向を交互に変えます* | the direction of travel alternates, not the axis stroke; also *制御装置* as elsewhere |
| `51cacb10` | *工具径補正* | *ワイヤ径補正* | the tool is a wire |
| `4166ef8c`, `40dc0c75` | *刃数*, *工具管理* | *刃*, *工具ライブラリ* | P17 and P18 above |
| `35732026`, `6e541e77`, `b362be68`, `20ecf552`, `869a79f6` | *キャプチャ* | *保持* | a captured punch is held when it comes free; *キャプチャ* reads as a screen or data capture. The retained plate was *保持プレート*; it is now *残す側のプレート* (also `187069b5`) |
| `44f71002`, `046a547c`, `0e95d0d3`, `cab65056`, `8f0ce782`, `ba6aea58`, `a445a784`, `6ceb46b9`, `514ab5f0` | *…できます* | *…ことがあります* | "can" is a possibility or a risk here, not an ability: a refused safe layout, data sent to a provider |
| `35732026`, `b362be68` | *二から九* | *二つから九つ* | counting words |
| `046a547c` | *プロファイル、分離の順序* | *プロファイルと分離の順序* | the English is the sequence of the two |
| `40e6ff30`, `8f0ce782`, `cab65056`, `57c35e52` | *加工* | *ワーク* | the AgieVision work, which the rest of the page calls *ワーク* |
| `14caa2c8`, `35732026` | *スクラップ* | *廃材* | one word for the waste side; the approach sentence of `14caa2c8` was also hard to read |
| `dd74d35f`, `2175b17b` | *溝*, *空気中*, *空気テール* | *加工溝*, *空中*, *空中の延長部* | *溝* alone is also a slot; the wire runs on in the air |
| `85791cf4` | an English section name, *素材厚さ別の…* | the two headings as the page has them | a reader could not find the sections |
| `a464299f`, `1a5975db` | *役割**荒削り***, *…の要求* | *役割**rough**（荒削り）*, *…を要求する* | the value the program shows, and the form of the sister heading |
| `bda04232` | *次の起動までそれを保持します* | *次の起動でもその尺度を使います* | the app keeps the scale for the next start, not only until it |
| `dd3c71d2` | *ディレクトリ全体を公開します* | *…をまとめて書き出します* | *公開* is to make public |
| `d40cdfbd`, `eb7c2f71`, `44f58fb6`, `815a6b1c`, `0fcdb763`, `1d654797`, `bb6deb1e`, `43515523`, `a8737a61`, `448ae1b8`, `a45a6149`, `5ae587d2`, `4c013116` | word-for-word Japanese | normal Japanese | for example *旋盤の沿い矢印* to *旋盤の軸方向矢印*, *ゴールデン* to *基準ファイル* |
| `02431646`, `c578256a`, `039f4ef5`, `3584fc2f`, `4d1c6125`, `1ce23ed4`, `ec6f8f22`, `4dff1eeb`, `a265d984`, `514ab5f0`, `a445a784` | two words or spellings for one thing | one | *正式チェック*, *オリジナルの例*, *治具プレート*, *コーナー*, *サーバー* |

Seven of these segments declare a glossary term another sense: `travel`, `condition` (2), `compensation`, `finish`,
`flutes` and `tool library`.

## The threading hole (the one real argument of the pass)

The review model asked for *ねじ穴* (a threaded or tapped hole) for the wire EDM *threading hole* three times (M1,
P02, P05). The English says "a **predrilled** 2 mm threading hole": the wire is threaded through a hole that is
drilled beforehand, it is not tapped, and *ねじ穴* would tell the reader to tap it. The glossary's enforced word for
`threading` is *ねじ切り* (cutting a screw thread, TW-DEJ-2002 p. 59; FANUC-B-63944JA-2 p. 49), which is the other
sense; the draft declared the wire sense another sense wherever the check looks for it (13 segments of the agie
page for `threading`, 4 of the brother page for `thread`) and kept one family: *結線穴* (the hole),
*結線点* (the point), *結線します* (the verb). The Claude final pass brought five segments that had *ワイヤ通し穴*
to the same family. *結線* also means connecting electric wires, and no source of the glossary has the wire EDM
sense, so it is not settled; the term is proposal 1 of [ja-glossary-proposals.md](ja-glossary-proposals.md) for someone who reads Japanese. The ro (*înfilare*),
sv (*träda*) and nl (*inrijgen*) pilots made the same call for their languages.

## The 60 flags

Verdicts after the Claude final pass; "reason" is the one line of the pass that decided. The agreed and
partly-agreed ones are stored in the memory; the disagreed ones keep the draft text, unless the table above says so. The 37 vendor-fixtures entries the review model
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
| P17 | themes | `4166ef8c` | agree | *刃数* is the number of flutes; the segment names the cutting part. It becomes *（刃）*, declared another sense (Claude final pass; proposal 6). |
| P18 | themes | `40dc0c75` | agree | *工具管理* is a screen of the control, not the app's library. It becomes *工具ライブラリ*, declared another sense (Claude final pass; proposal 7). |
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
| kerf | 加工溝 | no source (proposal 2) |
| erosion (step) | 放電ステップ | no source; 放電加工 is the standard word for EDM |
| entry | アプローチ | SIEMENS-SHOPTURN-JA p. 660 (medium) |
| exit | 後退 | SIEMENS-SHOPTURN-JA p. 660 (medium) |
| insert (verb) | 挿入 | no source (the glossary's *インサート*, TW-DEJ-2002 p. 38, is the cutting insert) |
| limits (caveats) | 制約 | no source; the glossary's *制限*/*ストロークリミット* are machine limits |
| flutes (the cutting part) | 刃 | no source (proposal 6); *刃数* (SIEMENS-SHOPMILL-TM-JA p. 29, high) is their number |
| tool library (app) | 工具ライブラリ | no source (proposal 7); *工具管理* (SIEMENS-SHOPTURN-JA p. 677) is the screen of a control |
| plate | プレート | TW-DEJ-2002 p. 3 (high) |
| vise | 万力 | TW-DEJ-2002 p. 122 (high) |
| fixture | 治具 | TW-DEJ-2002 p. 38 (high) |
| pocket | ポケット | SIEMENS-SHOPMILL-TM-JA p. 70 (high) |
| face | 面 | TW-DEJ-2002 p. 1 (medium); SolidCraft locale (high) |
| dimension | 寸法 | TW-DEJ-2002 p. 63 (high) |
| occurrences | オカレンス | no source (proposal 5) |

## For the native reader

- The seven proposals of [ja-glossary-proposals.md](ja-glossary-proposals.md) are **not applied**; the rows of
  `data/glossary` stay as they are until someone who reads Japanese decides.
- *結線穴* for the wire threading hole (proposal 1) and *オカレンス* for occurrences (proposal 5) are the two words
  the pages keep that no source settles; both are consistent across the pages.
- No page was read by a native speaker; the notice on every page says so.

## Meaning check after the merge (2026-12-22)

All 451 segments were read again against the English, for changed meaning only, by a Claude agent that had no part in
the passes above. 21 segments were corrected. The ones that touch an instruction:

- Brother: set the offset to zero, or do not call an offset register. The page could be read as "do not do either", which applies the offset twice.
- MCP page: the agent must ask the user before machine or post changes (*許可を求めて*); *確認* can mean that it checks for itself.
- MCP page: allow the read of that one file only.

The corrected segments have `claude-opus-5-6 review fix` in `model`; `reviewed` stays `no`. The check now reports 0 glossary
violations. `data/glossary` is unchanged. This is not a native review.
