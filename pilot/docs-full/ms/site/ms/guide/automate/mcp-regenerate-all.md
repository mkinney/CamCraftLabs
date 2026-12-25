+++
title = "Jana semula semua daripada ejen"
description = "Bina semula setiap laluan mata alat pemotong dalam program melalui MCP, sebagai satu langkah buat asal."
weight = 4
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Ejen yang disambungkan ke [pelayan MCP](@/guide/automate/mcp.md) boleh membina semula keseluruhan program, seperti **Regenerate all** dalam aplikasi:

```
generate { "all": true }
```

- Setiap operasi dalam program dijana semula mengikut urutan program, sama ada ia terkini atau tidak.
- Keseluruhan panggilan ialah satu langkah buat asal: satu `undo` mengembalikan semua hasil yang terdahulu.
- Operasi yang ditolak tidak menghentikan panggilan. Ralat menamakan setiap operasi yang ditolak, satu baris bagi setiap satu, kemudian `generated: A, B` dengan operasi yang telah dijana.
- `all` tidak boleh diberikan bersama `name`. `all: false` sama seperti `generate` biasa, yang melangkau operasi yang sudah terkini.

Dalam mod **Headless** (`camcraft-cli mcp`), panggilan dijalankan pada pekerja latar belakang, satu operasi pada satu masa, dan tidak menulis apa-apa sehingga operasi terakhir selesai:

- `notifications/cancelled` untuk panggilan itu membiarkan dokumen seperti sedia kala.
- Suntingan atau buat asal semasa panggilan sedang berjalan membuang keseluruhan panggilan (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- `generate` kedua ditolak semasa panggilan sedang berjalan.

Dalam mod tersambung (`--connect`), panggilan dijalankan secara segerak.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
