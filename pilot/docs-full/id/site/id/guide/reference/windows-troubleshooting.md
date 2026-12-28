+++
title = "Pemecahan masalah Windows"
description = "Coba backend grafis lain, periksa PC yang membeku, dan kumpulkan laporan masalah yang berguna."
weight = 6
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Aplikasi tidak mau mulai atau langsung tertutup

Coba backend grafis lain: jalur yang dipakai CamCraft untuk menggambar jendelanya. Tutup CamCraft, klik kanan pintasan Windows-nya, pilih **Properties**, lalu ubah **Target**. Biarkan lokasi file executable tetap dalam tanda kutip dan tambahkan opsi setelah tanda kutip penutup. Misalnya, dengan mengganti lokasinya sesuai instalasi Anda:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klik **Apply** dan jalankan pintasan tersebut. Coba satu backend setiap kali:

- `--gpu-backend vulkan` memakai Vulkan. Pada adapter AMD terintegrasi, CamCraft sudah mencoba Vulkan sebelum Direct3D 12. Jika layar menjadi hitam pada pemilihan otomatis, jalankan dengan opsi ini.
- `--gpu-backend dx12` memakai Direct3D 12, antarmuka grafis bawaan Windows. Kartu grafis diskret, dan laptop hibrida, tetap mencoba backend ini terlebih dahulu.
- `--gpu-backend gl` memakai OpenGL, antarmuka grafis lain yang dapat membantu bila driver bermasalah dengan backend lainnya.

Opsi-opsi ini tidak memperbaiki driver dan tidak menjamin suatu backend berfungsi di PC Anda. Catat opsi mana yang berhasil mulai. Hapus opsinya untuk kembali ke pemilihan otomatis. Untuk pesan kesalahan tertentu, lihat [Pemecahan masalah](@/guide/reference/troubleshooting.md).

## Seluruh PC membeku atau layar menampilkan “semut”

Desktop yang membeku atau tampilan yang rusak dapat menandakan driver grafis atau perangkat keras yang macet (hang), yang terpicu saat CamCraft menggambar tampilan 3D-nya. Ini berbeda dengan tertutupnya jendela CamCraft saja. Gejala ini saja tidak dapat menunjukkan komponen mana yang bermasalah. Satu laporan melibatkan Ryzen 5 desktop dengan grafis Radeon onboard; laporan itu tidak membuktikan bahwa setiap PC serupa mengalami masalah yang sama.

Simpan pekerjaan Anda sebelum menguji. Coba pemeriksaan berikut secara berurutan, dengan mengubah satu hal setiap kali:

1. Pasang driver grafis terbaru yang sesuai dari [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html), atau [NVIDIA](https://www.nvidia.com/en-us/drivers/), yang cocok dengan perangkat keras grafis dan versi Windows Anda. Mulai ulang dan coba lagi.
2. Grafis onboard memakai bersama RAM utama PC. Jika BIOS Anda mengaktifkan profil memori **XMP** atau **EXPO**, coba matikan untuk menguji pada pengaturan RAM standar. Catat pengaturan aslinya agar dapat Anda kembalikan. Jika motherboard menyediakan **UMA Frame Buffer Size**, pengaturan **Auto** yang biasa adalah titik awalnya. Coba alokasi manual 2–4 GB hanya jika pembuat board mendukungnya dan RAM Anda cukup; pilihan yang tersedia dan ukuran yang sesuai bergantung pada RAM yang terpasang. Ini adalah percobaan diagnostik, bukan perbaikan yang terbukti untuk masalah freeze. Alokasi ini mencadangkan RAM untuk grafis dan menyisakan lebih sedikit untuk Windows. Lihat [panduan UMA dari AMD](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Periksa halaman dukungan pembuat PC atau motherboard untuk pembaruan BIOS. Ikuti petunjuk pembuat tersebut untuk model Anda yang persis, dan jaga agar daya tetap tersambung selama seluruh proses pembaruan.
4. Periksa suhu CPU dan grafis terhadap batas dari pembuat perangkat keras. Hentikan pengujian jika suhu naik melampaui batas tersebut. Periksa pendinginan dan cari dukungan perangkat keras jika PC tetap tidak stabil.

## Menguji PC itu sendiri

Simpan pekerjaan dan tutup aplikasi lain terlebih dahulu. Stress test dapat membuat PC yang tidak stabil freeze atau restart. Alat-alat ini memiliki edisi gratis untuk penggunaan pribadi; semuanya disebut sebagai pilihan diagnostik, bukan didukung atau direkomendasikan resmi oleh CamCraft:

| Alat | Apa yang diperiksa |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Menguji RAM setelah booting dari drive USB. Ikuti petunjuk penyiapan USB-nya; menulis image pengujian akan menghapus isi drive USB yang dipilih. |
| [OCCT](https://www.ocbase.com/occt) | Menguji stabilitas CPU, RAM, dan grafis, dengan pemantauan suhu. Jalankan satu pengujian pada satu waktu. |
| [HWiNFO64](https://www.hwinfo.com/) | Menampilkan sensor perangkat keras, termasuk suhu CPU dan grafis; program ini sendiri tidak melakukan stress test terhadapnya. |

Lulus pengujian tidak membuktikan bahwa setiap komponen atau driver dalam kondisi baik. Catat kesalahan dan suhu, jangan berulang kali memaksa PC yang freeze menjalani pengujian yang sama.

## Apa yang perlu dikirim kepada kami

Sertakan **versi** CamCraft, versi Windows Anda, backend mana yang Anda coba, dan langkah persis tempat kegagalan terjadi. Sebutkan apakah hanya CamCraft yang tertutup atau seluruh PC berhenti merespons. Sertakan teks kesalahan dan sebuah proyek kecil yang dapat mereproduksinya, jika Anda bisa membagikannya.

Tekan **Windows+R**, ketik `dxdiag`, tekan **Enter**, lalu pilih **Save All Information**. Laporan tersebut menjelaskan perangkat keras grafis dan driver Anda. Laporan itu memuat **nama PC**. Baca laporan sebelum membagikannya dan hapus informasi pribadi yang tidak ingin Anda publikasikan.

CamCraft menyimpan file log, `%APPDATA%\camcraft\camcraft.log`, dan menuliskan diagnostik yang sama ke terminal yang menjalankannya. Setiap kali program dijalankan, isi file bertambah. Untuk menemukannya, tekan **Windows+R**, ketik `%APPDATA%\camcraft` lalu tekan **Enter**.

Untuk mencoba backend grafis yang berbeda, buka **Command Prompt** (`cmd.exe`) dan jalankan perintah berikut, dengan menggunakan path file executable Anda:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduksi masalahnya, lalu tutup CamCraft. Periksa log untuk mencari informasi pribadi sebelum membagikannya. Jika seluruh PC freeze, pesan-pesan terakhir mungkin tidak sempat ditulis.

Kirim laporan dan log yang tersedia dalam sebuah [issue GitHub](https://github.com/NeoTech/Camcraft/issues) atau ke [Discord CamCraft](https://discord.gg/bBWjkAgX5). Laporan di sana mungkin dapat dilihat publik.

## Windows on ARM dan mesin virtual

Rilis Windows adalah build x64. Windows 11 on ARM menjalankannya melalui emulasi x64, yang menambah overhead. Mesin virtual juga bergantung pada adaptor grafis dan driver yang disediakannya untuk Windows.

Dilaporkan bahwa satu mesin virtual Parallels ARM menjalankan CamCraft dengan software renderer, yang menggambar menggunakan CPU dan lebih lambat. Ini adalah hasil yang dilaporkan dari konfigurasi tersebut, bukan jaminan kompatibilitas untuk VM atau PC ARM lain. Sertakan produk VM, versi Windows, dan adaptor grafis dalam laporan Anda.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
