+++
title = "Buat ulang semuanya dari agen"
description = "Bangun ulang setiap lintasan pahat dalam program melalui MCP, sebagai satu langkah undo."
weight = 4
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Agen yang terhubung ke [server MCP](@/guide/automate/mcp.md) dapat membangun ulang seluruh program, seperti **Regenerate all** di aplikasi:

```
generate { "all": true }
```

- Lintasan pahat setiap operasi dalam program dibuat ulang sesuai urutan program, baik yang sudah mutakhir maupun belum.
- Seluruh panggilan merupakan satu langkah undo: satu `undo` mengembalikan semua hasil sebelumnya.
- Operasi yang ditolak tidak menghentikan panggilan. Pesan galat menyebutkan setiap operasi yang ditolak, satu baris untuk masing-masing, kemudian `generated: A, B` berisi operasi yang berhasil dibuat.
- `all` tidak dapat diberikan bersama `name`. `all: false` sama dengan `generate` biasa, yang melewati operasi yang sudah mutakhir.

Dalam mode **Headless** (`camcraft-cli mcp`), panggilan berjalan pada worker latar belakang, satu operasi setiap kali, dan tidak menulis apa pun sampai operasi terakhir selesai:

- `notifications/cancelled` untuk panggilan tersebut membiarkan dokumen seperti semula.
- Pengeditan atau undo saat panggilan berjalan akan membatalkan seluruh panggilan (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- `generate` kedua ditolak selama panggilan berjalan.

Dalam mode terhubung (`--connect`), panggilan berjalan secara sinkron.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
