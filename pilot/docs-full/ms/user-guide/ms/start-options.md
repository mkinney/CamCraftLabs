> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Memulakan CamCraft: pilihan dan pemboleh ubah persekitaran

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Jalankan `camcraft-ui --help` untuk memaparkan setiap pilihan permulaan dan setiap pemboleh ubah persekitaran. Tiada tetingkap dibuka. `camcraft-ui --version` memaparkan versi.

Sesuatu pilihan boleh ditulis sebagai `--option value` atau sebagai `--option=value`. Pilihan mengatasi pemboleh ubah persekitarannya. Pilihan yang tidak dikenali oleh program memberikan ralat yang menyebut nama pilihan itu. Dalam keadaan itu, program tidak dimulakan.

## Pilihan

| Pilihan | Nilai | Pemboleh ubah persekitaran | Lalai | Fungsinya |
|---|---|---|---|---|
| `--help`, `-h` | tiada | tiada | mati | Paparkan teks bantuan dan keluar. |
| `--version` | tiada | tiada | mati | Paparkan versi dan keluar. |
| `--headless` | tiada | tiada | mati | Jalankan tanpa tetingkap: semakan kendiri ringkas bagi pandangan 3D. Jika fail diberikan, larian itu membuka fail tersebut dan melukisnya sebagai ganti sampel; fail yang tidak dapat dibuka menyebabkan larian itu gagal. |
| `--ui` | `<name>` | tiada | `egui` | Pilih antara muka. Hanya `egui` yang wujud. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` atau `gl` | `CAMCRAFT_GPU_BACKEND` | automatik | Cuba sistem grafik ini dahulu. |
| `--gpu` | sebahagian daripada nama penyesuai | `CAMCRAFT_GPU` | automatik | Gunakan kad grafik yang namanya mengandungi teks ini. |
| `--mcp-port` | nombor port | `CAMCRAFT_MCP_PORT` | mati | Buka pelayan MCP untuk ejen AI pada port setempat ini. |
| `--mcp-idle-timeout` | saat bulat (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Tempoh melahu bagi klien MCP secara langsung dan klien pautan UI yang disahkan. `0` melumpuhkan tamat tempoh melahu dan had pemberian laluan sesi. Sesi `--mcp-port` tanpa token memberi laluan selepas 30 minit (atau tempoh ini jika lebih lama) apabila klien lain bersambung. Klien dalam giliran yang menghantar mesej sebelum penutupan bersih masih dikira sebagai menunggu. Hello pautan UI masih mempunyai had masa lima saat. |
| `--no-activate` | tiada | tiada | mati | Tunjukkan tetingkap tetapi jangan jadikannya tetingkap latar depan. Tetingkap yang mempunyai fokus mengekalkan fokus itu. |
| `--minimized` | tiada | tiada | mati | Mulakan dengan tetingkap diminimumkan. Tetingkap itu tidak mengambil fokus dan tidak menindih sebarang tetingkap lain. Pilihan ini turut menetapkan `--no-activate`. |
| `--read-only` | tiada | tiada | mati | Buka fail projek secara baca sahaja. Save tidak menulis ganti fail itu: ia membuka Save As, yang menulis salinan anda sendiri. Bar tajuk menyatakan baca sahaja (read-only). Perubahan dibenarkan. Fail model diimport seperti biasa. |

## Pemboleh ubah persekitaran tanpa pilihan

| Pemboleh ubah | Lalai | Fungsinya |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Banyaknya maklumat yang direkodkan dalam log. `RUST_LOG` ialah sandarannya. |
| `CAMCRAFT_CONFIG_DIR` | folder tetapan pengguna | Folder untuk senarai fail terkini. |
| `CAMCRAFT_MACHINES` | folder data pengguna | Folder untuk fail mesin pengguna. |
| `CAMCRAFT_FIXTURES` | folder data pengguna | Folder untuk pustaka lekapan pengguna. |
| `CAMCRAFT_THEMES` | `assets/themes` di sebelah program | Folder yang menyimpan fail tema. |

Jadual pilihan terdapat dalam `crates/ui/src/cli_options.rs`. Teks bantuan dan semakan pilihan kedua-duanya membaca jadual itu.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
