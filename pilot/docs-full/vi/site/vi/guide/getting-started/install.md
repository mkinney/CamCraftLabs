+++
title = "Cài đặt"
description = "Tải một tệp dành cho máy tính của bạn và cài đặt, theo từng bước."
weight = 1
aliases = ["guide/install/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

CamCraft là phần mềm trước phiên bản 1.0, dùng để thử nghiệm. Trước khi cắt kim loại, hãy kiểm tra mọi chương trình trong phần mô phỏng của chính máy bạn và chạy thử với trục chính tắt và Z nâng cao.

Bạn không cần tài khoản GitHub để tải xuống. Mở [bản phát hành mới nhất](https://github.com/NeoTech/Camcraft/releases/latest), cuộn xuống danh sách **Assets** và nhấp vào một tệp. Bỏ qua hai tệp có tên **Source code**: chúng dành cho lập trình viên.

## Tôi tải tệp nào?

| Máy tính của bạn | Tải tệp này | Sau đó |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, ví dụ `camcraft-0.30.0-win-x64-setup.exe` | Nhấp đúp vào tệp và làm theo trình cài đặt. |
| Mac dùng Apple Silicon (M1 trở lên) | `camcraft-<version>-macos-arm64.dmg`, ví dụ `camcraft-0.30.0-macos-arm64.dmg` | Mở tệp và kéo CamCraft vào Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, ví dụ `camcraft-0.30.0-linux-x86_64.AppImage`, hoặc tệp `.deb` trên Ubuntu hoặc Debian | Xem các bước cho Linux bên dưới. |

`<version>` là số bản phát hành, chẳng hạn `0.30.0`. Tên tệp của bạn có chứa số này.

Máy Mac Intel: hiện chưa có bản tải dựng sẵn; hãy hỏi trên [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Tải `camcraft-<version>-win-x64-setup.exe`.
2. Nhấp đúp vào tệp. Nó chỉ cài đặt cho người dùng của bạn và không yêu cầu mật khẩu quản trị viên.
3. Windows có thể hiện một hộp màu xanh **Windows protected your PC** (SmartScreen), vì trình cài đặt còn mới và chưa được tải nhiều. Nhấp **More info**, rồi **Run anyway**. Chỉ chạy nó nếu bạn đã tải nó từ trang phát hành của CamCraft.
4. Khởi động **CamCraft** từ menu Start.

Nếu ứng dụng đóng khi khởi động, màn hình bị đơ, hoặc bạn cần báo cáo sự cố, xem [Khắc phục sự cố trên Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Tải `camcraft-<version>-macos-arm64.dmg`. Tệp này dành cho máy Mac dùng Apple Silicon (M1 trở lên).
2. Mở tệp và kéo `CamCraft.app` vào Applications.
3. Mở CamCraft từ Applications. Nếu macOS báo rằng nó không thể kiểm tra ứng dụng hoặc chặn ứng dụng, trước hết hãy thử mở ứng dụng một lần. Nếu bạn tin tưởng bản tải xuống, vào **System Settings → Privacy & Security**, cuộn xuống và chọn **Open Anyway**. Xem [hướng dẫn của Apple về lần khởi chạy đầu tiên](https://support.apple.com/en-us/102445).

Các bản phát hành được dựng bằng thông tin xác thực Developer ID đã được ký và công chứng (notarized). Các bản dựng khác dùng chữ ký ad hoc, đó là lý do macOS 15 trở lên có thể yêu cầu bước ở trên.

## Linux

AppImage (mọi bản phân phối; không cài đặt gì cả):

1. Tải tệp `.AppImage`.
2. Trong trình quản lý tệp, nhấp chuột phải vào tệp, chọn **Properties**, rồi **Permissions**, và cho phép thực thi tệp như một chương trình (cách diễn đạt khác nhau tùy môi trường desktop). Trong terminal, dùng `chmod +x` cho tệp cũng có tác dụng tương tự.
3. Nhấp đúp vào tệp, hoặc chạy nó từ terminal.

Ubuntu hoặc Debian: tải tệp `.deb`, mở nó bằng trình cài đặt phần mềm (hoặc cài bằng công cụ quản lý gói), rồi khởi động **CamCraft** từ menu ứng dụng, hoặc chạy `camcraft`.

## Các định dạng khác

- **Bản zip di động cho Windows:** giải nén vào bất kỳ đâu và chạy `camcraft-ui.exe`.
- **Linux DEB hoặc RPM:** cài đặt gói và khởi động **CamCraft** từ menu ứng dụng, hoặc chạy `camcraft`.
- **Linux TAR.GZ:** giải nén và chạy `./camcraft-ui` từ thư mục đã giải nén.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, rồi chạy `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, rồi `flatpak run io.github.NeoTech.Camcraft`. Môi trường chạy Freedesktop được tải riêng trong lần đầu tiên.
- **Arch Linux:** cài đặt `pkg.tar.zst` từ bản phát hành, hoặc dựng công thức trong thư mục `aur/` của kho mã bằng `makepkg -si`.
- **macOS ZIP:** giải nén tệp này thay vì dùng DMG. Ứng dụng chạy từ `CamCraft.app/Contents/MacOS/camcraft-ui`, còn công cụ dòng lệnh (`camcraft-cli`) và bộ hậu xử lý (`post`) nằm trong cùng thư mục `MacOS`. Tên tệp là `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` liệt kê mã kiểm tra (checksum) cho từng tệp, nếu bạn muốn xác minh bản tải xuống.

## Trong các tệp nén có gì

Các tệp nén di động chứa ứng dụng desktop (`camcraft-ui`), công cụ dòng lệnh (`camcraft-cli`), bộ hậu xử lý độc lập (`post`), và các tài nguyên mà ứng dụng cần: bộ hậu xử lý, định nghĩa máy, biểu tượng, phông chữ và giao diện. `TESTING.md` trong mỗi tệp nén liệt kê các mục kiểm thử thủ công.

## Dựng từ mã nguồn

Bạn cần Rust 1.95 hoặc mới hơn.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Dòng lệnh được mô tả, kèm các ví dụ chạy được, trong [Dòng lệnh](@/guide/automate/cli.md).

Tiếp theo: chi tiết đầu tiên của bạn, trong [Lần chạy đầu tiên](@/guide/getting-started/first-run.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
