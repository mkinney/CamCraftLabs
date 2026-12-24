+++
title = "Câu hỏi thường gặp"
description = "Giải đáp nhanh và nơi tìm trợ giúp."
weight = 7
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## CamCraft không khởi động được trên Windows, hoặc máy tính của tôi bị treo. Tôi nên thử cách nào?

Hãy bắt đầu với [Khắc phục sự cố trên Windows](@/guide/reference/windows-troubleshooting.md). Trang này giải thích các tùy chọn backend đồ họa, các bước kiểm tra khi máy tính bị treo và những gì cần đưa vào báo cáo sự cố. Nếu CamCraft hiển thị thông báo từ chối, hãy tra thông báo đó trong [Khắc phục sự cố](@/guide/reference/troubleshooting.md).

## Chương trình tôi đã xuất qua post hiển thị sai trong trình xem mã G trực tuyến

Trước tiên, hãy so sánh chương trình với phần hiển thị đường chạy dao trong CamCraft. Nếu đường chạy dao hiển thị ở đó đúng, hãy kiểm tra cài đặt của trình xem trước khi báo lỗi bộ hậu xử lý:

- **Chế độ tiện hoặc chế độ đường kính**: tắt chế độ tiện/đường kính đối với chương trình phay (ví dụ: **Diameter Mode (Lathe)** trong NC Viewer chia đôi giá trị X và làm méo cung tròn).
- **Đơn vị**: đặt đơn vị của trình xem (`mm` hoặc `inch`) khớp với đầu ra của bộ hậu xử lý.
- **Chế độ tâm cung tròn**: đặt `G90.1` (tuyệt đối) hoặc `G91.1` (tương đối) khớp với mã mà bộ hậu xử lý xuất ra.

Nếu chương trình vẫn hiển thị sai sau khi đã kiểm tra các cài đặt đó, hãy đưa tên bộ hậu xử lý, tệp dự án và mã G đã xuất vào báo cáo lỗi.

<a id="support-camcraft"></a>

## Ủng hộ CamCraft

Ủng hộ CamCraft qua [GitHub Sponsors](https://github.com/sponsors/NeoTech) hoặc [quyên góp trên Ko-fi](https://ko-fi.com/camcraft).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
