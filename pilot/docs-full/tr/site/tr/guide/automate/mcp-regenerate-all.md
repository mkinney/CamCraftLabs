+++
title = "Bir ajandan tümünü yeniden üretme"
description = "Programın tüm alet yollarını MCP üzerinden, tek bir geri alma adımı olarak yeniden oluşturun."
weight = 4
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

[MCP sunucusuna](@/guide/automate/mcp.md) bağlı bir ajan, uygulamadaki **Regenerate all** gibi programın tamamını yeniden oluşturabilir:

```
generate { "all": true }
```

- Programdaki her operasyon, güncel olsun olmasın, program sırasıyla yeniden üretilir.
- Çağrının tamamı tek bir geri alma adımıdır: tek bir `undo` önceki tüm sonuçları geri getirir.
- Reddedilen bir operasyon çağrıyı durdurmaz. Hata, reddedilen her operasyonu ayrı bir satırda adıyla belirtir, ardından üretilen operasyonlarla birlikte `generated: A, B` verir.
- `all`, `name` ile birlikte verilemez. `all: false`, zaten güncel olan operasyonları atlayan yalın `generate` ile aynıdır.

**Headless** modunda (`camcraft-cli mcp`) çağrı, arka plan işçisinde (worker) her seferinde bir operasyon olarak çalışır ve sonuncusu bitene kadar hiçbir şey yazmaz:

- Çağrı için gönderilen bir `notifications/cancelled`, belgeyi olduğu gibi bırakır.
- Çağrı çalışırken yapılan bir düzenleme veya geri alma, çağrının tamamını iptal eder (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Çağrı çalışırken ikinci bir `generate` reddedilir.

Bağlı modda (`--connect`) çağrı senkron olarak çalışır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).
