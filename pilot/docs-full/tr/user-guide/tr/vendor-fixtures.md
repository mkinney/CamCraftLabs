> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Tedarikçiye ait bir bağlama aparatı veya mengene STEP dosyasını kullanma

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bağlama plakası, alt plaka ve modüler mengene tedarikçileri, donanımlarının STEP modellerini yayımlar. Bu sayfa, böyle bir modelin CamCraft'e bağlama aparatı olarak nasıl alınacağını, doğru yönelime nasıl döndürüleceğini, tezgaha nasıl yerleştirileceğini ve bağlama aparatı kütüphanesine nasıl kaydedileceğini gösterir. Aşağıdaki etiketler uygulamanın gösterdiği etiketlerdir.

## 1. Modeli açın: birimler ve ölçek

1. **File > Model** (Ctrl+O) komutunu seçin ve `.step` (veya `.stp`) dosyasını seçin.
2. Biriminin inç olduğunu bildiren bir STEP dosyası inç olarak okunur ve milimetre olarak gösterilir. Bilinen bir ölçüyü tedarikçinin teknik resmiyle karşılaştırın (örneğin bir plakanın toplam uzunluğunu). Ölçü 25.4 kat farklıysa dosyanın birimi teknik resimde belirtilen birim değildir; devam etmeden önce tedarikçiden metrik veya düzeltilmiş bir model isteyin.
3. Bağlamanın **Post** sayfasında bir **Program units** seçeneği vardır: **Millimeters** veya **Inches**. Bu seçenek, sayıların nasıl gösterildiğini ve yazıldığını, ayrıca post işlemiyle oluşturulan programın birimini değiştirir. Modelin kendisi her zaman milimetre olarak saklanır.
4. Bir parçayı tekrar örnekleri (occurrences) aracılığıyla taşıyan, döndüren veya yineleyen bir STEP montajı reddedilir ve iletide gövdenin adı belirtilir. CamCraft montaj yerleştirmelerini henüz uygulamaz (#6707). #6707 numaralı değişiklikten önce böyle bir parça yanlış yere veya yalnızca tek kopya olarak geliyordu. Tedarikçiden modeli tek parça olarak isteyin ya da modeli bir CAD programından montaj yapısı olmadan tek parça olarak dışa aktarın.

## 2. Modeli tablaya oturacak şekilde yönlendirin

Model, montaj yüzü aşağı bakacak şekilde tezgah tablasına oturmalıdır.

1. İçe aktarılan modelin **Model** sayfasını açmak için modeli tarayıcı ağacında seçin. **Turn X+ / X- / Y+ / Y- / Z+ / Z-** düğmeleri modeli dünya eksenleri etrafında çeyrek tur döndürür ve hemen uygulanır.
2. Başka bir açı için **Tilt about X (roll)**, **Tilt about Y (pitch)** ve **Turn about Z (yaw)** değerlerini derece cinsinden (modeli taşımak için de **X**, **Y**, **Z** değerlerini) yazın, ardından **Apply** düğmesine basın. Her değişiklik tek bir geri alma adımıdır. (**Setup > Origin** sayfasındaki döndürme ve **Align WCS (3-2-1)** denetimleri modeli değil, kurulumun iş koordinat sistemini hareket ettirir. Bunları bir bağlama aparatını dik konuma getirmek için kullanmayın.)
3. Devam etmeden önce modele üstten bakın: parça, tezgahta oturacağı şekilde durmalıdır.

## 3. Modeli bağlama aparatı olarak işaretleyin

1. Tarayıcı ağacında modelin menüsünü açın ve **Use as fixture** seçeneğini (geri almak için **Stop using as fixture** seçeneğini) seçin.
2. Bağlama aparatı, takım yollarıyla çarpışma açısından denetlenir. İşlenmez: CamCraft, kaynağı bir bağlama aparatı olan operasyonu reddeder.
3. Doğrudan bir dosyadan bağlama aparatı eklemek için kurulumun **Fixtures** düğümünü açın ve **Import fixture…** seçeneğini seçin.

## 4. Tezgaha yerleştirin

1. **Setup > Setups** sayfasını açın, **Fixtures** bölümünde bağlama aparatını bulun ve satırındaki **Locate part…** seçeneğini seçin.
2. Bir ila üç eşleştirme seçin: önce parçanın bir yüzünü veya köşe noktasını, ardından onun oturduğu bağlama aparatı yüzünü veya köşe noktasını seçin. Tipik eşleştirmeler bir taban, bir sabit çene ve bir dayamadır (üç nokta, 3-2-1).
3. Gerekirse milimetre cinsinden bir ofset veya derece cinsinden bir dönüş ayarlayın, ardından **Apply locate** seçeneğini seçin. CamCraft, parçayı bağlama aparatının içine sokan bir yerleştirmeyi reddeder ve nedenini söyler.
4. Aynı yerleştirme, model sayfasında parçanın **Locate in fixture** satırından da başlatılabilir.

## 5. Kütüphaneye kaydedin ve yeniden kullanın

1. Kurulumun **Fixtures** düğümünde **Save fixture to library…** seçeneğini seçin. CamCraft, aynı adlı bir kaydın yerine yazmadan önce sorar.
2. Başka bir kurulumda veya belgede **Fixtures** düğümünü açın, **Insert from library…** seçeneğini seçin ve ardından kaydı seçin.

## 6. Bilinmesi gereken sınırlar

- **Çene açıklığı değişmez.** Tedarikçiden alınan bir mengene modelinin tek bir çene açıklığı vardır. Modeli kullanacağınız açıklıkta modelleyin veya yerleşik parametrik mengeneleri kullanın (PR #802 ile sunuldu, #788).
- **Bağlama plakası delik ızgarası.** Yerleşik bağlama plakaları, bağlama aparatlarını bir delik ızgarası üzerine tek adımda yerleştirir (PR #823 ile sunuldu, #819). Plaka ızgarası üzerinde olmayan bir bağlama aparatını yerleştirmek için **Locate part…** seçeneğini kullanın.
- **Güvenlik mesafelerini kontrol edin.** Model ancak tedarikçinin dosyası kadar doğrudur. İlk kesimden önce güvenlik mesafesini gerçek donanım üzerinde kontrol edin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).
