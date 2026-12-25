+++
title = "Başka bir CAM sisteminden geçiş"
description = "Mevcut CAM sisteminizden CamCraft'a neleri getirebileceğiniz, bunları nasıl getireceğiniz ve neleri yeniden yapacağınız."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft kendi biçimlerini ve nötr biçimleri okur. Başka hiçbir CAM sisteminin alet kütüphanesi dosyalarını, proje dosyalarını veya post işlemcilerini okumaz ve buradaki hiçbir şey bunu yapmasını istemez. Bir parçayı ve bir alet listesini sade biçimlerde aktarırsınız, gerisini ise yeniden oluşturursunuz. Bu sayfa, aletlerden başlayarak bu süreci adım adım anlatır.

## 0.26.0 sürümüne yükseltme

CamCraft 0.26.0, proje biçimi **78** ile kaydeder. Desteklenen eski projeleri açar ve yükleme sırasında dönüştürür. 0.25.0 dahil eski sürümler, 0.26.0 ile kaydedilmiş bir projeyi reddeder. Başka birinin hâlâ eski bir sürüme ihtiyacı varsa eski bir kopyayı saklayın. Bu biçim değişikliği, çapak alma kiriş genişliğinin anlamını, bağlamaların oluşturulma sırasını ve saklanan alet rezervasyonlarını kapsar.

Eski bir projeyi post işlemeden önce her **part-off** operasyonunun takım yolunu yeniden hesaplayın. Kesim izi artık tamamen ayırma düzleminin çubuk tarafında kalır; daha önce önbelleğe alınmış bir yol, yeniden hesaplanmadan post işlenemez.

Sonraki sürümler proje biçimini yeniden değiştirdi. Sürüm notları her değişikliği listeler; daha eski bir CamCraft daha yeni bir projeyi reddeder.

Uzunluk birimi belirtilmemiş bir **STEP** dosyası için masaüstü uygulaması, modelin **milimetre** olarak mı yoksa **inç** olarak mı çizildiğini sorar. Amaçlanan birimi seçin; Cancel hiçbir şeyi içe aktarmaz. CamCraft artık milimetre varsaymaz. MCP ve betik ile içe aktarmalarda `units` belirtilmelidir (`"mm"` veya `"in"`). Mevcut birim kuralları ile tutucular ve bağlama aparatları için sınırlamalar için [Birimler ve koordinatlar](@/guide/reference/units-and-coordinates.md#imported-models) bölümüne bakın.

## Araçlar

İzlenecek yol şöyledir: alet listenizi mevcut CAM sisteminizden tarafsız bir biçimde dışa aktarın (çoğu sistem CSV veya hesap tablosu biçiminde bir alet listesi yazabilir), sütunlarını CamCraft'ın alet alanlarıyla eşleştirin, bir CamCraft alet kütüphanesi dosyası yazın ve bunu içe aktarın.

Bir Tormach PathPilot alet tablosu (`.csv`) veya bir Hurco WinMax tablosu (`.TCM`) için böyle bir dosya gerekmez: CamCraft bunu doğrudan içe aktarır. [Makine alet tabloları](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) bölümüne bakın.

### Alet kütüphanesi dosyası

Alet kütüphanesi, CamCraft'ın kendi `camcraft-tools` biçimindeki bir JSON dosyasıdır, sürüm 1. Uygulama `.camtools` uzantısını önerir; `.json` uzantılı bir ad da kullanılabilir. Dosya şöyle görünür:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` tam olarak gösterildiği gibi olmalıdır. Bu basit biçimde `version` değeri 1 olur; CamCraft 1 ile 11 arasındaki sürümleri okur (`max_chip_load` belirtilmiş bir alet, dosya sürümünü 11 yapar). `units` isteğe bağlıdır ve varsa `"mm"` olmalıdır: uygulama hangi birimi gösterirse göstersin, dosyadaki her uzunluk milimetre cinsindendir. İnç cinsinden alet föylerini dosyayı yazmadan önce milimetreye dönüştürün.
- Her aletin boş olmayan, benzersiz bir `name` değeri olmalıdır. Yinelenen bir ad, eksik bir tanım veya CamCraft'ın tutarlılık denetiminden geçemeyen bir tanım, dosyanın tamamının reddedilmesine neden olur ve ret iletisi sorunlu öğeyi adıyla belirtir; hiçbir şey yarım olarak içe aktarılmaz.
- Dış sarmalayıcı yapı olmadan, yalın bir `{name, definition}` nesneleri listesi de kabul edilir.

Bir aletin `definition` bölümü şu alanları içerir. İsteğe bağlı olarak işaretlenmedikçe her alan zorunludur; bir alan alet türü için geçerli değilse `0` kullanın:

| Alan | Anlamı |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, tornalama türleri `turning`, `groove`, `thread` ve `form` ile diğerleri; burada listelenmeyen bir tür için, o türden bir aletin dışa aktarımındaki sözcüğü kopyalayın (aşağıya bakın). |
| `diameter` | Kesme çapı, mm. 0 değerinin üzerinde ve en fazla 500 olmalıdır. |
| `corner_r` | Köşe radyüsü, mm. Düz parmak freze için `0`; en fazla çapın yarısı kadar. |
| `tip_angle` | Derece cinsinden uç açısı (toplam açı); matkaplar için okunur (örneğin `118`). İsteğe bağlıdır, varsayılan değeri `0`. |
| `pitch` | Devir başına mm cinsinden vida adımı; kılavuzlar için okunur. İsteğe bağlıdır, varsayılan değeri `0`. |
| `flute_len` | Kesici ağızların uzunluğu, mm. |
| `shank_d`, `shank_len` | Sap çapı ve uzunluğu, mm. |
| `holder_d`, `holder_len` | Tutucu silindirinin çapı ve uzunluğu, mm: çarpışma denetimlerinin kullandığı basit tutucu gövdesi. |
| `material_group` | Önerilen hızların geçerli olduğu malzemenin metin etiketi. |
| `rpm`, `feed` | Önerilen devir sayısı (rpm) ve ilerleme hızı (mm/min). |

İsteğe bağlı alanlar arasında `flutes` (kesici ağız sayısı; diş başına ilerleme önerisi bunu okur) ve `number` (kontrol ünitesindeki alet numarası; bu olmadan, post çıktısında alet numarası olarak aletin listedeki sıra numarası yazılır) bulunur.

İhtiyacınız olan bir türün tüm alanlarını görmenin en hızlı yolu, uygulamada o türden bir alet eklemek, **Tool library** sayfasında **Export library...** komutunu çalıştırmak ve dosyayı açmaktır; dışa aktarılan dosya, okuyabileceğiniz ve elle düzenleyebileceğiniz, düzgün biçimlendirilmiş JSON'dur.

### Uygulamalı bir örnek: CSV'den `camcraft-tools` biçimine

Alet listenizin dışa aktarımının şöyle göründüğünü varsayın (uzunluklar mm cinsinden; sütun adları sisteminiz ne yazıyorsa odur, bunları yalnızca bir kez eşleştirirsiniz):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Buna karşılık gelen CamCraft dosyası aynı üç aleti içerir:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Dönüştürmenin nelere karar vermek zorunda kaldığına dikkat edin. `stick_out` sütunu `shank_len` oldu; tutucu ölçüsü CSV'de yoktur, bu yüzden betik, sonradan gerçek tutucularınızla değiştireceğiniz tek bir varsayılan tutucu silindiri (burada 40 mm x 50 mm) koyar; `tip_angle` bir matkabın uç açısıdır, CSV bunu taşımadığı için betik 118 derece belirtir. Bunların her birini alet föyünüzle karşılaştırın.

Dönüştürmeyi kısa bir betik yapar. Bu, ek paket gerektirmeyen bir Python 3 betiğidir:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Betiği `python convert.py tools.csv shop.camtools` şeklinde çalıştırın. Alet föyünüz inç cinsindense, betikte uzunlukları 25.4 ile ve ilerleme hızlarını (dakikada inç) 25.4 ile çarpın. Betiğin çıktısını içe aktararak kontrol edin: CamCraft anlamadığı bir dosyayı reddeder ve hatalı aleti ve alanı adıyla belirtir.

### Kütüphaneyi içe aktarma

**Tool library** sayfasında **Import library...** öğesini seçin ve dosyayı belirleyin. Düğmenin yanındaki mod seçimi, belgede zaten bulunan adlarla ne yapılacağını belirler:

- **Add (rename duplicates)**: hiçbir zaman üzerine yazmaz. Zaten sahip olduğunuz bir aletle aynı olan alet atlanır; aynı ada sahip ama farklı olan alet ise `Name (2)` gibi yeni bir adla eklenir.
- **Update same-named**: aynı ada sahip alet, alet numarasını koruyarak dosyadaki tanımı yerinde alır; böylece onu kullanan operasyonlar bağlı kalır ve siz yeniden oluşturana kadar güncel değil olarak gösterilir. Belgede bulunmayan adlar eklenir.
- **Replace library**: dosya, belgenin alet kümesinin tamamı olur. Dosyada bulunmayan aletler kaldırılır; bir operasyon bunlardan birini kullanıyorsa içe aktarmanın tamamı reddedilir ve hiçbir şey değişmez.

İçe aktarma ne yaptığını bildirir (eklenen, yeniden adlandırılan, atlanan, güncellenen ve Replace için kaldırılan); her içe aktarma tek bir geri alma adımıdır. Aynı içe aktarma bir betikten `cam.importTools(path, "add" | "update" | "replace")` olarak da kullanılabilir; `cam.exportTools(path)` ise belgedeki aletleri yeniden bir kütüphane dosyası olarak yazar, bu aynı zamanda kullanışlı bir yedektir. Bir betiği `camcraft-cli script` ile çalıştırın; komut fiilleri `assets/scripts/cam.d.ts` dosyasında listelenmiştir.

### Tutucular

Bir alet, başlangıçta `holder_d` ve `holder_len` değerlerinden oluşan yalın tutucu silindirine sahiptir. Bir alet ayrıca, alet düzenleyicisinin Body bölümünden (**Import body...**) ayarlanan çizilmiş bir tutucu profili veya yerleştirilmiş bir tutucu modeli de taşıyabilir. Kütüphane dosyası bu tür gövdeleri bir `body` anahtarı altında taşır ve varsayılan olarak içe aktarır (`cam.importTools` içinde `holders` değeri true olur; bunları dışarıda bırakmak için `false` verin; bu durumda özet, dışarıda bırakılan tutucuları sayar). Satıcının STEP dosyasından içe aktarılan bir tutucu modeli, [satıcı bağlama aparatı kılavuzu](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) içinde açıklanan aynı birim ve yerleştirme denetimlerinden geçer.

### Kesimden önce kontrol edin

İçe aktardıktan sonra birkaç aleti alet föyünüzle karşılaştırın: çap, kesici ağız uzunluğu, taşma boyu ve alet numarası. En önemlisi alet numaralarıdır. `number` değeri olmayan bir alet için post çıktısında alet numarası olarak aletin listedeki sıra numarası yazılır ve CamCraft, iki aletin aynı numarayla yazılacağı bir programın postunu almayı reddeder.

## Modeller

Parçayı **File > Model** ile içeri alın. Tercih edilen biçim STEP'tir; STL ve OBJ ağları da kabul edilir. Model milimetre cinsinden saklanır. İnç belirten bir STEP dosyası inç olarak okunur ve milimetre olarak gösterilir; bu nedenle bilinen bir ölçüyü teknik resminizle karşılaştırın: 25.4 kat sapma varsa devam etmeden önce dosyayı düzeltin.

Bir STEP modeli üçgen ağa dönüştürülür. Bu ağın sınırı STEP faset bütçesidir; varsayılan değer 30 milyon üçgendir. Bütçeye sığmayacak kadar büyük bir model indirgenmiş olarak içe aktarılır ve CamCraft yüzeylerine ne kadar yakın yaklaşıldığını bildirir: ona karşı yapılan denetimler daha sıkıdır ve denetlenemeyecek kadar kaba bir model üzerindeki operasyonlar post sırasında reddedilir. Bunu gidermek için modeli daha büyük bir bütçeyle yeniden içe aktarın: içe aktarmadan önce model sayfasında **STEP facet budget (next import)** alanını ayarlayın veya değeri bir betikten `cam.import(path, name, facetBudget)` ile verin. Her iki durumda da 1 000 ile 60 000 000 arasındaki değerler kabul edilir.

## Makineler ve post işlemciler

**Setup** içinde makinenize en yakın yerleşik makineyi ve post işlemciyi seçin; [Kurulumlar](@/guide/set-up/setups.md) ve [Post alma](@/guide/check-and-post/posting.md) bölümlerine bakın. CamCraft; genel frezeler, bir torna ve bir torna-freze (tahrikli aletli torna) ile çeşitli Tormach ve diğer makineler için makine dosyaları (`.mch`) ve Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera ve Fanuc Lathe için post işlemciler (`.cps` betikleri) ile birlikte gelir. Dosyası olmayan bir makine için, katkıda bulunanlara yönelik [Makine ekleme](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) kılavuzu, bir makine dosyasının neleri kaydettiğini ve bu bilgilerin nereden geldiğini açıklar.

Mevcut sisteminizin post işlemcisi aktarılmaz ve çıktısı kopyalanıp taşınmamalıdır. Makineyi, kendi makinenizin kılavuzundan yararlanarak bir `.mch` dosyasında yeniden oluşturun ve bir CamCraft post işlemcisi kullanın veya yazın. Başka bir sistemin makine veya post dosyalarından hiçbir şey içe aktarılmaz.

CamCraft'ın bir makine için postunu aldığı ilk program, her yeni post işlemcide olduğu gibi doğrulanır: G kodunu okuyun, mil kapalı ve Z yukarı kaldırılmış durumda boşta çalıştırın ve herhangi bir kesim yapmadan önce tek blok modunda çalıştırın. CamCraft'ın denetimlerinden geçmek, makinenizin güvenli olduğuna dair bir belge değildir.

## Kavramlar

Mevcut sisteminizde bunların kendine özgü adları vardır; CamCraft'takiler şunlardır:

| Kavram | CamCraft'ta |
|---|---|
| Parçanın bir bağlanışı ve yönlendirilişi | Bir **kurulum**; isterseniz kendi makinesi ve post işlemcisiyle |
| İş parçası koordinat sistemi | Kurulumun **Setup > Origin** üzerinden ayarlanan **iş parçası sıfır noktası** |
| Ham malzeme | **Stock**; önceki bir kurulumdan devralınabilir |
| Bir kesme adımı | Kurulumun listesindeki bir **operation** |
| Bir kesici | Alet kütüphanesinde, kontrol ünitesindeki alet numarasını taşıyan bir **tool** |
| NC dosyasını yazan bileşen | Makinenin `.mch` bilgileriyle çalıştırılan bir **post işlemci** (`.cps`) |

CamCraft, kendi bildiği model, ham parça, bağlama aparatları ve makine bilgileri karşısında bir programın güvenli olduğunu gösteremediğinde post almayı reddeder. Bu, alıştığınızdan daha katı gelebilir; [CamCraft reddettiğinde](@/guide/reference/refusals.md) bölümüne bakın.

## Aktarılmayanlar

Mevcut alet yolları ve NC programları içe aktarılmaz. Operasyonlar CamCraft'ta parçadan yeniden oluşturulur ve program yeniden post edilir. İlerleme hızları, devirler ve her operasyon parametresi yeniden girilir; bunu yaparken eski ayar föyünüzü ekranın yanında tutun. Makineler ve postlar yukarıda anlatıldığı gibi yeniden oluşturulur.

## İlk iş için kontrol listesi

1. Uygulamayı kurun ve denetleyin ([Kurulum](@/guide/getting-started/install.md), [İlk çalıştırma](@/guide/getting-started/first-run.md)).
2. Alet listenizi içe aktarın ve alet föyünüzle karşılaştırın.
3. Parçayı içe aktarın ve bir ölçüyü, birimiyle birlikte denetleyin.
4. Makineyi, postu, ham parçayı ve iş parçası sıfır noktasını ayarlayın ([Bağlamalar](@/guide/set-up/setups.md)).
5. Operasyonları ekleyip oluşturun; tanılama iletilerini okuyun.
6. Post edin ([Post işlemi](@/guide/check-and-post/posting.md)). Reddetme bir sonuçtur, arıza değildir: iletiyi okuyun ([Reddetmeler](@/guide/reference/refusals.md)).
7. G kodunu okuyun. Mil kapalı ve Z yukarı kaldırılmış halde kuru çalıştırma yapın, ardından malzeme kesmeden önce kumandada tek tümce modunda çalıştırın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).
