+++
title = "Perintah dan buat asal"
description = "Setiap perubahan pada dokumen ialah perintah yang boleh dibuat asal."
weight = 2
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Semuanya ialah perintah

Perubahan pada dokumen tidak pernah berupa penulisan terus ke medan daripada UI. Ia ialah satu **perintah**: satu nilai yang tahu cara menggunakan dirinya pada dunia ECS dan cara menyongsangkan dirinya dengan tepat.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Sejarah (`History` dalam `crates/app/src/commands/mod.rs`) ialah tindanan buat asal/buat semula linear bagi perintah yang telah dilaksanakan, dan ia merupakan satu-satunya sumber kebenaran tentang apa yang boleh dilakukan oleh buat asal (Ctrl+Z, Cmd+Z pada macOS) dan buat semula (Ctrl+Y, Cmd+Y pada macOS). Melaksanakan perintah baharu mengosongkan tindanan buat semula. Sejarah juga menjejaki kedalaman pada simpanan terakhir, supaya membuat asal kembali ke titik yang disimpan menjadikan dokumen bersih semula.

Contoh: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Keadaan paparan sementara (tuding, kamera, pratonton seret, kedudukan main balik simulasi) menggunakan mod serta-merta (immediate-mode) dan tidak boleh dibuat asal.

## Sahkan semasa pembinaan

Sesuatu perintah menyemak inputnya semasa perintah itu dibina, bukan semasa ia dijalankan. Takrif bahan kerja yang cacat, nama persediaan yang kosong atau perubahan yang tidak mengubah apa-apa ditolak dengan `CommandError` yang menyatakan masalahnya, jadi input yang buruk tidak sekali-kali masuk ke dalam sejarah, dan `apply` / `invert` hanyalah penulisan biasa yang tidak boleh gagal di pertengahan jalan.

## Perintah disertakan dengan alat MCP

`camcraft-cli mcp` menjalankan pelayan Model Context Protocol yang membolehkan ejen AI mengendalikan CamCraft; alat-alatnya (dalam `crates/app/src/mcp/`) memanggil perintah boleh buat asal yang sama seperti yang digunakan oleh GUI. Cara menjalankan dan menggunakannya terdapat dalam [panduan ejen AI (MCP)](@/guide/automate/mcp.md). Pull request yang menambah perintah yang dihadapi pengguna turut menambah alat MCP perintah itu, atau memfailkan isu susulan untuknya.

## Pemadaman membebaskan semuanya

Pemadaman sesuatu entiti membebaskan setiap sumber yang dilampirkan padanya, contohnya laluan mata alat pemotong dan jejaring baki bahan yang dicache bagi operasi yang dipadamkan. Kebocoran dianggap sebagai pepijat kritikal.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).
