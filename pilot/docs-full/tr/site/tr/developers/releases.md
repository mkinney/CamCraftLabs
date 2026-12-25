+++
title = "Sürümler"
description = "Sürüm numaraları, issue'lar, pull request'ler ve sürüm çıkarma."
weight = 4
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## Sürüm numaraları

Sürüm numaraları, çıkarılan sürümün aralığındaki commit'lerden türetilen anlamsal sürümlemeyi izler (Conventional Commits: `feat:`, `fix:`, `docs:` vb.). Aralık, önceki etiketten ayrım noktasına kadar uzanır ve buna sürüme kopyalanan düzeltmeler eklenir:

| Sürüm aralığındaki commit'ler | Sürüm |
|---|---|
| uyumluluğu bozan bir değişiklik (`feat!:`, `fix!:` veya bir `BREAKING CHANGE:` alt bilgisi) | major (major 0 iken minor) |
| herhangi bir `feat` | minor |
| yalnızca `fix`, `perf` veya `refactor` | kendi başına sürüm çıkarılmaz; bir sonraki minor sürümle yayımlanır |
| yalnızca `docs`, `test`, `ci`, `build` veya `chore` | sürüm çıkarılmaz |

Yalnızca minor ve major sürümler, `vX.Y.0` etiketleri olarak çıkarılır.

## Issue'dan main dalına

İşler GitHub issue'ları olarak izlenir; `P1` ile `P9` arasındaki önceliğe göre, küçük numara önce olacak şekilde seçilir (`P1` güvensiz veya yanlış çıktı, çökme ya da veri kaybı; `P2` bozuk bir `main` veya geçici çözümü olmayan bir gerileme; `P3` geçici çözümü olan yanlış davranış; `P4` ile `P9` arası planlı işler, iyileştirmeler, son rötuşlar ve ileriye dönük fikirler) ve harcanacak emeğe göre ağırlıklandırılır (`effort:low` ile `effort:max` arası).

1. Kod yazmadan önce bir yorumla issue'yu **üstlenin**.
2. En güncel `main` dalından **dal açın** (`issue/<N>-<short-name>`).
3. Değişikliği sabitleyen bir testle **düzeltin** ve alınan her kararı `docs/decisions/<N>-<slug>.md` dosyasına kaydedin.
4. `cargo xtask gate quick` ile **kapıdan geçirin**.
5. Neyin değiştiğini, nasıl test edildiğini, nelerin denenmediğini ve bir `Changelog:` satırını içeren, `Fixes #N` (kısmi iş için `Refs #N`) ile biten **bir taslak pull request açın**.
6. PR, kapıları geçtiğinde hazır olarak işaretlenir, ardından onu yazmamış bir inceleyici tarafından **incelenir**. `main` korumalıdır: her değişiklik ona yalnızca merge commit'leri kullanılarak, bir pull request üzerinden ulaşır.

Bir `fix`, `perf`, `refactor` veya `feat` PR'si, incelemesi temiz çıktığında birleştirilir; uyumluluğu bozan PR de öyle. Ajanların bir kuralını gevşeten değişiklik gibi bazı değişiklikler ve dışarıdan gelen bazı pull request'ler ayrıca bakımcıyı bekler.

## Sürüm çıkarma

Sürüm çıkarma şu sırayla ilerler: ayırma, kapı, etiket, geri birleştirme. Bu sürerken `main` dalına birleştirmeler devam eder.

1. **Sürüm listesi.** Hangi açık issue'ların ve pull request'lerin sürüme dahil edileceğine bakımcı karar verir. Uyumluluğu bozanlar da dahil, listede olup sürümün beklediği her pull request önce `main` dalına birleştirilir.
2. **Ayrım noktası.** `release/vX.Y.0` dalı, `main` dalının bir commit'inden başlar. Sürüm commit'lerini ve sürüme alınan düzeltmelerin kopyalarını alır. Sürüm commit'leri: `cargo xtask decisions --version X.Y.0` karar dosyalarını `RECOMMENDED.md` dosyasında toplar; sürüm notları, `CHANGELOG.md` satırları, katkıda bulunanlar listesi ve anlık görüntü referansları yazılır; ardından `cargo xtask release --version X.Y.0 --no-tag --skip-gate` sürüm numarası artışını commit eder. Sürüm için gereken bir düzeltme önce `main` dalına birleştirilir ve `git cherry-pick -x` ile kopyalanır.
3. **Sürüm kapısı.** `cut.yml` iş akışının `gate` aşaması, sürüm kapısı kademesini sürüm dalı üzerinde, kendi barındırılan bir runner'da çalıştırır.
4. **Sürüm PR'si** `chore(release): X.Y.0`, sürüm dalından `main` dalına açılır. Etiketten önce incelenir ve etiket oluşana kadar bekletilir.
5. **Etiketleme.** `cut.yml`, `tag` aşamasında, sürüm dalının geçit denetiminden geçmiş uç commit'ini `vX.Y.0` olarak ve ayrım noktasını `split/vX.Y.0` olarak etiketler, ardından `release.yml` iş akışını başlatır. Bu iş akışı sürüm paketlerini derler, GitHub sürümünü dosyalarıyla birlikte yayımlar ve bu siteyi aynı etiketli ağaçtan derleyip yayımlar.
6. **Geri birleştirme.** Etiketten sonra sürüm çekme isteği (pull request), bir birleştirme commit'i ile `main` dalına birleştirilir.

Her sürüm sitenin üzerine yazar; bu nedenle site her zaman en son sürümü belgeler. Eski sürümler [sürümler sayfasında](https://github.com/NeoTech/Camcraft/releases) kalır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).
