<!-- provenance: glossary changes proposed by the Japanese final pass (CamCraftLabs#922); our own text. -->
# Japanese: proposed glossary changes (not applied)

The final pass of the Japanese pilot ([ja-final-pass.md](ja-final-pass.md)) found glossary rows that do not fit
Japanese in these pages. **None of them is applied**: `data/glossary` is unchanged. Someone who reads Japanese decides
each one; until then, the pages work around them as the "Now in the pages" column says.

| # | Term | Now in the glossary | Proposed | Why | Now in the pages |
|---:|---|---|---|---|---|
| 1 | `threading` | ねじ切り (high, for the screw-thread sense) | add the wire EDM sense: a word for threading the wire through its start hole — candidates a native reader may prefer: ワイヤ導入（穴）, 絲引入け穴, or keep the draft's 結線 | *ねじ切り* is cutting a screw thread. In wire EDM the wire is threaded through a **predrilled** start hole; the review model asked for *ねじ穴* (a tapped hole) three times, which would tell the reader to tap it. The ro (*înfilare*), sv (*träda*) and nl (*inrijgen*) pilots made the same call. The draft's *結線* properly means connecting wires, so it is not settled either. | *結線穴*, *結線点*, *結線します* (14 uses, `threading`/`thread` declared another sense) |
| 2 | `kerf` | no row (the book pass found none) | add a row for the slot the wire cuts: 溝 or 切削線溝, with a book or manual source | The draft wrote *カーフ*, a transliteration no Japanese machining word uses (it reads "calf"). Every other pilot language uses a cut-or-slit word (zh 割缝, de Schnittfuge, fr saignée, ro tăietura); the pages now say *溝*. | *溝* (1 segment; no violation either way, the term has no row) |
| 3 | `tool` | 工具 (high and medium, for both senses; the meaning even says "also: a software command or tool") | split the software sense: *ツール* (or 関数) for an MCP or software tool; *工具* stays for the cutting tool | An MCP tool is a command of a server. *工具* is a cutting or hand tool; on the MCP page it reads as hardware. The ro pilot split its row the same way (*instrument* for the software sense). | *ツール* on the MCP page (9 segments, declared another sense); *工具* for the cutting tool elsewhere |
| 4 | `control` | 制御装置 (medium), 制御器 (hint) — the machine or CNC unit | add the app sense: *コントロール* for a control of the app (a button, field or hint); *制御装置* stays for the CNC unit | The themes page and the MCP and fixture pages have "controls" and a "control hint" of the app, not of the machine; *制御装置* there reads as the CNC unit. The pages now say *コントロール*/*操作*, declared another sense. | *コントロール*, *操作ヒント* (4 segments, declared another sense); *制御装置* for the machine (37 uses) |
| 5 | `occurrences` (STEP assemblies) | no row | a row if a native reader wants one: 配置 collides with "placements" in the same sentence, so a distinct word (オカレンス, or 出現インスタンス) may be right | The review model asked for *配置*, but the same segment says "assembly placements" → *配置*; two English words must not share one Japanese word. The pages keep *オカレンス* (1 segment). | *オカレンス* (1 segment) |

Also for the tool, not the glossary: the review model asked for *刃数* to become *刃* or *切削刃* (P17) and for
*工具管理* to become *工具ライブラリ* (P18). Both stay: the glossary enforces flutes→*刃数* (high, two Siemens
manuals) and tool library→*工具管理* (SIEMENS-SHOPTURN-JA p. 677), and the check compares words, not senses.
