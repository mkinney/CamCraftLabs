> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Khởi động CamCraft: tùy chọn và biến môi trường

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Chạy `camcraft-ui --help` để in ra mọi tùy chọn khởi động và mọi biến môi trường. Không có cửa sổ nào mở ra. `camcraft-ui --version` in ra phiên bản.

Một tùy chọn có thể được viết dạng `--option value` hoặc `--option=value`. Tùy chọn được ưu tiên hơn biến môi trường tương ứng. Tùy chọn mà chương trình không biết sẽ gây ra lỗi có nêu tên tùy chọn đó. Trong trường hợp đó chương trình không khởi động.

## Các tùy chọn

| Tùy chọn | Giá trị | Biến môi trường | Mặc định | Chức năng |
|---|---|---|---|---|
| `--help`, `-h` | không có | không có | tắt | In nội dung trợ giúp rồi thoát. |
| `--version` | không có | không có | tắt | In phiên bản rồi thoát. |
| `--headless` | không có | không có | tắt | Chạy không có cửa sổ: một lần tự kiểm tra ngắn khung nhìn 3D. Nếu có tệp, lần chạy sẽ mở tệp đó và vẽ nó thay cho mẫu; tệp không mở được sẽ làm lần chạy thất bại. |
| `--ui` | `<name>` | không có | `egui` | Chọn giao diện. Chỉ có `egui`. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` hoặc `gl` | `CAMCRAFT_GPU_BACKEND` | tự động | Thử hệ thống đồ họa này trước. |
| `--gpu` | một đoạn trong tên bộ điều hợp | `CAMCRAFT_GPU` | tự động | Dùng card đồ họa có tên chứa chuỗi này. |
| `--mcp-port` | số cổng | `CAMCRAFT_MCP_PORT` | tắt | Mở máy chủ MCP cho các tác nhân AI trên cổng cục bộ này. |
| `--mcp-idle-timeout` | số giây nguyên (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Thời gian rảnh cho phép đối với các client MCP đang kết nối và các client liên kết UI đã xác thực. `0` tắt việc hết hạn khi rảnh và giới hạn nhường phiên. Phiên `--mcp-port` không dùng token sẽ nhường chỗ sau 30 phút (hoặc sau khoảng thời gian này nếu dài hơn) khi có client khác kết nối. Client đang xếp hàng đã gửi một thông điệp trước khi đóng sạch vẫn được tính là đang chờ. Thông điệp hello của liên kết UI vẫn có thời hạn năm giây. |
| `--no-activate` | không có | không có | tắt | Hiển thị cửa sổ nhưng không đưa nó thành cửa sổ tiền cảnh. Cửa sổ đang có tiêu điểm vẫn giữ tiêu điểm. |
| `--minimized` | không có | không có | tắt | Khởi động với cửa sổ được thu nhỏ. Nó không lấy tiêu điểm và không che cửa sổ nào khác. Tùy chọn này cũng bật `--no-activate`. |
| `--read-only` | không có | không có | tắt | Mở tệp dự án ở chế độ chỉ đọc. Save không ghi đè lên tệp: nó mở Save As để ghi một bản sao của riêng bạn. Thanh tiêu đề ghi read-only. Vẫn được phép thay đổi. Tệp mô hình được nhập như bình thường. |

## Biến môi trường không có tùy chọn tương ứng

| Biến | Mặc định | Chức năng |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Mức độ chi tiết của nhật ký. `RUST_LOG` là phương án dự phòng. |
| `CAMCRAFT_CONFIG_DIR` | thư mục cài đặt của người dùng | Thư mục chứa danh sách các tệp gần đây. |
| `CAMCRAFT_MACHINES` | thư mục dữ liệu của người dùng | Thư mục chứa các tệp máy của người dùng. |
| `CAMCRAFT_FIXTURES` | thư mục dữ liệu của người dùng | Thư mục chứa thư viện đồ gá của người dùng. |
| `CAMCRAFT_THEMES` | `assets/themes` bên cạnh chương trình | Thư mục chứa các tệp chủ đề. |

Bảng tùy chọn nằm trong `crates/ui/src/cli_options.rs`. Cả nội dung trợ giúp và phần kiểm tra tùy chọn đều đọc bảng đó.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=vi&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=vi&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).
