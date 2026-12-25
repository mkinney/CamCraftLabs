+++
title = "Các nguyên công tiện"
description = "Mỗi kiểu tiện một mục: dùng để làm gì, các thiết lập chính và giá trị mặc định, dao mà nó sử dụng, và những trường hợp từ chối bạn dễ gặp nhất."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho các kiểu trong nhóm **Turning** của dải lệnh [nguyên công](@/guide/operations/_index.md): Tiện mặt đầu (Facing), Gia công thô biên dạng (Profile Rough), Gia công tinh biên dạng (Profile Finish), Gia công thô rãnh (Groove Rough), Gia công tinh rãnh (Groove Finish), Cắt đứt (Part), Cắt ren (Threading), Vát mép (Chamfer), Tiện côn (Taper), Nhiều lượt chạy dao (Multi-Pass), Tiện định hình (Form) và Tiện lỗ (Bore). Dải lệnh hiển thị chúng trong tài liệu máy tiện hoặc máy tiện phay (đầu dao động lực (live tooling)). Về bản thân các tab, xem trang đó; về ý nghĩa chung của một thông báo từ chối, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

> **Hai nghĩa của "máy tiện phay" (mill-turn).**
>
> - **Máy tiện phay (đầu dao động lực)**: máy tiện, hoặc trung tâm tiện đa nhiệm, còn phay được bằng các dao dẫn động trên đài dao, thường có trục quay C và đôi khi có trục toạ độ Y. Đây là loại máy mà CamCraft gọi là **Mill-turn**: máy tích hợp sẵn `millturn.mch` (Multitasking 5-axis) và tab **Mill-turning** trên dải lệnh.
> - **Tiện trên máy phay**: máy phay được dùng như máy tiện. Chi tiết quay trên trục chính máy phay, các dao tiện đứng trên bàn máy, và mỗi dao có gốc tọa độ phôi riêng. Chế độ gá đặt này dùng được qua MCP, theo nghiên cứu trong #2580. Nó cho phép tiện và nguyên công khoan đúng tâm, nhưng từ chối phay và khoan lỗ xuyên tâm. Giao diện và quy trình xuất chương trình hoàn chỉnh chưa có.
>
> Trong hướng dẫn này, "máy tiện phay" luôn có nghĩa là loại có đầu dao động lực.

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), tốc độ tiến dao tính bằng mm/min (in/min). Các giá trị mặc định dưới đây là giá trị ban đầu của một nguyên công vừa tạo: tốc độ tiến dao 1200, tốc độ tiến dao khi ăn thẳng vào vật liệu (plunge feed) 300, chiều cao an toàn 25 phía trên đỉnh phôi, Z đỉnh chi tiết tại đỉnh mô hình, độ cao thấp (Z đáy chi tiết hoặc Z mặt phẳng cắt đứt) tại đáy mô hình, và dung sai 0.05. Tiện mặt đầu là ngoại lệ: nó bắt đầu tại đỉnh phôi và tiện mặt đầu xuống đến đỉnh mô hình. Nguyên công được đổi kiểu vẫn giữ các số đã có.

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

## Những điểm chung của mọi kiểu tiện

**Điểm bắt đầu và điểm ra dao.** Kiểu tiện làm việc trên mô hình được xoay tròn quanh trục của nó: giới hạn của nó là đường bao bóng của chính biên dạng tiện, được đọc giữa hai độ cao, và các thiết lập đường biên giới hạn không áp dụng. Mọi kiểu trừ Cắt ren đều nhận một **Start point** và một **Exit point** trên tab Geometry, mỗi điểm là một điểm trong mặt phẳng (Z, X) của máy tiện (MCP: `picks`, trong đó mỗi điểm chọn nêu `z` của nó, và bán kính được đọc quanh trục tiện). Lượt đầu tiên bắt đầu tại điểm bắt đầu và lượt cuối cùng rời đi tại điểm ra dao. Khi không nêu điểm nào, đường chạy dao giống như trước. Cắt ren giữ quy tắc bắt đầu riêng. Điểm không dùng được sẽ bị từ chối với thông báo nêu đích danh, kèm nguyên công và điểm đó:

- Tiện mặt đầu, Gia công thô biên dạng, Gia công tinh biên dạng, Vát mép, Tiện côn và Nhiều lượt (các kiểu dùng mảnh dao có mũi dao): điểm phải nằm ở khoảng trống ngoài vật liệu, đoạn chạy dao nhanh đến và rời điểm đó không được đi ngang qua phôi thanh, và đoạn chạy theo tốc độ tiến dao giữa điểm đó và đường cắt phải giữ mũi dao không chạm vào chi tiết. Điểm không thể thực hiện được sẽ bị từ chối với thông báo nêu đích danh.
- Gia công thô rãnh và Gia công tinh rãnh: quy tắc cho lưỡi dao kiểm tra theo bề rộng của lưỡi dao, không phải theo một đường tròn. Tất cả các trường hợp sau đều bị từ chối: điểm nằm bên trong bán kính thanh phôi hoặc nằm trước đầu tự do của thanh phôi một nửa bề rộng lưỡi dao; đường chạy dao nhanh cắt ngang qua thanh phôi; đường tiến dao có dải quét chạm vào chi tiết cộng lượng dư (khiến một cạnh bên của lưỡi dao đi xuyên qua thành rãnh); đường tiến dao không đi dọc theo chiều dài của lưỡi dao; và điểm trên đường chạy dao của lưỡi dao có cung tròn.
- Cắt đứt giữ tâm mạch cắt, cả hai mặt bên của lưỡi dao và phần được chọn; phép kiểm tra mạch cắt cuối cùng chạy trên toàn bộ đường chạy dao. Tiện định hình giữ biên dạng đỉnh cong và đường cắt hướng tâm tại mỗi đáy lõm, còn thay đổi theo Z được di chuyển trong khoảng trống, không chạm vật liệu, tại bán kính đã chọn. Tiện móc lỗ nhận một bán kính trên đường tiếp cận hoặc rút ra hướng tâm giữa mũi dao đã định tâm và thành lỗ, và, tại bán kính mũi dao đã định tâm, nhận một giá trị Z dọc theo đường đi dọc trục. Tiện móc lỗ kiểm tra mũi dao, đầu dao và cán dao so với chi tiết, phôi thô và các đường cắt đã hoàn thành, và từ chối đường đi chéo mà nó không chứng minh được là an toàn. Phép kiểm tra toàn bộ mảnh cắt bao gồm cả đồ gá cố định và chấu kẹp đang quay, và khi post, phép kiểm tra này được lặp lại theo vị trí đồ gá hiện tại. Một điểm chọn nằm cạnh một bậc cục bộ có thể bị từ chối vì vùng bao khoảng hở của các loại gia công ngoài được tính theo hướng thận trọng.

**Dao.** Mỗi loại nguyên công kiểm tra loại dao của nó: Tiện mặt đầu, Gia công thô biên dạng, Gia công tinh biên dạng, Vát mép, Tiện côn và Nhiều lượt chạy dao dùng mảnh cắt tiện; Gia công thô rãnh, Gia công tinh rãnh và Cắt đứt dùng lưỡi dao tiện rãnh; Cắt ren dùng mảnh cắt ren; Tiện định hình (Form) dùng dao định hình; Tiện lỗ (Bore) dùng cán dao tiện lỗ. Dao sai loại bị từ chối và thông báo nêu đích danh dao ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Bán kính mũi dao của mảnh cắt, bề rộng lưỡi dao, bề rộng và góc prôfin của mảnh cắt ren, cũng như bề rộng dải cắt và bán kính đỉnh cong của dao định hình được đặt trên dao, không đặt trên nguyên công.

**Đường tâm trục chính.** Máy tiện lập trình mọi đường kính quanh trục Z thế giới thông qua gốc tọa độ phôi. Chi tiết có trục tròn xoay nghiêng so với Z thế giới, hoặc nằm lệch khỏi gốc tọa độ, quá mức mà bộ post có thể ghi vào chương trình thì bị từ chối, trước khi tạo đường chạy dao và một lần nữa tại bước post: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (trục tròn xoay của chi tiết không trùng với trục chính máy tiện: hãy căn trục tròn xoay của chi tiết theo Z thế giới và dời gốc tọa độ phôi lên đó).

**Tốc độ cắt và lượng chạy dao mỗi vòng.** Mảnh cắt tiện, lưỡi dao tiện rãnh, dao định hình hoặc cán dao tiện lỗ có thể khai báo dữ liệu tiện trên trang dao: **Surface speed** (m/min, ft/min trong tài liệu hệ inch), **Feed per rev** (mm/rev) và **Max rpm** riêng của nó. Khi có khai báo, mọi loại tiện trừ Cắt ren đều post tốc độ cắt không đổi (G96); khi không có, số vòng quay (rpm) của dao được post (G97). Cắt ren luôn chạy ở rpm không đổi: một lượt chạy dao đồng bộ cần điều đó. Gợi ý của tab Feeds đọc đường kính quay (swing) của phôi; khi áp dụng, nó đặt các giá trị lượng chạy dao mm/min, và các giá trị này được post thành lượng chạy dao mỗi vòng của bảng.

**Giới hạn trên của rpm.** Một gá đặt có thể khai báo rpm tối đa định mức của mâm cặp hoặc ống kẹp (dòng đồ gá kẹp trên trang Setups). Tốc độ cắt không đổi được giới hạn ở mức thấp nhất trong các giới hạn của máy, của dao và giới hạn đó. Một đoạn chạy rpm không đổi vượt quá giới hạn này bị từ chối tại bước post, không bao giờ bị âm thầm cắt bớt: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Đầu kẹp dao.** Thân của dao gắn trên máy tiện được kiểm tra trong mọi chuyển động so với phôi đúng như trạng thái của phôi tại thời điểm đó; chỉ vùng cắt của dao mới được chạm vào vật liệu.

**Không nằm trên trục chính mang phôi.** Bộ post máy tiện cho phôi quay đối với các loại tiện và đối với nguyên công Khoan trên đường tâm trục chính. Một loại phay gửi đến bộ post máy tiện bị từ chối ("a <kind> operation would be posted on the work spindle
- ..."), trừ khi đường chạy dao của nó có khai báo góc C: đó là gia công bằng dao quay (live tool), trong đó dao quay và phôi được giữ trên trục C.

## Tiện mặt đầu (Facing)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Hình chiếu cạnh của các lượt chạy dao hướng tâm tiện mặt đầu ở đầu một thanh phôi đang quay.](../../../operation-paths.svg#Facing)

**Dùng cho:** tiện mặt đầu thanh phôi vuông góc với đường tâm quay, tiến dần từ đỉnh chi tiết vào đến mặt phẳng tiện mặt đầu. Chọn nguyên công này để làm sạch mặt đầu trước khi gia công biên dạng; các loại biên dạng tiện dọc theo thanh phôi, không tiện ngang qua mặt đầu.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Mặt phẳng tiện mặt đầu Z | 25 trên đỉnh phôi / đỉnh phôi / đỉnh mô hình |
| Chiều cao | Chiều sâu cắt (tiến dao dọc trục mỗi bậc) | 0.5 |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Chiều sâu cắt phải nhỏ hơn hai lần bán kính mũi dao của mảnh cắt, nếu không gờ giữa các bậc sẽ còn lại.

**Các trường hợp từ chối thường gặp:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (chiều sâu cắt vượt quá tầm của mũi dao, hãy giảm chiều sâu cắt); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (tiện mặt đầu cần một cung tròn: bán kính mũi dao này chỉ là một điểm toán học, và một điểm không thể tiện mặt đầu); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (không có gì để tiện mặt đầu: mặt phẳng tiện mặt đầu nằm ngang hoặc cao hơn đỉnh của cả chi tiết và phôi); "the facing ladder would run ... stations - the stepdown is far too fine ..." (thang tiện mặt đầu có quá nhiều vị trí vì chiều sâu cắt quá nhỏ).

## Gia công thô biên dạng (Profile Rough)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Hình chiếu cạnh của các lượt gia công thô liên tiếp bên ngoài một biên dạng tiện.](../../../operation-paths.svg#ProfileRough)

**Dùng cho:** gia công thô biên dạng ngoài theo một thang các bậc hướng tâm, chừa lại một lớp mỏng cho lượt gia công tinh. Chọn nguyên công này trước Gia công tinh biên dạng; chọn Nhiều lượt để gia công thô và gia công tinh trong một nguyên công.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Chiều cao | Chiều sâu cắt (lớp vật liệu hướng tâm mỗi bậc) | 0.5 |
| Chiều cao | Lượng dư | 0.25 |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Dao cắm vào ở một đầu của cửa sổ và trượt ra ở đầu kia.

Gia công thô biên dạng chấp nhận chi tiết tròn xoay có mặt côn và các vai vuông. Khi việc tạo đường chạy dao trước đây từ chối mô hình như vậy vì các pháp tuyến của nó không có chung trục quay, giờ đây nó khớp lại điểm chung của các pháp tuyến mặt lưới trong dung sai khoảng cách thông thường, và chỉ dùng kết quả khớp lại khi mọi điểm tiếp xúc ban đầu vẫn nằm trong dung sai đó. Các phép kiểm tra hướng (bearing) và từ chối vẫn giữ nguyên giới hạn, và chi tiết có khối lồi lớn lệch khỏi trục quay vẫn bị từ chối, kèm thông báo nêu đích danh.

**Các trường hợp từ chối thường gặp:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (chiều sâu cắt vượt quá tầm của mũi dao: một viên bi có bán kính đó chỉ quét sạch được một lớp dày giới hạn, hãy giảm chiều sâu cắt); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (giá trị lượng dư này lại thành phôi phải cắt bỏ: chính biên dạng thuộc về lượt gia công tinh); "nothing to turn - the height window holds no length of the bar" (không có gì để tiện: cửa sổ chiều cao không chứa đoạn nào của thanh phôi); "the roughing ladder holds no rung" (thang gia công thô không có bậc nào); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (thang gia công thô có quá nhiều bậc hướng tâm do chiều sâu cắt).

## Gia công tinh biên dạng (Profile Finish)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Hình chiếu cạnh của một lượt gia công tinh dọc theo một biên dạng tiện.](../../../operation-paths.svg#ProfileFinish)

**Dùng cho:** một lần mũi dao của mảnh cắt chạy dọc theo biên dạng đã hoàn thiện. Chọn nguyên công này sau Gia công thô biên dạng (hoặc sau khi phôi đã gần đúng kích thước).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Không có chiều sâu cắt: kiểu chạy chỉ gồm một lần chạy.

**Các trường hợp từ chối thường gặp:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (gia công biên dạng cần một cung tròn: bán kính mũi dao này chỉ là một điểm toán học, và một điểm không thể chạy theo biên dạng); "nothing to turn - the height window holds no length of the bar" (không có gì để tiện: cửa sổ chiều cao không chứa đoạn nào của thanh phôi); "the turned profile has nothing to ride" (biên dạng tiện không có gì để chạy theo).

## Gia công thô rãnh (Groove Rough)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Hình chiếu cạnh của các lần cắm lưỡi dao liên tiếp ngang qua một rãnh.](../../../operation-paths.svg#GrooveRough)

**Dùng cho:** cắt sâu một rãnh bằng lưỡi dao tiện rãnh, từng lần cắm dao một, chừa lại một lớp mỏng trên các thành và đáy. Chọn nguyên công này thay cho Gia công thô biên dạng ở nơi biên dạng bị undercut (rãnh mà mũi dao của mảnh cắt không với tới được); gia công tinh bằng Gia công tinh rãnh.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Chiều cao | Chiều sâu cắt | 0.5 |
| Chiều cao | Lượng dư | 0.25 |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Lượng chạy dao khi cắm dao | 300 |

Bề rộng lưỡi dao chính là mạch cắt: rãnh được cắt theo các vị trí tâm trải ngang qua cửa sổ.

**Các trường hợp từ chối thường gặp:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (cửa sổ hẹp hơn lưỡi dao: rãnh không thể nằm vừa tại vị trí được yêu cầu); "a blade of width ... cuts no band ..." (lưỡi dao có bề rộng này không cắt được dải nào); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (giá trị lượng dư này lại thành phôi phải cắt bỏ: đáy là đáy, không có lượng dư âm); "grooving needs a positive stepdown" (tiện rãnh cần chiều sâu cắt dương); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (lượt quét các vị trí tâm cần quá nhiều lượt chạy dao: lưỡi dao quá hẹp so với cửa sổ).

## Gia công tinh rãnh (Groove Finish)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Hình chiếu cạnh của các lần cắm lưỡi dao xuống đáy rãnh đã hoàn thiện.](../../../operation-paths.svg#GrooveFinish)

**Dùng cho:** mỗi vị trí tâm một lần cắm dao xuống đáy rãnh, không chừa lượng dư. Chọn nguyên công này sau Gia công thô rãnh.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Lượng chạy dao khi cắm dao | 300 |

**Các trường hợp từ chối thường gặp:** các trường hợp từ chối về cửa sổ và lưỡi dao của Gia công thô rãnh, và "nothing to groove - the height window holds no length of the bar" (không có gì để tiện rãnh: cửa sổ chiều cao không chứa đoạn nào của thanh phôi).

## Cắt đứt (Part)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Hình chiếu cạnh của một đường chạy dao cắt đứt hướng tâm về phía đường tâm trục chính.](../../../operation-paths.svg#Part)

**Dùng cho:** cắt chi tiết đã hoàn thành rời khỏi thanh phôi bằng lưỡi dao tiện rãnh, tại mặt phẳng cắt đứt. Thang các bậc đi xuống qua toàn bộ chiều cao của thanh phôi và bậc cuối cùng đưa đầu lưỡi dao đến đường tâm quay. Chọn nguyên công này sau cùng.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Mặt phẳng cắt đứt Z | 25 trên đỉnh phôi / đáy mô hình |
| Chiều cao | Chiều sâu cắt (tiến dao hướng tâm mỗi bậc) | 0.5 |
| Số lượt chạy dao | Dung sai | 0.05 |
| Số lượt chạy dao | Chi tiết là | Phần cắt đứt rời ra |
| Số lượt chạy dao | Phôi chừa phía sau | 0 |
| Lượng chạy dao | Lượng chạy dao khi cắm dao | 300 |
| Bộ cấp phôi thanh | Nạp thanh phôi trước khi cắt / Đẩy thanh phôi | tắt / Cữ chặn cấp phôi |
| Bộ cấp phôi thanh | Dỡ chi tiết sau khi cắt / Chuyển sang trục chính phụ | tắt / tắt |
| Bộ cấp phôi thanh | Ngưỡng đo dò | Tắt |

**The part is** chọn phần nào là chi tiết thành phẩm. **Cut-off piece** giữ lại phần được cắt đứt khỏi đầu tự do. **Chuck piece** giữ lại phần nằm trong mâm cặp và cắt đứt một mẩu ngắn khỏi đầu tự do. Toàn bộ mạch cắt nằm ở phía phế liệu của mặt phẳng cắt đứt.

**Back stock** dời toàn bộ mạch cắt ra xa mặt phẳng cắt đứt. Chi tiết giữ lại lượng vật liệu phôi này trên mặt đầu để tiện mặt đầu ở một lượt sau. Khi giá trị là số không, mặt bên của lưỡi dao nằm trên mặt phẳng đó.

Thẻ Bar feeder không tạo hình đường chạy dao nào: nó quy định những tín hiệu mà chương trình đã xuất phát ra quanh lúc cắt. **Transfer to sub-spindle** bị từ chối tại cổng kiểm tra chương trình trên máy không khai báo trục chính thứ hai. **Probe budget** xuất một phép đo chi tiết thành phẩm, và giữ lại việc xuất chương trình khi vật liệu nhô cao hơn mô hình quá mức giá trị này.

**Các lý do từ chối thường gặp:** "nothing to part - the parting plane stands off the end of the bar" (không có gì để cắt đứt - mặt phẳng cắt đứt nằm ngoài đầu thanh); "nothing to part - the parting plane stands in the air past the bar's top" (không có gì để cắt đứt - mặt phẳng cắt đứt nằm trong khoảng trống phía trên đỉnh thanh); "parting needs a positive stepdown" (cắt đứt cần chiều sâu cắt dương).

## Cắt ren (Threading)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Hình chiếu các lượt cắt ren theo đường xoắn ốc đồng bộ trên một thanh đang quay.](../../../operation-paths.svg#Threading)

**Dùng cho:** cắt ren bằng dao một lưỡi cho ren đã dựng trong mô hình (mặt cắt chữ V tròn xoay) với mảnh cắt ren, qua các lượt chạy dao có chiều sâu tăng dần. Mọi lượt đều chạy về phía mâm cặp.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Số lượt chạy dao | Bước ren | 2 |
| Số lượt chạy dao | Chiều sâu | 1.08 |
| Số lượt chạy dao | Tiến dao | 0.4 |
| Số lượt chạy dao | Chiều ren | Ren phải |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Góc của hình chữ V lấy từ dao (góc biên dạng của dao), không phải từ nguyên công. Ren phải được xuất với M03; ren trái được xuất với M04, và mảnh cắt phải được lắp phù hợp với chiều quay ngược của trục chính. Cắt ren xuất tốc độ quay không đổi (G97).

**Repeat each depth**, mặc định tắt trên thẻ Passes, lặp lại mỗi lượt gia công thô ở cùng chiều sâu, cùng sườn ren và cùng pha đường xoắn. Nó không lặp lại các lượt gia công tinh hay các lượt chạy lặp lại ở đáy ren. Mã xuất G32/G33 có chứa các lượt lặp đó; chu trình G76 của Fanuc và Tormach PathPilot từ chối tùy chọn này vì các chu trình ấy chỉ cắt mỗi chiều sâu thô một lần.

Với tùy chọn hậu xử lý Fanuc **G76**, lượng dư gia công tinh và số lượt chạy lặp lại (spring) mô tả các lượt đã được kiểm chứng. Ren hệ mét mặc định giờ ghi `R0.4`, thay vì `R0`, để tránh thêm một lượt ở toàn bộ chiều sâu. G32 vẫn là đầu ra mặc định. G76 từ chối tiến dao so le, ren chỉ một lượt, hoặc góc sườn ren nhân đôi nằm ngoài các giá trị 0, 29, 30, 55, 60 hoặc 80 độ. Nó cũng từ chối lịch cắt theo các giá trị từ lệnh đã làm tròn mà không thể khớp với số lượt đã kiểm chứng. Đây là các kiểm tra bằng phần mềm; hoạt động của Fanuc G76 với tiến dao theo sườn ren vẫn cần được chạy thử trên bộ điều khiển. Hãy đọc chương trình và xác nhận chu trình của bộ điều khiển trước khi gia công.

Nhân tính toán ren từ chối bước ren, chiều sâu hoặc lượng tiến dao không phải là số hữu hạn và dương, cũng như lượng chạy dao hoặc lượng chạy dao khi ăn dao không hữu hạn, và nêu rõ tên giá trị đó. Nó không ghi chuyển động nào cho các giá trị ấy.

**Các lý do từ chối thường gặp:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (không có gì để cắt ren - không có đáy rãnh nào thấp hơn bề mặt thanh nằm trong cửa sổ: cắt ren chỉ cắt ren ĐÃ DỰNG trong mô hình); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (mảnh cắt quá rộng so với bước ren - hình chữ V rộng hơn rãnh cần cắt); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (ren sâu đến mức vượt qua đường tâm của thanh, so với bán kính đỉnh ren của thanh); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (chiều sâu ren nằm trong dung sai của chính nó nên không phân biệt được đáy ren với đỉnh ren - hãy tăng chiều sâu ren hoặc thu hẹp dung sai); "the bar's axis stands ... degrees off the spindle ..." (đường tâm của thanh lệch góc so với trục chính); "the thread would run more than ... turns ..." (ren sẽ chạy quá số vòng cho phép); "threading needs a positive pitch" (cắt ren cần bước ren dương) (hoặc chiều sâu, hoặc lượng tiến dao).

## Vát mép (Chamfer)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Hình chiếu cạnh của một lượt tiện ngang qua mặt vát mép đã dựng trong mô hình.](../../../operation-paths.svg#Chamfering)

**Dùng cho:** chạy dao dọc theo mặt vát mép đã có sẵn trong mô hình, ở một góc được chỉ định, bằng mảnh cắt tiện. Hãy chọn nguyên công này thay cho Profile Finish để cắt riêng một mặt côn đã dựng trong mô hình, bên trong một cửa sổ hẹp.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Số lượt chạy dao | Góc so với mặt trụ | 45° |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

**Các lý do từ chối thường gặp:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (trong cửa sổ này mô hình không phải là mặt vát mép với góc đã nêu - bề mặt của nó lệch khỏi mặt côn đã khai báo tại một vị trí; hãy dựng bề mặt đó trong mô hình hoặc thu hẹp cửa sổ vào đúng nó); "a chamfer of ... degrees is a face - facing is its own kind" (vát mép ở góc này là một mặt đầu - tiện mặt đầu là một loại nguyên công riêng); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (vát mép ở góc này là một mặt trụ - loại nguyên công này chỉ xử lý mặt côn).

## Tiện côn (Taper)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Hình chiếu cạnh của một lượt tiện dọc theo mặt côn đã dựng trong mô hình.](../../../operation-paths.svg#TaperTurning)

**Dùng cho:** chạy dao dọc theo mặt côn đã dựng trong mô hình, giữa hai đường kính được chỉ định, bằng mảnh cắt tiện.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Số lượt chạy dao | Đường kính đáy / Đường kính đỉnh | 20 / 16 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Các đường kính này là cam kết mà mô hình phải đáp ứng trong phạm vi dung sai.

**Các lý do từ chối thường gặp:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (mô hình không phải là mặt côn đã khai báo - bề mặt của nó lệch khỏi đường côn tại một vị trí; hãy gia công thô thanh đến gần đó hoặc dựng biên dạng mặt côn vào mô hình); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (đường kính này không phải là một kích thước hợp lệ - các đầu của mặt côn nằm trên đường tâm hoặc ...); "a taper that stands on the axis at both ends is a line, not a part ..." (mặt côn có cả hai đầu nằm trên đường tâm là một đường thẳng, không phải một chi tiết).

## Nhiều lượt chạy dao (Multi-Pass)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Hình chiếu cạnh của các lượt gia công thô và gia công tinh dọc theo một biên dạng tiện.](../../../operation-paths.svg#MultiPassTurning)

**Dùng cho:** gia công thô và gia công tinh biên dạng ngoài trong một nguyên công: chuỗi lượt theo bậc của Profile Rough, sau đó là các lượt chạy tinh chia nhau lượng dư còn lại. Hãy chọn nguyên công này thay cho cặp Profile Rough và Profile Finish khi một dao làm được cả hai.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Số lượt chạy dao | Chiều sâu cắt | 0.5 |
| Số lượt chạy dao | Lượng dư | 0.25 |
| Số lượt chạy dao | Số lượt gia công tinh | 3 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

**Các lý do từ chối thường gặp:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (tiện nhiều lượt mà không có lượt chạy tinh nào sẽ để lại phôi chưa cắt - lượt tinh mới là lượt tạo biên dạng); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (số lượt chạy gia công tinh như vậy là một chuỗi đánh bóng, không phải chương trình tiện - loại nguyên công này giới hạn số bậc); các lý do từ chối về chiều sâu cắt và lượng dư của Profile Rough.

## Tiện định hình (Form)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Hình chiếu cạnh của một dao định hình ăn vào một rãnh cong.](../../../operation-paths.svg#FormTurning)

**Dùng cho:** cắt chìm một hình dạng đã dựng trong mô hình (rãnh tròn xoay có đáy cong) bằng dao định hình (form gauge) có đỉnh lồi được mài khớp với hình dạng đó. Hãy chọn nguyên công này thay cho Groove Rough khi đáy là một cung tròn mà dao này mang sẵn.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Không có chiều sâu nào phải đặt: mô hình đã quy định nó, còn đỉnh lồi lấy từ dao.

**Các lý do từ chối thường gặp:** "nothing to form - no surface stands ... down from the bar in this window ..." (không có gì để định hình - trong cửa sổ này không có bề mặt nào thấp hơn thanh); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (đỉnh lồi với bán kính này hoàn toàn không phải là cung tròn - đáy phẳng là việc của lưỡi dao rộng); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (dải có bề rộng này được mài vượt quá tầm với của chính đỉnh lồi của nó - hãy mài hẹp hơn hoặc làm đỉnh lồi nông hơn); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (cửa sổ chứa nhiều bề mặt định hình hơn mức nhân tính toán này lập chương trình được trong một nguyên công; hãy chia cửa sổ); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (đỉnh lồi khớp với đáy rãnh tại vị trí đó nằm trên đường tâm hoặc vượt qua đường tâm - đó là một lỗ, và lỗ là việc của tiện móc lỗ).

## Gia công lỗ (Bore)

<!-- catalog:examples:start -->
**Các ví dụ**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Hình chiếu cạnh của một cán dao tiện lỗ chạy theo thành lỗ có sẵn.](../../../operation-paths.svg#BoringTurning)

**Dùng cho:** tiện thành trong của một lỗ mà chi tiết đã có, bằng cán dao tiện lỗ cho mũi dao chạy dọc theo thành. Hãy chọn nguyên công này cho đường kính trong có trong mô hình; ở nơi mô hình là khối đặc ngay tại đường tâm, nó sẽ từ chối, vì tiện móc lỗ không khoan.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Đỉnh chi tiết Z / Đáy chi tiết Z | 25 trên đỉnh phôi / đỉnh mô hình / đáy mô hình |
| Số lượt chạy dao | Dung sai | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Kích thước mà nguyên công tiện lỗ giữ được là do bán kính mũi dao của cán dao quyết định, giá trị này được đặt trên dao.

**Các lý do từ chối thường gặp:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (không có gì để tiện lỗ - không có khoảng trống lỗ nào mở trong cửa sổ: tại vị trí đó đường tâm là kim loại khối đặc, và khoan không phải việc của nguyên công này); "the window's bottom stands within the nose's reach of the hole's floor ..." (đáy cửa sổ nằm trong tầm với của mũi dao tới đáy lỗ); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (đỉnh cửa sổ nằm trong tầm với của mũi dao tới một mặt trần; hãy hạ Z đỉnh xuống đến mức không cao hơn giá trị được nêu); "nothing to bore - the window holds no wall off the axis" (không có gì để tiện lỗ - cửa sổ không chứa thành nào cách khỏi đường tâm).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
