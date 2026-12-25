> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Buat tema

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

`assets/themes/theme.json.example` menyenaraikan setiap tetapan yang boleh ditetapkan oleh fail tema. Setiap tetapan mempunyai nilai lalainya (tema gelap).

1. Salin `theme.json.example` kepada nama baharu yang berakhir dengan `.json`, dalam folder yang sama. Aplikasi hanya menyenaraikan fail `.json`, jadi ia tidak sekali-kali menyenaraikan contoh itu.
2. Ubah `descriptor.name`. Tetapkan `base` kepada `dark` atau `light`.
3. Ubah nilai yang anda mahu. Padamkan tetapan yang anda tidak mahu ubah: tetapan yang tidak dimasukkan dalam fail mengekalkan nilai `base`. Ada satu pengecualian: warna kubus pandangan, penanda, paksi dan tuding (`cube_edge` hingga `viewport_hover`) mengikut `viewport`. Jika `viewport` menjadikan pandangan 3D cerah pada asas gelap, atau gelap pada asas cerah, setiap warna ini yang tidak dimasukkan dalam fail mengambil nilai daripada tema terbina dalam yang satu lagi.
4. Pilih tema itu dalam penukar tema.

Pemuat menolak fail, dengan menyebut nama fail itu, apabila sesuatu warna bukan `#rrggbb` atau `#rrggbbaa`, apabila sesuatu nama tetapan tidak dikenali, atau apabila teks tidak boleh dibaca pada latar belakangnya. Nilai geometri di luar julatnya dihadkan kepada julat itu.

## Warna (`colors`)

| Tetapan | Perkara yang diubahnya |
|---|---|
| `ink` | Latar tetingkap dan panel |
| `ink_alt` | Latar reben, pelayar dan pengepala |
| `well` | Medan input dan ruang lekuk kosong |
| `text` | Teks isi |
| `text_dim` | Teks sekunder |
| `text_faint` | Teks yang dilumpuhkan dan teks petunjuk |
| `border` | Garisan antara kawasan |
| `accent` | Warna aksen pemilihan dan tuding |
| `accent_hover` | Warna aksen apabila penuding berada di atasnya |
| `field_bg` | Latar medan input |
| `field_hover` | Latar medan input di bawah penuding |
| `field_active` | Latar medan input semasa ia disunting |
| `selection_bg` | Pemilihan teks dan serlahan senarai terbuka |
| `selection_stroke` | Garis bentuk pemilihan |
| `viewport` | Latar pandangan 3D |
| `ribbon_ink` | Warna dakwat glif reben biasa |
| `handle_shade` | Bayang di bawah pemegang seret untuk alih atau pusing, paparan bacaannya, dan triad titik asal |
| `handle_text` | Teks bacaan pemegang seret untuk alih atau pusing dalam pandangan 3D |
| `pick_rim` | Bingkai titik yang dipilih dalam pandangan 3D |
| `cube_edge` | Garis bentuk muka kubus pandangan dan butang navigasi |
| `cube_label` | Label muka kubus pandangan |
| `cube_glyph_on` | Glif butang navigasi yang dihidupkan |
| `cube_glyph_off` | Glif butang navigasi yang dimatikan |
| `viewport_hint` | Petunjuk kawalan di sudut pandangan 3D |
| `marker_stem` | Batang penanda mata alat semasa main balik |
| `marker_ring` | Gelang penanda mata alat semasa main balik |
| `marker_dot` | Titik tengah penanda mata alat semasa main balik |
| `axis_x` | Paksi X bagi butang Axes dan pemegang seret |
| `axis_y` | Paksi Y bagi butang Axes dan pemegang seret |
| `axis_z` | Paksi Z bagi butang Axes dan pemegang seret |
| `viewport_hover` | Titik tuding pada kubus pandangan dan faset bahagian yang dimesin yang sedang dituding |
| `overlay_panel` | Latar panel kemajuan penjanaan di atas pandangan 3D |
| `overlay_edge` | Garis bentuk panel kemajuan penjanaan |
| `overlay_text` | Teks panel kemajuan penjanaan, serta bingkai dan teks petunjuk untuk melepaskan fail |
| `overlay_track` | Trek bar kemajuan penjanaan |
| `drop_veil` | Tirai di atas paparan 3D semasa fail diseret di atas tetingkap |
| `empty_hint` | Teks paparan 3D yang kosong |
| `pick_halo` | Halo gelap di bawah tepi yang dipilih dan di bawah baris senarai Geometry yang dilalui penuding |
| `plate_hole` | Tanda silang lubang serta nama baris dan lajur plat lekapan |
| `plate_dowel` | Bentuk berlian cemat penetap pada plat lekapan |
| `gcode_line` | Pergerakan bagi baris G-code yang dipilih, dalam paparan 3D |
| `tool_ground` | Latar belakang pratonton mata alat, pemegang alat dan profil |
| `tool_axis` | Garis tengah pratonton mata alat |
| `tool_grid` | Garis aras pratonton profil mata alat |
| `tool_flute` | Jalur pemotongan pada pratonton mata alat |
| `tool_shank` | Batang pada pratonton mata alat dan pada imej kecil pustaka |
| `tool_body` | Jasad pemegang alat pada pratonton mata alat atau pemegang alat |
| `tool_edge` | Garis bentuk pratonton mata alat atau pemegang alat |
| `tool_holder` | Garis bentuk pemegang alat dalam profil mata alat dan pratonton mata alat; isiannya ialah warna ini, separa lut sinar |
| `tool_note` | Nota dan label dalam pratonton mata alat dan pemegang alat |
| `tool_dim` | Garis dimensi pada pandangan pemegang alat dan pandangan sisi |
| `thumb_flute` | Bahagian pemotongan pada imej kecil pustaka data mata alat |
| `tool_model_flute` | Bahagian pemotongan (seruling) pada pratonton mata alat 3D, dengan teduhan mengikut cahaya |
| `tool_model_shank` | Batang pada pratonton mata alat 3D, dibayangi oleh cahaya |
| `tool_model_holder` | Pemegang alat pada pratonton mata alat 3D, dibayangi oleh cahaya |
| `bad_ink` | Nilai yang ditolak atau perkakas pemotongan yang tidak boleh berfungsi: teks dan garis bentuk |
| `warn_ink` | Amaran bagi pemasangan mata alat |
| `mount_axis` | Paksi pengumpar pada halaman jasad mata alat, dan anak panah arah memanjang mesin larik |
| `mount_radial` | Anak panah jejarian mesin larik pada halaman jasad mata alat |
| `mount_tip` | Titik hujung mata alat pada halaman jasad mata alat |
| `mount_origin` | Gelang titik asal model pada halaman jasad mata alat |
| `mount_hint` | Teks petunjuk pemilihan pada halaman jasad mata alat |
| `close_hover` | Isian butang tutup tetingkap terapung apabila penuding berada di atasnya |
| `close_ink` | Tanda pangkah pada butang tutup apabila penuding berada di atasnya |

Tema tidak menetapkan warna yang membawa makna: warna keputusan simulasi (bersih, baki bahan, pemotongan yang termasuk ke dalam bahagian, tidak dinilai), jenis pergerakan (hantaran, pergerakan pantas, terjun), pemilihan, peranan sempadan, serta teks pada halaman yang menandakan amaran, ralat dan perkara yang tiada. Setiap mod penglihatan warna (View preferences) mempunyai set tetapnya sendiri, dan setiap set diuji supaya warna-warna ini kekal boleh dibezakan oleh penglihatan tersebut. Fail tema yang mempunyai kunci sedemikian ditolak dengan "unknown token" (token tidak dikenali).

## Geometri (`geometry`, dalam point)

Untuk membesarkan atau mengecilkan seluruh UI, jangan ubah saiz-saiz ini. Gunakan **Settings > Appearance > UI scale** (75 % hingga 250 %), atau Ctrl+Plus, Ctrl+Minus dan Ctrl+0. Skala UI mengubah teks, ikon dan jarak secara serentak, dan aplikasi menyimpannya untuk permulaan yang seterusnya.

| Tetapan | Perkara yang diubahnya | Julat |
|---|---|---|
| `radius_widget` | Jejari selekoh kawalan dan sel reben | 0 hingga 12 |
| `radius_window` | Jejari selekoh tetingkap | 0 hingga 24 |
| `radius_menu` | Jejari selekoh menu dan senarai | 0 hingga 24 |
| `item_spacing_x`, `item_spacing_y` | Jarak antara item | 0 hingga 32 |
| `button_padding_x`, `button_padding_y` | Pelapik butang | 0 hingga 32 |
| `control_height` | Tinggi minimum medan input | 12 hingga 64 |
| `row_height` | Tinggi baris pepohon pelayar | 12 hingga 64 |
| `cell_h` | Tinggi sel reben | 24 hingga 96 |
| `cell_w` | Lebar terbesar sel reben | 24 hingga 96 |
| `glyph_px` | Panjang sisi glif reben | 8 hingga 64 |
| `font_label` | Kapsyen di bawah glif reben | 6 hingga 32 |
| `font_label_min` | Saiz terkecil bagi kapsyen reben yang terlalu panjang untuk selnya. Saiznya tidak pernah lebih besar daripada `font_label` | 6 hingga 32 |
| `font_caption` | Kapsyen kumpulan reben | 6 hingga 32 |
| `font_row` | Label baris pelayar | 6 hingga 32 |
| `font_row_suffix` | Akhiran baris pelayar | 6 hingga 32 |
| `ribbon_tab_h` | Tinggi baris tab reben | 12 hingga 48 |
| `ribbon_cell_top_gap` | Jarak dari baris tab ke sel | 0 hingga 24 |
| `ribbon_caption_gap` | Jarak dari kotak sel ke baris kapsyen | 0 hingga 24 |
| `ribbon_caption_row_h` | Tinggi baris kapsyen | 12 hingga 48 |
| `ribbon_bottom_gap` | Jarak di bawah baris kapsyen | 0 hingga 24 |
| `tree_glyph_px` | Panjang sisi glif pepohon pelayar | 8 hingga 64 |
| `tree_inset_x` | Inset kiri akar pepohon pelayar | 0 hingga 32 |
| `tree_indent` | Inden bagi setiap aras pepohon pelayar | 0 hingga 32 |
| `tree_eye_reserve` | Lebar yang dikhaskan untuk ikon mata keterlihatan pada baris pelayar | 12 hingga 64 |
| `tree_pad_x`, `tree_pad_y` | Pelapik pengepala dan baris pelayar | 0 hingga 32 |
| `tree_suffix_gap` | Jarak dari label baris pelayar ke akhirannya | 0 hingga 32 |
| `tree_header_boost` | Saiz tambahan bagi fon pengepala pelayar | 0 hingga 12 |
| `highlight_stroke_px` | Lebar garisan bagi garis pemisah aktif, sorotan baris dan sasaran lepas | 0.5 hingga 8 |
| `window_margin` | Ruang antara tepi tetingkap terapung dengan kandungannya | 0 hingga 24 |
| `status_h` | Tinggi jalur status di bahagian bawah | 16 hingga 64 |
| `ribbon_tab_pad_x` | Ruang pada setiap sisi nama tab reben | 2 hingga 32 |
| `ribbon_tab_gap` | Jarak antara dua tab reben | 0 hingga 24 |
| `ribbon_tab_stroke` | Ketebalan garis bawah tab reben yang aktif | 1 hingga 8 |

Butang dan label kumpulan pada reben menggunakan saiz reben kit SolidCraft (#5889). Tetapan `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` dan `ribbon_bottom_gap` masih dimuatkan daripada fail tema, tetapi reben tidak menggunakannya.

Tetapan tab operasi `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` dan `font_op_tab` tidak lagi wujud (#5962). Fail tema yang mengandunginya masih boleh dimuatkan. CamCraft mengabaikannya dan mencatat setiap satu.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
