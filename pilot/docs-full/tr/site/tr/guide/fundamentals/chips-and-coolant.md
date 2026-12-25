+++
title = "Talaş tahliyesi ve soğutma sıvısı"
description = "Derin kesimlerden talaşların çıkarılması ve CamCraft'ın yazdığı soğutma sıvısı ayarları."
weight = 5
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Talaşlar kesimden uzaklaşmalıdır.** Derin bir cepte veya yivde kalan talaş yeniden kesime girer. Bu, kesici kenarı ısıtır, yüzeyi çizer ve aleti sıkıştırabilir. Risk; derinlik arttıkça, dar yivlerde (talaşların gidecek yeri yoktur) ve yapışkan malzemelerde büyür.

**Derin cepler ve yivler.** Tüm kesici ağız boyunu kullanmak yerine sınırlı derinlikte kademelerle kesim yapın. Yivde talaşların kaçabileceği tek yol helis kanalıdır; bu nedenle daha hafif bir kesim, daha düşük bir talaş derinliği veya daha az ağızlı bir alet kullanın.

**Gagalamalı delik delme.** Derin bir delikte matkap, talaşların temizlenmesi ve soğutma sıvısının uca ulaşabilmesi için gagalamalı delik delme adımları arasında kısmen veya tamamen geri çekme yapar. Derinliği birkaç çapı aşan bir delik genellikle bunu gerektirir.

**Hava, sis veya bol sıvı.** Bol soğutma sıvısı soğutur ve talaşları yıkayıp uzaklaştırır; çelik ve derin kesimler için uygundur. Sis daha hafiftir. Hava üflemesi talaşları temizler ve karbürde kesintili soğutma sıvısının yol açtığı ısıl şoku önler; alüminyum ve plastikler için yaygın bir seçimdir. Alet içinden soğutma sıvısı, sıvıyı derin bir deliğin içindeki uca ulaştırır.

## CamCraft ne yapar

- **Gagalamalı delik delme.** Delme operasyonundaki **Cycle** alanı; delik delme, kılavuz çekme ve baralama döngülerinin yanında, talaş kırma için **Peck** seçeneğini ve gagalamalı delik delme adımları arasında tam geri çekme için **Deep peck (full retract)** seçeneğini sunar. **Peck depth** artım miktarını belirler. **Dwell at bottom**, bunu destekleyen döngülere uygulanır.
- **Stepdown**, ceplerde ve yivlerde her seviyedeki derinliği sınırlar.
- **Coolant** her operasyon için ayrı yapılan bir seçimdir: **Off**, **Flood**, **Mist**, **Air** veya **Through tool**. Post işlemci, operasyon için makinenin kendi kodunu devreye alır. **Air**, sıvı kullanmadan talaşları temizleyen bir hava üflemesidir. Makinenin kod belirtmediği bir seçim (örneğin makine dosyasında hava için bir kayıt bulunmayan bir makinede hava veya alet içinden soğutma sıvısı bulunmayan bir makinede bu seçenek), tahmine dayalı olarak yazılmak yerine, seçimin adını belirterek post işlemini engeller. Soğutma sıvısı modları makine dosyasında tanımlanır; bkz. [Makine türleri](@/guide/check-and-post/machines.md). Tek soğutma sıvısı hava olan bir makine, yeni operasyonları **Air** ile başlatır.
- **Varsayılan değer makineden gelir.** Yeni bir operasyon, makine dosyasının varsayılan olarak belirttiği soğutma sıvısıyla başlar. Grbl, grblHAL, TinyG ve Sienci AltMill router'ları yeni operasyonları **Off** ile başlatır: çoğu hobi router'ında bol soğutma sıvısı yoktur ve M8 pinleri çoğunlukla bağlanmamıştır veya başka bir şeyi sürer. Flood ve Mist, bunlara sahip bir router için seçenek olarak sunulmaya devam eder. Varsayılan belirtmeyen bir makine dosyası, yeni operasyonları **Flood** ile, bol soğutma sıvısı belirtmiyorsa ilk soğutma sıvısıyla başlatır. Bir operasyon, kayıtlı soğutma sıvısını korur; dolayısıyla mevcut bir belge için post çıktısı eskisi gibi olur.
- **Belge, makinenin kendi kopyasını saklar.** Bu varsayılan değer var olmadan önce kaydedilmiş bir belge, yeni operasyonları hâlâ **Flood** ile başlatır. Makinenin varsayılanını almak için makine seçicide makineyi yeniden seçin.

CamCraft talaşları modellemez, bu nedenle bir yivin talaşla tıkanacağını size söyleyemez. İlk kesimi gözlemleyip değerlendirin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).
