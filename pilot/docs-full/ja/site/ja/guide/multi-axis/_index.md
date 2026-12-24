+++
title = "多軸加工"
description = "割り出しおよび同時の多軸加工：それぞれの種類でCamCraftが行うこと、設定方法、チェックされる内容。"
sort_by = "weight"
weight = 5
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

多軸加工は、三つの直線軸に回転軸を加えます。この章では、四種類の多軸加工、それぞれでCamCraftが行うこと、ユーザーが設定する内容、プログラムをポスト出力する前にCamCraftがチェックする内容を説明します。`main` 上のプログラムについて記述し、まだ存在しない機能についてはその旨を明記します。

| 種類 | 回転軸 | CamCraftでの呼び方 | ページ |
|---|---|---|---|
| 4軸割り出し（3+1） | 一つの回転軸が固定角度まで回り、その後3軸で切削 | A角度のみの傾斜平面（3+2） | [割り出し加工](@/guide/multi-axis/indexed.md) |
| 5軸割り出し（3+2） | 二つの回転軸が固定の向きを保持し、その後3軸で切削 | AとBによる傾斜平面（3+2） | [割り出し加工](@/guide/multi-axis/indexed.md) |
| 4軸連続 | 一つの回転軸が切削中に回る | Rotary Contour、Rotary Parallel、Rotary Offset、Rotary Flow、Rotary Guided | [4軸連続加工](@/guide/multi-axis/continuous-4-axis.md) |
| 5軸同時 | すべての軸が同時に動く | 5-Axis Contour、5-Axis Parallel、Swarf、Advanced Swarf、5-Axis Flow、Multi-Axis Rough、Multi-Axis Contour、Multi-Axis Deburr | [5軸同時加工](@/guide/multi-axis/simultaneous-5-axis.md) |

最初に[機械、キネマティクス、TCP](@/guide/multi-axis/machines-and-tcp.md)をお読みください。どの機械ファイルをマウントするかで何が許可されるかが決まり、どのポストを選ぶかで傾斜した移動がそもそも出力されるかが決まります。[チェック](@/guide/multi-axis/checks.md)の一覧には、何が拒否され、何が警告にとどまるかが示されています。

## 回転軸を備えた付属の機械

`assets/machines/` にある機械ファイルのうち、六つが回転軸を指定しています。その他の付属の機械はすべて3軸（または旋盤）です。

| 機械ファイル | 回転軸 | 備考 |
|---|---|---|
| `doosan-dnm.mch`（Doosan DNM 5700 + 回転テーブル） | X軸まわりのA、ストロークは -360000 から 360000 度、`nose_to_axis` なし | テーブル型のAです。`doosan-dnm.cps` と組み合わせます。カタログには主軸端から軸までの数値がないため、段取りが独自の値（`SetSetupNoseToAxis`）を指定するまで、すべての加工ステップが拒否されます。通常の3軸機は `doosan-dnm-3axis.mch`（Doosan DNM 5700）です。 |
| `tormach-770mx-microarc4.mch`（Tormach 770MX + microARC 4） | X軸まわりのA、Aのストローク制限の指定なし、`nose_to_axis` は 10.6 インチ | テーブル型のAです。`tormach.cps` と組み合わせます。このポストはAを割り出し、加工ステップ内で回転するA（`G93`）も出力します。ファイルにはAの速度として毎分 360 度が指定されています。 |
| `haas-vf2-hrt210.mch`（Haas VF-2 + HRT210） | X軸まわりのA（`table_rh`）、Aのストローク制限の指定なし、`nose_to_axis` は 457.6 mm | テーブル型のAです。`haas.cps` と組み合わせます。このポストはAを割り出し、加工ステップ内で回転するA（`G93`）も出力します。ファイルにはAの速度として毎分 4500 度が指定されています。通常の3軸機は `haas-vf2.mch`（Haas VF-2）です。 |
| `tilthead.mch`（傾斜ヘッド5軸） | X軸まわりのAとY軸まわりのB、それぞれ -120 から 120 度、ヘッドを搭載 | ヘッド・ヘッド型の傾斜。このセットの中の5軸機です。 |
| `ac-trunnion-mach4.mch`（ACトラニオン5軸（Mach4、例）） | X軸まわりのA（-120 から 30 度）がZ軸まわりのC（-720 から 720 度）を搭載 | `mach4.cps` 用のテーブル・テーブル型トラニオンで、工具先端点制御はありません。これは例です。数値はすべて架空のものなので、ストローク、Aの旋回中心、Cのオフセットは、お使いの機械の実測値に置き換えてください。 |
| `millturn.mch`（複合加工5軸） | Z軸まわりのC、-360 から 360 度 | ミルターン（回転工具付き）。C軸は何も傾斜させません。 |

お使いの機械ファイルに回転軸を追加するには、[`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)に従ってください。回転軸の部分に、その `axis` の向き、度単位の `travel`、そして（ワークを回すテーブルの場合は）`nose_to_axis` を指定します。

## 関連ページ

- Tormach 770MXと microARC 4 で、モデルからポスト出力したプログラムまでを行う割り出し加工の一連の例は、[はじめての4軸部品](@/guide/getting-started/first-4axis-part.md)にあります。
- 同じ機械で、モデルからポスト出力したプログラムと空切削（エアカット）までを行う連続加工の例は、[はじめての4軸連続プログラム](@/guide/getting-started/first-continuous-4axis-part.md)にあります。
- 多軸の加工ステップごとのリファレンスは、[多軸の加工ステップ](@/guide/multi-axis/operations-multiaxis.md)にあります。
- 各機械タイプが段取りと加工ステップにとって何を意味するかは、[機械タイプ](@/guide/check-and-post/machines.md)にあります。
- ポストが拒否された場合は、[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
