+++
title = "Çok eksenli"
description = "İndeksli ve eş zamanlı çok eksenli işleme: CamCraft her tür için ne yapar, nasıl kurulur ve neler denetlenir."
sort_by = "weight"
weight = 5
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Çok eksenli işleme, üç doğrusal eksene döner eksenler ekler. Bu bölüm dört çok eksenli işleme türünü, CamCraft'in her biri için ne yaptığını, sizin neyi kurduğunuzu ve bir program post edilmeden önce CamCraft'in neyi denetlediğini anlatır. `main` üzerindeki programı açıklar ve bir özelliğin henüz bulunmadığı yerleri açıkça söyler.

| Tür | Döner eksenler | CamCraft'teki adı | Sayfa |
|---|---|---|---|
| 4 eksen indeksli (3+1) | Tek bir döner eksen sabit bir açıya döner, ardından 3 eksenli kesim yapılır | Yalnızca A açısıyla eğik bir düzlem (3+2) | [İndeksli işleme](@/guide/multi-axis/indexed.md) |
| 5 eksen indeksli (3+2) | İki döner eksen sabit bir yönelimi tutar, ardından 3 eksenli kesim yapılır | A ve B ile eğik bir düzlem (3+2) | [İndeksli işleme](@/guide/multi-axis/indexed.md) |
| 4 eksen sürekli | Tek bir döner eksen kesim sırasında döner | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md) |
| 5 eksen eş zamanlı | Tüm eksenler birlikte hareket eder | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Eş zamanlı 5 eksen](@/guide/multi-axis/simultaneous-5-axis.md) |

Önce [Tezgahlar, kinematik ve TCP](@/guide/multi-axis/machines-and-tcp.md) sayfasını okuyun: hangi işlemlere izin verildiğini bağladığınız tezgah dosyası belirler, eğik hareketlerin post edilip edilmeyeceğini ise seçtiğiniz post işlemci belirler. [Denetimler](@/guide/multi-axis/checks.md) listesi neyin reddedildiğini ve neyin yalnızca uyarı verdiğini belirtir.

## Döner eksenle birlikte gelen tezgahlar

`assets/machines/` içindeki tezgah dosyalarının altısı bir döner eksen belirtir. Birlikte gelen diğer tüm tezgahlar 3 eksenlidir (veya tornadır).

| Tezgah dosyası | Döner eksenler | Notlar |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + döner tabla) | X etrafında A, hareket mesafesi -360000 ile 360000 derece arası, `nose_to_axis` yok | A bir tabladır. `doosan-dnm.cps` ile eşleşir. Katalog burun-eksen değeri vermez; bu nedenle kurulum kendi değerini belirtene kadar (`SetSetupNoseToAxis`) her operasyon reddedilir. Sade 3 eksenli tezgah `doosan-dnm-3axis.mch` dosyasıdır (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | X etrafında A, belirtilmiş A hareket sınırı yok, `nose_to_axis` 10.6 inç | A bir tabladır. `tormach.cps` ile eşleşir; bu post işlemci A eksenini indeksler ve bir operasyonun içinde dönen A hareketini de post eder (`G93`). Dosya, A için dakikada 360 derecelik bir hız belirtir. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | X etrafında A (`table_rh`), belirtilmiş A hareket sınırı yok, `nose_to_axis` 457.6 mm | A bir tabladır. `haas.cps` ile eşleşir; bu post işlemci A eksenini indeksler ve bir operasyonun içinde dönen A hareketini de post eder (`G93`). Dosya, A için dakikada 4500 derecelik bir hız belirtir. Sade 3 eksenli tezgah `haas-vf2.mch` dosyasıdır (Haas VF-2). |
| `tilthead.mch` (Eğilebilir kafalı 5 eksen) | X etrafında A ve Y etrafında B, her biri -120 ile 120 derece arası, kafayı taşır | Kafa-kafa eğme. Gruptaki 5 eksenli tezgah. |
| `ac-trunnion-mach4.mch` (AC beşikli 5 eksen (Mach4, örnek)) | X etrafında A, -120 ile 30 derece arası; Z etrafında C'yi taşır, -720 ile 720 derece arası | `mach4.cps` için tabla-tabla beşik (trunnion); alet ucu kontrolü yoktur. Bu bir örnektir: tüm sayılar uydurmadır, bu nedenle hareket mesafelerini, A pivotunu ve C ofsetini tezgahınızın ölçülen değerleriyle değiştirin. |
| `millturn.mch` (Çok görevli 5 eksen) | Z etrafında C, -360 ile 360 derece arası | Frezeli tornalama (tahrikli takımlar); C ekseni hiçbir şeyi eğmez. |

Kendi tezgah dosyanıza bir döner eksen eklemek için [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) belgesini izleyin: döner bileşeni `axis` yönüyle, derece cinsinden `travel` değeriyle ve (iş parçasını döndüren bir tabla için) `nose_to_axis` değeriyle belirtin.

## İlgili sayfalar

- Tormach 770MX ve microARC 4 üzerinde, modelden post edilmiş programa kadar eksiksiz bir indeksli iş [İlk 4 eksenli parçanız](@/guide/getting-started/first-4axis-part.md) sayfasındadır.
- Aynı tezgahta, modelden post edilmiş programa ve bir boş kesime kadar sürekli işlemeli bir iş [İlk sürekli 4 eksenli programınız](@/guide/getting-started/first-continuous-4axis-part.md) sayfasındadır.
- Çok eksenli operasyonların operasyon bazındaki başvuru bilgileri [Çok eksenli operasyonlar](@/guide/multi-axis/operations-multiaxis.md) sayfasındadır.
- Her tezgah tipinin kurulumlar ve operasyonlar için ne anlama geldiği [Tezgah tipleri](@/guide/check-and-post/machines.md) sayfasındadır.
- Bir post işlemi reddedilirse [Bir reddi okumak](@/guide/reference/refusals.md) sayfasına bakın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).
