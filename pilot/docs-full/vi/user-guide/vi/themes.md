> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Tạo một chủ đề

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

`assets/themes/theme.json.example` liệt kê mọi thiết lập mà tệp chủ đề có thể đặt. Mỗi thiết lập có giá trị mặc định (chủ đề tối).

1. Sao chép `theme.json.example` thành một tên mới kết thúc bằng `.json`, trong cùng thư mục. Ứng dụng chỉ liệt kê các tệp `.json`, nên không bao giờ liệt kê tệp ví dụ.
2. Đổi `descriptor.name`. Đặt `base` thành `dark` hoặc `light`.
3. Thay đổi các giá trị bạn muốn. Xóa các thiết lập bạn không muốn thay đổi: thiết lập mà tệp bỏ qua sẽ giữ giá trị của `base`. Có một ngoại lệ: các màu của khối điều hướng góc nhìn, dấu vị trí dao, trục toạ độ và khi di chuột (từ `cube_edge` đến `viewport_hover`) đi theo `viewport`. Nếu `viewport` làm khung nhìn 3D sáng trong khi chủ đề cơ sở là tối, hoặc tối trong khi chủ đề cơ sở là sáng, thì mỗi màu trong số này mà tệp bỏ qua sẽ lấy giá trị của chủ đề tích hợp còn lại.
4. Chọn chủ đề trong bộ chuyển chủ đề.

Trình nạp từ chối tệp, có nêu tên tệp, khi một màu không ở dạng `#rrggbb` hoặc `#rrggbbaa`, khi một tên thiết lập không được nhận biết, hoặc khi chữ không đọc được trên nền của nó. Giá trị hình học nằm ngoài phạm vi sẽ bị ép về trong phạm vi.

## Màu sắc (`colors`)

| Thiết lập | Nội dung được thay đổi |
|---|---|
| `ink` | Nền của cửa sổ và bảng điều khiển |
| `ink_alt` | Nền của ribbon, cây duyệt dự án (browser) và phần tiêu đề |
| `well` | Ô nhập liệu và các vùng lõm trống |
| `text` | Chữ nội dung |
| `text_dim` | Chữ phụ |
| `text_faint` | Chữ bị vô hiệu hóa và chữ gợi ý |
| `border` | Đường phân cách giữa các vùng |
| `accent` | Màu nhấn khi chọn và khi di chuột |
| `accent_hover` | Màu nhấn khi con trỏ ở trên nó |
| `field_bg` | Nền ô nhập liệu |
| `field_hover` | Nền ô nhập liệu khi con trỏ ở trên |
| `field_active` | Nền ô nhập liệu khi đang chỉnh sửa |
| `selection_bg` | Vùng chọn văn bản và phần tô sáng trong danh sách đang mở |
| `selection_stroke` | Đường viền của vùng chọn |
| `viewport` | Nền của khung nhìn 3D |
| `ribbon_ink` | Màu nét của biểu tượng ribbon thông thường |
| `handle_shade` | Bóng đổ dưới tay nắm di chuyển hoặc xoay, số đọc của nó, và các bộ ba trục tại gốc tọa độ |
| `handle_text` | Chữ số đọc của tay nắm di chuyển hoặc xoay trong khung nhìn 3D |
| `pick_rim` | Viền của điểm đã chọn trong khung nhìn 3D |
| `cube_edge` | Đường viền của một bề mặt trên khối điều hướng góc nhìn và của nút điều hướng |
| `cube_label` | Nhãn của một bề mặt trên khối điều hướng góc nhìn |
| `cube_glyph_on` | Biểu tượng của nút điều hướng đang bật |
| `cube_glyph_off` | Biểu tượng của nút điều hướng đang tắt |
| `viewport_hint` | Gợi ý điều khiển ở góc khung nhìn 3D |
| `marker_stem` | Thân của dấu vị trí dao khi phát lại |
| `marker_ring` | Vòng tròn của dấu vị trí dao khi phát lại |
| `marker_dot` | Chấm tâm của dấu vị trí dao khi phát lại |
| `axis_x` | Trục toạ độ X của nút Axes và của tay nắm |
| `axis_y` | Trục toạ độ Y của nút Axes và của tay nắm |
| `axis_z` | Trục toạ độ Z của nút Axes và của tay nắm |
| `viewport_hover` | Chấm di chuột trên khối điều hướng góc nhìn và mảnh lưới (facet) đang được di chuột tới của chi tiết đã gia công |
| `overlay_panel` | Nền của bảng tiến trình tạo đường chạy dao phủ trên khung nhìn 3D |
| `overlay_edge` | Đường viền của bảng tiến trình tạo đường chạy dao |
| `overlay_text` | Chữ của bảng tiến trình tạo, cùng khung và chữ của gợi ý thả tệp |
| `overlay_track` | Rãnh nền của thanh tiến trình tạo |
| `drop_veil` | Lớp phủ mờ trên khung nhìn 3D khi đang kéo tệp qua cửa sổ |
| `empty_hint` | Chữ của khung nhìn 3D khi trống |
| `pick_halo` | Quầng tối dưới cạnh được chọn và dưới hàng đang được rê chuột trong danh sách Geometry |
| `plate_hole` | Dấu chữ thập tại lỗ và tên hàng, tên cột của tấm gá có lưới lỗ |
| `plate_dowel` | Hình thoi đánh dấu chốt định vị của tấm gá có lưới lỗ |
| `gcode_line` | Đường di chuyển của dòng G-code được chọn, trong khung nhìn 3D |
| `tool_ground` | Nền của các bản xem trước dao, đầu kẹp dao và biên dạng |
| `tool_axis` | Đường tâm của bản xem trước dao |
| `tool_grid` | Các đường mức của bản xem trước biên dạng dao |
| `tool_flute` | Dải cắt của bản xem trước dao |
| `tool_shank` | Chuôi dao trong bản xem trước dao và trong hình thu nhỏ của thư viện |
| `tool_body` | Thân đầu kẹp dao trong bản xem trước dao hoặc đầu kẹp dao |
| `tool_edge` | Đường viền của bản xem trước dao hoặc đầu kẹp dao |
| `tool_holder` | Đường viền đầu kẹp dao trong bản xem trước biên dạng dao và bản xem trước dao; phần tô của nó là màu này, trong suốt một phần |
| `tool_note` | Ghi chú và nhãn trong các bản xem trước dao và đầu kẹp dao |
| `tool_dim` | Đường kích thước trên hình chiếu đầu kẹp dao và hình chiếu cạnh |
| `thumb_flute` | Phần cắt trong hình thu nhỏ của thư viện dao |
| `tool_model_flute` | Phần cắt (rãnh xoắn) của bản xem trước dao 3D, được đổ bóng theo ánh sáng |
| `tool_model_shank` | Chuôi dao của bản xem trước dao 3D, được đổ bóng theo ánh sáng |
| `tool_model_holder` | Đầu kẹp dao của bản xem trước dao 3D, được đổ bóng theo ánh sáng |
| `bad_ink` | Giá trị bị từ chối hoặc dao không thể làm việc: chữ và đường viền |
| `warn_ink` | Cảnh báo của cụm dao |
| `mount_axis` | Trục quay của trục chính trên trang thân dao, và mũi tên dọc trục của máy tiện |
| `mount_radial` | Mũi tên hướng tâm của máy tiện trên trang thân dao |
| `mount_tip` | Chấm đỉnh dao trên trang thân dao |
| `mount_origin` | Vòng đánh dấu gốc tọa độ mô hình trên trang thân dao |
| `mount_hint` | Chữ gợi ý chọn trên trang thân dao |
| `close_hover` | Màu tô khi rê chuột lên nút đóng của cửa sổ nổi |
| `close_ink` | Dấu X trên nút đóng khi đang được rê chuột |

Giao diện (theme) không đặt các màu mang ý nghĩa: các màu kết luận của mô phỏng (sạch, còn sót vật liệu, lẹm dao, chưa đánh giá), các kiểu di chuyển (chạy dao theo tốc độ tiến dao, chạy dao nhanh, ăn dao dọc trục), màu lựa chọn, các vai trò của đường biên giới hạn, và chữ cảnh báo, lỗi và thiếu trên các trang. Mỗi chế độ thị giác màu (View preferences) có một bộ màu cố định riêng, và mỗi bộ đã được kiểm thử để các màu này vẫn phân biệt được đối với loại thị giác đó. Tệp giao diện có khóa như vậy sẽ bị từ chối với thông báo "unknown token" (token không xác định).

## Hình học (`geometry`, tính bằng point)

Để làm toàn bộ giao diện lớn hơn hoặc nhỏ hơn, không thay đổi các kích thước này. Hãy dùng **Settings > Appearance > UI scale** (75 % đến 250 %), hoặc Ctrl+Plus, Ctrl+Minus và Ctrl+0. Tỷ lệ giao diện thay đổi đồng thời chữ, biểu tượng và khoảng cách, và ứng dụng giữ tỷ lệ này cho lần khởi động sau.

| Thiết lập | Nội dung được thay đổi | Phạm vi |
|---|---|---|
| `radius_widget` | Bán kính bo góc của các điều khiển và ô trên ribbon | 0 đến 12 |
| `radius_window` | Bán kính bo góc của cửa sổ | 0 đến 24 |
| `radius_menu` | Bán kính bo góc của menu và danh sách | 0 đến 24 |
| `item_spacing_x`, `item_spacing_y` | Khoảng cách giữa các mục | 0 đến 32 |
| `button_padding_x`, `button_padding_y` | Phần đệm của nút | 0 đến 32 |
| `control_height` | Chiều cao tối thiểu của ô nhập | 12 đến 64 |
| `row_height` | Chiều cao một hàng trong cây trình duyệt | 12 đến 64 |
| `cell_h` | Chiều cao một ô trên ribbon | 24 đến 96 |
| `cell_w` | Chiều rộng lớn nhất của một ô trên ribbon | 24 đến 96 |
| `glyph_px` | Cạnh của biểu tượng trên ribbon | 8 đến 64 |
| `font_label` | Chú thích dưới biểu tượng trên ribbon | 6 đến 32 |
| `font_label_min` | Cỡ nhỏ nhất của chú thích trên ribbon khi quá dài so với ô. Cỡ này không bao giờ lớn hơn `font_label` | 6 đến 32 |
| `font_caption` | Chú thích nhóm trên ribbon | 6 đến 32 |
| `font_row` | Nhãn hàng trong trình duyệt | 6 đến 32 |
| `font_row_suffix` | Hậu tố của hàng trong trình duyệt | 6 đến 32 |
| `ribbon_tab_h` | Chiều cao hàng thẻ của ribbon | 12 đến 48 |
| `ribbon_cell_top_gap` | Khoảng cách từ hàng thẻ đến các ô | 0 đến 24 |
| `ribbon_caption_gap` | Khoảng cách từ khung ô đến hàng chú thích | 0 đến 24 |
| `ribbon_caption_row_h` | Chiều cao hàng chú thích | 12 đến 48 |
| `ribbon_bottom_gap` | Khoảng cách bên dưới hàng chú thích | 0 đến 24 |
| `tree_glyph_px` | Cạnh của biểu tượng trong cây trình duyệt | 8 đến 64 |
| `tree_inset_x` | Khoảng thụt lề trái của gốc cây trình duyệt | 0 đến 32 |
| `tree_indent` | Khoảng thụt lề cho mỗi cấp của cây trình duyệt | 0 đến 32 |
| `tree_eye_reserve` | Chiều rộng dành cho biểu tượng mắt hiển thị của một hàng trong trình duyệt | 12 đến 64 |
| `tree_pad_x`, `tree_pad_y` | Phần đệm của tiêu đề và hàng trong trình duyệt | 0 đến 32 |
| `tree_suffix_gap` | Khoảng cách từ nhãn hàng trong trình duyệt đến hậu tố của nó | 0 đến 32 |
| `tree_header_boost` | Cỡ cộng thêm cho phông chữ tiêu đề trong trình duyệt | 0 đến 12 |
| `highlight_stroke_px` | Độ rộng nét của đường kẻ đang hoạt động, hàng được tô sáng và đích thả | 0.5 đến 8 |
| `window_margin` | Khoảng trống giữa mép cửa sổ nổi và nội dung bên trong | 0 đến 24 |
| `status_h` | Chiều cao dải trạng thái ở dưới cùng | 16 đến 64 |
| `ribbon_tab_pad_x` | Khoảng trống ở mỗi bên tên thẻ trên ribbon | 2 đến 32 |
| `ribbon_tab_gap` | Khoảng cách giữa hai thẻ trên ribbon | 0 đến 24 |
| `ribbon_tab_stroke` | Độ dày đường gạch chân của thẻ ribbon đang hoạt động | 1 đến 8 |

Các nút và nhãn nhóm trên ribbon dùng kích thước của ribbon trong bộ SolidCraft (#5889). Các cài đặt `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` và `ribbon_bottom_gap` vẫn được nạp từ tệp giao diện, nhưng ribbon không dùng chúng.

Các cài đặt thẻ nguyên công `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` và `font_op_tab` không còn tồn tại (#5962). Tệp giao diện có các cài đặt này vẫn nạp được. CamCraft bỏ qua chúng và ghi chú lại từng cài đặt.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
