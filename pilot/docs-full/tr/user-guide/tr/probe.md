> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Tarama sistemi operasyonu: her post işlemcinin sonucu sakladığı yer

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Probe (tarama sistemi) operasyonu, parçaya dokunmalı tarama sistemiyle temas eder ve onu ölçer. **Bore** ve **Boss** modunda, unsurun X ve Y üzerindeki merkezini ve ayrıca X ve Y çap hatasını ölçer: ölçülen genişlik eksi nominal çap, programın biriminde (mm veya inch). Pozitif hata unsurun nominalden büyük olduğu, negatif hata ise küçük olduğu anlamına gelir.

Program her değeri kumandanın bir parametresinde saklar. Tablo, her post işlemci için parametreleri belirtir. Bir delikte veya bir boss unsurunda merkez sapmaları ilk iki parametredir (önce X, sonra Y), çap hataları ise sonraki iki parametredir.

| Post | Merkez sapması X, Y | Çap hatası X, Y | Değerleri okuduğunuz yer |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Her değer için bir `DEBUG` satırı, durma olmadan |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Her değer için bir `DEBUG` satırı, durma olmadan |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Yalnızca ölçüm: `#3006` duruşu bunları belirtir |
| Haas | `#190`, `#191` | `#192`, `#193` | Yalnızca ölçüm: `#3006` duruşu bunları belirtir |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Yalnızca ölçüm: `#3006` duruşu bunları belirtir |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Yalnızca ölçüm: `#3006` duruşu bunları belirtir |
| Mazak | `#190`, `#191` | `#192`, `#193` | Yalnızca ölçüm: `M00` öncesindeki duruş yorumu bunları belirtir |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Yalnızca ölçüm: `M0` öncesindeki `MSG` bunları belirtir |

- Haas postunda ilk parametre `probeResultVar` post seçeneğidir (ayarlanmadığında 190). Çap hataları sapmalardan sonra gelir: `probeResultVar` 500 olduğunda bunlar `#502` ve `#503` olur. Ortak değişkenlerin (`#100`-`#199`, `#500`-`#999`) dışına veya bir tetikleme değişkenine denk gelecek bir değer, post işlemi sırasında reddedilir.
- Fanuc tarzı kumandalar (Fanuc, Haas, Doosan DNM, Mach4, Mazak) ve Siemens 840D yalnızca bir duruşla birlikte mesaj gösterir. Operasyon bir iş parçası sıfır noktası ayarladığında program değerler için durmaz: parametreleri kumandanın değişken sayfasından okuyun.
- Çap hatası yalnızca raporlanır. Bunun için bir tolerans testi yoktur ve bir iş parçası sıfır noktasını veya bir alet telafisini değiştirmez.
- Yalnızca tek eksende ölçülen bir yivde veya dikdörtgende tek bir sapma ve tek bir çap hatası vardır: bir Y yivinde bunlar `#190` ve `#191` olur.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
