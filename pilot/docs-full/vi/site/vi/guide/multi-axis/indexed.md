+++
title = "Gia công chia độ: 3+1 và gia công 3+2"
description = "Xoay trục quay đến một góc cố định, rồi cắt bằng các nguyên công 3 trục thông thường."
weight = 2
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Gia công chia độ giữ các trục quay đứng yên trong khi dao cắt. Dao hoặc chi tiết được giữ ở một hướng duy nhất trong suốt nguyên công, nên bản thân việc cắt là gia công 3 trục thông thường. Dùng cách này để gia công nhiều bề mặt của một chi tiết trong một lần gá đặt, để tiếp cận một bề mặt nghiêng góc, và để dùng dao ngắn hơn cho các đặc điểm sâu.

CamCraft có một điều khiển chung cho cả hai kiểu: nhóm **Tilted plane (3+2)** trên một nguyên công phẳng. Đây không phải là một chế độ máy riêng.

## Cách thiết lập

1. Lắp một tệp máy có trục quay bạn cần (xem [danh sách kèm theo phần mềm](@/guide/multi-axis/_index.md)).
2. Thêm một nguyên công phẳng. Các nguyên công sau chấp nhận góc nghiêng: Face (bề mặt), 2D Contour (biên dạng), 2D Pocket (hốc), Slot (rãnh), Trace, 2D Adaptive (thích ứng), Offset 2D, Engrave (khắc), 2D Chamfer (vát mép) và Circular. Khoan, các nguyên công 3D và đa trục, tiện, Trochoidal Slot (rãnh phay trochoidal), Probe và Plasma không có góc nghiêng.
3. Trong phần thuộc tính của nguyên công, đánh dấu **Tilted plane (3+2)**. Đặt **Tool axis A** và **Tool axis B** (độ) cùng X, Y và Z của **Plane origin** (điểm neo mặt phẳng cắt, tính bằng mm trong hệ tọa độ toàn cục). A bị giới hạn trong -90..90 và B trong -180..180 ngay tại thời điểm lệnh được tạo ra; mọi giá trị khác đều bị từ chối. C do máy quyết định.
4. Mọi chuyển động của nguyên công đều giữ đúng một tư thế đó. Các đối tượng được chọn, lượng offset và đường biên của nguyên công được đọc trong mặt phẳng nghiêng, theo X và Y riêng của mặt phẳng.

Mỗi nguyên công mang góc nghiêng riêng, nên một lần gá đặt có thể chứa nhiều vị trí chia độ: đặt một góc nghiêng khác nhau cho từng nguyên công. Thay đổi góc nghiêng là một thao tác sửa tham số bình thường, có thể hoàn tác.

**3+1** là kiểu nghiêng trong đó A được đặt một góc, còn B bằng không, trên máy có một bàn A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **Gia công 3+2** đặt cả A và B trên máy có hai trục quay (`tilthead.mch`).

## Gốc tọa độ phôi tại mỗi vị trí chia độ

Trên máy có bàn xoay, gốc tọa độ phôi được đặt trong hệ của lần gá đặt, và bộ hậu xử lý chia độ xoay bàn quanh đường tâm của trục quay. `tormach.cps` và `haas.cps` ghi đường chạy dao nghiêng của chúng trong hệ đã chia độ, nên Y0 và Z0 của gốc tọa độ phôi phải nằm trên đường tâm A; mỗi bộ đều nêu điều này trong một ghi chú tại vị trí chia độ đầu tiên. Phép kiểm tra vùng quét khi chia độ cũng dùng giả định đó: gốc tọa độ WCS nằm trên đường tâm của trục quay. Một lần gá đặt có gốc tọa độ WCS ở chỗ khác (mặt thứ nhất với gốc tọa độ phôi nằm trên mặt trên của phôi) sẽ khai báo gốc tọa độ cách tâm xoay bao xa, và phép kiểm tra đo từ đó ([Vùng quét khi chia độ](@/guide/multi-axis/checks.md#index-swing)).

Cách xuất mã cho một vị trí chia độ tùy thuộc vào bộ hậu xử lý:

- `tormach.cps` chỉ ghi riêng A, dưới dạng `G0 A..` sau khi lùi dao về Z an toàn của máy, ở đầu mỗi đoạn chương trình. Trên bề mặt đã chia độ, nó không ghi từ lệnh A nào trong chuyển động cắt. Nó từ chối góc nghiêng B hoặc C, góc A vượt quá hành trình đã khai báo, cung tròn khi đang nghiêng (đường chạy dao nghiêng là các dây cung), chuyển động làm quay A mà không phải là `G0` / `G1` thẳng, và góc nghiêng trên máy không có trục A quay quanh X. Trục A quay bên trong một nguyên công được ghi theo `G93` (xem [Gia công 4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` ghi A theo cùng cách đó, dưới dạng `G53 G0 Z` đến Z an toàn của máy rồi đến `G0 A..` đứng riêng, ở đầu mỗi đoạn chương trình, với `M11` trước nó và `M10` sau nó khi tùy chọn **Use rotary brake codes** được bật. Nó xoay A về lại 0 ở cuối chương trình. Nó từ chối góc nghiêng B hoặc C, góc A vượt quá hành trình đã khai báo, cung tròn, chu trình đóng hoặc chuyển động dò trên trục A đã chia độ hay có làm quay A, trục A quay bên trong một nguyên công trên máy không khai báo tốc độ quay của A, và góc nghiêng trên máy không có trục A quay quanh X. Trục A quay bên trong một nguyên công được ghi theo `G93` (xem [Gia công 4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` và `doosan-dnm.cps` với `machine.rtcp` là true sẽ kích hoạt `G43.4` và ghi các góc (xem [Máy, động học và TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` hỗ trợ gia công chia độ kiểu bàn–bàn AC với dữ liệu tâm xoay đã đo. Nó từ chối chuyển động đồng thời của trục quay. Chỉ sử dụng bàn xoay nghiêng (trunnion) mẫu sau khi đã thay các Kích thước giả định của nó bằng giá trị đo được.
- Các bộ hậu xử lý khác từ chối góc nghiêng.

## DXF trong một lần gá đặt gia công 3+2

Khi lần gá đặt thứ hai lấy phôi từ mô hình và xoay nó bằng phép căn chỉnh chi tiết (ví dụ A -90), bề mặt trên cũ của phôi sẽ nằm ở mặt bên. `import_dxf` vào lần gá đặt đó sẽ đặt biên dạng lên mặt phẳng trên cùng của chính lần gá đặt: độ cao là Z lớn nhất của phôi đã xoay trong hệ của lần gá đặt, tức là mặt trên phôi mà `get_job` hiển thị. Mặt phẳng này phải nằm phẳng trong hệ của lần gá đặt, nên phép xoay chỉ quanh Z. Gốc tọa độ XY và phép xoay quanh Z là của phôi trước khi căn chỉnh, nên phép căn chỉnh không làm dịch biên dạng. Phôi mô hình bị nghiêng mà không có phép căn chỉnh nào giải thích được góc nghiêng đó, và phôi không có mặt trên hữu hạn, đều bị từ chối kèm thông báo nêu đích danh. `import_svg`, `insert_text` và `insert_outline_text` nêu cùng lý do đó khi phôi không có mặt trên phẳng. Phôi đặt thẳng đứng và mọi lần gá đặt 3 trục thông thường vẫn giữ nguyên vị trí đặt của chúng.

## Những gì được kiểm tra

- Kiểm tra máy khi xuất mã: góc nghiêng trên máy không khai báo trục quay nghiêng nào, góc nằm ngoài hành trình của trục quay, và tư thế mà trục quay duy nhất của máy không thể đạt tới đều được nêu đích danh và chặn việc xuất mã.
- Bù bán kính dao phía bộ điều khiển không áp dụng cho 2D Contour (biên dạng) nghiêng: hãy chọn **In computer**.
- Chuôi dao và đầu kẹp dao so với chi tiết và đồ gá dọc theo các chuyển động nghiêng.
- Vùng quét khi chia độ: xem [Các phép kiểm tra](@/guide/multi-axis/checks.md).

![Ví dụ khỏa mặt chia độ không an toàn trong CamCraft, có cảnh báo lẹm dao trên một phôi hình chữ nhật](../../../images/guide/op-indexed-3plus2.png)

**Ví dụ không an toàn. Không xuất mã hay gia công.** Ảnh chụp màn hình cho thấy đường chạy dao trước đây của `Indexed Face1` trong `examples/guide-multiaxis.camproj`. Ảnh cho thấy **30 cảnh báo lẹm dao** tại những chỗ dao ăn vào bề mặt tinh được bảo vệ và **1 cảnh báo first-traverse-low**. Sau khi thay dao, lần chạy nhanh đầu tiên có thể đi ngang qua bất kỳ phần nào của phôi. Trong ảnh, góc cao nhất cách gốc tọa độ của mặt phẳng 11.114 mm dọc theo trục toạ độ của dao nghiêng, còn chiều cao an toàn chỉ là 10 mm dọc theo trục toạ độ đó.

Nguyên công đã lưu hiện đặt chiều cao an toàn là 34 mm và Top Z là 30 mm, với chiều sâu cắt 1.5 mm. Theo mốc tham chiếu độ cao của nguyên công, góc cao nhất của phôi ở 31.114 mm. Lượt Cắt đầu tiên lấy đi nhiều nhất 1.114 mm phôi, và chiều cao an toàn nằm cao hơn góc đó. Đường chạy dao được tạo lại vẫn còn **51 cảnh báo lẹm dao** tại chỗ nó đi qua bề mặt tinh được bảo vệ. Bộ hậu xử lý từ chối dự án khi các cảnh báo này vẫn còn.

Với một lần gá đặt dùng để gia công, hãy đặt chiều cao an toàn cao hơn phôi và toàn bộ đồ gá. Căn mặt phẳng nghiêng và gốc tọa độ của nó theo đúng bề mặt dự định, sau đó sửa chiều sâu Cắt và đường biên cắt sao cho dao không chạm vào mô hình hoàn thiện được bảo vệ. Tạo lại đường chạy dao và xác nhận không còn cảnh báo lẹm dao hay va chạm trước khi xuất mã hoặc gia công. Một chương trình có tư thế nghiêng mà mô phỏng phôi báo là "not judged" (chưa được đánh giá) thì chưa vượt qua kiểm tra an toàn. Xem [Các phép kiểm tra](@/guide/multi-axis/checks.md).

## Quy trình mẫu: khối ba mặt, 3+1

Trên máy có bàn A (ví dụ tệp Tormach microARC 4).

1. Kẹp khối phôi lên bàn xoay và đặt gốc tọa độ phôi trên đường tâm của nó.
2. Nguyên công 1: 2D Pocket (hốc) hoặc Face (bề mặt) trên mặt trên, không nghiêng (A0).
3. Nguyên công 2: sao chép nguyên công trên, đánh dấu **Tilted plane (3+2)**, A = 90, B = 0, và đặt Plane origin (gốc tọa độ mặt phẳng) tại điểm trên bề mặt đó.
4. Nguyên công 3: tương tự với A = -90.
5. Chạy từng nguyên công, rồi xuất mã (Post).

Trên bàn chỉ có một trục A, điều khiển mặt phẳng nghiêng này đạt được các góc A từ -90 đến 90 độ. Để gia công tới bề mặt đối diện, hãy dùng gá đặt thứ hai với căn chỉnh chi tiết **Flip over X**. Trong gá đặt đã căn chỉnh đó, hãy dùng các nguyên công phẳng không có mặt phẳng nghiêng; việc kết hợp căn chỉnh gá đặt với mặt phẳng nghiêng bị từ chối.

## Công thức: lỗ xiên, gia công 3+2

Nguyên công Drill (khoan) của CamCraft không mang độ nghiêng, nên lỗ lệch khỏi phương thẳng đứng được cắt dưới dạng đường tròn: trên máy có đầu nghiêng, hãy thêm nguyên công **Circular** (phay hốc tròn quanh tâm và bán kính đã khai báo), đánh dấu **Tilted plane (3+2)**, đặt A và B sao cho trục dao chạy dọc theo lỗ, đặt gốc tọa độ của mặt phẳng (Plane origin) tại điểm vào dao của lỗ, rồi đặt chiều sâu. Chu trình khoan theo góc xiên chưa được triển khai.

## Chưa được hỗ trợ

- Chu trình khoan nghiêng.
- Đánh giá chương trình nghiêng trong mô phỏng phôi: chương trình có đặt tư thế dao được báo đích danh là "not judged" (chưa được đánh giá), thay vì được đánh giá như thể dao đứng thẳng. Các kiểm tra tầm với và chuôi dao ở trên vẫn chạy.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
