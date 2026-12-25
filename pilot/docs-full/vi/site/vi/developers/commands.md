+++
title = "Lệnh và hoàn tác"
description = "Mọi thay đổi đối với tài liệu đều là một lệnh có thể hoàn tác."
weight = 2
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Mọi thứ đều là lệnh

Một thay đổi đối với tài liệu không bao giờ là việc UI ghi trực tiếp vào một trường dữ liệu. Nó là một **lệnh**: một giá trị biết cách tự áp dụng vào thế giới ECS và biết cách tự đảo ngược một cách chính xác.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Lịch sử (`History` trong `crates/app/src/commands/mod.rs`) là một ngăn xếp hoàn tác/làm lại tuyến tính gồm các lệnh đã thực thi, và nó là nguồn thông tin chính xác duy nhất về những gì hoàn tác (Ctrl+Z, Cmd+Z trên macOS) và làm lại (Ctrl+Y, Cmd+Y trên macOS) có thể thực hiện. Khi thực thi một lệnh mới, ngăn xếp làm lại bị xóa. Lịch sử cũng theo dõi độ sâu tại lần lưu gần nhất, nên khi hoàn tác về đúng điểm đã lưu, tài liệu trở lại trạng thái không có thay đổi chưa lưu.

Ví dụ: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Trạng thái hiển thị tạm thời (di chuột, camera, xem trước khi kéo thả, vị trí phát lại của mô phỏng) thuộc chế độ tức thời (immediate-mode) và không thể hoàn tác.

## Kiểm tra tính hợp lệ khi khởi tạo

Một lệnh kiểm tra đầu vào của nó khi được tạo ra, không phải khi chạy. Phôi sai định dạng, tên gá đặt để trống hoặc một thay đổi không làm gì cả sẽ bị từ chối kèm một `CommandError` nêu rõ vấn đề, nên đầu vào sai không bao giờ vào lịch sử, còn `apply` / `invert` chỉ là các thao tác ghi đơn thuần, không thể thất bại giữa chừng.

## Lệnh được cung cấp kèm một công cụ MCP

`camcraft-cli mcp` chạy một máy chủ Model Context Protocol cho phép một tác tử AI điều khiển CamCraft; các công cụ của nó (trong `crates/app/src/mcp/`) gọi chính những lệnh hoàn tác được mà giao diện đồ họa sử dụng. Cách chạy và sử dụng máy chủ này có trong [hướng dẫn về tác tử AI (MCP)](@/guide/automate/mcp.md). Một pull request thêm một lệnh dành cho người dùng thì cũng thêm công cụ MCP của lệnh đó, hoặc tạo một issue theo dõi tiếp cho công cụ này.

## Xóa là giải phóng mọi thứ

Xóa một thực thể sẽ giải phóng mọi tài nguyên gắn với nó, ví dụ đường chạy dao đã lưu đệm và các lưới vật liệu còn lại của một nguyên công đã xóa. Rò rỉ tài nguyên được coi là lỗi nghiêm trọng.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
