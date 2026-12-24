+++
title = "Perintah dan undo"
description = "Setiap perubahan pada dokumen adalah perintah yang dapat diurungkan."
weight = 2
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Semuanya adalah perintah

Perubahan pada dokumen tidak pernah berupa penulisan field secara langsung dari UI. Perubahan itu adalah sebuah **perintah**: sebuah nilai yang tahu cara menerapkan dirinya pada ECS world dan cara membalikkan dirinya secara persis.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Riwayat (`History` di `crates/app/src/commands/mod.rs`) adalah tumpukan undo/redo linear berisi perintah yang sudah dijalankan, dan merupakan satu-satunya sumber kebenaran tentang apa yang dapat dilakukan undo (Ctrl+Z, Cmd+Z di macOS) dan redo (Ctrl+Y, Cmd+Y di macOS). Menjalankan perintah baru akan mengosongkan tumpukan redo. Riwayat juga mencatat kedalaman tumpukan pada penyimpanan terakhir, sehingga melakukan undo kembali ke titik yang tersimpan membuat dokumen bersih lagi.

Contoh: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Status tampilan sementara (hover, kamera, pratinjau seret, posisi pemutaran simulasi) bersifat immediate-mode dan tidak dapat diurungkan.

## Validasi saat pembuatan

Perintah memeriksa masukannya saat dibuat, bukan saat dijalankan. Benda kerja yang definisinya cacat, nama setting benda kerja yang kosong, atau perubahan yang tidak mengubah apa pun ditolak dengan `CommandError` yang menyebutkan masalahnya, sehingga masukan yang salah tidak pernah masuk ke riwayat, dan `apply` / `invert` hanyalah penulisan biasa yang tidak bisa gagal di tengah jalan.

## Perintah dilengkapi dengan alat MCP

`camcraft-cli mcp` menjalankan server Model Context Protocol yang memungkinkan agen AI mengendalikan CamCraft; alat-alatnya (di `crates/app/src/mcp/`) memanggil perintah yang sama, yang bisa di-undo, seperti yang dipakai GUI. Cara menjalankan dan memakainya ada di [panduan agen AI (MCP)](@/guide/automate/mcp.md). Pull request yang menambahkan perintah untuk pengguna juga menambahkan alat MCP-nya, atau membuat issue lanjutan untuk itu.

## Menghapus membebaskan semuanya

Menghapus sebuah entitas membebaskan setiap sumber daya yang melekat padanya, misalnya lintasan pahat yang tersimpan di cache dan mesh material sisa dari operasi yang dihapus. Kebocoran diperlakukan sebagai bug kritis.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
