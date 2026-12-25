> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Tema oluşturma

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

`assets/themes/theme.json.example`, bir tema dosyasının ayarlayabileceği her ayarı listeler. Her ayarın varsayılan değeri vardır (koyu tema).

1. `theme.json.example` dosyasını aynı klasörde, sonu `.json` ile biten yeni bir adla kopyalayın. Uygulama yalnızca `.json` dosyalarını listeler, bu nedenle örnek dosyayı hiçbir zaman listelemez.
2. `descriptor.name` değerini değiştirin. `base` ayarını `dark` veya `light` yapın.
3. İstediğiniz değerleri değiştirin. Değiştirmek istemediğiniz ayarları silin: dosyada bulunmayan bir ayar `base` değerini korur. Bir istisna vardır: görünüm küpü, işaretçi, eksen ve üzerine gelme renkleri (`cube_edge` ile `viewport_hover` arası) `viewport` ayarını izler. `viewport`, koyu bir temelde 3D görünümü açık veya açık bir temelde koyu yaparsa, bu renklerden dosyada bulunmayanların her biri diğer yerleşik temanın değerini alır.
4. Tema değiştiriciden temayı seçin.

Yükleyici şu durumlarda dosyayı reddeder ve dosyayı adıyla belirtir: bir renk `#rrggbb` veya `#rrggbbaa` biçiminde değilse, bir ayar adı tanınmıyorsa ya da metin zeminine karşı okunaklı değilse. Aralığının dışındaki bir geometri değeri aralığa sınırlanır.

## Renkler (`colors`)

| Ayar | Neyi değiştirir |
|---|---|
| `ink` | Pencere ve panel zemini |
| `ink_alt` | Şerit, tarayıcı ve başlık zemini |
| `well` | Giriş alanları ve boş girintiler |
| `text` | Gövde metni |
| `text_dim` | İkincil metin |
| `text_faint` | Devre dışı metin ve ipucu metni |
| `border` | Alanlar arasındaki çizgiler |
| `accent` | Seçim ve üzerine gelme vurgu rengi |
| `accent_hover` | İmleç üzerindeyken vurgu rengi |
| `field_bg` | Giriş alanı zemini |
| `field_hover` | İmleç altındaki giriş alanı zemini |
| `field_active` | Düzenlenmekte olan giriş alanının zemini |
| `selection_bg` | Metin seçimi ve açık liste vurgusu |
| `selection_stroke` | Bir seçimin ana hattı |
| `viewport` | 3D görünümün zemini |
| `ribbon_ink` | Düz bir şerit simgesinin mürekkep rengi |
| `handle_shade` | Taşıma veya döndürme tutamacının, değer göstergesinin ve orijin eksen üçlülerinin altındaki gölge |
| `handle_text` | 3D görünümdeki taşıma veya döndürme tutamacının değer göstergesi metni |
| `pick_rim` | 3D görünümde seçilen bir noktanın çerçevesi |
| `cube_edge` | Görünüm küpü yüzünün ve gezinme düğmesinin ana hattı |
| `cube_label` | Görünüm küpü yüzünün etiketi |
| `cube_glyph_on` | Açık durumdaki gezinme düğmesinin simgesi |
| `cube_glyph_off` | Kapalı durumdaki gezinme düğmesinin simgesi |
| `viewport_hint` | 3D görünümün köşesindeki kullanım ipucu |
| `marker_stem` | Oynatma sırasında alet işaretçisinin sapı |
| `marker_ring` | Oynatma sırasında alet işaretçisinin halkası |
| `marker_dot` | Oynatma sırasında alet işaretçisinin merkez noktası |
| `axis_x` | Axes düğmesinin ve bir tutamacın X ekseni |
| `axis_y` | Axes düğmesinin ve bir tutamacın Y ekseni |
| `axis_z` | Axes düğmesinin ve bir tutamacın Z ekseni |
| `viewport_hover` | Görünüm küpündeki üzerine gelme noktası ve işlenmiş parçanın imleç altındaki faseti |
| `overlay_panel` | 3D görünümün üzerindeki üretim ilerleme panelinin zemini |
| `overlay_edge` | Üretim ilerleme panelinin ana hattı |
| `overlay_text` | Oluşturma ilerleme durumu panelinin metni ile dosya bırakma ipucunun çerçevesi ve metni |
| `overlay_track` | Oluşturma ilerleme çubuğunun yolu |
| `drop_veil` | Pencerenin üzerine bir dosya sürüklenirken 3D görünümü kaplayan örtü |
| `empty_hint` | Boş 3D görünümün metni |
| `pick_halo` | Seçilen bir kenarın altındaki ve Geometry listesinde üzerine gelinen satırın altındaki koyu hale |
| `plate_hole` | Bir bağlama plakasının delik artı işaretleri ile satır ve sütun adları |
| `plate_dowel` | Bir bağlama plakasının pim deliği baklava işaretleri |
| `gcode_line` | 3D görünümde, seçili G-code satırının hareketi |
| `tool_ground` | Alet, takım tutucu ve profil önizlemelerinin zemini |
| `tool_axis` | Alet önizlemesinin eksen çizgisi |
| `tool_grid` | Alet profili önizlemesinin seviye çizgileri |
| `tool_flute` | Alet önizlemesinin kesme bandı |
| `tool_shank` | Alet önizlemesinin ve kütüphane küçük resminin sapı |
| `tool_body` | Alet veya takım tutucu önizlemesinde tutucu gövdesi |
| `tool_edge` | Alet veya takım tutucu önizlemesinin dış çizgisi |
| `tool_holder` | Alet profilinde ve alet önizlemesinde takım tutucunun dış çizgisi; dolgusu bu rengin yarı saydam halidir |
| `tool_note` | Alet ve takım tutucu önizlemelerindeki notlar ve etiketler |
| `tool_dim` | Takım tutucu görünümlerinin ve yan görünümlerin ölçü çizgileri |
| `thumb_flute` | Alet kütüphanesi küçük resminin kesen kısmı |
| `tool_model_flute` | 3D alet önizlemesinin ışıkla gölgelendirilen kesen kısmı (helisel kanallar) |
| `tool_model_shank` | 3D alet önizlemesinin ışıkla gölgelendirilen sapı |
| `tool_model_holder` | 3D alet önizlemesinin ışıkla gölgelendirilen takım tutucusu |
| `bad_ink` | Reddedilen bir değer veya çalışamayacak bir kesici: metin ve dış çizgi |
| `warn_ink` | Alet montajının bir uyarısı |
| `mount_axis` | Alet gövdesi sayfasının iş mili ekseni ve torna boyuna yön oku |
| `mount_radial` | Alet gövdesi sayfasının torna radyal yön oku |
| `mount_tip` | Alet gövdesi sayfasının alet ucu noktası |
| `mount_origin` | Alet gövdesi sayfasının model orijini halkası |
| `mount_hint` | Alet gövdesi sayfasının seçim ipucu metni |
| `close_hover` | Yüzen bir pencerenin kapatma düğmesinin, üzerine gelindiğindeki dolgusu |
| `close_ink` | Üzerine gelinen kapatma düğmesindeki çarpı işareti |

Bir tema, anlam taşıyan renkleri belirlemez: simülasyonun değerlendirme sonucu renkleri (temiz, kalan malzeme, fazla kesme, değerlendirilmedi), hareket türleri (ilerleme, hızlı hareket, dalma), seçim, sınırlama rolleri ve sayfaların uyarı, hata ve eksik metinleri. Her renk görme modunun (View tercihleri) kendi sabit renk kümesi vardır ve her küme, bu renkler o göz için birbirinden ayırt edilebilir kalacak şekilde sınanmıştır. Böyle bir anahtar içeren tema dosyası "unknown token" (bilinmeyen belirteç) iletisiyle reddedilir.

## Geometri (`geometry`, punto cinsinden)

Tüm kullanıcı arayüzünü büyütmek veya küçültmek için bu boyutları değiştirmeyin. **Settings > Appearance > UI scale** (75 % ile 250 % arası) ayarını ya da Ctrl+Plus, Ctrl+Minus ve Ctrl+0 tuşlarını kullanın. Arayüz ölçeği metinleri, simgeleri ve boşlukları birlikte değiştirir ve uygulama bunu bir sonraki açılış için saklar.

| Ayar | Neyi değiştirir | Aralık |
|---|---|---|
| `radius_widget` | Denetimlerin ve şerit hücrelerinin köşe radyüsü | 0 ile 12 arası |
| `radius_window` | Pencerelerin köşe radyüsü | 0 ile 24 arası |
| `radius_menu` | Menülerin ve listelerin köşe radyüsü | 0 ile 24 arası |
| `item_spacing_x`, `item_spacing_y` | Öğeler arasındaki boşluk | 0 ile 32 arası |
| `button_padding_x`, `button_padding_y` | Düğme iç boşluğu | 0 ile 32 arası |
| `control_height` | Giriş alanının en küçük yüksekliği | 12 ile 64 arası |
| `row_height` | Tarayıcı ağacı satırının yüksekliği | 12 ile 64 arası |
| `cell_h` | Şerit hücresinin yüksekliği | 24 ile 96 arası |
| `cell_w` | Şerit hücresinin en büyük genişliği | 24 ile 96 arası |
| `glyph_px` | Şerit simgesinin kenar uzunluğu | 8 ile 64 arası |
| `font_label` | Şerit simgesinin altındaki başlık | 6 ile 32 arası |
| `font_label_min` | Hücresine sığmayacak kadar uzun olan bir şerit başlığının en küçük boyutu. Hiçbir zaman `font_label` değerinden büyük olmaz | 6 ile 32 arası |
| `font_caption` | Şerit grubu başlığı | 6 ile 32 arası |
| `font_row` | Tarayıcı satırı etiketi | 6 ile 32 arası |
| `font_row_suffix` | Tarayıcı satırı son eki | 6 ile 32 arası |
| `ribbon_tab_h` | Şerit sekme satırının yüksekliği | 12 ile 48 arası |
| `ribbon_cell_top_gap` | Sekme satırından hücrelere kadar olan boşluk | 0 ile 24 arası |
| `ribbon_caption_gap` | Hücre kutusundan başlık satırına kadar olan boşluk | 0 ile 24 arası |
| `ribbon_caption_row_h` | Başlık satırının yüksekliği | 12 ile 48 arası |
| `ribbon_bottom_gap` | Başlık satırının altındaki boşluk | 0 ile 24 arası |
| `tree_glyph_px` | Tarayıcı ağacı simgesinin kenar uzunluğu | 8 ile 64 arası |
| `tree_inset_x` | Tarayıcı ağacı kökünün sol girintisi | 0 ile 32 arası |
| `tree_indent` | Tarayıcı ağacının her düzeyi için girinti | 0 ile 32 arası |
| `tree_eye_reserve` | Tarayıcı satırının görünürlük göz simgesi için ayrılan genişlik | 12 ile 64 arası |
| `tree_pad_x`, `tree_pad_y` | Tarayıcı üst başlığının ve satırının iç boşluğu | 0 ile 32 arası |
| `tree_suffix_gap` | Tarayıcı satırı etiketinden son ekine kadar olan boşluk | 0 ile 32 arası |
| `tree_header_boost` | Tarayıcı üst başlığı yazı tipine eklenen boyut | 0 ile 12 arası |
| `highlight_stroke_px` | Etkin bir ayırıcı çizginin, satır vurgusunun ve bırakma hedefinin çizgi kalınlığı | 0.5 ile 8 arası |
| `window_margin` | Yüzen bir pencerenin kenarı ile içeriği arasındaki boşluk | 0 ile 24 arası |
| `status_h` | Alttaki durum şeridinin yüksekliği | 16 ile 64 arası |
| `ribbon_tab_pad_x` | Şerit sekmesi adının her iki yanındaki boşluk | 2 ile 32 arası |
| `ribbon_tab_gap` | İki şerit sekmesi arasındaki boşluk | 0 ile 24 arası |
| `ribbon_tab_stroke` | Etkin şerit sekmesinin alt çizgisinin kalınlığı | 1 ile 8 arası |

Şeridin düğmeleri ve grup etiketleri, SolidCraft kitinin şeridindeki boyutları kullanır (#5889). `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` ve `ribbon_bottom_gap` ayarları tema dosyasından hâlâ yüklenir, ancak şerit bunları kullanmaz.

`op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` ve `font_op_tab` operasyon sekmesi ayarları artık yoktur (#5962). Bunları içeren bir tema dosyası yine de yüklenir. CamCraft bunları yok sayar ve her birini not eder.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).
