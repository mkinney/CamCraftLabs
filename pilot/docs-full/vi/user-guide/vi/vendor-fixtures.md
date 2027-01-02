> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Sử dụng tệp STEP đồ gá hoặc ê tô của nhà cung cấp

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Các nhà cung cấp tấm gá có lưới lỗ, tấm đế lắp trên bàn máy và ê tô mô-đun có công bố mô hình STEP cho sản phẩm của họ. Trang này hướng dẫn cách đưa một mô hình như vậy vào CamCraft làm đồ gá, xoay nó về đúng hướng, đặt nó lên máy và lưu vào thư viện đồ gá. Các nhãn bên dưới là nhãn mà ứng dụng hiển thị.

## 1. Mở mô hình: đơn vị và tỷ lệ

1. Chọn **File > Model** (Ctrl+O) và chọn tệp `.step` (hoặc `.stp`).
2. Tệp STEP khai báo đơn vị inch được đọc theo inch và hiển thị theo milimét. Kiểm tra một kích thước đã biết so với bản vẽ của nhà cung cấp (ví dụ chiều dài tổng của một tấm). Nếu nó sai lệch 25.4 lần thì đơn vị của tệp không đúng như bản vẽ ghi; hãy yêu cầu nhà cung cấp gửi mô hình hệ mét hoặc mô hình đã sửa trước khi làm tiếp.
3. Trang **Post** của gá đặt có lựa chọn **Program units**, gồm **Millimeters** hoặc **Inches**. Nó thay đổi cách hiển thị và nhập số, cũng như đơn vị của chương trình được xuất. Bản thân mô hình luôn được lưu theo milimét.
4. Cụm lắp ráp STEP di chuyển, xoay hoặc lặp lại một chi tiết thông qua các thể hiện (occurrence) của nó sẽ bị từ chối, và thông báo nêu tên thân khối. CamCraft chưa áp dụng vị trí đặt trong cụm lắp ráp (#6707). Trước #6707, chi tiết như vậy được nhập vào sai vị trí, hoặc chỉ có một bản sao. Hãy yêu cầu nhà cung cấp gửi mô hình dưới dạng một chi tiết, hoặc xuất nó từ phần mềm CAD thành một chi tiết không có cấu trúc lắp ráp.

## 2. Định hướng mô hình để nó nằm trên bàn máy

Mô hình phải nằm trên bàn máy với bề mặt lắp úp xuống.

1. Chọn mô hình đã nhập trong cây Browser để mở trang **Model** của nó. Các nút **Turn X+ / X- / Y+ / Y- / Z+ / Z-** xoay mô hình một phần tư vòng quanh các trục thế giới và áp dụng ngay.
2. Với góc bất kỳ khác, nhập **Tilt about X (roll)**, **Tilt about Y (pitch)** và **Turn about Z (yaw)** theo độ (và **X**, **Y**, **Z** để di chuyển mô hình), rồi nhấn **Apply**. Mỗi thay đổi là một bước hoàn tác. (Các điều khiển xoay và **Align WCS (3-2-1)** trên **Setup > Origin** di chuyển hệ tọa độ phôi của gá đặt, không di chuyển mô hình. Không dùng chúng để dựng đồ gá đứng lên.)
3. Nhìn mô hình từ trên xuống trước khi làm tiếp: chi tiết phải đứng đúng như cách nó sẽ nằm trên máy.

## 3. Đánh dấu mô hình là đồ gá

1. Trong cây Browser, mở menu của mô hình và chọn **Use as fixture** (hoặc **Stop using as fixture** để bỏ đánh dấu).
2. Đồ gá được kiểm tra va chạm với các đường chạy dao. Nó không được gia công: CamCraft từ chối nguyên công có nguồn là đồ gá.
3. Để thêm đồ gá trực tiếp từ một tệp, mở nút **Fixtures** của gá đặt và chọn **Import fixture…**.

## 4. Đặt đồ gá lên máy

1. Mở **Setup > Setups**, tìm đồ gá trong mục **Fixtures** và chọn **Locate part…** trên hàng của nó.
2. Chọn từ một đến ba ràng buộc: một bề mặt hoặc đỉnh của chi tiết, rồi đến bề mặt hoặc đỉnh của đồ gá mà nó tựa lên. Các ràng buộc thường gặp là mặt đáy, hàm tĩnh và cữ chặn (ba điểm, 3-2-1).
3. Nếu cần, đặt độ dịch theo milimét hoặc góc xoay theo độ, rồi chọn **Apply locate**. CamCraft từ chối vị trí đặt làm chi tiết nằm lấn vào bên trong đồ gá và cho biết lý do.
4. Cũng có thể bắt đầu thao tác đặt này từ hàng **Locate in fixture** của chi tiết trên trang mô hình.

## 5. Lưu vào thư viện và dùng lại

1. Trên nút **Fixtures** của gá đặt, chọn **Save fixture to library…**. CamCraft hỏi trước khi thay thế một mục có cùng tên.
2. Trong một gá đặt hoặc tài liệu khác, mở nút **Fixtures** và chọn **Insert from library…**, rồi chọn mục cần dùng.

## 6. Các giới hạn cần biết

- **Độ mở hàm không thay đổi được.** Mô hình ê tô của nhà cung cấp chỉ có một độ mở hàm. Hãy dựng mô hình ở độ mở bạn sẽ dùng, hoặc dùng các ê tô tham số có sẵn (đã phát hành trong PR #802, #788).
- **Lưới lỗ của tấm gá.** Các tấm gá có lưới lỗ tích hợp sẵn đặt đồ gá lên lưới lỗ chỉ trong một bước (đã phát hành trong PR #823, #819). Dùng **Locate part…** để đặt đồ gá không nằm trên lưới lỗ của tấm.
- **Kiểm tra khoảng hở.** Mô hình chỉ chính xác đến mức của tệp do nhà cung cấp đưa ra. Hãy kiểm tra khoảng hở so với thiết bị thực trước lần cắt đầu tiên.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=vi&commit=485ba2026fa8702e87091060be95f53cab10e857) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=vi&commit=485ba2026fa8702e87091060be95f53cab10e857).
