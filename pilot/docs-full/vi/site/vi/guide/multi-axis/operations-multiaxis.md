+++
title = "Nguyên công đa trục"
description = "Mỗi kiểu đa trục có một mục: nó dùng để làm gì, các thiết lập chính và giá trị mặc định, nó chọn những gì, các kiểm tra tầm với và va chạm, và những lần từ chối bạn dễ gặp nhất."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho các kiểu trong nhóm **Multi-axis** trên dải lệnh [nguyên công](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough và Multi-Axis Deburr. Về bản thân các thẻ và một cú nhấp chọn được gì, xem trang đó; về ý nghĩa chung của một lần từ chối, xem [Cách đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu hệ inch), tốc độ tiến dao tính bằng mm/min (in/min), góc tính bằng độ. Các giá trị mặc định dưới đây là những gì một nguyên công mới tạo có ban đầu: tốc độ tiến dao 1200, tốc độ tiến dao khi ăn dao dọc trục 300, bật phay thuận, chiều cao an toàn 25 phía trên đỉnh phôi, mặt trên tại đỉnh mô hình, đáy tại đáy mô hình, chiều sâu cắt 5, bước dịch dao ngang 3 và dung sai 0.05. Nguyên công được đổi kiểu vẫn giữ các con số đã có; việc đổi kiểu từ một nguyên công xoay phân độ (gia công 3+2) sẽ bỏ độ nghiêng của nó.

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

## Điểm chung của mọi kiểu đa trục

**Dao.** Các kiểu gia công tinh và gia công thô dưới đây dùng dao phay cầu. Rotary Parallel, Rotary Flow và Rotary Guided còn nhận dao phay ngón đầu phẳng hoặc dao phay góc R, nhưng chương trình có một trong các dao này thì chưa thể xuất mã (xem [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) và [Rotary Guided](#rotary-guided)). Multi-Axis Deburr thì dùng dao vát mép. Khi dùng sai dao, thông báo từ chối sẽ nêu đích danh dao đó.

**Tư thế dao: góc dẫn, nghiêng ngang và nghiêng tối đa.** Mỗi kiểu đều có cùng ba góc này trên thẻ Passes. Giá trị mặc định là 0 / 0 / 90, trừ Multi-Axis Deburr, có góc nghiêng tối đa ban đầu là 30 độ:

| Thiết lập | Chức năng |
|---|---|
| Góc dẫn của dao | có dấu, theo hướng lượng chạy dao: góc dẫn dương ngả dao về phía trước theo lượng chạy dao, lệch khỏi pháp tuyến bề mặt (lệch khỏi phương hướng tâm đối với các kiểu trục quay). Góc dẫn âm ngả dao về phía sau, kéo theo sau đường cắt: thợ máy gọi đây là góc trễ (lag) |
| Góc nghiêng ngang | ngang với hướng lượng chạy dao: giá trị dương ngả đầu trục chính sang bên phải của hướng lượng chạy dao, nhìn từ phía trục chính; giá trị âm ngả nó sang bên trái |
| Nghiêng tối đa | hình nón mà trục chính được phép mở ra tính từ pháp tuyến; ở nơi bề mặt đòi hỏi nhiều hơn, độ ngả được gập về mép hình nón |

Tệp dự án và MCP giữ tên lưu trữ `lag_deg` cho góc nghiêng ngang, nên các dự án và tập lệnh cũ vẫn giữ được giá trị của chúng. Multi-Axis Deburr thì khác: góc dẫn và **Tool lag angle** của nó đều ngả theo đường di chuyển, và dao khi chạy được ngả một góc bằng góc dẫn trừ góc trễ ([Multi-Axis Deburr](#multi-axis-deburr)).

Tâm của đầu cầu không di chuyển khi dao ngả: tư thế dao quyết định trục chính chỉ về hướng nào, chứ không quyết định vị trí đường cắt. Các kiểu dùng dao đầu cầu kiểm tra đường cắt của chúng so với mô hình dưới dạng một quả cầu quét, trong phạm vi dung sai của kiểu đó. Multi-Axis Deburr thì kiểm tra phần côn, chuôi dao và đầu kẹp dao của nó.

**Ghi chú của kế hoạch nền.** 5-Axis Contour (biên dạng), 5-Axis Parallel, 5-Axis Flow, Swarf và Multi-Axis Rough (gia công thô đa trục) trước tiên lập kế hoạch các điểm cắt, sau đó mới đặt tư thế dao trên các điểm đó. Đường chạy dao đã đặt tư thế giữ lại các ghi chú của kế hoạch đó, đặt lên đầu và đúng thứ tự, nên một ghi chú như một điểm lấy mẫu bị từ chối hay một mặt sườn dốc chưa được cắt vẫn hiện trên dòng trạng thái và trên nguyên công, không bị mất khi dao được đặt tư thế.

**Avoid shank collisions** (5-Axis Contour (biên dạng), 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour (biên dạng đa trục) và Multi-Axis Rough (gia công thô đa trục); mặc định tắt). Ở chỗ chuôi dao của dao đã đặt tư thế sẽ chạm vào chi tiết, trục chính nghiêng sang góc không va chạm gần nhất nằm trong hình nón nghiêng tối đa; các vị trí không bao giờ dịch chuyển. Ở chỗ không có góc nào trong hình nón tránh được va chạm, việc tạo đường chạy dao sẽ dừng: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (chuôi dao chạm chi tiết và không tư thế nào trong hình nón nghiêng tối đa tránh được va chạm: hãy mở rộng hình nón, rút ngắn dao hoặc tắt tính năng tránh va chạm chuôi dao). Khi công tắc này tắt, chuôi dao chạm vẫn bị bước kiểm tra tại cổng hậu xử lý phát hiện.

**Việc xoay đổi tư thế diễn ra ở khoảng trống.** Một thay đổi tư thế lớn hơn 30 độ giữa các chuyển động nằm dưới mặt phẳng an toàn sẽ bị từ chối ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (bị từ chối: xoay tư thế vượt quá mức này chỉ được diễn ra ở khoảng trống, không bao giờ trong khi cắt)); thay vào đó, các đoạn nối sẽ lùi dao, xoay rồi ăn dao dọc trục.

**Máy phải đạt được tư thế đó.** Một chuyển động nghiêng cần máy có các trục quay nghiêng được. Phép kiểm tra máy từ chối từng chuyển động mà máy đang gắn không thể giữ được, và nêu đích danh: "move ... tilts the tool; <machine> states no tilting rotary" (chuyển động làm nghiêng dao; máy không khai báo trục quay nghiêng nào), "move ... commands B ... deg; <machine> states no B axis" (chuyển động yêu cầu góc B; máy không khai báo trục B), "move ... commands A ... deg, the travel is ..." (chuyển động yêu cầu góc A ... độ, hành trình là ...). Máy có trục quay duy nhất quay quanh X (bàn xoay trục thứ 4) được đánh giá thông qua đúng một trục quay đó: "<machine>'s only rotary, A about X, cannot reach that pose" (trục quay duy nhất của máy, A quanh X, không thể đạt tư thế đó). Máy **Tilt-head 5-axis** có sẵn giữ được các tư thế này; máy VMC thường thì không, vì vậy hãy hậu xử lý công việc đa trục bằng một máy có khai báo các trục quay của nó.

## 5-Axis Contour (biên dạng)

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Hình minh hoạ các lượt chạy dao theo mức Z không đổi với trục dao nghiêng.](../../../operation-paths.svg#Contour5D)

**Công dụng:** gia công tinh các thành dốc bằng các vòng chạy dao theo mức Z không đổi (waterline), với dao nghiêng ra khỏi thành. Hãy chọn nó thay cho đường chạy waterline của 3D Finish khi đầu kẹp dao hoặc chuôi dao sẽ cọ vào thành sâu ở tư thế thẳng đứng.

**Đối tượng chọn:** không có; nguyên công chạy các vòng quanh toàn bộ mô hình.

Nó chỉ chạy ở phía ngoài của mô hình. Ở chỗ dải Z của nó gặp một thành trong hở từ phía trên (một cửa sổ xuyên, một lỗ hoặc một hốc), nó sẽ để thành đó không được cắt, nên nó từ chối mức đó và thông báo đích danh, kèm Z và X Y của miệng hở: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (biên dạng chỉ chạy phía ngoài mô hình; dải của nó gặp một thành trong). Hãy dời dải (Top Z và Bottom Z) ra khỏi miệng hở, hoặc gia công thành trong bằng 2D Contour (biên dạng) hay 2D Pocket (phay hốc). Miệng hở mà dao không thể đi vào từ phía trên (hốc chỉ hở từ phía dưới) thì không bị từ chối.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Top Z / Bottom Z | Top là mặt phẳng của vòng đầu tiên, Bottom là mặt phẳng của mức cuối cùng |
| Chiều cao | Nhảy dao thấp hơn mức an toàn (lùi dao Retract Z) | tắt |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Tránh va chạm chuôi dao | tắt |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05: các mức hạ xuống mỗi lần 2 x sqrt(bán kính dao x chiều cao nhấp nhô) |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Hình minh hoạ các lượt chạy dao song song trên bề mặt với trục dao nghiêng.](../../../operation-paths.svg#Parallel5D)

**Công dụng:** gia công tinh kiểu chạy dao song song (raster) trên các vùng hở, thoải đến dốc vừa, với dao nghiêng. Hãy chọn nó thay cho kiểu song song của 3D Finish khi một góc dẫn giúp phần cầu tránh cắt bằng điểm tâm chết của nó trên các vùng tương đối phẳng.

**Đối tượng chọn:** không có; nguyên công phủ toàn bộ mô hình.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Số lượt chạy dao | Bước dịch dao ngang | Tự động: tính từ chiều cao nhấp nhô và dao theo quy luật nhấp nhô bề mặt (scallop), nhân với cosin của độ dốc |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Tránh va chạm chuôi dao | tắt |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

Bước dịch dao ngang do bạn nhập là khoảng cách trên vùng phẳng; trên mặt dốc, nó thay đổi theo cosin của địa hình.

5-Axis Parallel nhận một điểm bắt đầu và một điểm ra dao. Đường cắt bắt đầu tại góc của vùng chạy dao song song gần điểm bắt đầu nhất. Lượt cuối kết thúc tại góc gần điểm ra dao nhất. Một điểm chọn không gần góc nào sẽ bị từ chối, và thông báo nêu đích danh điểm đó.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Hình minh hoạ các lượt chạy dao trên bề mặt cong, đi theo hướng của bề mặt.](../../../operation-paths.svg#Flow5D)

**Công dụng:** các đường như của 5-Axis Parallel, nhưng đi theo hướng ít cong nhất của chính bề mặt thay vì chạy song song thẳng. Hãy chọn nó trên các vùng lượn chuyển tiếp, trải dài, nơi các đường thẳng sẽ cắt ngang dòng bề mặt; vùng phẳng được cắt bằng các lượt thẳng. Các thiết lập và giá trị mặc định giống 5-Axis Parallel; hướng chạy được đọc từ mô hình, không do người dùng đặt.

## Multi-Axis Contour (biên dạng đa trục)

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Hình minh hoạ một dao nghiêng đi theo một chuỗi đường trong không gian đã chọn.](../../../operation-paths.svg#MultiAxisContour)

**Công dụng:** cho phần cầu của dao chạy dọc theo các cạnh mô hình đã chọn, dù chúng nằm ở đâu, với dao nghiêng: vát mép hoặc chạy theo một cạnh 3D. Hãy chọn nó thay cho 2D Trace khi cạnh không nằm trong một mặt phẳng.

**Đối tượng chọn:** một hoặc nhiều chuỗi cạnh trên thẻ Geometry (hình học). Một nguyên công mới không cắt gì cho đến khi các chuỗi được chọn: "multi-axis contour needs at least one picked edge chain of two distinct points" (biên dạng đa trục cần ít nhất một chuỗi cạnh đã chọn gồm hai điểm phân biệt).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Top Z / Bottom Z | cửa sổ gia công; chuỗi nằm ngoài cửa sổ bị từ chối, không bao giờ bị xén bớt |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Tránh va chạm chuôi dao | tắt |
| Số lượt chạy dao | Dung sai | 0.05 (chỉ là ngưỡng sai số cho bước kiểm tra; nó không tạo ra đường chạy nào) |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

**Các trường hợp từ chối thường gặp:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (biên dạng đa trục cần dao phay cầu); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (chuỗi đã chọn nằm ngoài cửa sổ: hãy mở rộng Top/Bottom của Z chi tiết hoặc chọn lại); "multi-axis contour found no model to ride" (biên dạng đa trục không tìm thấy mô hình để chạy theo).

## Swarf

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Hình minh hoạ các lượt chạy dao dọc một mặt sườn kẻ với dao nghiêng.](../../../operation-paths.svg#Swarf)

**Công dụng:** gia công tinh các mặt sườn kẻ (bề mặt thẳng theo một phương, chẳng hạn một thành có góc thoát) bằng các lượt chạy dọc theo đường sinh. Hãy chọn nó trên các thành dạng mặt kẻ; vùng cong theo hai phương là việc của 5-Axis Parallel.

**Đối tượng chọn:** không có; đường sinh được đọc từ mô hình.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Top Z / Bottom Z | Top là mặt phẳng của đường đầu tiên, Bottom là mặt phẳng của đường cuối cùng |
| Số lượt chạy dao | Bước dịch dao ngang | Tự động: theo quy luật nhấp nhô bề mặt (scallop), theo phương ngang qua đường sinh |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05 |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

![Ví dụ swarf năm trục không an toàn trong CamCraft, với các đường chạy dao va chạm màu đỏ dọc theo một cánh hình trụ](../../../images/guide/op-multiaxis-swarf.png)

**Ví dụ không an toàn — không được hậu xử lý hoặc gia công.** Trong `examples/guide-multiaxis.camproj`, `Swarf1` có **1197 cảnh báo va chạm chuôi dao** (chuôi dao hoặc đầu kẹp dao giao vào vật liệu), **19 cảnh báo va chạm khi quét** (cụm dao giao vào vật liệu trong lúc đổi tư thế), **9 cảnh báo chạy dao nhanh trong phôi** (các chuyển động chạy dao nhanh đi vào vật liệu còn lại) và **6 cảnh báo chạy dao nhanh vào chi tiết** (dao chạm chi tiết trong một chuyển động chạy dao nhanh). Các đường chạy dao màu đỏ thể hiện trạng thái không an toàn này; đây không phải là một công thức swarf đã được kiểm chứng. Lệnh Post (hậu xử lý) từ chối dự án và nêu tên các va chạm này. Việc từ chối đó là đúng. Trước khi dùng gá đặt này, hãy gia công thô để loại bỏ phần phôi gây cản trở và chọn một cụm dao có đủ tầm với để tránh được chi tiết. Hãy chỉnh góc dẫn hoặc góc nghiêng ngang, hoặc chia và định hướng lại các lượt chạy dao ở những chỗ cụm dao không tránh được mặt sườn. Đặt chiều cao an toàn và chiều cao lùi dao sao cho các chuyển động chạy dao nhanh và các lần đổi tư thế diễn ra cách xa phôi còn lại, chi tiết và đồ gá. Hãy tạo lại đường chạy dao và kiểm tra rằng nguyên công đã sửa không còn cảnh báo va chạm chuôi dao, chạy dao nhanh trong phôi, va chạm khi quét hoặc lẹm dao trước khi hậu xử lý hoặc gia công. Một chương trình có đặt tư thế được mô phỏng phôi báo là "not judged" (chưa được đánh giá) không có nghĩa là đã đạt an toàn; xem [Các phép kiểm tra](@/guide/multi-axis/checks.md).

**Các trường hợp từ chối thường gặp:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (không có đường sinh để đi theo: bề mặt cong gần như nhau theo mọi phương); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (đường sinh chạy theo Z, tức là thành đứng: các mặt sườn thuộc về nguyên công biên dạng năm trục); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (đường sinh đổi hướng trên vùng gia công: hãy chia các bề mặt kẻ hoặc gia công tinh bằng kiểu song song); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (lưới quá thô để nhận ra đường sinh: hãy làm mịn lưới hoặc gia công tinh bằng kiểu song song).

Mỗi đoạn nâng khi ra dao được thực hiện trong lúc dao ở tư thế nằm được chứng minh bằng một khoảng cách quét dao chính xác. Chuyển động lùi dao chạy dao nhanh không thể đi thẳng lên thì trước hết rời ra theo pháp tuyến tại điểm tiếp xúc.

## Advanced Swarf

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Hình minh hoạ các lượt chạy dao thô rồi mịn nối tiếp nhau dọc một mặt sườn kẻ.](../../../operation-paths.svg#AdvancedSwarf)

**Công dụng:** chạy Swarf từ thô đến mịn. Mỗi lượt gia công thô nới chiều cao nhấp nhô lên bốn lần và tăng gấp đôi khoảng cách giữa các đường; lượt cuối cắt đến đúng chiều cao nhấp nhô đã nhập. Hãy chọn nó thay cho Swarf khi một lượt sẽ cắt quá nhiều cùng một lúc.

Các thiết lập giống Swarf, thêm **Pass count** trên thẻ Passes (lượt chạy dao): 2 với một nguyên công mới, từ 1 đến 4 (bảng thiết lập giới hạn giá trị trong khoảng này). Các trường hợp từ chối giống Swarf.

## Rotary Contour (biên dạng trên trục quay)

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Hình minh hoạ các lượt chạy dao dạng vòng quanh trục quay đã được khớp.](../../../operation-paths.svg#RotaryContour)

**Công dụng:** gia công tinh một phôi tiện bằng các vòng quanh trục quay của nó, dao được đặt tư thế tính từ phương hướng tâm. Trục quay này lấy theo **Rotation axis** của nguyên công, nếu không có thì theo máy đang gắn, nếu không nữa thì được khớp theo mô hình. Hãy chọn nó cho chi tiết đứng trên trục của nó; một thanh nằm ngang là việc của Rotary Parallel. Các biểu tượng trên thanh công cụ của Rotary Contour (biên dạng trên trục quay) và Rotary Parallel cho thấy sự khác biệt này: trục chi tiết Z thẳng đứng và trục chi tiết X nằm ngang.

**Đối tượng chọn:** không có.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Top Z / Bottom Z | được ánh xạ lên các vị trí dọc trục quay đã khớp: Top là nơi đường chạy bắt đầu, Bottom là nơi nó kết thúc |
| Chiều cao | Bán kính an toàn | tắt; khi bật, bán kính này quy định các lần chạy dao nhanh và các đoạn nối, còn Clearance Z giữ một ghi chú. Giữ Clearance Z cao hơn phôi: giá trị thấp hơn phôi có thể làm thay đổi chương trình. Top Z và Bottom Z vẫn còn: chúng là các vị trí dọc theo trục |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90, tính lệch từ phương hướng tâm |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05: các vị trí dọc trục hạ theo quy luật nhấp nhô bề mặt |
| Lead in / Lead out (vào dao / ra dao) | Lead in/out / Lead arc radius (vào dao/ra dao / bán kính cung) | None: ăn dao hướng tâm để vào và nhấc dao hướng tâm để ra (Tangential đặt sẵn bán kính 2 mm) |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

**Lead in / Lead out.** Khi **Lead in/out** được đặt là **Tangential**, mỗi lượt chạy dao (mỗi vòng trên Rotary Contour) được đi vào bằng ăn dao hướng tâm sẽ chạy vào chi tiết theo nửa đường tròn có **Lead arc radius**, tiếp tuyến với lượt chạy dao tại điểm đầu. Mỗi lượt kết thúc bằng nhấc dao hướng tâm sẽ chạy ra theo nửa đường tròn đối xứng. Đường tròn nằm trong mặt phẳng chứa lượt chạy dao và phương hướng tâm, nên chuyển động ăn dao dừng cách chi tiết hai lần bán kính. Dao giữ nguyên một tư thế trong suốt đoạn vào dao hoặc ra dao, nên trục quay không quay. Mọi đoạn vào dao và ra dao đều được kiểm tra với chi tiết bằng cùng phép kiểm tra khoảng hở của đầu cầu như các lượt chạy dao, và phải nằm dưới bán kính lùi dao. Khi có **Stock to leave** trên Rotary Parallel, phép kiểm tra tính đầu cầu, chuôi dao và đầu kẹp dao được nới thêm một khoảng bằng giá trị đó, nên đoạn vào dao và ra dao cũng giữ đúng lượng dư. Khi có các mục **Do not touch** trên Rotary Parallel, mỗi đoạn vào dao và ra dao cũng phải giữ khoảng hở của chúng. Với dao không cắt được ở tâm, đoạn vào dao hoặc ra dao sẽ ăn dao hướng tâm vào phôi thì không được ghi. Đoạn vào dao hoặc ra dao không đạt phép kiểm tra sẽ bị bỏ: lượt đó giữ nguyên chuyển động ăn dao hoặc nhấc dao, và một ghi chú nêu tên lượt chạy dao cùng lý do. Các ghi chú cũng đếm số đoạn vào dao và ra dao đã ghi. Đoạn nối không theo hướng tâm thì không có đoạn vào dao hay ra dao, ví dụ các đoạn nối dọc trục của một chi tiết dựng đứng không có chiều cao hướng tâm. Bán kính không phải là số lớn hơn 0 sẽ bị từ chối, thông báo có nêu tên mục đó. Trên Rotary Parallel, đoạn vào dao và ra dao kiểu Tangential cũng bị từ chối, có nêu tên, khi dùng dao phay ngón đầu phẳng hoặc dao phay góc R ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), và khi dùng cùng **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): hãy tắt đoạn vào dao và ra dao cho các lớp gia công thô, hoặc để trống chiều sâu cắt. **None** là chương trình không có đoạn vào dao và ra dao, không thay đổi gì.

**Resolved rotation axis.** Trên tab **Passes**, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow và Rotary Guided hiển thị **Resolved rotation axis** (trục quay đã xác định) cùng nguồn của nó (**Stated by operation**, **Stated by machine** hoặc **Fitted from model**), **Axis point (setup frame)** và **Axis direction**. Các hàng này đọc bản nháp hiện tại và dùng cùng bộ xác định như khi tạo đường chạy dao. Chúng hiển thị **Unavailable** khi bộ xác định không đưa ra được đường trục.

**Các trường hợp từ chối thường gặp:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (các pháp tuyến của mô hình không có chung trục quay - phôi tiện là việc của trục quay; hãy gia công tinh bề mặt tự do bằng các loại năm trục); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (mọi trục đều khớp với mô hình này như nhau - nó cong như nhau theo mọi phía; bề mặt dạng vòm là việc của gia công biên dạng năm trục hoặc gia công song song); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (trục của phôi nằm ngang trên bàn máy - thanh đặt nằm được gia công tinh bằng các lượt chạy dao dọc theo nó: Rotary Parallel).

**Chi tiết không phải là khối tròn xoay.** Trên một đường trục quay được khai báo (trục riêng của nguyên công hoặc của máy), Rotary Contour gia công tinh chi tiết dạng ô van, nhiều thùy hoặc có mặt vát phẳng bằng các vòng. Tại mỗi vị trí dọc trục, đầu cầu chạy một vòng quanh chi tiết, được hạ xuống chi tiết theo hướng tâm, và phép kiểm tra đầu cầu quét chứng minh mọi chuyển động. Một vòng dừng ở nơi đầu cầu hướng tâm không thể gia công tinh: một bề mặt ở đường xích đạo của đầu cầu, vùng mỏng hơn đầu cầu, hoặc chuôi dao hay đầu kẹp dao đã khai báo nằm cách chi tiết trong phạm vi 0.5 mm. Một ghi chú nêu từng loại điểm dừng cùng các vị trí dọc trục của nó và phần phôi còn lại ở đó. Phép kiểm tra kết quả cắt không báo lượt chạy dao bị thiếu, vì vậy hãy gia công tinh phần phôi đó bằng nguyên công khác. Trên chi tiết như vậy, góc lead, góc nghiêng bên, dải hướng tâm, bề mặt đã chọn và các mục Do not touch đều bị từ chối, thông báo có nêu tên. Mọi vòng kín đều quay A một vòng tròn trọn vẹn theo cùng một chiều, nên góc A cứ cộng dồn, hết vòng này đến vòng khác, và nguyên công tiếp theo quay ngược để gỡ lại. Việc này tốn thời gian chu trình: với tốc độ A là 360 độ mỗi phút, mỗi vòng mất ít nhất một phút. Ghi chú của chương trình nêu số vòng quay.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Hình trụ chiều cao của các loại Rotary (trục quay)

Chiều cao được cho dưới dạng bán kính quanh trục quay sẽ hiện trong khung nhìn 3D thành một hình trụ trong suốt quanh trục đó. Nó có màu của chiều cao tương ứng (Clearance, Retract, Top, Bottom), một đường tròn ở mỗi đầu, các đường dọc theo chiều dài, lớp tô nhạt và nhãn tên. Nó bắt đầu hơi trước phôi và kết thúc hơi sau phôi. Khi không có phôi, nó trải suốt chiều dài mô hình.

- Trên Rotary Contour, Rotary Parallel và Rotary Offset, hình trụ nằm ở nơi **đỉnh dao** đi qua. Chiều cao không có bán kính là một giá trị Z, và nó hiện thành một mặt phẳng. Khi **Clearance radius** đang bật, các chuyển động chạy dao nhanh dùng bán kính đó chứ không dùng Clearance Z nằm phía trên nó trên trang.
- Trên Rotary Parallel có **Stock to leave**, các chuyển động chạy dao nhanh và các đoạn nối nằm xa hơn hình trụ một khoảng bằng lượng dư. Ví dụ, với lượng dư 0.5 mm, hình trụ Clearance ở 16.2 mm có các chuyển động chạy dao nhanh ở 16.7 mm.
- Trên Rotary Flow và Rotary Guided, hình trụ nằm ở nơi **tâm đầu cầu** đi qua. Nhãn tên và chú giải chiều cao ghi "(ball center)" (tâm đầu cầu).
- Các đoạn nối nhảy ở bán kính nhỏ hơn trong hai bán kính trên Rotary Contour và Rotary Parallel. Nếu ở đó bạn đặt Retract cao hơn Clearance, hình trụ của nó hiện tại bán kính Clearance.
- Hình trụ thay đổi theo giá trị trong khi bạn chỉnh sửa. Chú giải chiều cao cho giá trị kèm chữ "R".
- Cú nhấp chuột đi xuyên qua hình trụ tới chi tiết. Hình trụ không làm thay đổi đường chạy dao nào.
- Nếu khung nhìn không hiện hình trụ nào thì không đọc được trục hoặc bán kính. Ví dụ, "Stock OD" cần có phôi.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Hình chiếu các lượt chạy dao dọc theo một thanh ở các vị trí quay liên tiếp.](../../../operation-paths.svg#RotaryParallel)

**Dùng để:** gia công tinh một thanh đã tiện bằng các lượt chạy dao dọc theo trục đã được khớp của nó, phân bố quanh vòng quay. Chọn loại này cho thanh nằm trên bàn.

Các thiết lập giống Rotary Contour (kể cả ghi chú **Clearance radius** trên tab Heights), thêm **Stepover** (Auto: theo quy luật nhấp nhô bề mặt, quanh vòng quay; giá trị được khai báo là khoảng cách quanh vòng quay). Các chiều cao của nó được đọc là bán kính quanh trục của thanh. Khung nhìn 3D hiện bán kính đã đặt thành một hình trụ trong suốt (xem [Hình trụ chiều cao](#height-cylinders-of-the-rotary-kinds)).

**Dao.** Dao phay cầu, dao phay ngón đầu phẳng hoặc dao phay góc R. Hai loại sau đi theo các lượt chạy của đầu cầu, mỗi điểm được dời ra cho đến khi dao thực tựa trên chi tiết.

> Chương trình dùng dao phay ngón đầu phẳng hoặc dao phay góc R **chưa thể xuất qua bộ hậu xử lý**. Phép kiểm tra phát hiện được lẹm dao của dao thực, nhưng không đo phần phôi mà dao để lại, nên việc xuất bị từ chối. Hãy dùng dao phay cầu cho chi tiết mà bạn muốn cắt.

Với hai loại dao này, nguyên công từ chối những trường hợp sau và nêu tên trường hợp đó:

- chi tiết không tròn;
- có lượng dư để lại;
- các mục **Do not touch**;
- góc lead hoặc góc lag;
- bề mặt đã chọn;
- chiều cao trên hoặc dưới theo hướng tâm;
- phôi kéo dài quá một đầu của mô hình;
- dao không cắt được ở tâm, tại nơi nó sẽ cần vào dao theo đường nghiêng.

**Stock to leave** trên tab Passes (mm, mặc định là 0) để lại lượng dư hướng tâm trên chi tiết, giống như trên Rotary Flow (xem [Stock to leave (lượng dư để lại)](#stock-to-leave-on-the-rotary-ball-kinds) ở đó).

<a id="stepdown-on-rotary-parallel"></a>

### Chiều sâu cắt trên Rotary Parallel

**Stepdown (radial)** trên tab Passes (mm, mặc định để trống) gia công thô thanh theo từng lớp bằng chính các lượt chạy dao dùng để gia công tinh nó, giống như trên Rotary Flow (xem [Chiều sâu cắt trên Rotary Flow](#stepdown-on-rotary-flow) về các lớp, phần chạy dao không cắt vào phôi được bỏ qua, các hình trụ nối và **Max passes**). Những điểm khác:

- Các lượt chạy dao chỉ được lập một lần, ở giá trị **Stock to leave** của nguyên công. Mỗi lớp giữ những lượt đó ở phía ngoài hình trụ riêng của lớp quanh trục quay, nên mỗi lớp chính là đường chạy dao song song của gia công tinh, được nâng lên ở nơi chi tiết nằm bên trong hình trụ.
- Khi bỏ qua phần chạy dao không cắt vào phôi, phôi được coi là hình trụ bao quanh phôi của gá đặt, không xét theo từng vị trí. Vì vậy, trên thanh có bậc, quãng chạy dao không cắt vào phôi mà vẫn đi ở tốc độ tiến dao sẽ nhiều hơn so với trên Rotary Flow, không bao giờ ít hơn. Khi có góc lead hoặc góc lag, các chuyển động mà lớp phía trên đã cắt sẽ được chạy lại ở tốc độ tiến dao.
- Ở từng đoạn mà nó cắt, mỗi lớp đi vào theo phương bán kính. Vì vậy, khi dùng chiều sâu cắt cần dao đầu cầu cắt được ở tâm: dao bắt buộc phải vào dao theo đường nghiêng sẽ bị từ chối, thông báo có nêu tên.
- Dãy các lớp lấy đỉnh từ phôi của gá đặt và lấy đáy từ chi tiết. Giá trị **Top** hoặc **Bottom** hướng tâm được khai báo trên tab Heights bị từ chối, thông báo có nêu tên; dải Z (Top và Bottom của Part Z) vẫn giới hạn các lượt chạy dao dọc theo thanh. Các bề mặt đã chọn giữ phần cắt của mỗi lớp nằm trên vùng được chọn.
- Các mục **Do not touch** chỉ được dao tránh khi cắt một lượt. Nếu đặt chiều sâu cắt mà có bất kỳ mục nào thì bị từ chối, thông báo nêu đích danh: hãy xóa các mục đó, hoặc để trống chiều sâu cắt. Chi tiết không phải là hình tròn xoay (các lượt chạy dao quấn quanh) cũng không nhận chiều sâu cắt.
- Mỗi mức được kiểm tra so với chi tiết bằng dao cầu đã lập kế hoạch. Bên cạnh một thành hướng ngang so với bán kính (mặt bên của rãnh then), mức nào phải lùi ra mà đâm vào thành đó thì bị từ chối, thông báo nêu đích danh, và không bao giờ được cắt.
- Để trống sẽ cho ra cùng chương trình như trước, và tệp dự án không ghi các khóa này. Qua MCP, đặt `stepdown` và `max_passes` trong `params` của `add_operation` hoặc `edit_operation`. Chiều sâu cắt không lớn hơn 0, Max passes nhỏ hơn 1, hoặc có Max passes mà không có chiều sâu cắt sẽ bị từ chối khi bạn áp dụng hoặc mở tệp.

**Các trường hợp từ chối thường gặp:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (phôi đứng trên trục của chính nó; các lượt chạy dao dọc một thanh đứng là các vòng của nó: dùng Rotary Contour, nguyên công biên dạng trên trục quay); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (độ cao được đọc là bán kính quanh trục của thanh và không vượt qua bán kính phôi: hãy tăng lên); "Rotary Parallel: a stepdown needs the setup's stock ..." (chiều sâu cắt cần phôi của gá đặt); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (chiều sâu cắt đọc đỉnh từ bán kính phôi và đáy từ chi tiết); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (mỗi đoạn được vào dao theo bán kính nên cần dao cầu cắt được tại tâm); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (cần nhiều mức hơn max passes cho phép: hãy tăng max passes hoặc chiều sâu cắt); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (chiều sâu cắt không được đối chiếu với các mục Do not touch: hãy xóa chúng trên nguyên công này, hoặc để trống chiều sâu cắt); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (chiều sâu cắt cắt các mức hướng tâm của chi tiết tròn xoay quanh trục của nó, còn chi tiết này không phải khối tròn xoay); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes giới hạn số mức của chiều sâu cắt: hãy đặt stepdown hoặc xóa max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (với dao phay ngón đáy phẳng, đoạn lead của lượt chạy dao chưa được chứng minh cho dao đáy phẳng hoặc dao bo góc: hãy đặt pass lead là none) (tương tự với "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (cung của đoạn lead tiếp tuyến được chứng minh so với chi tiết, không phải so với phôi mà các mức của chiều sâu cắt để lại: hãy tắt lead tiếp tuyến, hoặc để trống chiều sâu cắt).

**Do not touch** trên **Geometry > Boundary** bảo vệ các bề mặt hoặc chuỗi cạnh của mô hình, giống như ở 3D Finish (xem [Rotary Guided](#rotary-guided) để biết các lượt chạy dao dừng tại đó như thế nào).

## Rotary Offset

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Hình minh họa các lượt chạy dao gia công thô quấn quanh một phôi tiện.](../../../operation-paths.svg#RotaryOffset)

**Dùng cho:** gia công thô một thanh đã tiện bằng cách quấn quanh: mỗi mức bóc một lớp có chiều sâu ăn dao hướng tâm khỏi lớp ngoài, các lượt chạy dao được phân bố quanh thanh. Chọn nguyên công này để gia công thô trước Rotary Contour hoặc Rotary Parallel.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Clearance Z / Top Z / Bottom Z | các vị trí dọc theo trục quay đã khớp; thang mức chỉ gia công thô trong khoảng giữa chúng |
| Chiều cao | Bán kính an toàn | tắt; khi bật, hàng Clearance Z bị ẩn: Rotary Offset không đọc Clearance Z, và giá trị của nó trở lại khi tắt bán kính. Top Z vẫn giữ: đó là một vị trí dọc theo trục quay |
| Chiều cao | Chiều sâu cắt (hướng tâm) | 5 |
| Số lượt chạy dao | Bước dịch dao ngang | 3, tính theo chiều dài cung khai triển quanh thanh |
| Số lượt chạy dao | Lượng dư | 0 |
| Số lượt chạy dao | Chiến lược | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Dung sai | 0.05 (giới hạn sai số khi verify) |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Plunge (ăn dao), đi xuống theo phương hướng tâm (cũng có Ramp, Helix (đường xoắn ốc), Arc) |
| Lead in / Lead out (vào dao / ra dao) | Cuối mức | Nhấc thẳng (cũng có Arc) |

**Vào dao và cuối mức.** Khi **Entry** được đặt là **Plunge**, mỗi mức bắt đầu bằng một lần đâm dao theo phương hướng tâm xuống phôi. **Ramp** và **Helix** đi xuống từng mức dọc theo đường cắt hoặc quanh một lỗ tròn. Góc dốc và góc đường xoắn ốc là góc thực tại mũi dao, tại bán kính của từng mức, không phải trên tấm trải phẳng, nên không có phần nào của đoạn vào dao dốc hơn góc bạn đặt (tâm cầu, nằm xa hơn về phía ngoài, đi thoải hơn). Đường xoắn ốc đặt theo bước xoắn sẽ giữ độ hạ đó cho mỗi vòng. Ramp không có góc riêng sẽ chạy zig-zag theo góc dốc giữa các mức. Khi **Entry** được đặt là **Plunge**, không có gì được ánh xạ: đoạn nối giữa các mức kiểu Keep down đi dốc dọc theo một vòng vẫn giữ góc dốc giữa các mức như đo trên tấm trải phẳng. Khi **Level end** được đặt là **Arc**, mỗi mức kết thúc bằng một cung phần tư đi lên dọc theo đường cắt cuối cùng của nó, thay vì nhấc thẳng. Bán kính của cung là bán kính cung, hoặc đường kính dao khi không đặt bán kính cung.

Mỗi đoạn vào dao và mỗi đoạn ra dao phải nằm gọn trong vùng mà mức đó đã cắt trống, bên dưới bán kính an toàn (clearance radius), và không chạm chi tiết trong chương trình đã tính tư thế dao. Chỗ nào không đủ, mức đó vẫn giữ kiểu ăn dao dọc trục hoặc nhấc thẳng. Dòng trạng thái gọi mức theo bán kính của nó và nêu lý do, ví dụ "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Nếu một đoạn vào dao hoặc ra dao đến quá gần chi tiết trong chương trình đã tính tư thế dao (dao cầu, hoặc phần dao phía trên nó dọc theo tư thế của dao, nghiêng theo góc lead hoặc góc nghiêng bên nếu có: rãnh xoắn, chuôi dao và đầu kẹp dao với đường kính riêng của chúng, hoặc cổ dao được vẽ và thân đầu kẹp dao được dựng mô hình của dao nếu có), thì mọi mức đều dùng ăn dao dọc trục và nhấc thẳng, và dòng trạng thái cho biết lý do. Chương trình đó cũng được kiểm tra theo cùng cách; nếu nó cũng không đạt, nguyên công bị từ chối kèm cả hai lý do. **Level end: Arc** chỉ có trên Rotary Offset. Qua MCP, đó là tham số nguyên công `links.approach.level_exit_arc` (`true` cho cung). Tệp dự án chỉ ghi khóa này khi cung được bật.

Khi **Strategy** được đặt là **Zigzag**, mỗi mức hoàn tất các thành của nó bằng một vòng cắt khép lại ở cuối. Việc này loại bỏ các gờ nhấp nhô giữa các đầu hàng trên mặt phẳng và các thành khác vuông góc với các hàng. Vòng quấn trọn một vòng quay sẽ bỏ qua các cạnh trùng của đường nối, nên không cắt cùng một đường nối hai lần. Đường biên không quấn qua đường nối thì khép lại bình thường. Hãy kiểm tra đường chạy dao đã tạo; điều này không thay đổi các trường hợp từ chối về đường nối của chiến lược Adaptive (thích ứng) ở dưới.

Phép quấn mở chi tiết dọc theo một đường nối. Khi không có góc đường nối nào đi qua mà tránh được các đặc điểm hình học của chi tiết, ví dụ trên một tang trống bậc từ tệp STEP có một hốc quấn vào lớp vỏ của nó, phép quấn sẽ cắt đường nối chạy thẳng ngang qua một dải trơn của lớp vỏ ngoài hoặc một nắp đầu, ở giữa dải rộng nhất như vậy, cách xa mọi đặc điểm hình học. Chỉ khi một đặc điểm hình học chạy trọn một vòng, khiến mọi góc đều gặp nó, chi tiết mới bị từ chối.

**Các trường hợp từ chối thường gặp:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (phép quấn trên trục quay cần một khối đặc kín, nhưng lưới bị hở: có lỗ trên lớp vỏ); "at every angle the seam could take (a feature all the way round), ..." (ở mọi góc mà đường nối có thể đặt, do một đặc điểm hình học chạy trọn một vòng); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (một đặc điểm hình học không phải dạng tiện, như mặt phẳng, rãnh then, lỗ xuyên tâm, cắt ngang đường nối của phép quấn); "the wrapped work has no radial extent to rough" (phôi được quấn không có bề dày hướng tâm để gia công thô); "the height window leaves no station of the work to rough" (khoảng độ cao không chừa lại vị trí nào của phôi để gia công thô).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Hình minh họa các lượt chạy dao flow chuyển tiếp giữa hai cạnh xoắn đã chọn trên một rôto tiện.](../../../operation-paths.svg#RotaryFlow)

**Dùng cho:** gia công tinh một dải xoắn trên chi tiết tiện, chẳng hạn mặt sườn của rôto trục vít hoặc một rãnh xoắn ốc, trên trục quay liên tục 4 trục. Các lượt chạy dao chuyển tiếp dần từ một cạnh dẫn hướng đã chọn sang cạnh kế tiếp, nên mỗi lượt đi theo đường xoắn ốc. Chọn nguyên công này khi các vòng (Rotary Contour) hoặc các lượt thẳng (Rotary Parallel) cắt ngang dải ở một góc không thuận lợi.

**Chọn:** một hoặc nhiều chuỗi cạnh trên thẻ Geometry: các cạnh của dải. Không có Top Z hay Bottom Z: các chuỗi đã chọn giới hạn dải. Các chuỗi đã chọn được đọc như một tập có thứ tự:

- Hai chuỗi gia công một dải nằm giữa chúng.
- Ba chuỗi trở lên gia công một dải cho mỗi cặp liền kề. Chuỗi biên dùng chung chỉ được cắt một lần, không phải hai lần.
- Một chuỗi xoắn đơn gia công trọn một vòng quay: cạnh thứ hai của nó là vòng kế tiếp của chính chuỗi đó.
- Chuỗi chạy ngược chiều với chuỗi cùng cặp sẽ được đi theo chiều ngược lại, và phần ghi chú cho biết điều đó. Bạn không cần đảo chiều đối tượng đã chọn.

Rotary Flow từ chối bộ đường dẫn hướng trong đó có hai chuỗi dẫn hướng bất kỳ gặp nhau hoặc cắt nhau, không chỉ các chuỗi liền kề. Thông báo từ chối nêu tên hai đường dẫn hướng và điểm giao nhau.

**Rotation axis.** Trục quay được khai báo, không chỉ được khớp: trục quay riêng của nguyên công, nếu không có thì là trục quay của máy đi qua gốc tọa độ phôi. Nếu không có cả hai, trục quay được khớp theo mô hình như đối với Rotary Contour.

Một trục đã nêu rõ không đòi hỏi chi tiết phải là hình tròn xoay. Hình trụ cắt vát (một đầu vuông góc, đầu kia cắt theo một góc), rôto trục vít, chi tiết ô van hoặc có thuỳ và chi tiết dạng D-flat đều nhận đường trục đã nêu, dù đó là trục riêng của nguyên công hay đường trục quay của máy. Bộ đánh giá đọc chính đường trục đã nêu, không bao giờ đọc một đường khớp lại. Khi một kết quả khớp đáng tin cậy của chi tiết nằm trên cùng đường đó, đường trục đã nêu được chấp nhận. Khi một kết quả khớp đáng tin cậy nằm trên một đường khác, nguyên công bị từ chối, thông báo nêu tên trục khớp được của chính chi tiết và yêu cầu bạn căn chỉnh chi tiết; đường trục đã nêu không bao giờ bị ghi đè một cách âm thầm. Chi tiết không có hình tròn xoay đáng tin cậy (bề mặt tự do) sẽ nhận đường trục đã nêu đầu tiên. Với chi tiết tròn xoay có vài đặc điểm ở đầu, chẳng hạn mặt phẳng đầu nghiêng góc, bước kiểm tra chấp nhận số ít bề mặt không phù hợp. Dao cầu tới được các rãnh lõm của chi tiết có thuỳ, và phép kiểm tra theo thể tích quét của cầu vẫn chứng minh từng đoạn di chuyển được xuất ra so với từng mặt tam giác. Các loại nguyên công trục quay khác vẫn từ chối chi tiết không phải hình tròn xoay.

**Giữ đường cắt tránh xa mũi dao.** Tại mũi, dao phay cầu quay với tốc độ cắt gần như bằng không, nên nó cọ xát thay vì cắt. Hàng này trên thẻ Passes dời đường cắt ra khỏi đường tâm của dao bằng một trong hai phương pháp có cùng công dụng. Chọn một phương pháp trong danh sách thả xuống; chỉ các hàng của phương pháp đó hiện ra bên dưới, kèm một dòng cho biết nó làm gì trên máy:

- **Off** (mặc định): dao đứng ngay trên trục và cắt trên đường tâm của nó.
- **Tilt the tool**: các hàng **Tool lead angle**, **Side tilt angle** và **Max tilt**. Dao nghiêng khỏi phương hướng tâm theo các góc này; **Max tilt** là hình nón mà độ nghiêng được phép mở ra, và nó không giới hạn gì khác. Trên máy có hai trục quay, cả hai cùng chuyển động để giữ độ nghiêng. Trên máy có một trục quay (bàn máy 4 trục), góc dẫn xoay dao quanh trục quay đó, nghiêng về phía mà mỗi lượt chạy dao quay quanh trục; lượt chạy dao chạy dọc theo trục, hoặc quay theo cả hai chiều (đường dẫn hướng hình chữ S), bị từ chối khi generate và thông báo nêu đích danh nó; góc nghiêng bên cũng vậy, vì nó nghiêng dao về phía trục quay. Trên máy tiện phay có trục quay duy nhất là trục C của trục chính, giá trị C được ghi ra giữ dao quay tại vị trí hướng tâm của nó, nên mọi độ nghiêng đều bị từ chối khi generate và thông báo nêu đích danh. Dao chuyển sang tư thế nghiêng của lượt chạy dao khi còn ở khoảng không phía trên chi tiết, rồi ăn dao dọc trục với tư thế đó.
- **Shift the tool**: hàng **Lateral shift**. Dao vẫn đứng thẳng theo phương hướng tâm, còn cầu nằm lệch bên cạnh trục đúng khoảng đó, nên dao cắt bằng cạnh bên chứ không bằng mũi: giá trị dương là phía trước (-Y của máy, trên trục A quay quanh +X), giá trị âm là phía sau. Các độ cao vẫn là phần hướng tâm. Phép dịch cần một trục đã nêu rõ (của riêng nguyên công, hoặc trục quay của máy); với trục được khớp thì nó bị từ chối, vì trục khớp không có phía trước hay phía sau. Độ dịch quá lớn khiến cầu không tới được chi tiết bị từ chối và thông báo nêu đích danh.

Việc đổi phương pháp trong danh sách thả xuống không làm thay đổi giá trị nào: phương pháp cũ vẫn nằm trong chương trình cho đến khi bạn đặt một giá trị của phương pháp mới, khi đó nó mới bị gạt bỏ. **Off** đặt cả hai phương pháp về 0; chừng nào trang vẫn đang ở nguyên công này, việc chọn lại một phương pháp sẽ khôi phục các giá trị của nó. Một dự án nêu cả độ nghiêng lẫn độ dịch (được lưu trước khi hai thứ loại trừ nhau, hoặc được đặt qua MCP) sẽ hiển thị lựa chọn là cần sửa, với các hàng của cả hai phương pháp đều mở, và generate từ chối nó: "Rotary Flow: lead/side tilt and shift both set; pick one". Hãy đặt một trong hai về 0, hoặc chọn phương pháp muốn giữ lại.

**Dao.** Dao phay cầu, dao phay ngón đầu phẳng hoặc dao phay góc R. Hai loại sau đi theo các lượt chạy dao theo dòng của dao cầu: mỗi điểm được dịch ra ngoài dọc theo trục dao cho đến khi dao thực tựa lên chi tiết. Trên một mặt phẳng, dao đứng vuông góc với mặt phẳng đó, giống như tư thế của dao cầu, và đi ngang qua nó trong một chuyển động.

> Chương trình dùng dao phay ngón đầu phẳng hoặc dao phay góc R **chưa thể xuất qua bộ hậu xử lý**. Phép kiểm tra phát hiện được lẹm dao của dao thực, nhưng không đo phần phôi mà dao để lại, nên việc xuất bị từ chối. Hãy dùng dao phay cầu cho chi tiết mà bạn muốn cắt.

Với hai loại dao này, nguyên công từ chối những trường hợp sau và nêu tên trường hợp đó:

- có lượng dư để lại;
- chiều sâu cắt (stepdown);
- lượt dẫn vào, dẫn ra (pass lead): "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (lượt dẫn chưa được chứng minh cho dao đầu phẳng hoặc dao góc R - hãy đặt pass lead thành none);
- góc lead hoặc góc lag;
- độ dịch ngang (lateral shift);
- các kiểu đoạn nối **Spiral** và **Spiral lap** (dùng **Lift**).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Bán kính an toàn | 25 phía trên đỉnh phôi, được hiểu là bán kính tính đến tâm cầu quanh trục; nó hiển thị dưới dạng [hình trụ](#height-cylinders-of-the-rotary-kinds) |
| Chiều cao | Bán kính lùi dao | tắt: đoạn nối nằm ở bán kính an toàn |
| Số lượt chạy dao | Trục quay | theo máy |
| Số lượt chạy dao | Giữ đường cắt tránh xa mũi dao | Off: cầu đứng ngay trên trục |
| Số lượt chạy dao | Lượng dư | 0: cầu tựa trên chi tiết |
| Số lượt chạy dao | Chiều sâu cắt (hướng tâm) | Một lượt: toàn bộ chiều sâu trong một mức (xem [Chiều sâu cắt trên Rotary Flow](#stepdown-on-rotary-flow)) |
| Số lượt chạy dao | Số lượt tối đa | Không giới hạn; hiển thị khi đã đặt chiều sâu cắt |
| Số lượt chạy dao | Bước dịch dao ngang | Auto: theo quy luật nhấp nhô bề mặt; giá trị được nêu là khoảng cách giữa các lượt tại bán kính ngoài cùng của dải |
| Số lượt chạy dao | Kiểu đoạn nối | Lift |
| Số lượt chạy dao | Góc dẫn / nghiêng bên / nghiêng tối đa (Tilt) | 0 / 0 / 90 |
| Số lượt chạy dao | Dịch ngang (Shift) | 0 |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05: mức nhấp nhô cho phép giữa các lượt |
| Lead in / Lead out (vào dao / ra dao) | Đoạn vào/ra dao tiếp tuyến | tắt: ăn dao hướng tâm vào mỗi lượt và nhấc dao theo phương hướng tâm khỏi lượt đó; bật: bán kính tính bằng mm (2 khi được kích hoạt) |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Lượng dư ở các loại nguyên công trục quay dùng dao cầu

**Stock to leave** trên thẻ Passes (mm, mặc định 0) để lại vật liệu trên chi tiết cho một lượt chạy dao sau. Nó hoạt động giống nhau trên Rotary Flow, Rotary Guided và Rotary Parallel. Tâm cầu đứng cách chi tiết xa thêm đúng khoảng đó, dọc theo pháp tuyến bề mặt: nguyên công lập đường chạy cho một dao cầu bán kính `r + stock to leave` trên chi tiết. Các điểm dừng ở đầu dốc, các điểm dừng ở đầu mỏng và các kiểm tra bảo vệ theo thể tích quét của cầu đều được tính cho dao cầu lớn hơn đó, nên mỗi đoạn di chuyển đều giữ được lượng dư. Chương trình NC vẫn ghi theo mũi của dao cầu thực.

- Dùng nó để gia công thô hoặc bán tinh bằng dao cầu lớn, rồi gia công tinh bằng cùng loại nguyên công với dao cầu nhỏ hơn ở giá trị 0.
- Verify đánh giá chương trình so với chi tiết đã được nở thêm lượng dư. Lượng dư không được báo là vật liệu còn sót. Dao cầu đi vào phần lượng dư là lẹm dao. Chiều cao nhấp nhô giữa các lượt được đo cho dao cầu thực trên bề mặt đã nở, nên nhấp nhô bề mặt chính là nhấp nhô do dao cầu thực để lại.
- Giới hạn bước dịch dao ngang là giới hạn của dao cầu thực. Bước dịch dao ngang quá lớn đối với dao cầu thực ở giá trị 0 thì khi có lượng dư cũng bị từ chối.
- 0 cho ra cùng chương trình như trước, và tệp dự án không ghi khoá này.
- Giá trị âm bị từ chối khi bạn áp dụng nó hoặc mở tệp. Giá trị lớn đến mức dao cầu đã nở không có kích thước hữu hạn bị từ chối khi bạn generate.
- Notes cho biết lượng dư.
- Bán kính an toàn và bán kính lùi dao là bán kính tính đến tâm cầu, nên chúng không thay đổi. Trên Rotary Parallel, chúng là bán kính tính đến mũi dao: khi đó các đoạn chạy dao nhanh và các đoạn nối đứng xa ra thêm đúng bằng lượng dư.
- Trên Rotary Parallel, dải hướng tâm đã nêu sẽ khống chế đường cắt: các lượt chạy dao nằm giữa Top R và Bottom R đã nêu, tính cả lượng dư. Nếu một lượt không thể nằm trong dải, nguyên công bị từ chối và đoạn di chuyển đó được nêu tên. Trên Rotary Guided, dải tính theo bán kính đến tâm cầu, nên lượng dư không làm thay đổi nó.
- Nguyên công tiếp theo được đánh giá so với phôi đã khai báo, không phải phôi mà lượt chạy có lượng dư để lại. Cách này an toàn, nhưng nguyên công tiếp theo có thể báo một đoạn nối hoặc đầu kẹp dao nằm trong phần phôi thực ra đã được cắt bỏ.

<a id="stepdown-on-rotary-flow"></a>

### Chiều sâu cắt trên Rotary Flow

**Stepdown (radial)** trên thẻ Passes (mm, mặc định để trống) gia công thô dải theo từng mức bằng đúng mẫu đường chạy flow dùng để gia công tinh nó. Mỗi mức là mẫu gia công tinh, được giữ bên ngoài một hình trụ quanh trục quay:

- Hình trụ của mức đầu tiên nằm vào trong một chiều sâu cắt so với bán kính ngoài của phôi trong gá đặt. Mỗi mức sau đó giữ sâu vào thêm một chiều sâu cắt. Mức cuối cùng chính là mẫu gia công tinh, ở giá trị **Stock to leave** của riêng nguyên công (hoặc trên chi tiết khi giá trị đó là 0).
- Ở nơi chi tiết nằm bên trong hình trụ của một mức, mức đó chạy trên hình trụ. Ở nơi chi tiết nhô ra ngoài hình trụ, mức đó chạy trên chi tiết. Vì vậy tại mọi vị trí, không mức nào cắt sâu hơn một chiều sâu cắt bên dưới mức phía trên nó, đo theo phương hướng tâm. Điều này đúng cả trong rãnh quá hẹp đối với các mức trên lẫn trên phần đường kính hở.
- Mỗi mức được kiểm tra so với chi tiết đã nở thêm lượng dư, theo cùng quy luật như Stock to leave. Verify bóc phôi theo từng đoạn di chuyển, nên chuôi dao và đầu kẹp dao của mỗi mức được kiểm tra so với phần phôi mà các mức trước đó để lại.
- **Phần chạy dao không cắt vào phôi được bỏ qua.** Đoạn di chuyển mà toàn bộ dao nằm ngoài phôi thì không được chạy với lượng tiến dao. Đoạn di chuyển mà một mức phía trên đã cắt cũng không được chạy lại. Với kiểu đoạn nối **Lift**, lượt chạy dao được chia thành các đoạn có cắt thật. Giữa hai đoạn, dao lùi dao về hình trụ nối, xoay đến góc mới và ăn dao dọc trục, giống như giữa hai lượt. Mức không cắt gì thì bị loại bỏ.
  - Phôi được đọc quanh trục, theo từng vị trí: thanh có bậc, hoặc thanh mà lần gia công thô trước đã để lại một rãnh hay một mặt phẳng, được đọc đúng như hình dạng của nó, không phải như hình trụ bao quanh. Mỗi mặt tam giác của lưới phôi được tính tại góc ngoài cùng của nó, vì lưới của thanh tròn là đa giác dây cung còn thanh thực nằm ở các góc. Do đó, các mặt phẳng của phôi hình hộp hoặc lục giác được tính theo các góc của chúng trên toàn bề rộng của chính mặt đó.
  - Phép kiểm tra xét toàn bộ dao dọc theo chuyển động: đầu cầu, các me cắt, chuôi dao và bầu kẹp dao (đúng như thư viện dao khai báo; không xét gì phía trên bầu kẹp dao). Khi có góc dẫn (lead) hoặc nghiêng bên, dao ngả khỏi phương hướng tâm, và một chuyển động trên bậc thấp vẫn có thể đưa các me cắt hoặc chuôi dao vào bậc cao bên cạnh. Chuyển động như vậy vẫn được cắt.
  - Khi không có góc dẫn (lead) và không nghiêng bên, một chuyển động được coi là của chính mức phía trên khi cả hai tâm cầu của nó đều nằm ngoài trụ của mức đó. Khi có góc dẫn hoặc nghiêng bên, tư thế dao phụ thuộc vào hướng di chuyển, nên một chuyển động chỉ được tính là của mức phía trên khi một mức phía trên đã thực hiện đúng chuyển động đó: cùng các điểm mũi dao và cùng các tư thế dao.
  - Lưới của phôi phải kín. Nếu không kín, việc chia chiều sâu cắt sẽ đọc hình trụ bao quanh phôi, và phần Notes cho biết điều đó.
  - Những gì các nguyên công phay trước đó trong cùng gá đặt đã cắt bỏ cũng là vùng không có phôi: một nguyên công gia công thô dạng xoay đến góc cố định (gia công 3+2), một nguyên công gia công thô trên trục quay hoặc một nguyên công gia công thô 3 trục, dùng dao phay ngón liền khối, dao phay bo góc hoặc dao phay cầu. Phần Notes cho biết đã đọc bao nhiêu nguyên công. Chỉ phần mà các dao đó chắc chắn đã cắt mới được tính, lùi vào trong đường chạy dao của chúng vài phần trăm milimét. Khi còn nghi ngờ, chuyển động đó vẫn được cắt.
  - Dao được đọc theo các thông số của nó (đường kính, bán kính góc, chiều dài me cắt), không theo hình dạng dao được vẽ.
  - Các chu trình gia công lỗ, tiện, dao gắn mảnh, các nguyên công đang bị tạm tắt, các thành viên của một thư mục mảng và các đường chạy dao có bù dao trong bộ điều khiển đều không được đọc. Nguyên công chưa được tạo cũng không được đọc. Việc chia chiều sâu cắt trong một thư mục mảng không đọc nguyên công nào trước đó.
  - Không có gì được đọc khi chương trình cho phép bộ điều khiển làm trơn hoặc pha trộn đường chạy dao: **Smoothing** đang bật trong các tùy chọn hậu xử lý của gá đặt đang hoạt động hoặc của chính gá đặt có chia chiều sâu cắt (bất kể nguyên công trước đó thuộc loại nào); Fanuc với điều khiển biên dạng AI (AI contour control); LinuxCNC với chế độ điều khiển đường chạy dao G64 P (mặc định của nó); Tormach PathPilot, Mach3, Mach4 và TinyG, vì phần đầu chương trình của chúng luôn ghi G64; một tệp script hậu xử lý, hoặc một bộ hậu xử lý không được nêu tên ở đây, hoặc một bản đã chỉnh sửa của bộ hậu xử lý đi kèm phần mềm. Để việc chia chiều sâu cắt đọc được các lần cắt trước, hãy dùng LinuxCNC với chế độ điều khiển đường chạy dao G61, hoặc một bộ hậu xử lý không ghi lệnh pha trộn nào.
  - Bộ hậu xử lý hoặc các tùy chọn hậu xử lý chỉ được chọn lúc bạn xuất chương trình (`cam.post` của một script, hoặc `--cps` và `--post-option` trên dòng lệnh) sẽ được kiểm tra vào lúc đó. Nếu chúng pha trộn đường chạy dao và việc chia chiều sâu cắt đã đọc các lần cắt trước, việc xuất bị từ chối và thông báo nêu tên nguyên công chia chiều sâu cắt đó. Hãy chọn bộ hậu xử lý đó và các tùy chọn đó cho gá đặt rồi tạo lại nguyên công chia chiều sâu cắt: khi đó nó sẽ cắt cả vùng không có phôi đó.
  - Không đọc bất cứ phần nào đã cắt trước một lần dò có đặt gốc tọa độ phôi: lần dò làm hệ tọa độ dịch chuyển. Lần dò đang bị tạm tắt thì không được xuất ra và không làm dịch chuyển gì.
  - Các giá trị bù chiều dài dao và bù mòn dao, cùng việc làm trơn mà bộ điều khiển áp dụng theo cài đặt riêng của nó, được coi là do người vận hành thiết lập, giống như với mọi nguyên công khác. Trên bộ điều khiển làm trơn theo mặc định (ví dụ Haas bật G187 theo mặc định, hoặc Fanuc có điều khiển biên dạng AI (AI contour control) được đặt bằng một tham số), hãy tắt chức năng đó, hoặc không dùng việc chia chiều sâu cắt sau các nguyên công trước đó.
  - Vùng không có phôi nằm sâu hơn mức mà các me cắt của dao cầu với tới được thì không bị bỏ qua.
  - Khi một nguyên công trước đó thay đổi, đổi vị trí trong chương trình hoặc bị tạm tắt, hoặc khi bộ hậu xử lý, các tùy chọn của nó hay **Smoothing** thay đổi, nguyên công chia chiều sâu cắt trở nên lỗi thời: hãy tạo lại nó.
  - Nếu các nguyên công trước đó không để lại gì để cắt, việc chia chiều sâu cắt được lập như thể chúng chưa cắt gì, và phần Notes cho biết điều đó.
- Khi cần, trụ nối và trụ an toàn được nâng lên để đầu cầu không chạm phôi. Phần Notes cho biết khi nào chúng được nâng.
- **Max passes** giới hạn số mức. Phôi cần nhiều mức hơn thì bị từ chối, không bao giờ được cắt với ít mức hơn. Chỉ có thể đặt nó khi có chia chiều sâu cắt: chuyển chiều sâu cắt về một lượt thì nó bị xóa.
- Phần Notes cho biết chiều sâu cắt, các mức và trụ của chúng, các chuyển động được bỏ qua ở từng mức, và mọi mức bị loại bỏ.
- Để trống thì cho ra cùng chương trình như trước, và tệp dự án không ghi các khóa này. Qua MCP, đặt `stepdown` và `max_passes` trong `params` của `add_operation` hoặc `edit_operation`.
- **Với kiểu nối xoắn ốc**, mỗi mức là toàn bộ đường xoắn ốc, được giữ bên ngoài trụ của mức đó, và dao không nhấc lên trong phạm vi một mức. Mức cuối cùng chính là đường xoắn ốc gia công tinh. Giữa hai mức, dao rời ra đến trụ an toàn, xoay đến góc mới rồi ăn dao dọc trục với tốc độ tiến dao ăn dao dọc trục.
  - Vùng không có phôi chỉ được bỏ qua trước lần cắt đầu tiên và sau lần cắt cuối cùng của một mức. Giữa hai thời điểm đó, dao vẫn ở dưới và chạy với tốc độ tiến dao khi cắt, kể cả ở nơi mức phía trên đã gia công xong nền. Phần Notes cho biết ở mỗi mức có bao nhiêu chuyển động, và bao nhiêu milimét, chạy với tốc độ tiến dao mà không còn phôi để cắt.
  - **Lift** bỏ qua được vùng không có phôi đó, nhưng nó lùi dao và ăn dao dọc trục ở mỗi khoảng trống. Trên chi tiết dạng thanh tròn trong phôi tròn, gần như hoặc hoàn toàn không có gì để bỏ qua, và đường xoắn ốc cho chương trình ngắn hơn. Trên tiết diện ô van hoặc mặt phẳng nằm trong phôi tròn, các mức sâu chỉ cắt một đoạn của mỗi vòng, còn đường xoắn ốc vẫn chạy dao quanh đoạn còn lại.
  - Mọi mức đều quay trục quay theo cùng một chiều, nên góc của trục đó cứ tăng dần từ mức này sang mức khác.
  - Ở nơi đường xoắn ốc lao xuống theo phương hướng tâm dọc một thành, chẳng hạn vào một rãnh vòng, mỗi mức lao sâu hơn mức phía trên tại cùng vị trí, và đầu cầu ở sâu hơn quét một góc rộng hơn. Tại đó, mặt bên của đầu cầu có thể gặp lượng phôi nhiều hơn một chiều sâu cắt, thành một dải mỏng dọc theo thành, còn phần lõi của nó gặp nhiều hơn một chút. Trên rãnh 3 mm cắt bằng dao phay cầu 2.5 mm với chiều sâu cắt 1 mm, chúng tôi đo được tới 1.06 mm ở lõi và 2.56 mm ở mặt bên với **Spiral**, và 1.13 mm cùng 2.68 mm với **Spiral lap**. Mỗi mức có lao xuống đều đưa ra một cảnh báo: nguyên công hiển thị **Review**, trang của nó và danh sách Issues nêu tên mức đó, và việc xuất chương trình không bị chặn. Cảnh báo chỉ đọc đường chạy dao, không đọc phôi bên cạnh đoạn lao xuống, nên nó mang tính thận trọng: nó có thể nêu tên một mức mà mặt bên vẫn nằm trong một chiều sâu cắt. Hãy dùng **Lift** ở nơi tải trọng đó đáng lưu ý: các lượt cắt của nó không lao xuống.
- Việc chia chiều sâu cắt cần có phôi của gá đặt. Chiều sâu cắt không lớn hơn 0, Max passes nhỏ hơn 1, hoặc có Max passes mà không chia chiều sâu cắt đều bị từ chối khi bạn áp dụng hoặc mở tệp.

**Hạn chế của việc chia chiều sâu cắt.**

- Các mức chỉ cắt dải gia công. Phôi nằm bên cạnh một dải không bao quanh toàn bộ chi tiết vẫn giữ nguyên chiều cao. Chuôi dao hoặc bầu kẹp dao ở một mức sâu có thể chạm vào thành đó. Khi đó Verify báo va chạm chuôi dao hoặc bầu kẹp dao và chặn việc xuất chương trình. Hãy dùng dải phủ hết phôi, dùng me cắt dài hơn, hoặc gia công thô phần còn lại trước.
- Chiều sâu cắt giới hạn độ sâu hướng tâm của mỗi mức. Trên một thành dốc ngang qua lượt cắt, dao cầu còn cắt cả theo phương ngang, như ở mọi lượt gia công tinh. Tải cắt không được kiểm tra.
- Góc dẫn (lead) hoặc nghiêng bên mà lượt gia công tinh không chứng minh được là an toàn sẽ bị từ chối ở mọi mức, và thông báo nêu đích danh nó.

**Link style.** **Lift**, mặc định, lùi dao sau mỗi lượt cắt về trụ nối rồi dịch ngang sang lượt kế. **Spiral** giữ dao trong vết cắt. Trên một dải kín vòng, khi cả hai cạnh đều là vòng kín, mỗi vòng có điểm đầu và điểm cuối gặp nhau trong phạm vi bước dịch dao ngang, dải là một đường xoắn ốc liên tục: nó vào ở cạnh thứ nhất, chỉ quay theo một chiều, tiến một bước dịch dao ngang sau mỗi vòng, và ra ở cạnh thứ hai. Không có đường ghép, không có đoạn nối và không có lần quay vòng theo đường dài, nên không còn dải mỏng nào chưa cắt tại đường ghép. Trên một cặp cạnh hở, **Spiral** đi xiên ngang qua bề mặt dải, mỗi vòng một bước dịch dao ngang; ở nơi bề mặt không chứng minh được việc băng qua đó là an toàn, bước nhảy của **Lift** được dùng thay tại đó. **Spiral lap** giữ kiểu chạy hết vòng rồi đi xiên đó, kể cả trên dải kín vòng. Khi dải quay trên trục quay C có hành trình bị giới hạn, cả hai kiểu xoắn ốc đều bị từ chối, và thông báo nêu đích danh kiểu đó: chúng không có đoạn nối lùi dao nào để tháo vòng quay của trục quay C. Ở đó hãy dùng **Lift**, hoặc dùng máy có trục C quay không giới hạn.

**Đoạn vào/ra dao tiếp tuyến.** Thẻ Lead in / Lead out có cùng kiểu đoạn vào dao và ra dao như Rotary Guided. Khi bật đoạn vào/ra dao, dao không còn ăn dao dọc trục thẳng xuống điểm đầu của mỗi lượt, cũng không nhấc thẳng lên khỏi điểm cuối của lượt, là những chỗ mà các vết đó sẽ còn lại trên dải đã gia công tinh. Dao đi vào theo một nửa đường tròn có bán kính đã khai báo, gặp lượt cắt trong khi đang di chuyển dọc theo lượt đó, và đi ra theo nửa đường tròn đối xứng. Đường tròn nằm trong mặt phẳng chứa lượt cắt và phương hướng tâm tính từ trục, và dao giữ nguyên tư thế trên suốt đường tròn: trục quay không quay trong đoạn vào/ra dao. Khi có góc nghiêng trước (lead) hoặc góc nghiêng sau (lag), hoặc có độ dịch ngang, đoạn vào/ra dao cũng giữ nguyên tư thế đó. Đoạn vào/ra dao được dùng ở mọi chỗ dao nhấc lên: vào lượt đầu tiên, giữa các lượt dùng đoạn nối **Lift**, giữa các dải, và ra khỏi lượt cuối cùng. Đoạn nối **Spiral** giữ dao trong vết cắt thì không có đoạn vào/ra dao: đường xoắn ốc có một đoạn vào dao để vào nó và một đoạn ra dao để rời nó. Ở chỗ đoạn nối **Spiral** phải chuyển sang bước nhảy **Lift**, bước nhảy đó có đoạn vào/ra dao. Mỗi đoạn vào/ra dao được kiểm tra trước khi ghi ra, giống như của Rotary Guided: nó phải nằm dưới bán kính lùi dao (hoặc bán kính an toàn), và không bộ phận nào của dao - đầu cầu, phần rãnh xoắn, chuôi dao và đầu kẹp dao, mỗi phần theo đường kính riêng và với đầu phẳng riêng của nó - được phép chạm vào chi tiết ở bất kỳ đâu dọc theo đoạn ăn dao dọc trục hoặc đoạn nhấc dao, nửa đường tròn, hoặc chuyển động xoay của dao đang nghiêng trong khoảng không. Các đoạn vào/ra dao được kiểm tra theo mô hình, không theo phôi. Đoạn vào/ra dao không đạt sẽ bị bỏ: lượt đó giữ nguyên đoạn ăn dao dọc trục hoặc đoạn nhấc dao, và phần ghi chú nêu tên lượt (lượt 3 của dải 1) cùng lý do. Ghi chú cuối cùng cho biết số đoạn vào/ra dao đã được ghi ra. Bán kính không lớn hơn 0 bị từ chối, thông báo nêu đích danh nó. Đoạn vào/ra dao hiện chưa thể kết hợp với **Stepdown** (chiều sâu cắt) hoặc **Stock to leave** (lượng dư) lớn hơn 0: mỗi trường hợp đều bị từ chối, thông báo nêu đích danh trường hợp đó ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), vì đoạn vào/ra dao của một mức chưa được kiểm tra theo phần phôi mà mức phía trên để lại, và đoạn vào/ra dao khi có lượng dư gia công chưa được kiểm chứng trọn vẹn qua cả nguyên công. Hãy tắt đoạn vào/ra dao cho các lượt đó.

**Các thông báo từ chối thường gặp:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow cần ít nhất một chuỗi dẫn hướng được chọn - hãy chọn một cạnh xoắn cho trọn một vòng, hoặc hai cạnh giới hạn dải); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (các dải giữa các chuỗi tiến theo hướng ngược nhau - hãy chọn các chuỗi dẫn hướng theo thứ tự dải dọc theo bề mặt); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow hiểu chiều cao an toàn là bán kính tính đến tâm cầu quanh trục đã khai báo - hãy tăng nó lên); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow cần dao phay cầu, dao phay ngón đầu phẳng hoặc dao phay góc R); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (chưa được chứng minh cho dao đầu phẳng hoặc dao góc R); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (một chuyển động xoay dao theo đường mà các chữ trục của bộ điều khiển không đi theo - hãy xoay chi tiết quanh X, hoặc dùng dao phay cầu) (dao đầu phẳng hoặc dao góc R trên chi tiết quay quanh Y, khi một lần xoay dao sẽ làm `B` quấn vòng qua 180 độ); "Rotary Flow: a stepdown needs the setup's stock ..." (chiều sâu cắt cần có phôi của gá đặt); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (cần N mức nhưng số lượt tối đa là M - hãy tăng số lượt tối đa hoặc chiều sâu cắt); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes giới hạn số mức của chiều sâu cắt - hãy đặt chiều sâu cắt, hoặc xóa max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (tại đây, một mức chiều sâu cắt không thể giữ đường xoắn ốc ở ngoài đáy của nó - đường cong cắt ngang trục quay; hãy dùng kiểu đoạn nối Lift, hoặc để trống chiều sâu cắt).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Các ví dụ**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Hình các lượt cắt chạy dọc theo chiều dài một thanh đã tiện, mỗi lượt uốn theo cạnh dẫn hướng được chọn điều khiển nó.](../../../operation-paths.svg#RotaryGuided)

**Dùng cho:** gia công tinh một chi tiết xoắn hoặc có rãnh xoắn trên trục quay 4 trục liên tục, chẳng hạn phôi mũi khoan xoắn, thanh xoắn hoặc trục vít có bước xoắn thay đổi, bằng các lượt chạy dọc theo chiều dài chi tiết. Mỗi lượt đi theo độ xoắn của các đường dẫn hướng được chọn, nên dao cắt dọc theo các rãnh xoắn, không cắt ngang qua chúng. Hãy chọn kiểu này khi các lượt thẳng của Rotary Parallel cắt ngang đường xoắn ở góc không thuận lợi, hoặc khi chiều xoắn đổi dọc theo chi tiết.

**Đối tượng chọn:** một hoặc nhiều chuỗi cạnh trên thẻ Geometry: các đường dẫn hướng. Đường dẫn hướng là một cạnh chạy dọc theo chi tiết, đi một chiều dọc theo trục, theo hướng mà các lượt cắt đi: cạnh rãnh xoắn, nếp gấp hoặc đường ghép dọc theo thanh. Không chọn vòng cạnh ở đầu hoặc vành cạnh chạy vòng tròn quanh chi tiết. Rotary Flow lấy những cạnh đó làm hai bên dải của nó, nhưng đường dẫn hướng không thể là loại cạnh đó: nó quay ngược lại dọc theo trục, và Rotary Guided từ chối nó, thông báo nêu đích danh nó. Dòng đầu tiên của nhóm Selection trên thẻ Geometry nói điều này, và chú giải khi rê chuột của dòng đó nêu quy tắc đầy đủ.

Các chuỗi có chung điểm đầu mút được nối thành một đường dẫn hướng, và thẻ Geometry đặt tên chúng là **Guide 1**, **Guide 2**, v.v.: Ctrl+click (Cmd+click trên macOS) thêm đoạn kế tiếp của một đường ghép. Bề mặt hoặc điểm bị từ chối. Đường ghép tiếp tuyến của mô hình STEP (nơi góc lượn gặp thành) chỉ chọn được khi mô hình có bảng bề mặt B-rep. Nếu đường ghép không sáng lên, hãy nhập lại mô hình.

**Các đường dẫn hướng chỉ lái đường chạy dao; chúng không giới hạn vùng gia công.** Khác với Rotary Flow, các đường dẫn hướng không đánh dấu mép của vùng. Các lượt cắt phủ toàn bộ chi tiết, trọn cả vòng tròn và từ đầu này đến đầu kia dọc theo trục. Giữa hai đường dẫn hướng, độ xoắn của mỗi lượt chuyển dần từ đường này sang đường kế tiếp. Để chỉ gia công một phần chiều dài, hãy khai báo **Axial window**.

- Mọi lượt đều chạy một chiều dọc theo trục và cắt theo cùng một kiểu phay thuận (hoặc phay nghịch). Giữa các lượt, dao nhấc lên đến bán kính lùi dao (hoặc bán kính an toàn) và quay về phía bắt đầu.
- Ở chỗ chiều xoắn thay đổi, các lượt cắt đi theo nó và trục quay A đảo chiều tại đó; phần ghi chú cho biết ở vị trí nào.
- Đường dẫn hướng quay ngược lại dọc theo trục (ví dụ vòng cạnh ở đầu) bị từ chối, thông báo nêu đích danh nó: một lượt cắt không thể đi theo nó từ đầu đến cuối. Đường dẫn hướng ngắn hơn một đường kính đầu cầu tính dọc theo trục (vành cạnh ở đầu vuông góc không trải dài chút nào theo trục) cũng bị từ chối. Cả hai thông báo từ chối đều cho biết nên chọn gì thay thế.

**Trục quay.** Giống như ở Rotary Flow: trục do chính nguyên công khai báo, nếu không thì trục quay của máy đi qua gốc tọa độ phôi, nếu không nữa thì trục được khớp theo mô hình. **Lateral shift** cần một trục được khai báo.

**Giữ cho đỉnh dao không tham gia cắt.** Cùng hàng thiết lập như ở [Rotary Flow](#rotary-flow), với **Tilt the tool** bị khóa: loại này chưa có nghiêng dao, và góc nghiêng trước hoặc nghiêng ngang do dự án khai báo sẽ bị từ chối khi tạo đường chạy dao (khi đó lựa chọn hiển thị là Tilt, với các hàng của nó được mở để có thể đặt về 0). **Shift the tool** mở **Lateral shift**.

**Không được chạm.** Trên thẻ Geometry, dưới **Boundary**, chọn **Pick protected**, chọn các bề mặt hoặc chuỗi cạnh mà dao phải tránh xa (bề mặt đã gia công tinh, bề mặt chuẩn, đầu được kẹp giữ), chọn **Done**, đặt **Clearance** rồi nhấn **Apply**. Lượt cắt nào sẽ đưa đầu cầu, phần rãnh xoắn hoặc chuôi dao đến gần đối tượng được bảo vệ hơn khoảng hở thì dừng lại trước đối tượng đó, lùi dao lên đến bán kính lùi dao, rồi bắt đầu lại phía sau nó. Phần ghi chú nêu tên từng đối tượng được bảo vệ và số đoạn đã dừng tại đó. Đoạn nối đi qua phía trên đối tượng cũng được kiểm tra: nếu bán kính lùi dao thấp đến mức đoạn nhấc dao, chuyển động ngang qua hoặc đoạn ăn dao dọc trục đến gần hơn khoảng hở, nguyên công bị từ chối với thông báo "raise the retract" (hãy nâng mức lùi dao); hãy tăng **Retract** (và **Clearance**) hoặc giảm khoảng hở. Sau đó, mọi chuyển động được kiểm tra theo các đối tượng được bảo vệ với toàn bộ dao, kể cả đầu kẹp dao; chuyển động nào vẫn còn quá gần sẽ bị từ chối, thông báo nêu đích danh nó, và không thể xuất qua bộ hậu xử lý. Trục quay và các đường dẫn hướng vẫn đọc toàn bộ mô hình. Khi có **Stock to leave**, dao giữ cách đối tượng được bảo vệ một khoảng bằng khoảng hở cộng với lượng dư, giống như ở các loại khác. Rotary Parallel hoạt động theo cùng cách đó.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Bán kính an toàn | 25 phía trên đỉnh phôi, được hiểu là bán kính tính đến tâm cầu quanh trục; nó hiển thị dưới dạng [hình trụ](#height-cylinders-of-the-rotary-kinds) |
| Chiều cao | Bán kính lùi dao | tắt: đoạn nối nằm ở bán kính an toàn |
| Số lượt chạy dao | Trục quay | theo máy |
| Số lượt chạy dao | Giữ đường cắt tránh xa mũi dao | Tắt; Shift the tool mở **Lateral shift** (0). Không thể chọn Tilt the tool: loại này chưa có nghiêng dao |
| Số lượt chạy dao | Lượng dư | 0: đầu cầu tì lên chi tiết mà chạy (như ở [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Số lượt chạy dao | Chiều sâu cắt (hướng tâm) | Một lượt: toàn bộ chiều sâu trong một mức (xem [Chiều sâu cắt trên Rotary Guided](#stepdown-on-rotary-guided)) |
| Số lượt chạy dao | Số lượt tối đa | Không giới hạn; hiển thị khi đã đặt chiều sâu cắt |
| Số lượt chạy dao | Bước dịch dao ngang | Tự động: theo quy luật nhấp nhô bề mặt; giá trị được khai báo là khoảng cách lớn nhất giữa tâm cầu của các lượt liền kề, tại mọi vị trí (các lượt cách nhau không đều) |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05: mức nhấp nhô cho phép giữa các lượt |
| Số lượt chạy dao | Cửa sổ dọc trục | tắt: toàn bộ chi tiết dọc theo trục; giá trị từ và đến tính bằng mm dọc theo trục, kể từ gốc tọa độ phôi |
| Lead in / Lead out (vào dao / ra dao) | Đoạn vào/ra dao tiếp tuyến | tắt: ăn dao hướng tâm vào mỗi lượt và nhấc dao theo phương hướng tâm khỏi lượt đó; bật: bán kính tính bằng mm (2 khi được kích hoạt) |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục / Phay thuận | 1200 / 300 / bật |

**Dao.** Dao phay cầu, dao phay ngón đầu phẳng hoặc dao phay bo góc (bull nose). Dao phay ngón đầu phẳng và dao phay bo góc đi theo các lượt của đầu cầu, mỗi điểm được dời ra ngoài theo phương hướng tâm của nó cho đến khi dao thực (bề mặt phẳng, vành hoặc góc của nó) tì lên chi tiết. Mọi chuyển động giữa hai điểm như vậy đều được kiểm tra với dao thực và được cắt thành các đoạn ngắn hơn ở những chỗ cần thiết. Ở chỗ một lượt đi ngang qua mặt phẳng trong khi trục quay được giữ yên, các đoạn nằm trên cùng một đường thẳng được nối lại, nên lượt đó vẫn là một chuyển động dài. Dao phay bo góc có chiều dài lưỡi cắt ngắn hơn bán kính góc của nó bị từ chối, thông báo nêu đích danh nó: bước kiểm tra không thể đọc được góc của loại dao như vậy trên một lượt có xoay.

> Chương trình dùng dao phay ngón đầu phẳng hoặc dao phay góc R **chưa thể xuất qua bộ hậu xử lý**. Phép kiểm tra phát hiện được lẹm dao của dao thực, nhưng không đo phần phôi mà dao để lại, nên việc xuất bị từ chối. Hãy dùng dao phay cầu cho chi tiết mà bạn muốn cắt.

Với dao phay ngón đầu phẳng hoặc dao phay góc R, nguyên công từ chối các mục sau và nêu đích danh mục đó:

- độ dịch ngang (lateral shift);
- có lượng dư để lại;
- chiều sâu cắt hoặc số lượt tối đa (max passes);
- đoạn dẫn dao tiếp tuyến;
- các mục **Do not touch**;
- phôi kéo dài quá một đầu của mô hình, trừ khi cửa sổ dọc trục dừng trước đầu đó một khoảng ít nhất bằng đường kính dao cộng dung sai;
- góc nghiêng dẫn (lead) hoặc góc nghiêng bên (bị từ chối với mọi loại dao ở kiểu nguyên công này).

Dao đứng theo đường bán kính kẻ từ trục. Nghiêng dẫn (lead) và nghiêng bên chưa dùng được ở kiểu nguyên công này; dự án có khai báo chúng sẽ bị từ chối, thông báo nêu đích danh chúng, và khi đó thẻ Passes hiển thị hai góc này để bạn có thể đặt chúng về 0.

**Tangential lead.** Khi bật đoạn dẫn dao, dao không còn ăn dao dọc trục thẳng xuống điểm đầu của mỗi lượt chạy dao, cũng không nhấc thẳng lên khỏi điểm cuối, là những chỗ mà vết dao sẽ còn lại trên bề mặt đã gia công tinh. Dao đi vào theo một nửa đường tròn có bán kính đã khai báo, nối vào lượt chạy dao theo đúng hướng chạy của lượt đó, và đi ra theo nửa đường tròn đối xứng. Đường tròn nằm trong mặt phẳng chứa lượt chạy dao và đường bán kính kẻ từ trục, nên nó đi lên rời khỏi chi tiết giống như đoạn ăn dao dọc trục, và dao giữ nguyên tư thế trong suốt đoạn đó: trục quay không quay trong khi chạy đoạn dẫn. Đoạn dẫn được dùng ở mọi chỗ dao nhấc lên: vào lượt chạy dao đầu tiên, giữa các lượt, ở chỗ khoảng trống chia một lượt ra, và ra khỏi lượt cuối cùng. Mỗi đoạn dẫn được kiểm tra trước khi ghi ra: nó phải nằm dưới bán kính rút dao (hoặc bán kính an toàn), và không phần nào của dao - đầu cầu, rãnh xoắn, chuôi dao và đầu kẹp dao, mỗi phần theo đường kính riêng và với đầu phẳng riêng của nó, được nới rộng về mọi phía thêm lượng dư nếu có (kể cả đầu phẳng) - được phép chạm vào chi tiết ở bất kỳ đâu dọc theo đoạn ăn dao dọc trục hoặc đoạn nhấc dao, nửa đường tròn, hay chuyển động xoay của dao đang nghiêng ở khoảng trống phía trên vật liệu. Các đoạn dẫn được kiểm tra so với mô hình, không phải so với phôi: đoạn dẫn đi vào một khe mà ở đó vẫn còn phôi sẽ chạy dao xuyên qua phần phôi đó, giống như đoạn ăn dao dọc trục. Đoạn dẫn không đạt sẽ bị bỏ: lượt đó giữ nguyên đoạn ăn dao dọc trục hoặc đoạn nhấc dao, và phần ghi chú nêu lượt đó cùng lý do. Ghi chú cuối cùng đếm số đoạn dẫn đã ghi ra. Bán kính không lớn hơn 0 sẽ bị từ chối, thông báo nêu đích danh nó.

<a id="stepdown-on-rotary-guided"></a>

### Chiều sâu cắt trong Rotary Guided

**Stepdown (radial)** trên thẻ Passes (mm, mặc định để trống) gia công thô chi tiết theo từng mức bằng chính các lượt chạy dao dẫn hướng dùng để gia công tinh nó. Các mức tuân theo quy luật của [Chiều sâu cắt trong Rotary Flow](#stepdown-on-rotary-flow):

- Mức đầu tiên giữ các lượt chạy dao ở bên ngoài một hình trụ nằm phía trong bán kính ngoài của phôi trong gá đặt một khoảng bằng một chiều sâu cắt; mỗi mức tiếp theo giữ chúng vào sâu thêm một chiều sâu cắt nữa. Mức cuối cùng chính là lượt gia công tinh, với **Stock to leave** của riêng nguyên công (hoặc nằm trên chi tiết khi giá trị đó là 0). Vì vậy không mức nào cắt sâu hơn một chiều sâu cắt bên dưới mức phía trên nó, đo theo phương hướng tâm.
- **Bỏ qua chỗ không có vật liệu.** Đoạn nào của lượt chạy dao nằm ngoài phôi, hoặc đã được mức phía trên cắt rồi, thì không chạy với tốc độ tiến dao. Mỗi lượt được cắt theo các đoạn có cắt vào phôi. Giữa hai đoạn, dao rút dao theo đường bán kính ra đến hình trụ nối, xoay phôi đến góc mới và ăn dao theo đường bán kính tiếp theo, giống như giữa hai lượt. Mức không cắt gì sẽ bị bỏ, và phần ghi chú cho biết điều đó. Phiên bản này coi phôi là hình trụ bao quanh phôi của gá đặt, không phải phần phôi mà các nguyên công trước đã lấy đi.
- Mỗi mức được kiểm tra so với chi tiết đã nới rộng thêm lượng dư, và toàn bộ chương trình được kiểm tra lại với đầu cầu thật so với chi tiết. Verify lấy phôi đi theo từng chuyển động, nên chuôi dao và đầu kẹp dao ở mỗi mức được kiểm tra so với phần phôi mà các mức trước đó để lại.
- **Do not touch** có tác dụng ở mọi mức giống như ở lượt gia công tinh: mỗi mức dừng trước đối tượng được bảo vệ và chạy tiếp sau đối tượng đó, và mọi đoạn nối cũng như mọi chỗ chuyển giữa các mức đều được kiểm tra so với các đối tượng này. Mức mà các đối tượng được bảo vệ không để lại gì để cắt sẽ bị bỏ, và phần ghi chú cho biết điều đó.
- Khi cần, trụ nối và trụ an toàn được nâng lên để đầu cầu không chạm phôi. Phần Notes cho biết khi nào chúng được nâng.
- **Max passes** giới hạn số mức. Phôi cần nhiều mức hơn thì bị từ chối, không bao giờ được cắt với ít mức hơn. Chỉ có thể đặt nó khi có chia chiều sâu cắt: chuyển chiều sâu cắt về một lượt thì nó bị xóa.
- Phần Notes cho biết chiều sâu cắt, các mức và hình trụ của chúng, cùng mọi mức bị bỏ.
- Để trống thì cho ra cùng chương trình như trước, và tệp dự án không ghi các khóa này. Qua MCP, đặt `stepdown` và `max_passes` trong `params` của `add_operation` hoặc `edit_operation`.
- Chiều sâu cắt cần có phôi của gá đặt và đầu cầu cắt được ở tâm: mỗi đoạn được vào bằng một lần ăn dao theo đường bán kính, vào phần phôi mà mức phía trên để lại. **Lateral shift** dùng được cùng với chiều sâu cắt; nghiêng dẫn (lead) và nghiêng bên vẫn bị từ chối ở kiểu nguyên công này, dù có hay không có chiều sâu cắt.
- Chiều sâu cắt khi **Tangential lead** đang bật sẽ bị từ chối, thông báo nêu đích danh nó. Đoạn dẫn được kiểm tra so với chi tiết, không phải so với phần phôi mà các mức phía trên để lại, và cung của nó chạy vượt quá điểm đầu của đoạn: ở bên ngoài đầu chi tiết, đó là phôi mà chưa mức nào cắt. Hãy tắt đoạn dẫn cho các mức gia công thô; lượt gia công tinh không có chiều sâu cắt thì có thể giữ đoạn dẫn. Chiều sâu cắt không lớn hơn 0, Max passes nhỏ hơn 1, hoặc Max passes mà không có chiều sâu cắt sẽ bị từ chối khi bạn áp dụng hoặc mở tệp.

**Các thông báo từ chối thường gặp:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided gia công các chuỗi cạnh đã chọn - hãy chọn chúng trong phần Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (cần dao phay cầu, dao phay ngón đầu phẳng hoặc dao phay góc R); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (dao phay góc R có chiều dài lưỡi cắt ngắn hơn bán kính góc - hãy dùng dao có rãnh xoắn phủ hết phần góc); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (lượng dư chưa được chứng minh cho dao đầu phẳng hoặc dao phay góc R); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (chuỗi dẫn hướng quay ngược lại dọc trục - hãy chọn cạnh chạy dọc chi tiết theo hướng lượt chạy dao, không phải vòng ở đầu hay vành mép); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (chuỗi dẫn hướng ngắn hơn một đường kính đầu cầu dọc trục - hãy chọn đường dẫn hướng dài hơn); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (hai chuỗi dẫn hướng mâu thuẫn tại một vị trí dọc trục - hãy chọn các đường dẫn hướng theo cùng một rãnh, hoặc ở các vị trí khác nhau); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (đầu cầu sẽ vượt qua trục quay - hãy dùng đầu cầu nhỏ hơn); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (độ dịch ngang cần khai báo trục quay); "Rotary Guided: a stepdown needs the setup's stock ..." (chiều sâu cắt cần phôi của gá đặt); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (mỗi đoạn được vào bằng ăn dao theo bán kính, mà đầu cầu này không cắt được ở tâm); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (mỗi mức chỉ được chứng minh so với phôi còn lại dọc theo đường bán kính ăn dao - hãy tắt đoạn dẫn tiếp tuyến, hoặc để trống chiều sâu cắt); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (số mức cần thiết nhiều hơn max passes - hãy tăng max passes hoặc chiều sâu cắt); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes giới hạn số mức của chiều sâu cắt - hãy đặt chiều sâu cắt, hoặc xóa max_passes). Trên máy có hành trình trục quay bị giới hạn, lượt chạy dao quay quá hành trình sẽ bị từ chối, và việc xuất post bị chặn, thông báo nêu đích danh nguyên nhân.

## Gia công thô đa trục

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Hình chiếu các mức gia công thô với trục dao nghiêng ở gần thành.](../../../operation-paths.svg#MultiAxisRough)

**Dùng cho:** gia công thô theo từng mức của nguyên công phay hốc 3D Pocket, giống hệt từng chuyển động, với trục chính được đặt tư thế nghiêng ở nơi thành hoặc góc cần đến, và thẳng đứng ở nơi đáy không đòi hỏi. Hãy chọn nó thay cho 3D Pocket khi ở tư thế thẳng đứng, chuôi dao hoặc đầu kẹp dao sẽ chạm vào một thành sâu.

**Chọn:** không có; nó gia công thô quanh toàn bộ mô hình. Giống như [phay hốc 3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) trên toàn mô hình, nó dọn vật liệu ra tới đường bao của phôi, kể cả phôi ở xa đường bao bóng, và kéo dài qua các miệng rãnh khuyết hở mà không để lại gờ rộng bằng bán kính dao. Các chi tiết khác vẫn được bảo vệ bằng cùng các phép kiểm tra đó.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Chiều sâu cắt | 5 |
| Số lượt chạy dao | Bước dịch dao ngang / Lượng dư | 3 / 0 |
| Số lượt chạy dao | Chiến lược | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Số lượt chạy dao | Góc dẫn / nghiêng ngang / nghiêng tối đa | 0 / 0 / 90 |
| Số lượt chạy dao | Tránh va chạm chuôi dao | tắt |
| Số lượt chạy dao | Dung sai | 0.05 (giới hạn sai số khi verify) |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Ăn dao dọc trục |

Các trường hợp từ chối của nó giống của phay hốc 3D Pocket, cộng thêm các phép kiểm tra tư thế ở trên.

<a id="multi-axis-deburr"></a>

## Phá ba via đa trục

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Mặt cắt của dao vát mép nghiêng vào chỗ bẻ cạnh, với một mặt bên nằm trên mặt phẳng vát mép.](../../../operation-paths.svg#MultiAxisDeburr)

**Dùng cho:** việc bẻ cạnh của [Phá ba via](@/guide/operations/operations-3d.md#deburr) nhưng với trục dao nghiêng vào từng chỗ bẻ cạnh. Một mặt bên của hình côn nằm trên mặt phẳng vát mép, nên những cạnh mà hình côn thẳng đứng không với tới được cũng được bẻ cạnh giống như vậy.

**Chọn:** không có; giống như Phá ba via, nó tự tìm các cạnh lộ ra của mô hình, với cùng bộ lọc cạnh và kích thước bẻ cạnh. Phôi phải chính là mô hình nguồn. Gá đặt có thể chứa các chi tiết khác. Mỗi chuyển động được kiểm tra so với chúng ở độ nghiêng riêng của nó, và cả trong khi độ nghiêng thay đổi. Dao không tự lái tránh chi tiết khác: đường chạy dao đi vào một chi tiết như vậy vẫn được tạo ra, nhưng verify đánh dấu nó và post từ chối nó. Phép kiểm tra đó chạy lại khi xuất post, nên chi tiết mà bạn thêm hoặc di chuyển sau này cũng được phát hiện.

Một vòng cạnh khép kín quay về phía dao, chẳng hạn miệng của một cửa sổ hoặc vành của một hốc, được cắt trọn một vòng liền mạch. Tại mỗi góc, dao đổi hướng ở nơi hai đường mũi dao của hai cạnh gặp nhau (đường ghép mòi), không phải tại đỉnh, nhờ vậy góc và cả hai đầu của mỗi cạnh thẳng đều được vát cạnh.

**Dụng cụ cắt:** dao vát mép. Loại dao khác bị từ chối ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (phá ba via đa trục đặt mặt bên của côn lên cạnh vát - cần dao vát mép, ...)).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Bề rộng vát cạnh | 0.5 |
| Hình học | Góc cạnh tối thiểu | 40 |
| Hình học | Cạnh không với tới được | Skip with note (hoặc Refuse) |
| Số lượt chạy dao | Chế độ trục | Nghiêng 5 trục (hoặc trục quay 4 trục, A quanh X) |
| Số lượt chạy dao | Góc dẫn / góc trễ / nghiêng tối đa | 0 / 0 / 30 |
| Số lượt chạy dao | Bảo vệ chuôi dao và bầu kẹp dao | Luôn bật |

Giới hạn nghiêng, góc dẫn và góc trễ đều chỉ được từ 0 đến 85 độ, và cho phép giá trị 0. Giá trị nằm ngoài khoảng này bị từ chối kèm tên trường, khoảng cho phép và giá trị, ví dụ "max_tilt_deg must be from 0 to 85 degrees (got 86)". Độ lệch nghiêng, tức hiệu giữa góc dẫn và góc trễ, nếu vượt giới hạn nghiêng thì bị từ chối kèm ba giá trị. MCP `list_operation_types` nêu khoảng giá trị của ba trường này.

**Tầm với.** Ở đây, độ nghiêng tối đa được đo từ tư thế tự nhiên của cạnh, và góc dẫn trừ góc trễ phải nằm trong giới hạn đó. Cạnh không có tư thế nào thông thoáng trong giới hạn nghiêng tối đa là ngoài tầm với: **Skip with note** bỏ qua cạnh đó và vát các cạnh còn lại, **Refuse** dừng nguyên công. Côn, chuôi dao và bầu kẹp dao được kiểm tra với chi tiết ở mọi tư thế. Khi có cạnh lộ ra nhưng không tư thế nào với tới được bất kỳ cạnh nào trong số đó, nguyên công bị từ chối với thông báo "no pose reaches the picked edges" (hoặc các cạnh lộ ra bên trong cửa sổ đã lập trình). Thông báo cho biết độ nghiêng tối đa, số đoạn nằm ngoài giới hạn đó và số đoạn bị chuôi dao, bầu kẹp dao hoặc côn cản, mỗi loại kèm vị trí đầu tiên. Hãy tăng **Max tilt**, dùng Axis5, dùng dao vươn dài hơn khỏi bầu kẹp dao, hoặc vát các cạnh đó trong một gá đặt khác.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
