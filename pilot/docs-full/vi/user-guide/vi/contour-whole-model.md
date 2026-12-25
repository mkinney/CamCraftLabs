> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Biên dạng với 2D Contour trên toàn bộ mô hình

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Nguyên công biên dạng **2D Contour** không chọn bề mặt hay cạnh nào sẽ cắt quanh toàn bộ chi tiết. Khi chi tiết nở ra phía ngoài ở bên dưới Top Z (một vai, một bậc, một vát mép), nguyên công này đi theo từng đường bao thấp hơn và rộng hơn xuống đến Bottom Z.

## Đường bao mới được cắt hạ dần từ Top Z

Nguyên công biên dạng không biết đường bao của phôi. Nó coi vật liệu bên ngoài chi tiết cao đến Top Z, hoặc đến mặt trên của phôi khi phôi cao hơn Top Z. Đường bao vươn ra ngoài mọi lượt chạy dao đã cắt trước đó được cắt từ Top Z trở xuống, mỗi lần một chiều sâu cắt. Lượt chạy dao đầu tiên của đường bao mới không bao giờ bị ngập dao ở cao độ nơi đường bao đó xuất hiện.

## Dải mỏng của vát mép mở rộng chậm

Đường bao vươn ra ngoài các lượt chạy dao đã cắt trước đó ít hơn 0.05 mm thì không được cắt hạ dần từ Top Z. Nó chỉ được cắt ở cao độ của chính nó. Lượt chạy dao đó cũng cắt luôn dải mỏng nằm ngoài các lượt trước, trên toàn bộ chiều cao từ Top Z xuống đến lượt chạy dao, trong một lần cắt.

Điều này xảy ra ở vát mép mở rộng chậm hoặc góc nghiêng thoát khuôn nhỏ: khi đó mỗi dải chiều sâu chỉ nở thêm ít hơn 0.05 mm. Một trường hợp đã đo: một vát mép tròn nở 0.02 mm cho mỗi mm chiều sâu, với chiều sâu cắt 2 mm, để lại các dải rộng 0.04 mm. Dải cuối cùng cắt dải mỏng của nó cao 20 mm, từ Top Z xuống đến Bottom Z.

Phần tiếp xúc hướng tâm của lần cắt như vậy dưới 0.05 mm, giống như một lượt chạy tinh nhẹ, nhưng trên toàn bộ chiều dài lưỡi cắt đang nằm trong vùng cắt. Nếu dao hoặc vật liệu của bạn không chịu được điều đó, hãy dùng chiều sâu cắt nhỏ hơn, hoặc cắt vát mép bằng một nguyên công riêng.

## Các ghi chú mà nguyên công biên dạng đưa ra

- "the outline changes between Z a and Z b but has no floor level there" (đường bao thay đổi giữa Z a và Z b nhưng ở đó không có cao độ đáy): thành nằm giữa hai dải chiều sâu không có cao độ nào để dao đứng mà không vướng vào chi tiết. Thành đó không được cắt. Hãy dùng chiều sâu cắt nhỏ hơn.
- "the ring at (x, y) has no floor level between Z a and Z b" (vòng tại (x, y) không có cao độ đáy giữa Z a và Z b): tương tự, đối với một đường bao thuộc một dải có cắt các đường bao khác.
- "stock stays near (x, y) between the sweeps of two outlines" (phôi còn sót gần (x, y) giữa các đường quét của hai đường bao): nguyên công biên dạng không cắt sạch phôi nằm giữa các lượt chạy dao quanh hai đường bao.
- "levels below skipped" (bỏ qua các cao độ bên dưới): một đường bao kết thúc trên vật liệu đặc (khối đặc) của chi tiết, và không có dải nào sau đó cắt các cao độ bên dưới nó. Ở nơi không thể lấy được tiết diện của chi tiết, nguyên công biên dạng thay vào đó dừng tại đấy và nêu đích danh. Lỗ thu hẹp ở bên dưới không sinh ra ghi chú như vậy: phần lỗ hẹp hơn được cắt trong dải tiếp theo.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
