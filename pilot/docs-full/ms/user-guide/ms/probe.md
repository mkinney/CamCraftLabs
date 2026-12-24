> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operasi Probe: tempat setiap pascapemproses menyimpan hasil

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Operasi Probe menyentuh bahagian dengan kuar sentuh dan mengukurnya. Dalam mod **Bore** dan **Boss**, ia mengukur pusat ciri pada X dan Y, serta ralat diameter X dan Y: lebar yang diukur tolak diameter nominal, dalam unit atur cara (mm atau inci). Ralat positif bermakna ciri itu lebih besar daripada nominal, ralat negatif bermakna ia lebih kecil.

Atur cara menyimpan setiap nilai dalam parameter pengawal. Jadual menamakan parameter bagi setiap pascapemproses. Pada lubang gerek atau bos, sisihan pusat ialah dua parameter pertama (X, kemudian Y), dan ralat diameter ialah dua parameter berikutnya.

| Pascaproses | Sisihan pusat X, Y | Ralat diameter X, Y | Tempat anda membaca nilai |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Satu baris `DEBUG` bagi setiap nilai, tanpa hentian |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Satu baris `DEBUG` bagi setiap nilai, tanpa hentian |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Ukur sahaja: hentian `#3006` menyebut nama parameter tersebut |
| Haas | `#190`, `#191` | `#192`, `#193` | Ukur sahaja: hentian `#3006` menyebut nama parameter tersebut |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Ukur sahaja: hentian `#3006` menyebut nama parameter tersebut |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Ukur sahaja: hentian `#3006` menyebut nama parameter tersebut |
| Mazak | `#190`, `#191` | `#192`, `#193` | Ukur sahaja: komen hentian sebelum `M00` menyebut nama parameter tersebut |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Ukur sahaja: `MSG` sebelum `M0` menyebut nama parameter tersebut |

- Pada pascapemproses Haas, parameter pertama ialah pilihan pascapemproses `probeResultVar` (190 apabila ia tidak ditetapkan). Ralat diameter menyusul selepas sisihan: dengan `probeResultVar` 500, ralat tersebut ialah `#502` dan `#503`. Nilai yang akan jatuh di luar pemboleh ubah sepunya (`#100`-`#199`, `#500`-`#999`) atau pada pemboleh ubah trip akan ditolak semasa anda menjalankan pascapemproses.
- Pengawal jenis Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) dan Siemens 840D memaparkan mesej hanya bersama hentian. Apabila operasi menetapkan ofset titik sifar bahan kerja, program tidak berhenti untuk nilai tersebut: baca parameter pada halaman pemboleh ubah pengawal.
- Ralat diameter hanya dilaporkan. Ia tidak mempunyai ujian toleransi, dan ia tidak mengubah ofset titik sifar bahan kerja atau ofset mata alat.
- Lurah atau segi empat tepat yang diukur pada satu paksi sahaja mempunyai satu sisihan dan satu ralat diameter: pada lurah Y, nilai tersebut ialah `#190` dan `#191`.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
