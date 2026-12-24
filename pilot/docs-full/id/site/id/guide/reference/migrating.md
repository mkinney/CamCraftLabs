+++
title = "Beralih dari sistem CAM lain"
description = "Apa yang dapat Anda bawa ke CamCraft dari sistem CAM Anda saat ini, cara membawanya, dan apa yang harus Anda buat ulang."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

CamCraft membaca formatnya sendiri dan format netral. CamCraft tidak membaca file pustaka pahat, file proyek, atau post-processor dari sistem CAM lain mana pun, dan tidak ada langkah di sini yang memintanya melakukan itu. Anda memindahkan sebuah komponen dan daftar pahat dalam format biasa, lalu membuat ulang sisanya. Halaman ini menjelaskan langkah-langkahnya, dimulai dari pahat.

## Upgrade ke 0.26.0

CamCraft 0.26.0 menyimpan proyek dalam format **78**. Versi ini membuka proyek lama yang didukung dan mengonversinya saat dimuat. Build yang lebih lama, termasuk 0.25.0, menolak proyek yang disimpan oleh 0.26.0. Simpan salinan lama jika orang lain masih memerlukan build yang lebih lama. Perubahan format ini mencakup arti lebar tali busur pada Deburr, urutan pembuatan setting benda kerja, dan reservasi pahat yang tersimpan.

Buat ulang (generate) setiap operasi **part-off** sebelum melakukan post pada proyek lama. Lebar kerf sekarang seluruhnya berada di sisi batang dari bidang parting; lintasan cache yang lebih lama tidak dapat di-post sebelum dibuat ulang.

Rilis-rilis berikutnya mengubah format proyek lagi. Catatan rilis mencantumkan setiap perubahan, dan CamCraft yang lebih lama menolak proyek yang lebih baru.

Untuk file **STEP** tanpa satuan panjang, aplikasi desktop menanyakan apakah model digambar dalam **milimeter** atau **inci**. Pilih satuan yang dimaksud; Cancel tidak mengimpor apa pun. CamCraft tidak lagi menganggap satuannya milimeter. Impor melalui MCP dan skrip harus menyatakan `units` (`"mm"` atau `"in"`). Lihat [Satuan dan koordinat](@/guide/reference/units-and-coordinates.md#imported-models) untuk aturan satuan yang berlaku serta batasan untuk pemegang pahat dan fixture.

## Alat

Alurnya adalah: ekspor daftar pahat dari sistem CAM Anda saat ini dalam bentuk netral (kebanyakan sistem dapat menulis daftar pahat berupa CSV atau spreadsheet), petakan kolom-kolomnya ke bidang data pahat CamCraft, tulis file pustaka pahat CamCraft, lalu impor file tersebut.

Tabel pahat Tormach PathPilot (`.csv`) atau tabel Hurco WinMax (`.TCM`) tidak memerlukan file seperti itu: CamCraft mengimpornya secara langsung. Lihat [Tabel pahat mesin](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### File pustaka pahat

Pustaka pahat adalah file JSON dalam format `camcraft-tools` milik CamCraft sendiri, versi 1. Aplikasi menyarankan ekstensi `.camtools`; nama `.json` juga dapat digunakan. Bentuknya seperti ini:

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

- `format` harus persis seperti yang ditunjukkan. `version` bernilai 1 untuk bentuk sederhana ini; CamCraft membaca versi 1 sampai 11 (pahat dengan `max_chip_load` yang dinyatakan menjadikan file versi 11). `units` bersifat opsional, dan jika ada harus bernilai `"mm"`: setiap panjang dalam file dinyatakan dalam milimeter, apa pun satuan yang ditampilkan aplikasi. Konversikan lembar data pahat yang bersatuan inci ke milimeter sebelum menulis file.
- Setiap pahat memerlukan `name` yang tidak kosong dan unik. Nama yang berulang, definisi yang tidak ada, atau definisi yang gagal dalam pemeriksaan kewajaran CamCraft menyebabkan seluruh file ditolak, dengan menyebut nama yang bermasalah; tidak ada yang diimpor setengah-setengah.
- Daftar polos berisi objek `{name, definition}` tanpa pembungkus (envelope) juga diterima.

`definition` sebuah pahat memuat bidang-bidang berikut. Setiap bidang wajib diisi kecuali ditandai opsional; gunakan `0` jika suatu bidang tidak berlaku untuk jenis pahat tersebut:

| Isian | Arti |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, jenis pembubutan `turning`, `groove`, `thread` dan `form`, serta lainnya; untuk jenis yang tidak tercantum di sini, salin kata dari hasil ekspor pahat berjenis tersebut (lihat di bawah). |
| `diameter` | Diameter pemotongan, mm. Harus di atas 0 dan paling besar 500. |
| `corner_r` | Radius sudut, mm. `0` untuk end mill rata; paling besar setengah diameter. |
| `tip_angle` | Sudut ujung total (included) dalam derajat, dibaca oleh mata bor (misalnya `118`). Opsional, nilai bawaannya `0`. |
| `pitch` | Pitch ulir dalam mm per putaran, dibaca oleh tap. Opsional, nilai bawaannya `0`. |
| `flute_len` | Panjang flute pemotong, mm. |
| `shank_d`, `shank_len` | Diameter dan panjang shank, mm. |
| `holder_d`, `holder_len` | Diameter dan panjang silinder pemegang pahat, mm: bodi pemegang pahat sederhana yang digunakan oleh pemeriksaan tabrakan. |
| `material_group` | Label teks untuk bahan yang menjadi acuan kecepatan yang disarankan. |
| `rpm`, `feed` | Putaran spindel (rpm) dan kecepatan pemakanan (mm/min) yang disarankan. |

Bidang opsional mencakup `flutes` (jumlah mata potong, yang dibaca oleh saran kecepatan pemakanan per gigi) dan `number` (nomor pahat pada kontroler; tanpa bidang ini, pahat di-post dengan nomor sesuai posisinya dalam daftar).

Cara tercepat untuk melihat semua bidang bagi jenis yang Anda perlukan adalah menambahkan satu pahat jenis tersebut di aplikasi, menjalankan **Export library...** pada halaman **Tool library**, lalu membuka file-nya; hasil ekspor berupa JSON berformat rapi yang dapat Anda baca dan sunting secara manual.

### Contoh pengerjaan: CSV ke `camcraft-tools`

Misalkan hasil ekspor daftar pahat Anda seperti ini (panjang dalam mm; nama kolom mengikuti apa pun yang ditulis sistem Anda, Anda hanya perlu memetakannya sekali):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

File CamCraft yang bersesuaian memuat tiga pahat yang sama:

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

Perhatikan apa saja yang harus diputuskan dalam konversi ini. Kolom `stick_out` menjadi `shank_len`; ukuran pemegang pahat tidak ada dalam CSV, sehingga skrip memasukkan satu silinder pemegang pahat bawaan (di sini 40 mm kali 50 mm) yang nantinya Anda ganti dengan pemegang pahat Anda yang sebenarnya; `tip_angle` adalah sudut ujung mata bor, yang tidak dimuat dalam CSV, sehingga skrip menyatakan 118 derajat. Periksa setiap hal ini terhadap lembar data pahat Anda.

Sebuah skrip pendek melakukan konversi tersebut. Ini adalah Python 3, tanpa paket tambahan:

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

Jalankan dengan `python convert.py tools.csv shop.camtools`. Jika lembar data pahat Anda dalam inci, kalikan panjang dengan 25.4 dan kecepatan pemakanan (inci per menit) dengan 25.4 di dalam skrip. Periksa keluaran skrip dengan mengimpornya: CamCraft menolak file yang tidak dipahaminya dan menyebutkan pahat serta bidang yang bermasalah.

### Mengimpor pustaka

Pada halaman **Tool library**, pilih **Import library...** lalu pilih file-nya. Di samping tombol tersebut, sebuah pilihan mode menentukan apa yang dilakukan terhadap nama yang sudah ada dalam dokumen:

- **Add (rename duplicates)**: tidak pernah menimpa. Pahat yang identik dengan pahat yang sudah Anda miliki dilewati; pahat bernama sama tetapi berbeda dimasukkan dengan nama baru seperti `Name (2)`.
- **Update same-named**: pahat bernama sama mengambil definisi dari file di tempatnya, dengan mempertahankan nomor pahatnya, sehingga operasi yang menggunakannya tetap terhubung dan ditampilkan sebagai usang (stale) sampai Anda membuatnya ulang. Nama yang belum ada dalam dokumen ditambahkan.
- **Replace library**: file tersebut menjadi seluruh kumpulan pahat dokumen. Pahat yang tidak ada dalam file dihapus; jika ada operasi yang menggunakan salah satunya, seluruh impor ditolak dan tidak ada yang berubah.

Impor melaporkan apa yang dilakukannya (ditambahkan, diganti namanya, dilewati, diperbarui, dan untuk Replace, dihapus), dan setiap impor merupakan satu langkah undo. Impor yang sama tersedia dari skrip sebagai `cam.importTools(path, "add" | "update" | "replace")`, dan `cam.exportTools(path)` menulis kembali pahat dalam dokumen sebagai file pustaka, yang juga berguna sebagai cadangan. Jalankan skrip dengan `camcraft-cli script`; daftar perintahnya ada di `assets/scripts/cam.d.ts`.

### Pemegang pahat

Sebuah pahat pada awalnya memakai silinder pemegang pahat polos dari `holder_d` dan `holder_len`. Pahat juga dapat memuat profil pemegang pahat yang digambar atau model pemegang pahat yang ditempatkan, yang diatur pada bagian Body di editor pahat (**Import body...**). File pustaka menyimpan bodi semacam itu di bawah kunci `body` dan mengimpornya secara bawaan (`holders` bernilai true pada `cam.importTools`; berikan `false` untuk tidak menyertakannya, dan ringkasan kemudian menghitung pemegang pahat yang tidak disertakan). Model pemegang pahat yang diimpor dari file STEP vendor mengikuti pemeriksaan satuan dan penempatan yang sama seperti yang dijelaskan dalam [panduan fixture vendor](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Periksa sebelum memotong

Setelah mengimpor, bandingkan beberapa pahat dengan lembar data pahat Anda: diameter, panjang flute, panjang pahat yang menonjol dari pemegang, dan nomor pahat. Nomor pahat paling penting. Pahat tanpa `number` di-post dengan nomor sesuai posisinya dalam daftar, dan CamCraft menolak melakukan post pada program yang di dalamnya dua pahat akan di-post dengan nomor yang sama.

## Model

Masukkan komponen dengan **File > Model**. STEP adalah format yang disarankan; mesh STL dan OBJ juga diterima. Model disimpan dalam milimeter. File STEP yang menyatakan satuan inci dibaca dalam inci dan ditampilkan dalam milimeter, jadi periksa satu Dimensi yang sudah diketahui terhadap gambar kerja Anda: jika selisihnya sebesar 25.4 kali, perbaiki file tersebut sebelum melanjutkan.

Model STEP diubah menjadi mesh segitiga. Batas untuk mesh tersebut adalah anggaran faset STEP, secara bawaan 30 juta segitiga. Model yang terlalu besar untuk anggaran itu diimpor dalam bentuk yang direduksi, dan CamCraft memberitahukan seberapa dekat permukaannya diaproksimasi: pemeriksaan terhadapnya lebih ketat, dan operasi pada model yang terlalu kasar untuk diperiksa ditolak saat post. Impor kembali dengan anggaran yang lebih besar untuk mengatasinya: atur **STEP facet budget (next import)** pada halaman model sebelum mengimpor, atau berikan nilainya dari skrip, `cam.import(path, name, facetBudget)`. Dengan cara mana pun, nilai yang diterima adalah 1 000 hingga 60 000 000.

## Mesin dan post

Pilih mesin dan post bawaan yang paling mendekati mesin Anda di **Setup**; lihat [Setting benda kerja](@/guide/set-up/setups.md) dan [Post](@/guide/check-and-post/posting.md). CamCraft menyertakan file mesin (`.mch`) untuk mesin frais generik, sebuah mesin bubut, dan sebuah mill-turn (mesin bubut dengan pahat berputar bertenaga), serta untuk beberapa mesin Tormach dan mesin lainnya, juga post (skrip `.cps`) untuk Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera, dan Fanuc Lathe. Untuk mesin yang belum memilikinya, panduan kontributor [Machine onboarding](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) menjelaskan apa yang dicatat dalam file mesin dan dari mana datanya berasal.

Post processor dari sistem Anda saat ini tidak dapat dipindahkan, dan keluarannya tidak boleh disalin ke CamCraft. Buat ulang mesin tersebut dalam file `.mch` berdasarkan manual mesin Anda sendiri, lalu gunakan atau tulis sebuah post CamCraft. Tidak ada yang diimpor dari file mesin atau file post sistem lain.

Program pertama yang di-post CamCraft untuk sebuah mesin dibuktikan seperti post baru mana pun: baca G-code-nya, lakukan dry-run dengan spindel mati dan Z dinaikkan, lalu jalankan secara single-block sebelum program itu memotong apa pun. Lolos pemeriksaan CamCraft bukanlah sertifikat bahwa mesin Anda aman.

## Konsep

Sistem Anda saat ini memiliki nama sendiri untuk hal-hal berikut; nama di CamCraft adalah:

| Gagasan | Di CamCraft |
|---|---|
| Pencekaman dan orientasi komponen | Sebuah **setting benda kerja**, dengan mesin dan post sendiri jika Anda mau |
| Sistem koordinat kerja | **Titik nol kerja** milik setting benda kerja, diatur dari **Setup > Origin** |
| Bahan mentah | **Stock**, yang dapat diteruskan dari setting benda kerja sebelumnya |
| Satu langkah pemotongan | Sebuah **operation**, dalam daftar milik setting benda kerja |
| Pahat potong | Sebuah **tool** di pustaka pahat, dengan nomor kontroler |
| Penulis file NC | Sebuah **post** (`.cps`), dijalankan dengan data `.mch` milik mesin |

CamCraft menolak mem-post jika tidak dapat menunjukkan bahwa sebuah program aman terhadap model, benda kerja, fixture, dan data mesin yang diketahuinya. Hal itu bisa terasa lebih ketat daripada yang biasa Anda alami; lihat [Saat CamCraft menolak](@/guide/reference/refusals.md).

## Apa yang tidak ikut bermigrasi

Lintasan pahat dan program NC yang sudah ada tidak diimpor. Operasi dibuat ulang di CamCraft dari komponen, dan program di-post lagi. Kecepatan pemakanan, kecepatan putar, dan setiap parameter operasi dimasukkan lagi; letakkan lembar setting benda kerja lama Anda di samping layar saat melakukannya. Mesin dan post dibuat ulang seperti dijelaskan di atas.

## Daftar periksa pekerjaan pertama

1. Instal dan periksa aplikasi ([Instalasi](@/guide/getting-started/install.md), [Menjalankan pertama kali](@/guide/getting-started/first-run.md)).
2. Impor daftar pahat Anda dan bandingkan dengan lembar pahat Anda.
3. Impor komponen dan periksa satu dimensi, termasuk satuannya.
4. Atur mesin, post, benda kerja, dan titik nol kerja ([Setting benda kerja](@/guide/set-up/setups.md)).
5. Tambahkan operasi dan buat lintasannya; baca diagnostiknya.
6. Lakukan post ([Post](@/guide/check-and-post/posting.md)). Penolakan adalah sebuah hasil, bukan kerusakan: bacalah ([Penolakan](@/guide/reference/refusals.md)).
7. Baca G-code-nya. Lakukan dry-run dengan spindel mati dan Z dinaikkan, lalu jalankan secara single-block pada kontrol sebelum memotong bahan.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
