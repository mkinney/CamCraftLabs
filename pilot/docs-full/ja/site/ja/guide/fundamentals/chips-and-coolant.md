+++
title = "切粉の排出とクーラント"
description = "深い切削で切粉を排出する方法と、CamCraft が書き出すクーラント設定。"
weight = 5
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**切粉は切削部から排出しなければなりません。** 深いポケットやスロットに残った切粉は、再び切削されます。その結果、刃先が発熱し、表面に傷が付き、工具が詰まることもあります。このリスクは、深さが増すほど、スロットが狭い場合（切粉の逃げ場がない）、また粘り気のある材料ほど大きくなります。

**深いポケットとスロット。** 刃長全体を一度に使わず、深さを抑えて段階的に切削します。スロットでは切粉の逃げ道が工具の溝しかないため、切削を軽くするか、切込み深さを小さくするか、刃数の少ない工具を使います。

**ペックドリル加工。** 深穴では、切粉を排出してクーラントが先端に届くように、ドリルはペックの間に途中まで、または完全に退避します。直径の数倍を超える深さの穴では、通常これが必要です。

**エア、ミスト、フラッド。** フラッドクーラントは冷却と切粉の洗い流しを行い、鋼や深い切削に適しています。ミストはより軽い供給です。エアブローは切粉を吹き飛ばし、超硬工具に断続的にクーラントがかかることによる熱衝撃を避けられるため、アルミニウムやプラスチックでよく選ばれます。工具貫通クーラントは、深穴の先端に液を供給します。

## CamCraft が行うこと

- **ペックドリル加工。** ドリル加工ステップの **Cycle** には、ドリル、タッピング、中ぐりの固定サイクルに加えて、切粉を分断する **Peck** と、ペックの間に完全に引き抜く **Deep peck (full retract)**（完全退避の深穴ペック）があります。**Peck depth** で切り込みの増分を設定します。**Dwell at bottom** は、これに対応するサイクルに適用されます。
- **Stepdown** は、ポケットと溝で各段の深さを制限します。
- **Coolant** は加工ステップごとに選択します：**Off**、**Flood**、**Mist**、**Air**、**Through tool**（工具貫通）。ポストは、その加工ステップでマシン固有のコードをオンにします。**Air** は、液体を使わずに切粉を吹き飛ばすエアブローです。エアの項目がないマシンでのエアや、工具貫通に対応していないマシンでの工具貫通クーラントのように、マシンにコードが記載されていない選択肢は、推測で書き出されることはなく、該当する選択肢の名前を示してポスト出力を阻止します。クーラントのモードはマシンファイルで宣言します。[マシンの種類](@/guide/check-and-post/machines.md)を参照してください。クーラントがエアのみのマシンでは、新しい加工ステップは **Air** で始まります。
- **既定値はマシンによって決まります。** 新しい加工ステップは、マシンファイルに既定として記載されたクーラントで始まります。Grbl、grblHAL、TinyG、Sienci AltMill のルーターでは、新しい加工ステップは **Off** で始まります。ホビー向けルーターの多くにはフラッドクーラントがなく、M8 のピンは未配線か、別の機器を駆動していることがよくあります。Flood と Mist は、それらを備えたルーター向けに引き続き選択できます。既定値が記載されていないマシンファイルでは、新しい加工ステップは **Flood** で始まり、フラッドの記載がない場合は最初のクーラントで始まります。加工ステップは保存されているクーラントを保持するため、既存のドキュメントは以前と同じようにポスト出力されます。
- **ドキュメントはマシンの独自のコピーを保持します。** この既定値が導入される前に保存されたドキュメントでは、新しい加工ステップは引き続き **Flood** で始まります。マシンの既定値を反映するには、マシン選択画面でマシンを選び直してください。

CamCraft は切粉をモデル化しないため、スロットに切粉が詰まるかどうかは判断できません。最初の切削の状態をよく確認してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
