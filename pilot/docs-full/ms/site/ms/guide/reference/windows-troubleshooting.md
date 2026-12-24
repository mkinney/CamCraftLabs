+++
title = "Penyelesaian masalah Windows"
description = "Cuba bahagian belakang grafik yang lain, periksa PC yang membeku, dan kumpulkan laporan masalah yang berguna."
weight = 6
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Aplikasi tidak bermula atau terus tertutup

Cuba bahagian belakang grafik (graphics backend) yang lain: cara yang digunakan oleh CamCraft untuk melukis tetingkapnya. Tutup CamCraft, klik kanan pintasan Windowsnya, pilih **Properties**, dan edit **Target**. Kekalkan laluan fail boleh laku dalam tanda petik dan tambahkan pilihan selepas tanda petik penutup. Contohnya, dengan menggantikan laluan itu dengan pemasangan anda:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klik **Apply** dan mulakan pintasan itu. Cuba satu bahagian belakang pada satu masa:

- `--gpu-backend vulkan` menggunakan Vulkan. Pada penyesuai AMD bersepadu, CamCraft sudah pun mencuba Vulkan sebelum Direct3D 12. Jika skrin menjadi hitam semasa pemilihan automatik, mulakan dengan pilihan ini.
- `--gpu-backend dx12` menggunakan Direct3D 12, antara muka grafik asli Windows. Kad diskret, dan komputer riba hibrid, masih mencuba bahagian belakang ini terlebih dahulu.
- `--gpu-backend gl` menggunakan OpenGL, satu lagi antara muka grafik yang boleh membantu apabila pemacu menghadapi masalah dengan bahagian belakang yang lain.

Pilihan ini tidak membaiki pemacu dan tidak menjamin bahawa sesuatu bahagian belakang berfungsi pada PC anda. Catatkan yang mana bermula dengan jayanya. Buang pilihan tersebut untuk kembali kepada pemilihan automatik. Untuk mesej ralat yang bernama, lihat [Penyelesaian masalah](@/guide/reference/troubleshooting.md).

## Seluruh PC membeku atau skrin menunjukkan “salji”

Desktop yang membeku atau paparan yang rosak boleh menandakan pemacu grafik atau perkakasan tergantung, yang tercetus semasa CamCraft melukis pandangan 3D. Ini berbeza daripada keadaan apabila hanya tetingkap CamCraft tertutup. Gejala itu sahaja tidak dapat mengenal pasti komponen yang rosak. Satu laporan melibatkan Ryzen 5 desktop dengan grafik Radeon terbina dalam; ia tidak membuktikan bahawa setiap PC yang serupa mempunyai masalah yang sama.

Simpan kerja anda sebelum menguji. Cuba pemeriksaan ini mengikut urutan, dengan mengubah satu perkara pada satu masa:

1. Pasang pemacu grafik sesuai yang terkini daripada [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html), atau [NVIDIA](https://www.nvidia.com/en-us/drivers/), yang sepadan dengan perkakasan grafik dan versi Windows anda. Mulakan semula dan cuba lagi.
2. Grafik atas papan berkongsi RAM utama PC. Jika BIOS anda mempunyai profil memori **XMP** atau **EXPO** yang didayakan, cuba matikannya untuk menguji pada tetapan RAM standard. Catat tetapan asal supaya anda boleh memulihkannya. Jika papan induk menawarkan **UMA Frame Buffer Size**, tetapan biasanya iaitu **Auto** ialah titik permulaan. Hanya cuba peruntukan manual 2–4 GB jika pembuat papan menyokongnya dan anda mempunyai RAM yang mencukupi; pilihan yang tersedia dan saiz yang sesuai bergantung pada RAM yang dipasang. Ini ialah percubaan diagnostik, bukan pembaikan yang terbukti untuk masalah beku. Ia menempah RAM untuk grafik dan meninggalkan kurang RAM untuk Windows. Lihat [panduan UMA daripada AMD](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Semak halaman sokongan pembuat PC atau papan induk untuk kemas kini BIOS. Ikut arahan pembuat tersebut untuk model anda yang tepat dan pastikan kuasa kekal bersambung sepanjang kemas kini.
4. Semak suhu CPU dan grafik berbanding had pembuat perkakasan. Hentikan ujian jika suhu meningkat melebihi had tersebut. Periksa penyejukan dan dapatkan sokongan perkakasan jika PC tetap tidak stabil.

## Menguji PC itu sendiri

Simpan kerja dan tutup aplikasi lain dahulu. Ujian tekanan boleh membekukan atau memulakan semula PC yang tidak stabil. Alat-alat ini mempunyai edisi percuma untuk kegunaan peribadi; ia disebut sebagai pilihan diagnostik, bukan disahkan atau disyorkan oleh CamCraft:

| Alat | Apa yang diperiksanya |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Menguji RAM selepas but daripada pemacu USB. Ikut arahan persediaan USBnya; menulis imej ujian akan memadamkan pemacu USB yang dipilih. |
| [OCCT](https://www.ocbase.com/occt) | Menguji kestabilan CPU, RAM dan grafik, dengan pemantauan suhu. Jalankan satu ujian pada satu masa. |
| [HWiNFO64](https://www.hwinfo.com/) | Memaparkan penderia perkakasan, termasuk suhu CPU dan grafik; ia sendiri tidak melakukan ujian tekanan pada perkakasan tersebut. |

Ujian yang lulus tidak membuktikan bahawa setiap komponen atau pemacu berada dalam keadaan baik. Catat ralat dan suhu, dan jangan paksa PC yang kerap beku menjalani ujian yang sama berulang kali.

## Apa yang perlu dihantar kepada kami

Sertakan **versi** CamCraft, versi Windows anda, backend yang telah anda cuba, dan langkah tepat di mana ia gagal. Nyatakan sama ada hanya CamCraft yang tertutup atau seluruh PC berhenti bertindak balas. Sertakan teks ralat dan projek kecil yang menghasilkan semula masalah itu, jika anda boleh berkongsinya.

Tekan **Windows+R**, taip `dxdiag`, tekan **Enter**, kemudian pilih **Save All Information**. Laporan itu menerangkan perkakasan grafik dan pemacu anda. Ia mengandungi **nama PC**. Baca laporan itu sebelum berkongsi dan buang maklumat peribadi yang anda tidak mahu siarkan.

CamCraft menyimpan fail log, `%APPDATA%\camcraft\camcraft.log`, dan menulis diagnostik yang sama ke terminal yang melancarkannya. Setiap kali dimulakan, maklumat ditambah pada fail itu. Untuk mencarinya, tekan **Windows+R**, taip `%APPDATA%\camcraft` dan tekan **Enter**.

Untuk mencuba backend grafik yang lain, buka **Command Prompt** (`cmd.exe`) dan jalankan yang berikut, menggunakan laluan fail boleh laku anda:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Hasilkan semula masalah itu dan tutup CamCraft. Periksa log untuk maklumat peribadi sebelum berkongsinya. Apabila seluruh PC beku, mesej terakhir mungkin tidak dapat ditulis.

Hantar laporan dan log yang tersedia dalam [isu GitHub](https://github.com/NeoTech/Camcraft/issues) atau [Discord CamCraft](https://discord.gg/bBWjkAgX5). Laporan di sana mungkin boleh dilihat oleh umum.

## Windows pada ARM dan mesin maya

Keluaran Windows ialah binaan x64. Windows 11 pada ARM menjalankannya melalui emulasi x64, yang menambah overhed. Mesin maya juga bergantung pada penyesuai grafik dan pemacu yang didedahkannya kepada Windows.

Satu mesin maya Parallels ARM yang dilaporkan telah menjalankan CamCraft menggunakan pemapar perisian, yang melukis pada CPU dan lebih perlahan. Ini ialah hasil yang dilaporkan daripada persediaan tersebut, bukan jaminan keserasian untuk VM atau PC ARM yang lain. Sertakan produk VM, versi Windows dan penyesuai grafik dalam laporan anda.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
