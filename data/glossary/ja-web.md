<!-- provenance: result of the web check of the doubtful Japanese words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Japanese

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/ja.md](questions/ja.md)
(25 cards).

| Terms looked up | 78 |
|---|---|
| have a word from two publishers (`high`) | 24 |
| from one publisher (`medium`) | 24 |
| only a translated page, a near sense or a weak page (`low`) | 28 |
| nothing found | 2 |
| pages and documents cited | 124 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 89 | axis | 回転軸 | FANUC-B-63944JA PDF p. 121 | high | 軸 |
| 144 | core | 中子 | TW-DEJ-2002 p. 74 | medium | コア |

Both readers think that these words are wrong too, but the rows stay as they are:

- surface, *表面*: no other word with two publishers
- exit, *後退*: no other word with two publishers
- speeds and feeds, *切削速度*: no other word with two publishers
- surface speed, *周速一定制御*: no other word with two publishers

## Rows lowered after the review of the first head

The review of #1266 found two more words that are a near sense and would be the only word that the check accepts.
They are `low` now, with the reason in their note (CamCraftLabs#1244); the rule is in `1244-web-check.md`.

| Rank | Term | Word | Source | Was |
|---|---|---|---|---|
| 63 | cusp | カスプハイト | JA-NS-TOOL-2 p. 872 | medium |
| 92 | skim | セカンドカット | JA-KUMAMOTO-PCT PDF p. 2 | medium |

Every new word is in `ja-web.tsv`.

## The hints of the second model

49 hints: 11 right, 34 partly right, 3 wrong, 1 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Wrong*: the pages use our word. *Open*: no usable page.
The verdict is that of the second reader; where the first one saw it in another way, the last column says so.

### Wrong: the hint, not our word

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| shut-off | 食い切り | 押し切り (low), 押し切り面 (low), 食い切り (low) | The hint is wrong: モリヨシ技研 and 角一化成 both define 食い切り as mating faces in an injection mold, not as a pinch-off. It is only the sliding kind, though; the flat kind is 押し切り, so the glossary word covers half of the meaning. 突き切り and すり合わせ were not met. |
| junction | 接合部 | 交差する部分 (medium), 付け根 (low), 接合部 (low) | The hint's reason is contradicted: 府中プラ writes 接合部 for the place where a boss joins the wall of one molded part. It occurs once there, against three uses of 付け根, and PlaBase says 交差する部分, so 接合部 is possible but not the strongest word. |
| micro-joint | ミクロジョイント | ミクロジョイント (high), マイクロジョイント (medium) | The hint is wrong that shops universally say マイクロジョイント: モノト and 髙橋金属 both write ミクロジョイント for exactly this link. マイクロジョイント is also in use, on a laser machine seller's blog, so both can stand. |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| control | 制御器 | NC装置 (high), 数値制御装置 (medium), 制御装置 (low) | Not met on any page opened, and no page calls it wrong. Pages for the CNC unit use NC装置, 数値制御装置 and 制御装置, so 制御装置 or NC装置 should lead. |
| clearance | 隙間 | クリアランスエリア (low), クリアランス点 (low), 安全な高さ (low), 安全高さ (low) | Not met in this sense, and no page rules it out. The manual has 安全高さ for clearance height; other pages have クリアランス in compounds. Our own note gives 隙間 only as mechanical play. |
| bar | 棒 | 棒 (medium), 棒材 (high) | The hint goes too far: Citizen's lathe page writes 長い棒（例えば3ｍ）の材料 and 棒をつかみ替え for bar work, so 棒 is a row of its own (medium, the same section as 棒材). As the name of the stock, both lathe pages use 棒材. |
| flank | 歯面 | フランク摩耗 (low), 歯面 (low), 逃げ面 (low) | Right for the side of a gear tooth, as the TNC7 manual uses it. For a cutting edge the tool maker's page uses 逃げ面, so 歯面 does not cover the whole meaning. |
| shell | 殻 | シェル (high) | Neither CAD page has 殻; both use only シェル for the feature. That does not prove 殻 wrong, but シェル should stand alone for this meaning. 肉抜き was not met either. |
| ramp | 揺動切り込み | ランピング加工 (low), ランピング角 (low), ランプ (low), 傾斜 (low) | Not met on the pages opened. By our own note it is the back-and-forth ramped plunge, one kind of ramp. Pages opened use ランプ, ランピング and 傾斜; 斜め切り込み was not met as a term. |
| pierce | 穴抜き | ピアシング (high), ピアス (medium) | Not met on the pages opened, and none rules it out. Amada names the start hole ピアシング or ピアス; our own note ties 穴抜き to press work, so it should not lead for laser or plasma. |
| operation | 加工ステップ | 工程 (medium), 加工ステップ (low), 加工工程 (low) | 加工ステップ is real in the HEIDENHAIN manual (PDF p. 443), but it is a translation and means partial steps inside one cycle. C&G SYSTEMS uses 工程 for the CAM step, so 工程 is better supported; nothing read shows 加工ステップ to be wrong. オペレーション was not met in this sense. |
| cut | 切り取り | 切り取る (low), 切削 (low), 切削加工 (low) | The noun 切り取り was not met. The Kyoto paper uses the verb 切り取る in machining, so the hint is too strict there, but it means cutting a part out of a plate, not one cut. HEIDENHAIN has 各切削後 for 'after every cut', which supports 切削. (First reader: right.) |
| gouge | 切り込み過ぎ | 過切削 (medium), 食い込み (medium) | 切り込み過ぎ was not met on any page opened, so nothing read shows it to be wrong. The pages use 食い込み (牧野フライス) and 過切削 (UEL) for this meaning, so both are better supported. |
| feature | 形体 | フィーチャー (high), フィーチャ (low) | 形体 was not met on any page opened, so its GD&T sense could not be checked here. All three CAD pages use フィーチャー or フィーチャ for the modelling step. |
| solid | 中実 | ソリッドボディ (medium), ソリッド (low), ソリッドモデル (low) | The pages read define the CAD body as ソリッド and none of them has 中実; nothing read shows that 中実 is wrong. |
| vise | 万力 | マシンバイス (high), バイス (medium), 万力 (low) | The native pages say バイス or マシンバイス and one sets 万力 apart as the DIY tool, but the TNC7 manual (a translation) uses 万力 for the vise in the machine, so 'always' is too strong. |
| limits | 制限 | ソフトウェアストロークリミット (low), 移動限界 (low) | The pages read use ストロークリミット, 移動限界 and ソフトリミット; bare 制限 was not met in this sense, which does not prove it wrong. |
| op | 加工ステップ | 工程 (high), 加工工程 (medium) | Three CAM makers' pages say 工程 or 加工工程. The TNC7 manual uses 加工ステップ, matching 'machining step' in English, so the word exists but for a step. オペレーション was not on the pages checked for it. |
| trace | 倣い削り | カーブ切削 (medium), カーブ加工 (medium) | The CG CAM-TOOL page lists 倣い and カーブ加工 as different modes, which speaks for the hint, but 倣い削り itself was not met. トレース was seen only for a path display and a CAD curve. |
| engagement | 噛合い | 介入角度 (low), 圧力角 (low), 接触弧長さ (low) | The TNC7 manual says 工具がかみ合っている for an engaged tool, so the word is not only for gears; it shows a state, not an amount. The noun 噛合い was not met. |
| teeth | 歯 | 切れ刃 (medium), 刃 (low), 歯 (low) | For tool edges the pages use 刃 or 切れ刃, as the hint says; but the meaning also includes gear teeth, and for those 歯 is right. Both words are needed. |
| tool library | 工具管理 | 工具ライブラリ (high), 工具データベース (low) | CAM pages say 工具ライブラリ, and WinTool keeps it apart from 工具管理. But 工具管理 in the TNC7 manual is the view that lists all tool definitions, so it is near and not only stock and tool life. (First reader: right.) |
| chord | 弦長 | 弦 (low), 弦誤差 (low) | The page on arc splitting calls the segment 弦; 弦長 was not met, so nothing read shows how it is used. |
| tooth | 歯 | 刃 (high), 歯 (low) | A cutter tooth is 刃 on every page read, as the hint says; for the gear tooth, which is part of the meaning, 歯 is right. |
| spot drill | スポットドリリング | スポットドリル (low) | The dealer's page calls the tool NCスポットドリル and the operation モミツケ加工; スポットドリリング was not met. |
| dowel | ダボ | ダウエルピン (medium), ノックピン (medium), 平行ピン (low) | The pin maker uses ダウエルピン and ノックピン and not ダボ; a private designer's blog gives ダボピン as an everyday name of the same pin, which speaks against the hint. Bare ダボ was not met. |
| start point | 出発点 | 始点 (low), 輪郭開始点 (low) | The start of tool movement is 始点 on all pages read. 出発点 stands in the TNC7 cycles manual (PDF p. 435) for the surface from which the infeed is calculated, so it is not a toolpath start there, but 'never used' was not shown. |
| controller | 制御器 | NC装置 (medium), 数値制御装置 (medium), 制御装置 (medium, ja-vendor-2.tsv), コントローラ (low) | 制御器 was not met on any page opened, nor in the four HEIDENHAIN manuals, so nothing read shows that it is wrong. The pages use 数値制御装置, NC装置 and コントローラ, which are better supported. After the review of the first head, controller also has 制御装置 from the Siemens manual (the row that control has); コントローラ stays a hint until #1310 decides it. |
| grooving | 溝切 | 溝入れ (medium), 溝入れ加工 (medium), 溝加工 (medium), 溝切り (low) | 溝入れ, 溝入れ加工 and 溝加工 are the words on the native pages. The HEIDENHAIN manual (a translation) uses 溝切り for the turning recess and once 溝切工具幅 for the recessing tool width, so the stem does occur in turning; bare 溝切 as a noun was not met. |
| grooving | 溝削り | 溝入れ (medium), 溝入れ加工 (medium), 溝加工 (medium), 溝切り (low) | The hint's reason does not hold fully: the HEIDENHAIN setup manual, PDF p. 463, has 溝削り工具 and 溝削りバイト for the recessing tool in the turning tool table. That is a translation, and no native page read uses 溝削り, so 溝入れ is better supported. |
| boring bar | 中ぐり棒 | ボーリングバー (high) | 中ぐり棒 was not met on any page opened, which does not prove it wrong or archaic. The two native pages and the HEIDENHAIN manual all use ボーリングバー; 中ぐり occurs only for the operation. |
| side action | サイドアクション | スライドコア (high), スライド機構 (low) | サイドアクション is not on either mold page opened, and both say スライドコア. Nothing read shows it to be wrong, but スライドコア is clearly better supported. |
| sink mark | ひけマーク | ヒケ (high) | キーエンス and PlaBase use ヒケ (PlaBase once ひけ), and キーエンス equates ヒケ with 'sink mark'. ひけマーク was not met, which does not prove it wrong; ヒケ alone is enough. |
| pour spout | 注ぎ口 | 湯口 (medium), 受け口 (low), 注ぎ口 (low) | A resin hobby blog uses 注ぎ口 for the pouring-in opening of a silicone mold, against the hint's reason, but it is a weak source. The foundry page defines 湯口 for this, and a hobby site uses 湯口 for resin too, so 湯口 is better supported. 注湯口 and 注入口 were not met. (First reader: wrong.) |
| flood coolant | 大量給油 | フラッディング (medium), フラッド供給 (medium) | 大量給油 was not met. 淀川金属 has フラッド供給（大量供給） and 長谷川加工所 has フラッディング, explained as 大量にかけ流す, so the idea of 大量 is right but 給油 is unsupported. フラッドクーラント was not met either. |
| control dialect | 制御装置の方言 | 方言 (low) | 方言 was met only in ISO 方言, the name of a G-code mode on Siemens controls. That supports 方言 for a variant of the code, but nothing read shows 制御装置の方言 to be wrong. NC仕様 and Gコードの方言 were not met. |
| slug | スラグ | スクラップ (medium), スラグ (low), 抜きカス (low) | コニック uses スラグ for the punched slug, so it is a real word for a slug in punching. For laser cutting the pages say スクラップ, and none of them uses スラグ in either sense, so the confusion with slag could not be checked here. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| axis | 回転軸 | 軸 (high), 直線軸 (low) | The hint is right: DMG森精機 sets 回転軸 (rotary) against 直線軸 (linear), and ブラザー uses 軸 for X, Y, Z and 回転軸 only for the two rotary axes. 回転軸 fits only a rotary axis; 軸 is the general word. |
| lead-out | 後退 | リードアウト (low), 退避 (low) | In the HEIDENHAIN manual 後退 is the straight retract along the tool axis (M140, PDF p. 585), while the smooth departure from the contour is 退避 (PDF p. 257). リードアウト was met only for laser cutting; 退出 was not met. (First reader: partly.) |
| surface | 表面 | サーフェス (low), 曲面 (low) | On HEIDENHAIN PDF p. 107 表面 is the physical top of the workpiece. For CAD geometry the pages use サーフェス or 面 (大塚商会) and 曲面 (C&G SYSTEMS). |
| core | 中子 | コア (high) | The foundry page defines 中子 as a sand core for hollows in castings; both mould pages call the mould half コア. |
| exit | 後退 | 退避 (low) | In the TNC7 manual 後退 is the retraction along the tool axis; leaving the contour is 退避. The proposed 退出 and リードアウト were not seen. |
| speeds and feeds | 切削速度 | 切削データ (low), 切削条件 (low) | The page defines 切削速度 as the distance the edge goes per minute and lists 回転数 and 送り量 separately; the set of values is 切削条件. |
| surface speed | 周速一定制御 | 切削速度 (low), 周速 (low) | The hint is right: サーフ・エンジニアリング and CNC自動旋盤ナビ both describe 周速一定制御 as an NC function (G96) that holds the speed constant. The speed itself is 切削速度 or 周速. |
| insert grade | 超硬合金 | インサート材種 (medium), 材種 (medium) | The hint is right: Sharing FACTORY defines 超硬合金 as the tungsten carbide and cobalt material and uses 材種 for the grade; 京セラ uses インサート材種. |
| countersink | 皿頭 | 皿ざぐり (medium), 皿もみ (medium), 皿穴 (medium) | The hint is right: アマダ and ねじの山崎 both use 皿頭 for the head of the screw. The recess is 皿穴, 皿もみ or 皿ざぐり. |
| sprue plate | ランナーストリッパープレート | 固定側取付板 (low) | The hint is right: 府中プラ describes it as the intermediate plate that separates the runner, and 北野化成 lists it apart from 固定側取付板. 固定側取付板 is the likelier plate, but no page read says that it holds the nozzle seat and sprue. スプループレート was not met. |
| bend allowance | 曲げ代 | 伸び代 (medium), ベンドアローワンス (low) | The only native page with the word, 厚板プレス工業, defines 曲げ代 as extra material beyond the finished length, not the bend length; the page that uses it for BA looks machine-translated. The native pages say 伸び代 or ベンドアローワンス. The hint's own reason (minimum flange) and its words 曲げ許容値 and 曲げ部展開長 were not met. (First reader: partly.) |

### Open

overburn (*オーバーバーン*).

## Texts of the guides to redo

None: no segment of the translated guides has a word that both readers call wrong and a better one with a source.

## Nothing found

skin, overburn.

These terms have no row: no usable page, or only a word that the page uses in another sense. A word can still exist.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- Rows that are `low` because the word is narrower than the term, or one spelling of it, and would be the only word that the
  check accepts: tab *固定用タブ* (the bare word would be an error).
- No row rests on a site that refuses automated readers. The robots.txt files were compared after the reading: some pages of
  such sites had been opened by then. Their claims were removed, and the sites are named below.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second
  publisher beside a page written in the language. This holds for the free HEIDENHAIN and RÖHM manuals too, which were read
  beside their English editions.
- Claims of the first reader without a row, because the second one did not find the word there or could not open the page: 0.
- Left out: `kanto-seimitsu.jp`, *「削る」のをやめた時、本当の平面が姿を現す。平面研削の極意『スパークアウト（ゼロカット）』と1ミクロンの真実*: possible signs of machine writing: one-line dramatic paragraphs, the same point repeated in each section, 研削 and 研磨 mixed; not proven.
- Left out: `machinetools.muratec.net`, *#16 旋盤における送り速度の基礎と重要性*: Possible sign of machine writing: one garbled sentence, 刃先の摩耗が進既にしやすく, and much generic filler.
- Left out: `mcweb.nagaokaut.ac.jp`, *長岡技術科学大学 工作センター (フライス盤のページ)*: robots.txt refuses automated reading.
- Left out: `note.com`, *【デジタルものづくりレシピ】CNCルーターで写真立てを作ってみよう*: put online by a third party, or a site for anybody's posts.
- Left out: `patents.google.com`, *レーザ切断方法*: a third party put the text online.
- Left out: `taroimo-lifestyle.com`, *【FANUC】ソフトリミットのパラメータ設定と応用方法*: robots.txt refuses automated reading.
- Left out: `www.tenral.com`, *板金曲げ加工：基礎、種類、曲げ半径の計算*: Shows signs of machine translation: broken date '01XNUMX月01/01/2025', 木目 for grain direction, 学校区概要 in the menu; the publisher is a company in Foshan, China.
- The pages of the dealer CAMCRAFT and of the maker C&G SYSTEMS are about the same product (CAM-TOOL). They count as one publisher.
