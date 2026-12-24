+++
title = "Komponen router pertama Anda"
description = "Programkan komponen dari bahan lembaran pada Sienci AltMill 4x4 (grblHAL) dan siapkan output untuk router bengkel RichAuto DSP A11."
weight = 5
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Panduan ini membahas pekerjaan router CNC untuk bahan lembaran, mulai dari setting benda kerja hingga file `.nc` yang sudah diperiksa, menggunakan profil mesin **Sienci AltMill 4x4** dari CamCraft dan post **grblHAL** bawaan (`assets/posts/grblhal.cps`), ditambah catatan bengkel untuk router **RichAuto DSP A11** dengan pengendali genggam.

Proyek pendamping di repositori: `examples/first-router-part.camproj` (pelat bracket `140 × 100 × 12 mm` yang diletakkan di tengah benda kerja lembaran `200 × 160 × 12 mm`). Anda dapat membukanya di aplikasi dengan **Open**, atau menjalankannya secara headless melalui [panduan CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Panduan langkah demi langkah: dari gambar kerja 2D hingga program router

Bagian-bagian di bawah ini membahas komponen pada proyek pendamping secara rinci. Langkah yang sama berlaku untuk komponen lembaran apa pun yang dipotong dari gambar kerja 2D:

1. **Siapkan lembaran dan mesin.** Muat mesin router Anda (misalnya **Tormach 24R** atau **Sienci AltMill 4x4**), atur benda kerja **Box** yang sesuai dengan tebal dan dimensi lembaran Anda di halaman **Stock**, lalu impor profil DXF 2D Anda ke permukaan atas benda kerja.
2. **Potong garis kontur dengan jembatan penahan.** Tambahkan operasi **2D Contour** pada rantai profil luar, pilih end mill rata (misalnya `EM-0400-2FL`), dan pada tab **Passes** atur **Tab count**, **Tab width** dan **Tab height** agar komponen tetap tertahan pada lembaran pada lintasan paling bawah. Jembatan penahan aktif bila `Tab count` lebih besar dari `0`; tidak ada sakelar terpisah. Klik **Generate** dan periksa lintasan pahat di viewport.
3. **Post lalu uji jalan di udara.** Klik **Post** untuk menulis file G-code bagi kontroler router Anda. Selalu lakukan uji jalan kering di udara di atas spoilboard sebelum memotong bahan.

## Mesin, benda kerja lembaran, dan G54 di sudut

1. **Pilih profil router dan post.** Buka pemilih mesin dan pilih **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, spindel `1200–24000 RPM`). Atur post processor ke **grblHAL** (`grblhal.cps`). Lihat [Mesin](@/guide/check-and-post/machines.md) untuk cara CamCraft memodelkan router dalam jenis mesin `mill`.
2. **Tentukan benda kerja lembaran (`Setup > Stock`).** Gunakan benda kerja `Box` berukuran `200 × 160 × 12 mm` di sekeliling model `140 × 100 × 12 mm`. Ini menyisakan tepi penahan selebar `30 mm` di keempat sisi untuk klem keliling, sekrup kuningan, atau selotip dua sisi di atas spoilboard MDF Anda.
3. **Modelkan klem jika letaknya dekat dengan pemotongan.** CamCraft belum memiliki pembuat khusus untuk spoilboard, meja vakum, atau klem pada router — modelkan klem fisik sebagai fixture (lihat [Pencekaman benda kerja](@/guide/set-up/workholding.md)) atau jaga tinggi retract dengan aman di atas kepala pengencang.
4. **Atur titik nol di sudut (`G54`).** Di **Setup > Origin**, letakkan `G54` di **sudut atas depan-kiri** benda kerja lembaran (`X = -100`, `Y = -80`, `Z = 12` dalam koordinat dokumen). Dalam G-code hasil post (`G54`), setiap koordinat X/Y tetap positif di dalam `0..200 mm × 0..160 mm`. Kedalaman potong bernilai negatif relatif terhadap permukaan atas lembaran: kontur mencapai `-12 mm`, dan mata bor mencapai `-14.803 mm` untuk tembusan (`1 mm` melewati diameter penuh ditambah `1.803 mm` untuk ujung mata bor `118°` di bawah benda kerja `12 mm`). Ini sesuai dengan pelat sentuh Z sudut atau puck nol yang diletakkan di atas lembaran. Lihat [Satuan dan koordinat](@/guide/reference/units-and-coordinates.md) untuk informasi lebih lanjut tentang orientasi WCS.

## Pemilihan pahat (pisau frais jari rata dan mata bor)

Buka **Setup > Tools** dan tambahkan dua pahat dari katalog:

- **Pisau frais jari rata (`EM-0600-4FL`):** diameter `6 mm`, radius sudut `0 mm`, panjang bagian pemotong `15 mm`, diameter shank `8 mm`, `9500 RPM`, kecepatan pemakanan `1800 mm/min`. Ujung rata memotong dasar pocket dan profil luar dengan pahat yang sama. Selalu bandingkan panjang bagian pemotong yang dapat dipakai dengan tebal lembaran sebelum memotong profil: di sini bagian pemotong `15 mm` melampaui lembaran `12 mm` dengan cadangan, sedangkan lembaran `18 mm` akan membuat shank `8 mm` yang lebih lebar menekan dinding benda kerja yang belum terpotong dan memicu penolakan karena jangkauan pahat.
- **Mata bor (`DR-0600`):** mata bor spiral `6 mm` (panjang bagian pemotong `18 mm`, `7500 RPM`, kecepatan pemakanan `620 mm/min`) untuk empat lubang pemasangan `Ø6.2 mm` di sudut. Mata bor spiral membuat lubang tembus sebelum pemotongan frais melonggarkan komponen.

Pada kayu kering, MDF, atau kayu lapis, atur **Coolant = Off** di setiap operasi agar post tidak menyalakan cairan pendingin banjir (`M8`). Lihat [Pahat](@/guide/set-up/tools.md) dan [Setting benda kerja](@/guide/set-up/setups.md).

## Urutan potong dan operasi

Urutkan operasi dari dalam ke luar agar lembaran di sekelilingnya tetap menahan komponen dengan kaku sampai pemotongan yang paling akhir (lihat [Urutan operasi](@/guide/check-and-post/order-of-operations.md) dan [Operasi 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (tab Drill > Drill).** Klik **Detect holes** pada `router-part` untuk mengisi keempat lubang tembus selagi lembaran masih utuh sepenuhnya. Biarkan **Cycle** pada `Auto` (`grblhal.cps` mem-post peck drilling `G73` pemutus geram bila peck `4 mm` diatur), **Clearance** pada `Top of stock + 15 mm`, **Retract** pada `Top of stock + 5 mm`, dan **Coolant = Off** (cairan pendingin mati). Lubang tembus yang terdeteksi mencakup tembusan `1 mm` melewati diameter penuh (ditambah ujung mata bor `1.803 mm` `118°`) di bawah benda kerja `12 mm`: dasar pengeboran hasil post adalah `-14.803 mm` dalam `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` untuk lubang pertama). Periksa kedalaman ini sebelum menjalankan mata bor.
2. **`2D Pocket1` (tab 2D > Pocket).** Pilih muka dasar ceruk tengah `50 × 30 × 4 mm` menggunakan `EM-0600-4FL`. Gunakan strategi `Waterline`, **Entry = Helix** (radius heliks `1.2 mm`), step over `3 mm`, kedalaman potong per lintasan (stepdown) `2 mm`, kecepatan pemakanan plunge `400 mm/min`, dan **Coolant = Off** (cairan pendingin mati).
3. **`2D Contour1` (tab 2D > Contour — terakhir, dengan jembatan penahan).** Pilih rantai tepi bawah luar `router-part` menggunakan pisau frais jari rata `EM-0600-4FL` yang sama sehingga `Drill` -> `Pocket` -> `Contour` hanya memerlukan satu kali penggantian pahat manual (`T1 M6` -> `T2 M6`):
   - Pertahankan **Side = Outside** dan kompensasi pahat **In computer** (`G40`).
   - Atur **Top** ke `Top of stock (0 mm)`, **Bottom** ke `Bottom of stock (0 mm)`, dan **Stepdown** ke `4 mm` (tiga lintasan kedalaman: `-4`, `-8`, `-12 mm`).
   - Pada tab **Passes**, atur jembatan penahan: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Pada lintasan kedalaman penuh yang terakhir, pahat melompati empat jembatan `8 mm` di keliling sehingga bracket yang sudah jadi tetap tertahan pada lembaran, bukan terlepas dan menghantam mata pahat.

## Simulasikan, periksa jarak aman, dan post ke `.nc`

Klik **Simulate**, geser melalui `Drill1` -> `2D Pocket1` -> `2D Contour1`, dan periksa **Deviate**:

- Pastikan ada `0` gouge (pemotongan berlebih ke komponen) dan konfirmasikan bahwa keempat jembatan penahan di keliling tetap tersambung ke sisa lembaran di bagian luar.
- Fillet sudut dalam kecil `3 mm` tetap tidak terpotong di dalam sudut pocket `90°` yang tajam (kelebihan bahan yang ditinggalkan oleh pisau frais jari `6 mm` karena penampangnya bundar, bukan gouge).
- Periksa jarak aman untuk kontur (`-12 mm` Z dalam `G54`) maupun tembusan mata bor (`-14.803 mm` Z: `1 mm` melewati diameter penuh ditambah ujung mata bor `1.803 mm` di bawah benda kerja `12 mm`). Pastikan spoilboard mengizinkan penetrasi ini dan semua sekrup serta pengencang lain tidak terkena lintasan mata bor dan lintasan kontur di seluruh kedalaman potongnya.

Klik **Post** (dengan **grblHAL** terpilih) untuk menulis `first-router-part.nc`. Program yang valid diawali dengan header metrik dari `grblhal.cps`, mengangkat melalui `G53 G0 Z0` sebelum setiap `T<n> M6`, menjalankan `G54`, peck drilling `G73` untuk `Drill1`, gerakan masuk heliks untuk `2D Pocket1`, lintasan keliling berjembatan penahan untuk `2D Contour1`, dan berakhir dengan bersih menggunakan `G53 G0 Z0` / `M30` (serta tidak mengeluarkan baris `G43`, `G49`, atau `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Penolakan umum pada router

Beberapa gerbang pengaman melindungi pekerjaan router sebelum file `.nc` ditulis (lihat [Post dan verifikasi](@/guide/check-and-post/posting.md) dan [Referensi penolakan](@/guide/reference/refusals.md)):

- **Kompensasi pahat `G41` / `G42`:** `grblhal.cps` menolak kompensasi Control atau Wear dan menyebutkan namanya dalam pesan (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Biarkan **In computer** tetap terpilih.
- **Penguliran kaku (`G84`):** `grblhal.cps` menolak siklus penguliran tap `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Tinggi clearance atau retract tidak ada / `AfterOperation::Home`:** `grblhal.cps` menolak operasi tanpa bidang clearance atau retract yang dinyatakan, dan menolak tindakan `Home` setelah suatu operasi.
- **Batas putaran spindel:** nilai RPM di atas `24000` (atau nilai negatif/nilai yang bukan bilangan berhingga) ditolak berdasarkan rentang spindel `Sienci AltMill 4x4`.
- **Probing pada grblHAL:** operasi probing ditolak oleh `grblhal.cps`.
- **Jangkauan shank dan tabrakan dengan meja / fixture:** pemotongan tembus yang dalam, yang melebihi `flute_len` yang dapat dipakai dengan shank yang lebih besar, atau lintasan pahat yang mengalami tabrakan dengan fixture atau batas Z, gagal dalam verifikasi dan memblokir posting.

## Router bengkel dengan RichAuto DSP A11

CamCraft menyertakan post khusus `richauto.cps` untuk **RichAuto DSP A11**. Post ini menulis file `.mmg` metrik. Profil mesin Laguna dan Grizzly belum disertakan; konfigurasikan dan periksa file mesin untuk router Anda. Program grblHAL di atas bukan program RichAuto.

Secara bawaan, post RichAuto memakai satu pahat per program. Pergantian manual di dalam satu program memerlukan opsi post `ReadT`, pendant yang disetel ke Read T, dan file mesin yang menyatakan pergantian pahat manual. Ikuti praktik persiapan kontroler berikut dari manual operator OEM RichAuto DSP A11 yang tersedia untuk umum:

- **Pemformatan stik USB (`FAT16` / `FAT32`) dan nama file `8.3`:** Format flash drive USB sebagai **`FAT32`** (atau `FAT16`; drive `2–8 GB` biasanya paling andal — hindari exFAT atau NTFS) dan beri setiap file nama ASCII huruf besar yang mengikuti format **`8.3`** secara ketat, tanpa spasi (misalnya `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Salin program yang lebih besar dari beberapa ratus kilobyte dari `U-Disk` ke memori internal DSP (`512 MB`) sebelum menekan start agar putusnya sambungan USB tidak dapat menghentikan gerakan di tengah pemotongan.
- **Periksa `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Setel **`AbsCntr = Off`** agar pusat busur inkremental (`I`/`J`, sesuai dengan `G91.1`) yang digunakan, bukan menafsirkan `I`/`J` sebagai koordinat pusat absolut, yang merusak busur kecil menjadi lingkaran besar yang menyapu.
  - Periksa `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49`, dan `Ign G40` terhadap pengawatan router Anda sebelum memotong benda kerja.
- **Kalibrasi puck touch-off Z Anda (`C.A.D Thickness`):** Ukur tinggi puck touch-off aluminium atau kuningan dalam milimeter dengan jangka sorong dan simpan angka yang persis itu di **`MENU -> Machine Setup -> C.A.D Thickness`**. Lakukan jog X dan Y ke sudut depan kiri lembaran Anda (`G54` `(0, 0)`) lalu tekan **`XY→0`** untuk menetapkan titik nol kerja X/Y. **`ORIGIN/OK`** kembali ke titik nol kerja yang sudah ada; tombol ini tidak menetapkan titik nol. Lihat [manual OEM RichAuto A11, bagian 2.3 dan 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Letakkan puck rata pada permukaan lembaran di bawah mata pahat (pasang klip ground jika diperlukan), lalu tekan **`ON/OFF + MENU`** untuk menolkan Z secara otomatis (atau lakukan touch-off dengan kertas perasa dan nolkan Z secara manual).
- **Gunakan satu file `.mmg` per mata pahat dengan pengaturan post bawaan.** Lakukan suppress pada operasi milik pahat lainnya di CamCraft, pilih post RichAuto DSP A11, lalu lakukan post satu file **satu pahat** untuk setiap pahat: `DRILL1.MMG` untuk `DR-0600`, kemudian `MILL1.MMG` untuk `EM-0600-4FL`. Periksa pengaturan program dan pendant untuk titik nol kerja dan jarak aman yang dimaksud sebelum melakukan **potong udara** di atas benda kerja. Syarat untuk pergantian manual di dalam satu program disebutkan di atas.

## Daftar periksa tangkapan layar

Pengambilan gambar UI secara headless tersedia. Gambar panduan berikut masih perlu diambil dan diperiksa:

- Kotak benda kerja (`200 × 160 × 12 mm`), model braket, dan titik nol `G54` di depan kiri
- Gerak masuk miring heliks `2D Pocket1` dan lintasan kontur pada Z konstan yang konsentris di dalam ceruk tengah
- Jalur keliling `2D Contour1` yang memperlihatkan empat jembatan penahan `8 mm` pada lintasan terakhir
- Tampilan pembuangan bahan `Simulate` + `Deviate` dari braket ber-tab yang sudah selesai

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
