> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Membuat tema

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

`assets/themes/theme.json.example` mencantumkan setiap pengaturan yang dapat diatur oleh file tema. Setiap pengaturan memiliki nilai default-nya (tema gelap).

1. Salin `theme.json.example` ke nama baru yang berakhiran `.json`, di folder yang sama. Aplikasi hanya mendaftar file `.json`, sehingga contoh tersebut tidak pernah muncul dalam daftar.
2. Ubah `descriptor.name`. Atur `base` ke `dark` atau `light`.
3. Ubah nilai yang Anda inginkan. Hapus pengaturan yang tidak ingin Anda ubah: pengaturan yang tidak dicantumkan dalam file tetap memakai nilai dari `base`. Ada satu pengecualian: warna kubus tampilan, penanda, sumbu, dan hover (`cube_edge` hingga `viewport_hover`) mengikuti `viewport`. Jika `viewport` membuat tampilan 3D terang pada dasar gelap, atau gelap pada dasar terang, setiap warna tersebut yang tidak dicantumkan dalam file memakai nilai dari tema bawaan lainnya.
4. Pilih tema tersebut di pengalih tema.

Pemuat menolak file, dengan menyebutkan nama file itu, jika suatu warna bukan `#rrggbb` atau `#rrggbbaa`, jika suatu nama pengaturan tidak dikenal, atau jika teks tidak terbaca di atas latarnya. Nilai geometri di luar rentangnya dibatasi ke rentang tersebut.

## Warna (`colors`)

| Pengaturan | Yang diubah |
|---|---|
| `ink` | Latar jendela dan panel |
| `ink_alt` | Latar ribbon, browser, dan header |
| `well` | Kolom input dan area cekung yang kosong |
| `text` | Teks isi |
| `text_dim` | Teks sekunder |
| `text_faint` | Teks nonaktif dan teks petunjuk |
| `border` | Garis antararea |
| `accent` | Aksen pilihan dan hover |
| `accent_hover` | Aksen saat penunjuk berada di atasnya |
| `field_bg` | Latar kolom input |
| `field_hover` | Latar kolom input di bawah penunjuk |
| `field_active` | Latar kolom input saat sedang diedit |
| `selection_bg` | Pilihan teks dan sorotan daftar yang terbuka |
| `selection_stroke` | Garis kontur suatu pilihan |
| `viewport` | Latar tampilan 3D |
| `ribbon_ink` | Tinta glyph ribbon polos |
| `handle_shade` | Bayangan di bawah pegangan geser atau putar, pembacaan nilainya, dan triad titik nol |
| `handle_text` | Teks pembacaan nilai pegangan geser atau putar di tampilan 3D |
| `pick_rim` | Tepi lingkar titik yang dipilih di tampilan 3D |
| `cube_edge` | Garis kontur muka kubus tampilan dan tombol navigasi |
| `cube_label` | Label muka kubus tampilan |
| `cube_glyph_on` | Glyph tombol navigasi yang aktif |
| `cube_glyph_off` | Glyph tombol navigasi yang nonaktif |
| `viewport_hint` | Petunjuk kendali di sudut tampilan 3D |
| `marker_stem` | Batang penanda pahat selama pemutaran |
| `marker_ring` | Cincin penanda pahat selama pemutaran |
| `marker_dot` | Titik tengah penanda pahat selama pemutaran |
| `axis_x` | Sumbu X pada tombol Axes dan pada pegangan |
| `axis_y` | Sumbu Y pada tombol Axes dan pada pegangan |
| `axis_z` | Sumbu Z pada tombol Axes dan pada pegangan |
| `viewport_hover` | Titik hover pada kubus tampilan dan facet yang di-hover pada komponen yang dimesin |
| `overlay_panel` | Latar panel progres pembuatan di atas tampilan 3D |
| `overlay_edge` | Garis kontur panel progres pembuatan |
| `overlay_text` | Teks panel kemajuan pembuatan, serta bingkai dan teks petunjuk saat file akan dilepas |
| `overlay_track` | Alur latar bilah kemajuan pembuatan |
| `drop_veil` | Selubung di atas tampilan 3D saat file diseret di atas jendela |
| `empty_hint` | Teks pada tampilan 3D yang kosong |
| `pick_halo` | Halo gelap di bawah tepi yang dipilih dan di bawah baris daftar Geometry saat ditunjuk kursor |
| `plate_hole` | Tanda silang lubang serta nama baris dan kolom pada pelat fixture |
| `plate_dowel` | Tanda belah ketupat untuk pasak pada pelat fixture |
| `gcode_line` | Gerakan dari baris G-code yang dipilih, pada tampilan 3D |
| `tool_ground` | Latar pratinjau pahat, pemegang pahat, dan profil |
| `tool_axis` | Garis sumbu pada pratinjau pahat |
| `tool_grid` | Garis ketinggian pada pratinjau profil pahat |
| `tool_flute` | Pita bagian potong pada pratinjau pahat |
| `tool_shank` | Shank pada pratinjau pahat dan pada gambar mini pustaka |
| `tool_body` | Bodi pemegang pahat pada pratinjau pahat atau pemegang pahat |
| `tool_edge` | Garis luar pada pratinjau pahat atau pemegang pahat |
| `tool_holder` | Garis luar pemegang pahat pada profil pahat dan pratinjau pahat; isiannya berwarna sama, sebagian transparan |
| `tool_note` | Catatan dan label pada pratinjau pahat dan pemegang pahat |
| `tool_dim` | Garis dimensi pada tampak pemegang pahat dan tampak samping |
| `thumb_flute` | Bagian potong pada gambar mini pustaka pahat |
| `tool_model_flute` | Bagian potong (alur sayat) pada pratinjau pahat 3D, diarsir oleh cahaya |
| `tool_model_shank` | Shank pada pratinjau pahat 3D, diarsir oleh cahaya |
| `tool_model_holder` | Pemegang pahat pada pratinjau pahat 3D, diarsir oleh cahaya |
| `bad_ink` | Nilai yang ditolak atau pahat yang tidak dapat bekerja: teks dan garis luar |
| `warn_ink` | Peringatan dari perakitan pahat |
| `mount_axis` | Sumbu spindel pada halaman bodi pahat, dan panah arah memanjang bubut |
| `mount_radial` | Panah radial bubut pada halaman bodi pahat |
| `mount_tip` | Titik ujung pahat pada halaman bodi pahat |
| `mount_origin` | Cincin titik nol model pada halaman bodi pahat |
| `mount_hint` | Teks petunjuk pemilihan pada halaman bodi pahat |
| `close_hover` | Isian tombol tutup jendela mengambang saat ditunjuk kursor |
| `close_ink` | Tanda silang pada tombol tutup yang sedang ditunjuk kursor |

Tema tidak mengatur warna yang mengandung arti: warna hasil penilaian simulasi (bersih, material sisa, gouge, tidak dinilai), jenis gerakan (asutan, gerakan cepat, plunge), pilihan, peran garis batas, serta teks peringatan, kesalahan, dan data hilang pada halaman. Setiap mode penglihatan warna (preferensi View) memiliki set warna tetapnya sendiri, dan setiap set diuji agar warna-warna ini tetap dapat dibedakan oleh penglihatan tersebut. File tema yang memuat kunci seperti itu ditolak dengan "unknown token" (token tidak dikenal).

## Geometri (`geometry`, dalam poin)

Untuk memperbesar atau memperkecil seluruh UI, jangan ubah ukuran-ukuran ini. Gunakan **Settings > Appearance > UI scale** (75 % hingga 250 %), atau Ctrl+Plus, Ctrl+Minus, dan Ctrl+0. Skala UI mengubah teks, ikon, dan jarak secara bersamaan, dan aplikasi menyimpannya untuk dipakai saat dijalankan berikutnya.

| Pengaturan | Yang diubah | Rentang |
|---|---|---|
| `radius_widget` | Radius sudut elemen kontrol dan sel ribbon | 0 hingga 12 |
| `radius_window` | Radius sudut jendela | 0 hingga 24 |
| `radius_menu` | Radius sudut menu dan daftar | 0 hingga 24 |
| `item_spacing_x`, `item_spacing_y` | Jarak antar-item | 0 hingga 32 |
| `button_padding_x`, `button_padding_y` | Padding tombol | 0 hingga 32 |
| `control_height` | Tinggi minimum kolom input | 12 hingga 64 |
| `row_height` | Tinggi baris pohon browser | 12 hingga 64 |
| `cell_h` | Tinggi sel ribbon | 24 hingga 96 |
| `cell_w` | Lebar terbesar sel ribbon | 24 hingga 96 |
| `glyph_px` | Ukuran sisi ikon ribbon | 8 hingga 64 |
| `font_label` | Keterangan di bawah ikon ribbon | 6 hingga 32 |
| `font_label_min` | Ukuran terkecil keterangan ribbon yang terlalu panjang untuk selnya. Ukuran ini tidak pernah lebih besar daripada `font_label` | 6 hingga 32 |
| `font_caption` | Keterangan grup ribbon | 6 hingga 32 |
| `font_row` | Label baris browser | 6 hingga 32 |
| `font_row_suffix` | Akhiran baris browser | 6 hingga 32 |
| `ribbon_tab_h` | Tinggi baris tab ribbon | 12 hingga 48 |
| `ribbon_cell_top_gap` | Jarak dari baris tab ke sel | 0 hingga 24 |
| `ribbon_caption_gap` | Jarak dari kotak sel ke baris keterangan | 0 hingga 24 |
| `ribbon_caption_row_h` | Tinggi baris keterangan | 12 hingga 48 |
| `ribbon_bottom_gap` | Jarak di bawah baris keterangan | 0 hingga 24 |
| `tree_glyph_px` | Ukuran sisi ikon pohon browser | 8 hingga 64 |
| `tree_inset_x` | Inset kiri akar pohon browser | 0 hingga 32 |
| `tree_indent` | Indentasi untuk setiap tingkat pohon browser | 0 hingga 32 |
| `tree_eye_reserve` | Lebar yang disediakan untuk ikon mata visibilitas pada baris browser | 12 hingga 64 |
| `tree_pad_x`, `tree_pad_y` | Padding header dan baris browser | 0 hingga 32 |
| `tree_suffix_gap` | Jarak dari label baris browser ke akhirannya | 0 hingga 32 |
| `tree_header_boost` | Tambahan ukuran font header browser | 0 hingga 12 |
| `highlight_stroke_px` | Tebal garis untuk garis pemisah aktif, sorotan baris, dan target pelepasan | 0.5 hingga 8 |
| `window_margin` | Jarak antara tepi jendela mengambang dan isinya | 0 hingga 24 |
| `status_h` | Tinggi bilah status di bagian bawah | 16 hingga 64 |
| `ribbon_tab_pad_x` | Jarak di setiap sisi nama tab ribbon | 2 hingga 32 |
| `ribbon_tab_gap` | Jarak antara dua tab ribbon | 0 hingga 24 |
| `ribbon_tab_stroke` | Tebal garis bawah tab ribbon yang aktif | 1 hingga 8 |

Tombol dan label grup pada ribbon memakai ukuran ribbon dari kit SolidCraft (#5889). Pengaturan `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h`, dan `ribbon_bottom_gap` masih dimuat dari file tema, tetapi ribbon tidak memakainya.

Pengaturan tab operasi `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius`, dan `font_op_tab` sudah tidak ada (#5962). File tema yang memuatnya masih dapat dimuat. CamCraft mengabaikannya dan mencatat masing-masing.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
