+++
title = "SSS"
description = "Kısa yanıtlar ve yardımın nerede bulunacağı."
weight = 7
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## CamCraft Windows'ta başlamıyor veya bilgisayarım donuyor. Ne denemeliyim?

[Windows sorun giderme](@/guide/reference/windows-troubleshooting.md) sayfasıyla başlayın. Bu sayfa grafik arka ucu seçeneklerini, donan bir bilgisayar için yapılacak kontrolleri ve sorun bildirimine nelerin ekleneceğini açıklar. CamCraft bir ret mesajı gösterirse, mesajı [Sorun giderme](@/guide/reference/troubleshooting.md) sayfasında arayın.

## Post edilen programım çevrimiçi bir G-code görüntüleyicide yanlış görünüyor

Önce programı CamCraft'taki takım yolu görünümüyle karşılaştırın. Takım yolu görünümü doğruysa, bir post hatası bildirmeden önce görüntüleyicinizin ayarlarını kontrol edin:

- **Torna veya çap modu**: frezeleme programları için torna/çap modunu kapatın (örneğin NC Viewer'daki **Diameter Mode (Lathe)**, X değerlerini yarıya indirir ve yayları bozar).
- **Birimler**: görüntüleyicinin birimlerini (`mm` veya `inch`) post çıktınızla eşleştirin.
- **Yay merkezi modu**: `G90.1` (mutlak) veya `G91.1` (artımlı) ayarını postun verdiği çıktıyla eşleştirin.

Bu ayarları kontrol ettikten sonra program hâlâ yanlış görünüyorsa, hata bildiriminize postun adını, proje dosyasını ve post edilen G-code'u ekleyin.

<a id="support-camcraft"></a>

## CamCraft'ı destekleyin

CamCraft'ı [GitHub Sponsors](https://github.com/sponsors/NeoTech) üzerinden destekleyin veya [Ko-fi üzerinden bağış](https://ko-fi.com/camcraft) yapın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).
