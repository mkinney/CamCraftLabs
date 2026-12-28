+++
title = "Sơ đồ crate"
description = "Các crate trong workspace và cách chúng phụ thuộc lẫn nhau."
weight = 1
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

CamCraft là một workspace Cargo. Mỗi crate đảm nhận một mảng công việc.

| Crate | Gói | Vai trò |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Lưới, cắt lớp, vùng 2D, sửa lưới |
| `crates/cl` | `camcraft-cl` | Luồng di chuyển của vị trí dao (CL) |
| `crates/tools` | `camcraft-tools` | Thư viện dao và các quy luật của dao |
| `crates/motion` | `camcraft-motion` | Bộ tạo đường chạy dao: 2D, 3D, khoan, đa trục, tiện |
| `crates/sim` | `camcraft-sim` | Mô phỏng phôi và bộ kiểm chứng |
| `crates/simview` | `camcraft-simview` | Tệp nhị phân độc lập `camcraft-sim`: `cl` cắt một CLFile trong một khối phôi hình hộp; `check` đánh giá một tệp mã G 3 trục đã xuất qua bộ hậu xử lý, đối chiếu với tệp mô tả máy, bộ hậu xử lý và phôi. Tính năng `window` bổ sung `camcraft-sim-window`, hiển thị phép kiểm tra đó bên cạnh chương trình |
| `crates/post` | `camcraft-post` | Bộ máy hậu xử lý `.cps` và tệp nhị phân độc lập `post` |
| `crates/kernel` | `camcraft-kernel` | Lớp ghép nối với nhân B-rep: một trait `Kernel` mỏng (khối cơ bản, phép toán boolean, offset hình học, bo/vát chuyển tiếp, đo lường) và bộ đánh giá hiệu năng so sánh các nhân ứng viên |
| `crates/gcode` | `camcraft-gcode` | Bộ phân tích cú pháp mã G phay 3 trục (RS-274/NGC, ISO 6983) thành đường chạy dao CL |
| `crates/nclint` | `camcraft-nclint` | Kiểm tra mã G đã xuất theo các quy tắc phương ngữ của bộ điều khiển (dữ liệu JSON có trích dẫn tài liệu hướng dẫn của bộ điều khiển); các lệnh lint có định kiểu và tệp nhị phân dòng lệnh `nclint` |
| `crates/pathkernel` | `camcraft-pathkernel` | Các kiểu dữ liệu cho từng giai đoạn của một bộ lập đường chạy dao 2D (vùng, đường cong dẫn hướng, kiểm soát tải, thứ tự, đoạn nối, vào dao và ra dao) và các quy luật của chúng |
| `crates/gpu` | `camcraft-gpu` | Lớp ghép nối tính toán GPU không giao diện: chính sách chọn thiết bị, dò khả năng, phương án dự phòng bằng CPU |
| `crates/i18n` | `camcraft-i18n` | Ngôn ngữ giao diện: danh mục, bộ phân tích cú pháp của nó và lớp tra cứu `tr!` |
| `crates/ui-kit` | `camcraft-ui-kit` | Hệ thống thiết kế của khung giao diện: token và tệp chủ đề, kiểm tra độ tương phản, tệp nhị phân `ui-kit-gallery` |
| `crates/app` | `camcraft-app` | Mô hình tài liệu trên một world ECS của Flecs, các lệnh có hoàn tác/làm lại, nguyên công, xuất mã qua bộ hậu xử lý, tệp nhị phân `camcraft-cli` và máy chủ MCP của nó |
| `crates/ui` | `camcraft-ui` | Giao diện máy tính để bàn dùng egui |
| `xtask` | `xtask` | Công cụ cho dự án: các cổng kiểm thử, các bước đóng gói và phát hành |

`assets/` chứa các bộ hậu xử lý (`assets/posts/*.cps`), định nghĩa máy (`assets/machines/*.mch`), biểu tượng giao diện, phông chữ và chủ đề. `testdata/` chứa các mô hình kiểm thử.

## Phân lớp

Việc phân lớp được áp dụng nghiêm ngặt: **ui → app → flecs**. Các bảng, widget và hộp thoại của giao diện không bao giờ tác động trực tiếp vào world ECS; chúng đưa lệnh vào hàng đợi, và chỉ các lệnh và hệ thống ở lớp app mới gọi trực tiếp Flecs. Các component của ECS được khai báo tại một nơi duy nhất, `crates/app/src/schema.rs`, và được đăng ký cho mọi tệp nhị phân khi khởi động.

## Hình thức mã nguồn

- Các tệp mã nguồn giữ dưới khoảng 400 dòng; một tệp ngày càng lớn được tách theo ranh giới lĩnh vực của nó. Các script hậu xử lý được miễn trừ: một tệp `.cps` là một script mà bộ máy hậu xử lý chạy nguyên vẹn.
- Mỗi mô-đun bắt đầu bằng một chú thích nguồn gốc dài một dòng: mô-đun hiện thực điều gì và được viết dựa trên nguồn công khai nào.
- Mã lõi không có giả định nào riêng cho một nền tảng: cùng một mã nguồn biên dịch được trên Windows, Linux và macOS.

## Không bao giờ sập, không bao giờ lẹm dao

Quy tắc đầu tiên của dự án: đầu ra phải đúng, nếu không thì bị từ chối kèm thông báo chẩn đoán. `unwrap()`, `expect()` và `panic!()` không được dùng ngoài các bài kiểm thử; lỗi được xử lý hoặc chuyển tiếp lên trên. Đầu vào suy biến (tam giác có diện tích bằng không, tệp STEP hỏng, dung sai vô lý) cho ra một lỗi rõ ràng, không làm sập hay treo chương trình. Bất cứ điều gì mà phép kiểm tra va chạm hoặc mô phỏng đánh dấu là không an toàn đều chặn việc xuất mã qua bộ hậu xử lý.

## Phát triển phòng sạch

CamCraft hiện thực lại hành vi mà người dùng nhìn thấy (loại nguyên công, tham số, quy trình làm việc) dựa trên tài liệu công khai, các tiêu chuẩn mã G (RS-274, ISO 6983) và sổ tay gia công. Không đọc hay sao chép mã nguồn, văn bản, biểu tượng, thư viện dao hoặc bộ hậu xử lý nào của nhà cung cấp, và các thuật toán đường chạy dao mới được viết dựa trên tài liệu kỹ thuật đã công bố. Quy trình đầy đủ nằm trong `AGENTS.md`.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
