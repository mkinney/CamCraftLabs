+++
title = "Test kapıları"
description = "cargo xtask gate ile yerel olarak çalıştırılan üç kapı kademesi."
weight = 3
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Testler, herhangi bir işletim sisteminde, çalışma alanının `xtask/` crate'indeki tek bir komutla yerel olarak çalıştırılır: `cargo xtask gate <tier>`. Üç kademe vardır; böylece bir değişiklik, saatler süren ilgisiz testler yüzünden asla bekletilmez. İnceleme için ayrı bir hafif test hattı vardır.

| Kademe | Ne zaman | Ne çalıştırır | Hedef |
|---|---|---|---|
| `quick` | her değişiklikte | yalnızca diff'in dokunduğu test ikili dosyaları ve test fonksiyonları, debug modunda | 5 dakika veya daha az |
| `batch` | bir commit grubundan önce | yavaş olanlar dışındaki tüm debug test takımları, UI test takımları ve clippy | 20 dakika veya daha az |
| `release` | sürüm çıkarılırken | her şey; yok sayılan ağır test hatları da release modunda | ne kadar sürerse |

`cargo xtask gate light`, ağır testlerin hafif eşlerini (daha küçük test verileri veya azaltılmış kümeler) inceleme ve birleştirme sırasında release modunda çalıştırır.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Günlükler `gate-logs/<tier>-<timestamp>/` klasörüne yazılır. `scripts/gate.ps1` (PowerShell) ve `scripts/gate.sh` (bash) betikleri, `cargo xtask gate` komutuna yönlendiren ince sarmalayıcılardır. `cargo xtask gate` komutunun kendisi Windows, macOS ve Linux üzerinde aynıdır.

## Her şeyi değil, değişikliği test edin

Bir düzeltme, onu sabitleyen testlerin tek tek çalıştırılmasıyla kanıtlanır. Bir test takımının tamamı yalnızca değişiklik o takımın kapsadığı alana dokunduğunda çalışır; her takımın başlığı kapsadığı modülleri (kapı haritasını) belirtir ve `quick` takımları bu haritalardan seçer.

## Testlerin bulunduğu yerler

- `crates/app/tests/`: app ve komut testleri; ortak test verileri `tests/common/` klasöründedir.
- `crates/ui/tests/`: gerçek uygulamayı başlatan UI testleri; bunları `crates/ui` çalışma dizininde çalıştırın.
- Diğer her crate kendi testlerini taşır. Referans (golden) takım yolu ve G kodu çıktıları `tests/golden/` altında bulunur.
- Debug modunda yaklaşık bir dakikadan uzun süren testler, ağır test hattı belirtilerek `#[ignore]` ile işaretlenir ve release kademesinde çalışır.
- UI piksel anlık görüntüleri yalnızca release kademesinde çalışır. Bir pull request hiçbir zaman bir anlık görüntü PNG'sini değiştirmez; yapısal testler her anlık görüntünün neyi koruduğunu, her işletim sisteminde geçerli olan metin biçiminde doğrular.

## GitHub Actions

Actions dakikaları bütçelidir ve bir pull request kendiliğinden hiçbir çalıştırma başlatmaz. `main` dalına yapılan her push, batch kademesini kendi barındırılan bir runner üzerinde çalıştırır (`post-merge.yml`). `release.yml`, bir `vX.Y.0` etiketinden bir sürüm (ve bu siteyi) derleyip yayımlar. Bir dalda elle başlatılan düz bir çalıştırma, denetim amacıyla derler ve hiçbir şey yayımlamaz; bir `vX.Y.0` etiketinde elle başlatılan çalıştırma, `cut.yml` etiket aşaması gibi yayımlar. Bir `site/*` dalından yapılan `site_only` çalıştırması, sürüm çıkarmadan siteyi dağıtır. Sürüm çıkarma iş akışı (`cut.yml`) ve pull request test çalıştırıcısı (`pr-test.yml`) elle başlatılır ve kendi barındırılan runner'ları kullanır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
