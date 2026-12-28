+++
title = "Khắc phục sự cố trên Windows"
description = "Thử backend đồ họa khác, kiểm tra máy tính bị treo và thu thập báo cáo sự cố hữu ích."
weight = 6
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Ứng dụng không khởi động hoặc đóng ngay lập tức

Hãy thử backend đồ họa khác: đó là con đường CamCraft dùng để vẽ cửa sổ của nó. Đóng CamCraft, nhấp chuột phải vào lối tắt Windows của nó, chọn **Properties**, rồi sửa **Target**. Giữ đường dẫn tệp thực thi trong dấu ngoặc kép và thêm tùy chọn vào sau dấu ngoặc kép đóng. Ví dụ, thay đường dẫn bằng đường dẫn cài đặt của bạn:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Nhấp **Apply** rồi khởi động lối tắt đó. Mỗi lần chỉ thử một backend:

- `--gpu-backend vulkan` dùng Vulkan. Trên card đồ họa AMD tích hợp, CamCraft vốn đã thử Vulkan trước Direct3D 12. Nếu màn hình bị đen khi chọn tự động, hãy khởi động với tùy chọn này.
- `--gpu-backend dx12` dùng Direct3D 12, giao diện đồ họa gốc của Windows. Card đồ họa rời, và máy tính xách tay đồ họa lai, vẫn thử phần nền này trước.
- `--gpu-backend gl` dùng OpenGL, một giao diện đồ họa khác có thể hữu ích khi trình điều khiển gặp trục trặc với các backend còn lại.

Các tùy chọn này không sửa trình điều khiển và không bảo đảm một backend sẽ hoạt động trên máy tính của bạn. Hãy ghi lại những backend nào khởi động thành công. Gỡ tùy chọn đó để trở về chế độ chọn tự động. Với một thông báo lỗi cụ thể, hãy xem [Khắc phục sự cố](@/guide/reference/troubleshooting.md).

## Cả máy tính bị treo hoặc màn hình hiện “tuyết” (nhiễu hạt)

Màn hình nền bị đơ hoặc hiển thị bị lỗi có thể cho thấy trình điều khiển đồ họa hoặc phần cứng bị treo, do bị kích hoạt trong lúc CamCraft vẽ khung nhìn 3D của nó. Hiện tượng này khác với việc chỉ cửa sổ CamCraft bị đóng. Chỉ riêng triệu chứng thì không thể xác định linh kiện bị lỗi. Có một báo cáo liên quan đến một máy để bàn dùng Ryzen 5 với đồ họa Radeon tích hợp; điều đó không chứng minh rằng mọi máy tính tương tự đều gặp cùng sự cố.

Hãy lưu công việc trước khi thử nghiệm. Thử các bước kiểm tra sau theo thứ tự, mỗi lần chỉ thay đổi một thứ:

1. Cài đặt trình điều khiển đồ họa phù hợp mới nhất từ [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) hoặc [NVIDIA](https://www.nvidia.com/en-us/drivers/), đúng với phần cứng đồ họa và phiên bản Windows của bạn. Khởi động lại và thử lại.
2. Đồ họa tích hợp dùng chung RAM chính của PC. Nếu BIOS của bạn đang bật cấu hình bộ nhớ **XMP** hoặc **EXPO**, hãy thử tắt nó để kiểm tra ở thiết lập RAM tiêu chuẩn. Ghi lại thiết lập ban đầu để bạn có thể khôi phục. Nếu bo mạch chủ có tùy chọn **UMA Frame Buffer Size**, thiết lập **Auto** thông thường của nó là điểm bắt đầu. Chỉ thử cấp phát thủ công 2–4 GB nếu nhà sản xuất bo mạch hỗ trợ và bạn có đủ RAM; các tùy chọn có sẵn và dung lượng phù hợp phụ thuộc vào lượng RAM đã lắp. Đây là phép thử để chẩn đoán, không phải cách khắc phục treo máy đã được chứng minh. Nó dành riêng RAM cho đồ họa và để lại ít RAM hơn cho Windows. Xem [hướng dẫn về UMA của AMD](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Kiểm tra trang hỗ trợ của nhà sản xuất PC hoặc bo mạch chủ xem có bản cập nhật BIOS không. Làm theo hướng dẫn của nhà sản xuất đó cho đúng model của bạn và duy trì nguồn điện trong suốt quá trình cập nhật.
4. Kiểm tra nhiệt độ CPU và đồ họa so với giới hạn của nhà sản xuất phần cứng. Dừng kiểm tra nếu nhiệt độ tăng vượt quá các giới hạn đó. Kiểm tra hệ thống làm mát và tìm hỗ trợ phần cứng nếu PC vẫn không ổn định.

## Kiểm tra chính chiếc PC

Trước tiên hãy lưu công việc và đóng các ứng dụng khác. Kiểm tra tải nặng (stress test) có thể làm PC không ổn định bị treo hoặc khởi động lại. Các công cụ này có phiên bản miễn phí cho mục đích cá nhân; chúng được nêu tên như các lựa chọn chẩn đoán, không phải được CamCraft chứng thực:

| Công cụ | Nội dung kiểm tra |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Kiểm tra RAM sau khi khởi động từ ổ USB. Làm theo hướng dẫn chuẩn bị USB của công cụ; việc ghi ảnh đĩa kiểm tra sẽ xóa ổ USB được chọn. |
| [OCCT](https://www.ocbase.com/occt) | Kiểm tra độ ổn định của CPU, RAM và đồ họa, có giám sát nhiệt độ. Mỗi lần chỉ chạy một bài kiểm tra. |
| [HWiNFO64](https://www.hwinfo.com/) | Hiển thị các cảm biến phần cứng, gồm nhiệt độ CPU và đồ họa; bản thân nó không chạy kiểm tra tải nặng cho chúng. |

Vượt qua một bài kiểm tra không chứng minh rằng mọi linh kiện hay trình điều khiển đều tốt. Hãy ghi lại lỗi và nhiệt độ thay vì liên tục ép một PC đang bị treo chạy lại cùng một bài kiểm tra.

## Những gì cần gửi cho chúng tôi

Hãy ghi kèm **phiên bản** CamCraft, phiên bản Windows của bạn, backend bạn đã thử và đúng bước xảy ra lỗi. Cho biết chỉ CamCraft bị đóng hay toàn bộ PC ngừng phản hồi. Gửi kèm nội dung lỗi và một dự án nhỏ tái hiện được lỗi, nếu bạn có thể chia sẻ.

Nhấn **Windows+R**, gõ `dxdiag`, nhấn **Enter**, rồi chọn **Save All Information**. Báo cáo mô tả phần cứng đồ họa và trình điều khiển của bạn. Nó có chứa **PC name**. Hãy đọc báo cáo trước khi chia sẻ và xóa thông tin cá nhân mà bạn không muốn công khai.

CamCraft lưu một tệp nhật ký, `%APPDATA%\camcraft\camcraft.log`, và ghi cùng các thông tin chẩn đoán đó ra cửa sổ dòng lệnh đã khởi chạy nó. Mỗi lần khởi động đều ghi thêm vào tệp. Để tìm tệp, nhấn **Windows+R**, gõ `%APPDATA%\camcraft` và nhấn **Enter**.

Để thử một backend đồ họa khác, mở **Command Prompt** (`cmd.exe`) và chạy lệnh sau, dùng đường dẫn đến tệp thực thi của bạn:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Tái hiện sự cố rồi đóng CamCraft. Kiểm tra nhật ký xem có thông tin cá nhân không trước khi chia sẻ. Khi toàn bộ PC bị treo, các thông báo cuối cùng có thể không được ghi lại.

Gửi báo cáo và nhật ký hiện có trong một [issue trên GitHub](https://github.com/NeoTech/Camcraft/issues) hoặc trên [Discord của CamCraft](https://discord.gg/bBWjkAgX5). Các báo cáo ở đó có thể được công khai.

## Windows trên ARM và máy ảo

Bản phát hành cho Windows là bản dựng x64. Windows 11 trên ARM chạy nó qua lớp giả lập x64, làm tăng thêm chi phí xử lý. Máy ảo cũng phụ thuộc vào các bộ điều hợp đồ họa và trình điều khiển mà chúng cung cấp cho Windows.

Có báo cáo về một máy ảo Parallels ARM đã chạy CamCraft bằng bộ kết xuất phần mềm, vốn vẽ bằng CPU và chậm hơn. Đây là kết quả được báo cáo từ cấu hình đó, không phải cam kết tương thích cho các máy ảo hay PC ARM khác. Hãy ghi sản phẩm máy ảo, phiên bản Windows và bộ điều hợp đồ họa trong báo cáo của bạn.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
