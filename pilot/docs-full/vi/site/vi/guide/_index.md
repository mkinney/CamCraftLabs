+++
title = "Hướng dẫn sử dụng"
description = "Cài đặt CamCraft, thiết lập một công việc, thêm các nguyên công và xuất G-code."
sort_by = "weight"
weight = 1
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Bắt đầu tại đây: [Cài đặt](@/guide/getting-started/install.md) → [Lần chạy đầu tiên](@/guide/getting-started/first-run.md) → [Gá đặt](@/guide/set-up/setups.md) → [Nguyên công](@/guide/operations/_index.md) → [Kiểm tra](@/guide/check-and-post/_index.md) → [Xuất mã G](@/guide/check-and-post/posting.md).

Bạn mới làm quen với CNC, hoặc chưa chắc mình cần tệp nào hay bộ hậu xử lý xuất mã G (post) nào? Hãy đọc [Từ mô hình đến máy](@/guide/model-to-machine.md) trước. Bài này trình bày năm bước từ CAD đến máy và sự khác nhau giữa tệp mô tả máy và bộ hậu xử lý.

Các phần dưới đây đi theo một công việc từ mô hình đầu tiên đến chương trình NC. Dùng thanh điều hướng của hướng dẫn để tìm một giai đoạn của công việc hoặc một trang tra cứu.

Phần [Kiến thức CAM cơ bản](@/guide/fundamentals/_index.md) giải thích các nguyên lý gia công đằng sau những bước này: lượng chạy dao và tốc độ cắt, dao, chiến lược, độ cứng vững, phoi, độ tinh bề mặt, chạy thử kiểm chứng và bộ hậu xử lý.

Về các quy trình mẫu cho từng tác vụ (khỏa mặt, gia công vuông phôi qua hai lần gá đặt, hốc, lỗ, tiện, xuất lại mã G), xem [Các quy trình thường dùng](@/guide/getting-started/workflows.md).

[Dao và thư viện dao](@/guide/set-up/tools.md) trình bày cách tạo dao, đầu kẹp dao, thân mô-đun, số hiệu trên bộ điều khiển, cũng như nhập và xuất thư viện.

[Dùng AI với CamCraft](@/guide/automate/ai.md) giải thích cách cấu hình nhà cung cấp, agent bên ngoài, các tác vụ CAM mẫu có lời giải, hoàn tác theo lượt và xác nhận xuất mã G.

[Bảng thuật ngữ](@/guide/reference/glossary.md) định nghĩa các thuật ngữ mà CamCraft dùng, chẳng hạn gá đặt, gốc tọa độ phôi, lỗi thời, lẹm dao và từ chối, và liên kết mỗi thuật ngữ đến trang của nó.

Phần [Đa trục](@/guide/multi-axis/_index.md) trình bày gia công 3+1 và gia công 3+2 phân độ, 4 trục liên tục, 5 trục đồng thời, TCP và các phép kiểm tra tương ứng.

Bị vướng ở một thông báo? Xem [Khắc phục sự cố](@/guide/reference/troubleshooting.md).

Bạn muốn hỗ trợ dự án? Xem [mục Hỗ trợ CamCraft](@/guide/reference/faq.md#support-camcraft) trong phần Câu hỏi thường gặp.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2F_index.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2F_index.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
