> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operasi Probe: tempat setiap post menyimpan hasilnya

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Operasi Probe menyentuh komponen dengan touch probe dan mengukurnya. Dalam mode **Bore** dan **Boss**, operasi ini mengukur pusat fitur pada X dan Y, serta galat diameter X dan Y: lebar terukur dikurangi diameter nominal, dalam satuan program (mm atau inch). Galat positif berarti fitur lebih besar daripada nominal, galat negatif berarti fitur lebih kecil.

Program menyimpan setiap nilai dalam sebuah parameter kontrol. Tabel ini menyebutkan parameter untuk setiap post. Pada lubang atau boss, simpangan pusat adalah dua parameter pertama (X, lalu Y), dan galat diameter adalah dua parameter berikutnya.

| Post | Simpangan pusat X, Y | Galat diameter X, Y | Tempat Anda membaca nilainya |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Satu baris `DEBUG` untuk setiap nilai, tanpa penghentian |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Satu baris `DEBUG` untuk setiap nilai, tanpa penghentian |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Hanya mengukur: penghentian `#3006` menyebutkan parameternya |
| Haas | `#190`, `#191` | `#192`, `#193` | Hanya mengukur: penghentian `#3006` menyebutkan parameternya |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Hanya mengukur: penghentian `#3006` menyebutkan parameternya |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Hanya mengukur: penghentian `#3006` menyebutkan parameternya |
| Mazak | `#190`, `#191` | `#192`, `#193` | Hanya mengukur: komentar penghentian sebelum `M00` menyebutkan parameternya |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Hanya mengukur: `MSG` sebelum `M0` menyebutkan parameternya |

- Pada post Haas, parameter pertama adalah opsi post `probeResultVar` (190 jika tidak diatur). Kesalahan diameter mengikuti deviasi: dengan `probeResultVar` 500, parameternya adalah `#502` dan `#503`. Nilai yang akan jatuh di luar variabel umum (`#100`-`#199`, `#500`-`#999`) atau pada variabel trip akan ditolak saat Anda melakukan post.
- Kontrol bergaya Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) dan Siemens 840D hanya menampilkan pesan disertai stop. Jika operasi menetapkan titik nol benda kerja, program tidak berhenti untuk menampilkan nilai: baca parameternya pada halaman variabel di kontrol.
- Kesalahan diameter hanya dilaporkan. Nilai ini tidak diuji terhadap toleransi, dan tidak mengubah titik nol benda kerja maupun offset pahat.
- Alur atau persegi panjang yang diukur pada satu sumbu saja memiliki satu deviasi dan satu kesalahan diameter: pada alur Y, keduanya adalah `#190` dan `#191`.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
