+++
title = "ポストと機械の癖"
description = "開始ブロック、単位、工具先端点の出力、および新しい機械での最初のプログラムの確認。"
weight = 8
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**ポストは方言です。** 同じ工具経路でも、制御装置が違えば書き方が異なります。工具交換の呼び出し方、固定サイクルの書き方、制御装置が一行に受け付けるワードなどです。

**安全な開始ブロック。** プログラムは、直前のプログラムが残した状態に依存すべきではありません。最初のブロックでは、モードを明示的に指定します。アブソリュート指令 (G90)、工具径補正キャンセル (G40)、工具長補正キャンセル (G49)、固定サイクルキャンセル (G80)、ワーク原点オフセット（G54 とその関連コード）、平面です。その後に、工具交換と工具長補正を指定します。

**インチかミリメートルか。** 直前のプログラムでインチのままになった制御装置は、ミリメートルの数値をインチとして読み取り、25 倍の誤差になります。単位は、RS-274 に従い、すべての移動より前の単独のブロックで、G20（インチ）または G21（ミリメートル）により指定します。

**工具先端点制御 (TCP) の有無。** 傾斜軸を持つ機械では、軸が傾斜する間、制御装置が工具先端をプログラムされた点に保持する方法（TCP。RTCP や TCPM とも呼ばれ、G43.4 などのワードを使用）と、プログラムを軸の位置で記述する方法があります。三軸の機械には、このどちらもありません。

**新しい機械の最初のプログラム。** まず空切削をします。単位、ワーク原点オフセットと工具長の数値が機械に登録された値と合っているか、主軸の回転方向、工具交換の動作を確認します。その後、[プログラムの実証](@/guide/fundamentals/proving-out.md)に進みます。

## CamCraft が行うこと

- **内蔵ポスト**はスクリプトです。例として、Fanuc、Haas、Siemens 840D、Heidenhain、Mazak、Tormach PathPilot、Makera Carvera、Fanuc Lathe があります。独自のポストを読み込むこともできます。ポストと機械は段取りで選択します。[段取り](@/guide/set-up/setups.md)と[機械の種類](@/guide/check-and-post/machines.md)を参照してください。
- **開始ブロック。** Fanuc 系のポストは、各加工ステップで、アブソリュート指令、ワーク原点オフセット、工具径補正キャンセル、工具長補正キャンセル、固定サイクルキャンセルを出力し、その後に工具交換と工具長補正を出力します。Fanuc と Haas の両ポストは、XY 平面を指定します。
- **単位。** ドキュメントの **Program units** 設定で、表示とポスト出力されるプログラムの単位をミリメートルかインチから選びます。機械ファイルで選ぶものではありません。Fanuc と Haas のポストは、すべての移動より前の単独のブロックで、G21（ミリメートル）または G20（インチ）を出力します。Carvera のポストは、ファームウェアがミリメートルしか受け付けないため、インチのドキュメントを拒否します。最初のブロックが、制御装置が想定する単位と合っているか確認してください。
- **傾斜出力。** Fanuc のポストは、工具経路が工具を傾斜させる場合に、工具先端点モード (G43.4) を有効にします。中間ストリームの仕様では、機械を傾斜なしの角物加工に保つポストは、傾斜したレコードを別の意味に解釈し直すのではなく、拒否することになっています（[ストリーム仕様](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)）。[機械の種類](@/guide/check-and-post/machines.md)と[多軸の加工ステップ](@/guide/multi-axis/operations-multiaxis.md)を参照してください。
- **機械ファイル**には、事実（軸のストローク、主軸回転数の範囲、工具交換装置、リジッドタッピング、クーラントのコード）を記述し、プログラムは記述された事実と照合されます。機械ファイルは、実際の機械が安全であることを保証するものではありません。その数値を取扱説明書と照合してください。新しい機械の記述方法は、[機械の導入ガイド](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)で説明しています。

ポスト出力は、常に下書きの段階のものです。最初のプログラムは、実行する前に、制御装置の取扱説明書と照らし合わせて一行ずつ読んでください。[ポスト処理](@/guide/check-and-post/posting.md)を参照してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
