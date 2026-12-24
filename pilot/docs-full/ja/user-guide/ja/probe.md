> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# プローブの加工ステップ：各ポストが結果を保存する場所

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

プローブの加工ステップは、タッチプローブを部品に接触させて測定します。**Bore**モードと**Boss**（ボス）モードでは、フィーチャーの中心をXとYで測定し、さらにXとYの直径誤差も測定します。直径誤差は、測定した幅から呼び直径を引いた値で、単位はプログラムの単位（mmまたはinch）です。正の誤差はフィーチャーが呼び寸法より大きいこと、負の誤差は小さいことを意味します。

プログラムは、各値を制御装置のパラメータに保持します。テーブルには、ポストごとのパラメータ名を示します。穴またはボスでは、最初の二つのパラメータが中心のずれ（X、次にY）で、次の二つが直径誤差です。

| ポスト | 中心のずれ X, Y | 直径誤差 X, Y | 値の確認場所 |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | 値ごとに`DEBUG`行を出力、停止なし |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | 値ごとに`DEBUG`行を出力、停止なし |
| Fanuc | `#190`, `#191` | `#192`, `#193` | 測定のみの場合: `#3006`の停止でパラメータ名を表示 |
| Haas | `#190`, `#191` | `#192`, `#193` | 測定のみの場合: `#3006`の停止でパラメータ名を表示 |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | 測定のみの場合: `#3006`の停止でパラメータ名を表示 |
| Mach4 | `#190`, `#191` | `#192`, `#193` | 測定のみの場合: `#3006`の停止でパラメータ名を表示 |
| Mazak | `#190`, `#191` | `#192`, `#193` | 測定のみの場合: `M00`の前の停止コメントでパラメータ名を表示 |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | 測定のみの場合: `M0`の前の`MSG`でパラメータ名を表示 |

- Haasポストでは、最初のパラメータはポストオプション`probeResultVar`で指定します（未設定の場合は190）。直径誤差のパラメータは、ずれのパラメータの後に続きます。`probeResultVar`が500の場合、直径誤差は`#502`と`#503`です。コモン変数（`#100`-`#199`、`#500`-`#999`）の範囲外になる値や、トリップ変数に当たる値は、ポスト処理時に拒否されます。
- Fanuc系の制御装置（Fanuc、Haas、Doosan DNM、Mach4、Mazak）とSiemens 840Dは、停止を伴う場合にのみメッセージを表示します。加工ステップがワーク原点オフセットを設定する場合、プログラムは値を示すための停止をしません。制御装置の変数画面でパラメータを読み取ってください。
- 直径誤差は報告されるだけです。公差の判定は行わず、ワーク原点オフセットも工具オフセットも変更しません。
- 一方の軸のみで測定する溝または長方形では、ずれと直径誤差は一つずつです。Y方向の溝では、それらは`#190`と`#191`です。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
