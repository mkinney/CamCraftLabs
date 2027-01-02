> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Memulai CamCraft: opsi dan variabel lingkungan

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Jalankan `camcraft-ui --help` untuk mencetak semua opsi awal dan semua variabel lingkungan. Tidak ada jendela yang terbuka. `camcraft-ui --version` mencetak versinya.

Sebuah opsi dapat ditulis sebagai `--option value` atau sebagai `--option=value`. Opsi mengalahkan variabel lingkungannya. Opsi yang tidak dikenal oleh program menghasilkan kesalahan yang menyebutkan namanya. Dalam kasus itu, program tidak dimulai.

## Opsi

| Opsi | Nilai | Variabel lingkungan | Bawaan | Fungsinya |
|---|---|---|---|---|
| `--help`, `-h` | tidak ada | tidak ada | nonaktif | Cetak teks bantuan lalu keluar. |
| `--version` | tidak ada | tidak ada | nonaktif | Cetak versi lalu keluar. |
| `--headless` | tidak ada | tidak ada | nonaktif | Jalankan tanpa jendela: pemeriksaan mandiri singkat atas tampilan 3D. Jika diberi file, proses ini membuka file tersebut dan menggambarnya sebagai pengganti sampel; file yang tidak dapat dibuka membuat proses gagal. |
| `--ui` | `<name>` | tidak ada | `egui` | Pilih antarmuka. Hanya `egui` yang tersedia. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan`, atau `gl` | `CAMCRAFT_GPU_BACKEND` | otomatis | Coba sistem grafis ini terlebih dahulu. |
| `--gpu` | bagian dari nama adapter | `CAMCRAFT_GPU` | otomatis | Gunakan kartu grafis yang namanya memuat teks ini. |
| `--mcp-port` | nomor port | `CAMCRAFT_MCP_PORT` | nonaktif | Buka server MCP untuk agen AI pada port lokal ini. |
| `--mcp-idle-timeout` | detik bulat (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Batas waktu menganggur untuk klien MCP langsung dan klien koneksi UI yang terautentikasi. `0` menonaktifkan kedaluwarsa karena menganggur dan batas pelepasan sesi. Sesi `--mcp-port` tanpa token dilepaskan setelah 30 menit (atau setelah batas waktu ini jika lebih lama) ketika klien lain terhubung. Klien dalam antrean yang sudah mengirim pesan sebelum penutupan bersih tetap dihitung sebagai menunggu. Hello pada koneksi UI tetap memiliki tenggat lima detik. |
| `--no-activate` | tidak ada | tidak ada | nonaktif | Tampilkan jendela, tetapi jangan jadikan jendela latar depan. Jendela yang memiliki fokus tetap memegang fokus. |
| `--minimized` | tidak ada | tidak ada | nonaktif | Mulai dengan jendela diminimalkan. Jendela tidak mengambil fokus dan tidak menutupi jendela lain. Ini juga mengaktifkan `--no-activate`. |
| `--read-only` | tidak ada | tidak ada | nonaktif | Buka file proyek dalam mode hanya-baca. Save tidak menimpa file tersebut: perintah ini membuka Save As, yang menulis salinan milik Anda sendiri. Bilah judul menunjukkan hanya-baca. Perubahan diperbolehkan. File model diimpor seperti biasa. |

## Variabel lingkungan tanpa opsi

| Variabel | Bawaan | Fungsinya |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Seberapa banyak isi log. `RUST_LOG` adalah cadangannya. |
| `CAMCRAFT_CONFIG_DIR` | folder pengaturan pengguna | Folder untuk daftar file terbaru. |
| `CAMCRAFT_MACHINES` | folder data pengguna | Folder untuk file mesin milik pengguna. |
| `CAMCRAFT_FIXTURES` | folder data pengguna | Folder untuk pustaka fixture milik pengguna. |
| `CAMCRAFT_THEMES` | `assets/themes` di sebelah program | Folder yang berisi file tema. |

Tabel opsi berada di `crates/ui/src/cli_options.rs`. Teks bantuan dan pemeriksaan opsi sama-sama membaca tabel tersebut.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857).
