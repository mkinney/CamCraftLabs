> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Gốc tọa độ phôi nằm ở đâu và cách thay đổi

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Mỗi gá đặt có một gốc tọa độ phôi (WCS). Đó là điểm mà chương trình gọi là X0 Y0 Z0, và là điểm bạn rà dao để lấy gốc trên máy. Nếu gốc tọa độ của máy và gốc tọa độ của CamCraft không trùng nhau, chương trình sẽ cắt sai vị trí, ví dụ cắt vào khoảng không phía trên chi tiết. Hãy kiểm tra trước lần cắt đầu tiên.

## CamCraft cho biết gốc tọa độ nằm ở đâu

- **Trang WCS** (nhấp vào hàng **WCS** của gá đặt trong khung Browser). Dòng dưới tiêu đề cho biết bằng lời gốc tọa độ nằm ở đâu, ví dụ `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Phiếu công nghệ** có cùng nội dung mô tả đó trên dòng `origin:`, bên dưới các số WCS.
- **Khung nhìn** vẽ gốc tọa độ dưới dạng bộ ba trục toạ độ WCS.

Phần mô tả bằng lời xác định gốc tọa độ so với hộp bao phôi, hoặc so với hộp bao của mô hình khi không có phôi. Trái và phải chạy dọc theo X, trước và sau dọc theo Y (bạn đứng ở phía trước, tại -Y), còn đáy và đỉnh dọc theo Z. Gốc tọa độ không nằm ở góc, ở trung điểm cạnh hoặc ở tâm hộp thì được cho bằng khoảng cách tính từ mặt trái, mặt trước và mặt trên của hộp.

Phần mô tả bằng lời luôn gọi tên các vị trí trên phôi theo đúng cách phôi nằm trên bàn máy, nhìn từ phía trước máy. Điều này đúng với cả gá đặt có chi tiết được căn chỉnh hoặc kẹp lại (lật hoặc xoay), và với gốc tọa độ phôi đã xoay: hộp bao phôi được đặt trên bàn máy, và việc xoay gốc tọa độ làm thay đổi các trục toạ độ của chương trình, không làm thay đổi góc mà gốc tọa độ nằm trên đó.

Gốc tọa độ của một gá đặt mới nằm tại gốc tọa độ thế giới cho đến khi bạn đặt nó.

## Cách thay đổi gốc tọa độ

Trên trang WCS, thực hiện một trong hai cách:

- nhấp vào một trong chín điểm **Anchor on** (sau khi chọn mức Z của nó), thao tác này đặt gốc tọa độ ngay lập tức; hoặc
- nhập **X / Y / Z origin** và các góc, sau đó nhấp **Set origin** ở cuối trang, bên cạnh **Close**. Nút này bị làm mờ khi không có giá trị nào đã nhập đang chờ được áp dụng.

Khi các giá trị đã nhập chưa được áp dụng, chân trang hiển thị **Origin not applied**. Đóng trang không áp dụng các giá trị đó. Các lệnh xoay một phần tư vòng và **Level** được áp dụng ngay lập tức.

Danh sách thả xuống chọn gốc tọa độ phôi (G54-G59) bên dưới trang chỉ chọn từ lệnh mà bộ hậu xử lý ghi ra. Nó không di chuyển gốc tọa độ.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
