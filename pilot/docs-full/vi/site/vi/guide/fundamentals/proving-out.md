+++
title = "Chạy kiểm chứng chương trình"
description = "Mô phỏng, kiểm tra (Verify) và ý nghĩa của các lần nó từ chối, chạy thử không cắt, chạy từng dòng lệnh và kiểm tra chi tiết đầu tiên."
weight = 7
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

Một chương trình là một lời khẳng định rằng đường chạy dao an toàn và lấy đi đúng phần vật liệu cần lấy. Hãy kiểm chứng nó theo từng giai đoạn, mỗi giai đoạn đều rẻ hơn một lần đâm máy:

1. **Simulate** quá trình cắt phôi, và so sánh kết quả với mô hình.
2. **Dry run** (chạy thử không cắt) trên máy với trục chính tắt và dao ở cao hơn hẳn phía trên chi tiết (ví dụ bằng cách nâng giá trị offset Z), đồng thời quan sát toàn bộ đường chạy dao để phát hiện bất kỳ điều gì bất thường.
3. **Single block** (chạy từng dòng lệnh) cho những đường cắt đầu tiên: mỗi lần một dòng, giảm mức điều chỉnh (override) của tốc độ tiến dao và chạy dao nhanh, để sẵn tay trên nút dừng, theo dõi quãng đường còn lại (distance to go).
4. **Chi tiết đầu tiên.** Cắt một chi tiết, đo nó, và chỉ sau đó mới chạy cả loạt.

Phần mềm kiểm tra theo các thông tin về mô hình, phôi, dao và máy mà nó được cung cấp. Nó không thể thấy một cơ cấu kẹp mà bạn quên nhập hoặc một chiều dài dao bị sai.

## CamCraft làm gì

- **Simulate** chạy chương trình trên phôi. **Deviate** tô màu những chỗ còn sót vật liệu hoặc chỗ chương trình đã cắt lẹm vào chi tiết, còn **Frame rest** và **Frame gouge** đưa đến vị trí tệ nhất của từng loại. **Paths** hiển thị cùng lúc các đường chạy dao đã lưu trong bộ nhớ đệm.
- **Verify** chạy khi **Post**. Nó chỉ ghi chương trình khi mọi nguyên công đều đã được tạo và còn cập nhật, không nguyên công nào mang cảnh báo chặn, và toàn bộ chương trình đạt kiểm tra: không lẹm dao vào chi tiết, không chuyển động nào đụng vào đồ gá, không đoạn chạy dao nhanh nào đi xuyên qua phôi, và không chuyển động nào vượt quá giới hạn mà máy đang lắp khai báo. Xem [Xuất chương trình (post)](@/guide/check-and-post/posting.md).
- **Ý nghĩa của một lần từ chối.** Thông báo nêu tên nguyên công và vấn đề. Từ chối do lẹm dao có nghĩa là dao mô phỏng đã lấy đi vật liệu của mô hình; từ chối do cảnh báo nêu tên các chuyển động bị đánh dấu, và các chuyển động này được đánh dấu trong khung nhìn. Bảng các thông báo thường gặp nằm trong [Đọc thông báo từ chối](@/guide/reference/refusals.md) và [Khắc phục sự cố](@/guide/reference/troubleshooting.md).
- **Vì sao từ chối thay vì chỉ cảnh báo.** Cảnh báo trên hộp thoại thường bị bấm bỏ qua và chương trình vẫn được xuất. Ở những chỗ đầu ra có thể đưa dao đâm vào chi tiết hoặc đồ gá, CamCraft không ghi gì cả, và giữ nguyên mọi tệp đã có. Các ghi chú tư vấn hiển thị trên nguyên công mà không chặn việc xuất chương trình (post). Ví dụ gồm chất lượng nhấp nhô bề mặt, khoảng cách dò tìm của đầu dò, tầm với của rãnh xoắn, lựa chọn kiểu vào dao và phần dao tiếp xúc với phôi. Hãy đọc các ghi chú này trước khi cắt; ghi chú không thay thế cho các kiểm tra va chạm.
- **"Not judged" (chưa phán định) không phải là "fine" (ổn).** Một lần quét vật liệu bị che khuất mà chạm đến giới hạn tính toán của nó được báo là chưa phán định và chặn việc xuất chương trình (post). Nó không bao giờ được tính là vật liệu còn lại bằng không. Nếu mô phỏng phôi của chương trình không thể hoàn tất, nó báo lý do. Việc xuất chương trình chỉ có thể tiếp tục khi các kiểm tra nguyên công hiện hành bao phủ được chương trình và các kiểm tra bắt buộc khác đều đạt; nếu không, việc xuất bị từ chối. Ở chế độ Envelope, đường cắt thẳng, dao đứng thẳng bằng dao phay ngón đầu phẳng hoặc dao phay góc R được kiểm tra lẹm dao so với khối đặc của mô hình; mọi đường cắt cung tròn hoặc nghiêng bằng các dao đó đều bị coi là không đạt và báo là lẹm dao, để bảo đảm an toàn. Với 3D Finish Waterline dùng các dao đó, Envelope sau đó đo phôi còn lại: vết bậc giữa các mức được hiển thị thành ghi chú về nhấp nhô bề mặt, còn phôi nằm trong góc hẹp hơn dao thì được nêu tên (loại MCP `rest_unformed`) và chặn việc xuất chương trình. Với mọi đường cắt khác bằng dao đầu phẳng hoặc dao góc R, Envelope không đo phôi còn lại. Sau khi kiểm tra hình học ở tư thế dao đứng thẳng hoàn tất, nó báo `flat or bull-nose rest unmeasured from move <n>` (loại MCP `rest_unjudged`) và chặn việc xuất chương trình thay vì coi phôi còn lại bằng không. Đường cắt cung tròn hoặc nghiêng mà không thể phán định thì báo là lẹm dao, không kèm cảnh báo về phần vật liệu để lại này. (3D Finish chỉ nhận dao phay ngón đầu phẳng hoặc dao phay góc R trong kiểu đường chạy Waterline của nó; các nguyên công phay Envelope khác vẫn yêu cầu dao phay cầu.)
- **Phôi mà dao cầu không với tới được.** Ở lượt chạy dao cầu đứng thẳng, phôi bị che khuất dưới chính vật liệu của chi tiết - một lỗ ngang kín, một phần undercut - mà không tư thế nào của dao cầu từ trên xuống có thể chạm tới nếu không cắt vào chi tiết phía trên nó, sẽ được nêu tên kèm độ sâu và vị trí (loại MCP `beyond_reach`) và không chặn việc xuất chương trình (post): một gá đặt khác hoặc một dao cắt undercut phải cắt phần đó. Ở lượt chạy dao nghiêng, phôi đó vẫn là phôi còn lại của lượt chạy và chặn việc xuất chương trình; với dao cầu có cổ dao, tầm với kết thúc ở cổ dao, nên phôi nằm dưới một phần che phía trên mà cổ dao có thể đi lọt bên dưới cũng chặn việc xuất chương trình.
- **Phiếu gia công** liệt kê cho người vận hành các dao của từng gá đặt theo thứ tự thay dao, kèm thời gian ước tính.

Cổng kiểm tra báo xanh không phải là một sự bảo đảm. Với mọi chương trình mới, hãy thực hiện các bước chạy thử không cắt, chạy từng dòng lệnh và chi tiết đầu tiên nêu ở trên.

## Mô phỏng phôi trong CamCraft

Các điểm sau mô tả cách mô phỏng phôi hoạt động trong bản phát hành này:

- Khi hàng Stock (phôi) của gá đặt đang hoạt động bị ẩn trong Browser, dòng bên dưới thanh điều khiển phát mô phỏng ghi: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Phôi đang bị ẩn nên không hiển thị việc lấy vật liệu. Hãy hiện hàng Stock trong Browser để xem.)
- Khi chương trình có nhiều hơn một gá đặt, mô phỏng hiển thị phôi chưa cắt. Điều này chỉ dùng để hiển thị. Thẻ phát lại ghi "Uncut stock shown (display only)" (đang hiển thị phôi chưa cắt, chỉ để hiển thị), và dòng phía trên khung nhìn nêu tên phôi mà các nguyên công sử dụng, ví dụ "the operations of Setup2 use what Setup1 leaves behind" (các nguyên công của gá đặt sau dùng phần mà gá đặt trước để lại). Trang thiết lập của gá đặt như vậy cũng ghi điều đó.
- Bộ tính toán dạng trường (field engine) cắt các lượt chạy dao dài và các lần ăn dao dọc trục sâu của dao rộng theo từng đoạn. Chuyển động ngắn của dao rộng cũng cắt. Trước đây, bộ tính toán dạng trường từ chối những chuyển động mà bộ tính toán dạng cột (column engine) cắt được.
- Một cạnh phôi dài hơn một số nguyên ô chỉ vài bước số dấu phẩy động sẽ không được thêm cột, lớp (slab) hay ô phán định nào.
- Đáy được cắt nằm trùng trên mạng điểm lấy mẫu vẫn được tạo lưới thành một khối đặc kín hợp lệ bằng phương pháp marching tetrahedra, kể cả khi các mẫu của nó đọc ra những giá trị rất nhỏ mang cả hai dấu.
- Phép kiểm tra lưới kín từ chối cạnh nằm trên bốn mặt tam giác trở lên, chứ không chỉ khi số mặt là số lẻ. Lưới như vậy được chuyển sang dùng phương pháp marching tetrahedra.
- Chức năng xuất phôi ghi lưới của phôi đã gia công thành một khối đặc kín, kể cả khi các góc của nó nằm gần nhau hơn độ chính xác số dấu phẩy động của tệp STL. Trước khi ghi, nó hàn và kiểm tra các góc bị gộp lại trong tệp.
- Đoạn chạy dao nhanh khi phay theo phương thẳng đứng mà cắt ngang qua chi tiết đã hoàn thiện sẽ bị chặn. Các bộ nhớ đệm gia công tinh cũ phải được tạo lại.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
