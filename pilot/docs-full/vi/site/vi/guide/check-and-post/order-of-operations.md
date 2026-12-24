+++
title = "Thứ tự nguyên công"
description = "Cách sắp thứ tự các nguyên công của một công việc, và cách CamCraft giúp bạn kiểm tra thứ tự đó."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Thứ tự của một chương trình là một quyết định gia công, và là một trong những kỹ năng chính trong CAM. Cùng các nguyên công đó nhưng theo thứ tự khác có thể cắt nhanh hơn, giữ chắc hơn, cho bề mặt tinh đẹp hơn hoặc làm gãy dao. CamCraft xuất mã các nguyên công theo đúng thứ tự mà khung Browser hiển thị, nên thứ tự bạn chọn chính là thứ tự máy chạy.

## Các nguyên tắc và lý do

- **Khỏa mặt trước tiên.** Khỏa mặt tạo ra một chuẩn phẳng và một giá trị Z đã biết. Mọi chiều sâu sau đó đều được đo từ bề mặt do bạn cắt, không phải từ mặt cưa thô.
- **Gia công thô trước khi gia công tinh.** Gia công thô lấy đi phần lớn vật liệu và để lại lượng dư đều. Sau đó, lượt chạy dao tinh cắt với tải nhẹ và không đổi, giữ cho độ võng và độ mòn dao ổn định, bề mặt đồng đều.
- **Cắt nặng khi chi tiết còn cứng vững.** Lấy đi phần lớn vật liệu khi phôi còn là một khối đặc. Thành mỏng, gân cao và vấu nhỏ được gia công sau cùng, vì khi đã đứng riêng lẻ, chúng bị uốn, rung và có thể xê dịch dưới lực cắt.
- **Dao lớn trước, sau đó dao nhỏ cho phần còn lại.** Dao lớn phá nhanh nhưng không vào được các góc hẹp. Sau đó, dao nhỏ hơn chỉ dọn phần còn sót, nên tốn ít thời gian cắt và ít mòn hơn.
- **Gia công lỗ theo từng bước.** Khoan điểm hoặc khoan tâm trước để mũi khoan bắt đầu đúng tâm, sau đó khoan, rồi doa, tiện lỗ, dùng mũi taro hoặc dao phay ren. Khoan trước hay sau khi phay hốc tại cùng vị trí tùy thuộc vào việc thoát phoi và lúc khoan thủng: khoan trước tạo cho dao phay hốc một lỗ mồi, khoan sau thì mũi khoan gặp đáy phẳng thay vì đáy bị gián đoạn.
- **Vát mép và làm sạch ba via sau cùng.** Chỉ làm cùn cạnh sắc sau khi các bề mặt tạo nên cạnh đó đã gia công xong, nếu không lượt chạy dao tiếp theo sẽ để lại ba via mới hoặc cắt mất vát mép.
- **Cân nhắc giữa thay dao và nhóm theo đặc trưng hình học.** Làm liền mọi nguyên công của cùng một dao giúp giảm số lần thay dao. Làm liền mọi nguyên công của cùng một đặc trưng hình học có thể giảm việc định vị lại và giữ cho gia công thô và gia công tinh của đặc trưng đó gần nhau về thời gian. Không cách nào luôn thắng: hãy ưu tiên ít lần thay dao hơn, trừ khi chi tiết xê dịch hoặc nguội đi giữa các lượt chạy dao cần khớp nhau.
- **Nhóm theo gá đặt.** Trong gá đặt đầu tiên, hãy làm mọi thứ mà gá đặt thứ hai cần để kẹp và định vị chi tiết: một bề mặt chuẩn sạch, một cạnh vuông góc, một lỗ định vị đã tiện lỗ. Xem [Gá đặt](@/guide/set-up/setups.md).
- **Tiện.** Khỏa mặt đầu, gia công thô mặt ngoài, gia công tinh mặt ngoài, cắt rãnh, tiện ren, rồi cắt đứt. Làm các phần việc bên trong (khoan và tiện móc lỗ) trước khi chi tiết bị yếu đi do rãnh sâu hoặc phần nhô ra dài.
- **Đa trục.** Nhóm các lượt chạy dao có chung góc nghiêng hoặc góc phân độ, và sắp thứ tự các vị trí phân độ sao cho trục quay di chuyển ít nhất có thể.

Đây là những thói quen, không phải luật. Một chi tiết mỏng và dài có thể nên được gia công tinh ở giữa chương trình để giữ độ cứng vững, còn vật liệu mềm có thể hoàn toàn không cần gia công tinh riêng. Hãy chọn theo chi tiết đang ở trước mặt bạn.

## CamCraft hỗ trợ thứ tự như thế nào

### Sắp xếp lại thứ tự

Kéo một nguyên công trong khung Browser để di chuyển nó, hoặc gọi công cụ MCP `reorder_operation` để chuyển một nguyên công lên trước hoặc ra sau một nguyên công khác trong cùng gá đặt. Cả hai cách đều chạy cùng một lệnh có thể hoàn tác, nên một lần hoàn tác sẽ đảo lại việc di chuyển. Việc chuyển một nguyên công sang gá đặt khác bị từ chối: nguyên công thuộc về một gá đặt, vì vậy hãy tạo nó trong gá đặt kia.

Thứ tự được lưu cùng dự án và là thứ tự chương trình duy nhất. Việc xuất mã đọc thứ tự này, mô phỏng và phần vật liệu còn lại cũng vậy, nên những gì bạn thấy trong khung Browser chính là những gì được xuất mã và mô phỏng. Xem [Xuất mã](@/guide/check-and-post/posting.md).

### Nguyên công sau nhìn thấy kết quả của nguyên công trước

Về bản thân các loại nguyên công, xem [Nguyên công](@/guide/operations/_index.md).

CamCraft cắt phôi tiến dần theo thứ tự chương trình, nên mỗi nguyên công nhìn thấy vật liệu mà các nguyên công trước đó để lại:

- **3D Pocket** có tùy chọn **Rest roughing**: một chuỗi bậc chạy ở cuối nguyên công, cắt phần mà các lượt chạy dao theo tầng còn để sót, với một nửa bước.
- Các phép kiểm tra tầm với và đầu kẹp dao của **Drill** đọc bề mặt mà các nguyên công trước đó của gá đặt để lại. Việc khoan sau khi phay hốc được xét theo đáy hốc, không phải theo mặt trên ban đầu của phôi.
- Một gá đặt mới có thể lấy phôi từ những gì gá đặt trước nó để lại, nhờ đó phần kiểm chứng, gia công vét lượng dư và các phép kiểm tra đồ gá của gá đặt đó nhìn thấy chi tiết đã gia công. Xem [Chuyển phôi sang gá đặt tiếp theo](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Vì vậy, việc di chuyển một nguyên công có thể làm thay đổi kết quả của nguyên công khác. Sau khi sắp xếp lại, hãy tạo lại các nguyên công đứng sau nó và kiểm tra kết quả.

### Các trường hợp từ chối phụ thuộc vào thứ tự

CamCraft thà từ chối chứ không cắt theo một chương trình sai (xem [Đọc thông báo từ chối](@/guide/reference/refusals.md)). Một số trường hợp từ chối bắt nguồn từ thứ tự, vì chúng xét dao dựa trên vật liệu đang có tại thời điểm đó:

- Mũi khoan có rãnh thoát phoi không với tới đáy lỗ sẽ bị từ chối kèm một thông báo như "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (dao: rãnh thoát phoi chỉ với tới một độ sâu nhất định, quá độ sâu đó chuôi dao sẽ đi vào phôi chưa cắt, tức là va chạm). Vì phép kiểm tra đọc phôi do các nguyên công trước để lại, việc chuyển mũi khoan ra sau một nguyên công phay hốc đã hạ thấp bề mặt có thể làm hết lỗi từ chối, còn chuyển nó ra trước nguyên công phay hốc đó có thể làm lỗi xuất hiện trở lại.
- Chuôi dao hoặc đầu kẹp dao nằm trong khoảng trống, do một nguyên công trước đó của lần gá đặt đã lấy hết vật liệu ở đó, thì không bị kết luận là vi phạm. CamCraft đọc lại từng kết luận vi phạm của chuôi dao hoặc đầu kẹp dao, đối chiếu với phần mà các nguyên công trước còn để lại, giống như cách làm đối với chạy dao nhanh và ăn dao dọc trục. Kết luận vi phạm vẫn được giữ nguyên đối với chạy dao nhanh, chuyển động nghiêng và chuyển động đầu tiên của chu trình, cũng như ở bất cứ chỗ nào không đọc được vật liệu do các nguyên công trước để lại. Đầu kẹp dao nằm trên phần vật liệu vẫn còn đó thì vẫn bị từ chối.
- Mũi taro được đánh giá tại lõi ren của nó. Mũi taro có bước ren quá lớn đến mức không còn lại lõi sẽ bị từ chối kèm thông báo nêu đích danh ("tap leaves no thread core").

Thứ tự cũng được đánh giá. Mũi taro hoặc dao phay ren được đối chiếu với phôi do phần chương trình đứng trước nó để lại: lỗ mà chưa nguyên công nào trước đó của lần gá đặt mở đủ sâu sẽ bị từ chối kèm thông báo nêu đích danh lỗ đó ("the hole at (x, y) is not drilled yet"). Hãy xếp thứ tự khoan tâm, khoan, rồi phay ren hoặc taro, và dùng mô phỏng để xác nhận.

Lỗ xuyên có thể thông ra khoảng trống bên dưới chi tiết. Khi mũi khoan đã đi xuyên qua một tai vào một khe hở, chẳng hạn khe giữa hai tai của một càng nối hoặc khoảng trống dưới một phần nhô ra, thì mũi taro hoặc dao phay ren được phép đi xuống vào khe hở đó. Phép kiểm tra đọc phần vật liệu mà các nguyên công trước thực sự để lại phía trên lỗ, không chỉ bề mặt trên cùng. Phôi mà chưa mũi khoan nào mở ra thì vẫn bị từ chối.

### Dùng mô phỏng để kiểm tra

Xem từng bước **Simulate** theo thứ tự chương trình trước khi xuất chương trình, và dùng **Deviate** để xem chỗ nào còn sót vật liệu hoặc chỗ nào chương trình đã cắt lẹm vào chi tiết. Thứ tự sai thường lộ ra ở đó trước tiên: dao chạy không cắt vào phôi, lượt chạy dao tinh gặp một bậc vai dày, mũi khoan đi vào phôi chưa cắt.

## Ví dụ minh họa

Một tấm nhỏ, 80 x 50 x 20 mm, có một hốc, bốn lỗ xuyên và cạnh ngoài được vát mép. Bản nháp đầu tiên, theo thứ tự các nguyên công được tạo ra:

| # | Nguyên công | Công cụ |
|---|---|---|
| 1 | Vát mép cạnh ngoài | Dao vát mép 90 độ |
| 2 | Phay hốc (tinh, hết chiều sâu) | Dao phay ngón 6 mm |
| 3 | Khoan bốn lỗ | Mũi khoan 8 mm |
| 4 | Phay mặt đầu phía trên | Dao phay mặt đầu 50 mm |
| 5 | Phay hốc (gia công thô) | Dao phay ngón 12 mm |

Sau khi sắp xếp lại bằng khung Browser (hoặc `reorder_operation`):

| # | Nguyên công | Công cụ |
|---|---|---|
| 1 | Phay mặt đầu phía trên | Dao phay mặt đầu 50 mm |
| 2 | Phay hốc (gia công thô) | Dao phay ngón 12 mm |
| 3 | Phay hốc (tinh) | Dao phay ngón 6 mm |
| 4 | Khoan bốn lỗ | Mũi khoan 8 mm |
| 5 | Vát mép cạnh ngoài | Dao vát mép 90 độ |

Vì sao thứ tự thứ hai tốt hơn:

- Nguyên công khỏa mặt được chuyển lên đầu, nên mọi chiều sâu về sau đều được đo từ mặt trên đã cắt.
- Việc phay hốc được tách thành gia công thô rồi đến tinh. Dao lớn lấy phần lớn vật liệu, còn dao nhỏ chỉ dọn phần sót và gia công tinh, thay vì dao nhỏ phải làm tất cả.
- Các lỗ được khoan sau khi phay hốc, nên mũi khoan không bị gián đoạn bởi thành hốc còn đang gia công thô, và tầm với của nó được kiểm tra theo bề mặt đang có lúc này.
- Vát mép được thực hiện cuối cùng, sau khi mặt trên và các cạnh hốc mà nó vát đã được gia công xong, để không có lượt chạy dao nào về sau để lại ba via trên đó.
- Các dao lớn chạy trước, còn phần gia công tinh cần nhẹ tay chạy sau cùng.

Để đi từ danh sách thứ nhất đến danh sách thứ hai, hãy chuyển "Face top" (phay mặt đầu phía trên) và nguyên công phay hốc gia công thô lên đầu, tiếp theo là nguyên công phay hốc tinh và khoan, rồi chuyển "Chamfer outer edge" (vát mép cạnh ngoài) xuống cuối. Sau đó mô phỏng và kiểm tra kết quả trước khi xuất chương trình.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
