> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Brother HS-70A postunu test etme

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

`brother-hs-wire.cps` postu ("Brother HS Wire EDM") ve `brother-hs70a.mch` makine dosyası ("Brother HS-70A"), çalışan bir kumandadan değil, Brother kılavuzlarından yola çıkılarak yazılmıştır (#7518). Bunların çıktısını henüz kimse bir HS-70A üzerinde çalıştırmadı. Bu sayfa, ilk test eden kişiye programı adım adım, güvenli şekilde nasıl kontrol edeceğini ve neleri bildireceğini anlatır.

Kaynaklar ve her bilginin bulunduğu sayfa `docs/decisions/7518-brother-hs-wire-post.md` dosyasındadır.

## Postun yazdıkları

Varsayılan seçeneklerle postlanan 20 x 20 mm'lik kare bir zımba şu programdır (referans dosya `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

0.165 mm'lik ofset, örnek koşuldan gelir (0.25 mm tel, 0.04 mm aralık).

- `G92 X Y`, "tel şu anda bu noktada duruyor" demektir. HS-70A kullanım kılavuzunda işleme başlangıç noktası için anlatıldığı gibi, döngü başlatmadan önce teli o noktaya siz getirirsiniz (JOG, kenar bulma veya delik merkezleme ile, tel dik durumda).
- Program, teli takıp koşulu yüklemeniz için durur (`M00`); teli kesip göbeği çıkarmanız için de yeniden durur.
- `F` kelimesi yoktur: kesme hızını koşul belirler.
- `G41` / `G42` yoktur: tel ofseti (tel yarıçapı artı kıvılcım aralığı) zaten yolun içindedir. Kumandadaki ofseti sıfır yapın veya bir ofset kaydı çağırmayın.
- Yaylar `G2` / `G3` ile verilir; `I J` yay başlangıcından ölçülür.

## İlk testten önce

1. "Brother HS-70A" için Machine editor'ü açın. Makinenizin X, Y, U ve V eksen hareket mesafelerini girin. Kılavuzlar bunları vermez, bu yüzden dosyada da yoktur.
2. `1` ve `2` örnek koşullarını değiştirin: kumandada yükleyeceğiniz koşulun tel çapını ve kıvılcım aralığını girin. Yol ofseti, tel çapının yarısı artı aralıktır. Örnek sayılarla parça ölçüsü yanlış çıkar.
3. Yaklaşık 10 mm kalınlığında düz bir hurda plaka üzerinde 20 x 20 mm'lik kare bir zımba postlayın (Wire Contour tel kontur işlemi, taraf Punch, başlangıç noktası karenin 10 mm dışında).

## Adım 1 - programı kumandanın ekranında kontrol edin (hareket yok)

1. Dosyayı kumandaya yükleyin (nasıl yapılacağı için aşağıdaki sorulara bakın). Bir programı yüklemek veya düzenlemek için veri koruma anahtarı OFF konumunda olmalıdır.
2. Programı PROGRAM ekranında okuyun. Kumanda programı okurken alarm olup olmadığına bakın. Her alarmın numarasını ve metnini not edin.
3. Makine kilidi fonksiyonunu ([M.LCK]) etkinleştirin ve programı MEM modunda çalıştırın. Eksenler hareket etmez. Grafik veya konum ekranında şunları kontrol edin:
   - yol 20 x 20'lik bir karedir; 20 x 20 µm değildir ve 1000 kat büyük de değildir (ondalık nokta sorusu);
   - başlangıç noktası, program yorumunun belirttiği yerdedir;
   - program her `M00` komutunda durur;
   - çalışma `M02` komutunda alarm vermeden biter.
4. Makine kilidi fonksiyonunu devre dışı bırakın.

## Adım 2 - tel takılmadan kuru çalıştırma

1. Üst nozul plakadan iyice uzak olacak şekilde Z eksenini yükseltin.
2. Teli takmayın. İşleme gücünü ([ELEC]) ve suyu kapalı tutun.
3. Kılavuzları başlangıç noktasına getirin.
4. Programı MEM modunda düşük bir ilerleme ile çalıştırın (kuru çalıştırma modu veya en düşük tabla hızı). Her `M00` komutunda yeniden [START] tuşuna basın.
5. Kılavuzların kareyi izlemesini gözleyin. Bir nozul bir bağlama pabucuna yaklaşırsa [HOLD] ile durdurun.

## Adım 3 - hurda malzemede karenin kesimi

1. Kendi koşul tablonuzdan yumuşak bir koşul kullanın (düşük güç).
2. Teli başlangıç noktasında, tel dik durumda takın.
3. Programı çalıştırın. İlk `M00` komutunda koşulu yükleyin, ardından [START] tuşuna basın.
4. Kesimden sonra, ikinci `M00` komutunda teli kesin ve göbeği çıkarın.
5. Kareyi ölçün. Ölçtüğünüz boyutu ve kullandığınız teli, aralığı ve ofseti bildirin.

## Kumanda bir kelimeyi reddederse denenecek post seçenekleri

| Seçenek | Varsayılan | Şu durumda deneyin |
|---|---|---|
| Sayı biçimi | Ondalık nokta (`X12.5`) | Kare 1000 kat küçük çıkıyor veya kumanda noktayı reddediyor: Integer um (tam sayı µm) seçin (`X12500`) |
| Başlangıç noktası | `G92 X Y` | Kumanda `G92` komutunu reddediyor: Work offset (iş parçası sıfır noktası) seçeneğini seçin, iş parçası sıfırını kumandada ayarlayın |
| G21 / G20 yaz | açık | Kumanda `G21` komutunu reddediyor |
| O satırını yaz | açık | Kumanda dosyadaki `O` satırını reddediyor |
| Koşul çağırma | `M00` duruşu ve bir not | `G210 U<n>` komutunun kayıtlı bir koşulu çağırdığını doğruluyorsunuz |
| Satır sonu | LF | Aktarım CR LF gerektiriyor |

## Açık sorular

Lütfen her birini issue'da veya PR'da, varsa alarm metniyle birlikte yanıtlayın.

1. HS-70A ondalık noktayı (`X12.5`) mı, yoksa tam sayı µm (`X12500`) mi okuyor?
2. `G21` ve `G20` komutlarını kabul ediyor mu?
3. `G92 X Y` komutunu kabul ediyor mu? Etmiyorsa başlangıç noktasını hangi kod ayarlar?
4. Bir dosyada `%` işaretini ve bir `O` satırını kabul ediyor mu?
5. Kayıtlı bir koşulu hangi kod çağırır (`G210 U<n>`)? Yoksa koşulları yalnızca ekranda mı ayarlıyorsunuz?
6. AWT ile: teli hangi M kodu takar (M522?) ve hangi M kodu keser?
7. Koni kesimini hangi kod açar ve açıyı hangi kelime verir? (Bu bilinene kadar post, koni kesimini reddeder.)
8. Atölyeniz `G41` / `G42 H<n>` (kumandanın tel ofseti) kullanıyor mu?
9. Kumanda `M01` komutunu kabul ediyor mu? (Post her duruş için `M00` yazar.)
10. Programlar kumandaya nasıl aktarılır (Ethernet, RS-232C, disket, USB)? Hangi satır sonu, baud hızı ve parite kullanılır?
11. X, Y, U, V ve Z stroklarının değerleri ve maksimum koni açısı nedir?
12. Köşe pah/yuvarlatma fonksiyonu varsayılan olarak açık mı?

Test tamamlandığında sonucu "Machine support report" issue formuyla bildirin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).
