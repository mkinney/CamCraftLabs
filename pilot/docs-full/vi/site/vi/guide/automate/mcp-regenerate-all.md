+++
title = "Tạo lại tất cả từ agent"
description = "Dựng lại mọi đường chạy dao của chương trình qua MCP, thành một bước hoàn tác."
weight = 4
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Agent được kết nối với [máy chủ MCP](@/guide/automate/mcp.md) có thể dựng lại toàn bộ chương trình, giống như **Regenerate all** trong ứng dụng:

```
generate { "all": true }
```

- Mọi nguyên công của chương trình được tạo lại theo thứ tự trong chương trình, dù đã cập nhật hay chưa.
- Toàn bộ lệnh gọi là một bước hoàn tác: một lần `undo` trả lại mọi kết quả trước đó.
- Một nguyên công bị từ chối không làm dừng lệnh gọi. Thông báo lỗi nêu tên từng nguyên công bị từ chối, mỗi nguyên công một dòng, rồi đến `generated: A, B` với các nguyên công đã được tạo.
- Không thể dùng `all` cùng với `name`. `all: false` giống như `generate` thông thường, lệnh này bỏ qua các nguyên công đã cập nhật.

Ở chế độ **Headless** (`camcraft-cli mcp`), lệnh gọi chạy trên tiến trình nền, mỗi lần một nguyên công, và không ghi gì cho đến khi nguyên công cuối cùng hoàn tất:

- `notifications/cancelled` cho lệnh gọi này giữ nguyên tài liệu như trước.
- Chỉnh sửa hoặc hoàn tác trong khi lệnh gọi đang chạy sẽ hủy bỏ toàn bộ lệnh gọi (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Lệnh `generate` thứ hai bị từ chối trong khi lệnh gọi đang chạy.

Ở chế độ gắn kết (`--connect`), lệnh gọi chạy đồng bộ.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
