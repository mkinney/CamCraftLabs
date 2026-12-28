+++
title = "Chi tiết 4 trục đầu tiên của bạn"
description = "Cắt bốn mặt phẳng và một rãnh ngang trên một thanh tròn bằng Tormach 770MX và microARC 4, mỗi lần một bề mặt ở góc xoay cố định (3+1)."
weight = 6
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Hướng dẫn này làm một chi tiết nhỏ từ đầu đến cuối trên máy **Tormach 770MX** với bàn xoay **microARC 4**: một thanh tròn có một mặt phẳng trên mỗi bề mặt trong bốn bề mặt và một rãnh ngang trên một trong số đó. Công việc này là gia công *ở góc xoay cố định*, còn gọi là 3+1: trục quay A xoay thanh đến một góc rồi dừng, sau đó chạy một đường cắt 3 trục thông thường. Trục quay A không bao giờ quay trong khi cắt.

Bạn cần tệp mô tả máy `tormach-770mx-microarc4.mch` và bộ hậu xử lý `tormach.cps`. Cả hai đều được cung cấp kèm CamCraft, dưới dạng máy `Tormach 770MX + microARC 4` và bộ hậu xử lý `Tormach PathPilot`.

Các tệp đi kèm trong kho mã nguồn:

- `examples/first-4axis-part.camproj`: dự án đã hoàn chỉnh.
- `examples/models/first-4axis-part.obj`: mô hình của chi tiết đã hoàn thiện.
- `examples/first-4axis-part.nc`: chương trình do dự án xuất ra. Mỗi đoạn trích mã G trên trang này đều được sao chép từ tệp này.

Mở dự án trong ứng dụng bằng **Open**, hoặc xuất chương trình từ [dòng lệnh](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Gia công 4 trục liên tục, trong đó A quay trong khi cắt, là một công việc khác và không được hướng dẫn ở đây. `tormach.cps` xuất được chương trình cho công việc đó. Bốn bài thử chuyển động viết tay trong trình mô phỏng PathPilot xác nhận hành vi của bộ điều khiển. Chương trình liên tục đã xuất ra vẫn cần được chạy mô phỏng và kiểm tra trên phần cứng. Xem [Chương trình 4 trục liên tục đầu tiên của bạn](@/guide/getting-started/first-continuous-4axis-part.md), [Gia công 4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md) và [Những gì bộ hậu xử lý từ chối](#what-the-post-refuses) bên dưới.

Bài hướng dẫn này đặt mâm cặp ở phía bên trái của bàn máy. Đối với bàn xoay ở phía bên phải, xem [Bàn xoay ở phía bên phải của bàn máy](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Chi tiết và cách kẹp giữ

Phôi là một thanh tròn nhôm 6061 đường kính 3/4 in, dài tối thiểu 2.5 in. Kẹp nó trong mâm cặp microARC 4 sao cho 1.5 in nhô ra ngoài chấu kẹp. Mỗi đường cắt đều nông, nên lần chạy đầu tiên có rủi ro thấp.

| Nguyên công | Góc xoay | Công cụ | Cắt |
|---|---|---|---|
| Mặt phẳng A-90 | `G0 A-90` | T1, dao phay ngón đầu phẳng 1/4 in | Một mặt phẳng thấp hơn mặt ngoài của thanh 0.020 in |
| Mặt phẳng A0 | `G0 A0` | T1 | Một mặt phẳng thấp hơn mặt ngoài 0.015 in trên bề mặt phía trên |
| Mặt phẳng A90 | `G0 A90` | T1 | Một mặt phẳng thấp hơn mặt ngoài 0.018 in, đối diện A-90 |
| Mặt phẳng A180 | `G0 A180` | T1 | Một mặt phẳng thấp hơn mặt ngoài 0.021 in, đối diện A0 |
| Rãnh ngang A0 | `G0 A0` | T2, dao phay ngón đầu phẳng 1/8 in | Một rãnh rộng 1/8 in cắt ngang mặt phẳng phía trên, cách đầu tự do 1/2 in, thấp hơn mặt ngoài của thanh 0.030 in |

Rãnh ngang đánh dấu bề mặt hướng lên trên khi ở A0.

Mỗi mặt phẳng có hai đầu tròn vì dao 1/4 in tạo ra nó trong một lượt chạy dao dọc theo thanh. Trên đường tâm của một mặt phẳng, mỗi đầu vươn ra 0.125 in ngoài khoảng chạy của tâm dao. Mô hình `first-4axis-part.obj` có bao gồm các đầu tròn này.

CamCraft không tạo một lần gá đặt cho mỗi góc. Một lần gá đặt chứa cả năm nguyên công, và mỗi nguyên công mang góc xoay riêng của nó. Xem [Gia công ở góc xoay cố định](@/guide/multi-axis/indexed.md) để biết các quy tắc làm cơ sở cho trang này.

## Máy, bộ hậu xử lý và đơn vị

1. **Lắp máy.** Trong bảng duyệt dự án (browser) của CamCraft, nhấp vào hàng **Machine**. Trong danh sách **Library**, chọn `Tormach 770MX + microARC 4`. Máy được lắp ngay lập tức. Tệp mô tả máy khai báo một trục quay tên A quay quanh X, không có giới hạn hành trình (PathPilot coi A là trục quay liên tục, không có giới hạn mềm). Tệp này cũng khai báo `nose_to_axis` 10.6 (inch, từ đầu trục chính đến đường tâm A khi ở đỉnh hành trình Z). Phép [kiểm tra khoảng quét khi xoay](@/guide/multi-axis/checks.md) sử dụng con số đó.
2. **Chọn bộ hậu xử lý.** Trong bảng duyệt dự án (browser) của CamCraft, nhấp vào hàng **Post** và chọn `Tormach PathPilot` trong danh sách.
3. **Đặt đơn vị.** Trên cùng trang đó, trong hàng **Program units**, chọn **Inches**. Đơn vị của tài liệu cũng là đơn vị của chương trình được xuất ra, vì vậy chương trình này bắt đầu bằng `G20`.

## Mô hình, phôi và gốc tọa độ phôi

1. **Nhập mô hình.** Chọn **File** > **Import model…** và chọn `examples/models/first-4axis-part.obj`. Tệp OBJ không có đơn vị và CamCraft đọc các số trong tệp là milimét. Trang phôi (Stock) hiển thị kích thước mô hình: 1.5 x 0.75 x 0.75 in. Đường tâm dọc của thanh là trục X. Đầu tự do nằm tại X 0 và đường tâm dọc này đi qua Y 0, Z 0.
2. **Khớp phôi.** Mở menu của nhóm **Setup** (nhấp vào tên nhóm bên dưới các nút) và chọn {{ <icon name="tree-stock" /> }} **Stock**. Chọn **Box** và **Around the model**, rồi đặt **Add sides**, **Add top** và **Add bottom** bằng 0. Mỗi giá trị được áp dụng khi bạn rời ô của nó. Phôi lúc này là khối hộp vừa chứa thanh tròn: **Length (X)** 1.5, **Width (Y)** 0.75 và **Height (Z)** 0.75, với (trong **Position and rotation**) **X center** -0.75, **Y center** 0 và **Z bottom** -0.375. Phôi dạng Cylinder luôn đứng dọc theo Z, nên nó không thể là một thanh nằm dọc theo X. Khối hộp tiếp xúc với thanh trên bốn bề mặt mà công việc này cắt.
3. **Kiểm tra gốc tọa độ phôi.** Nhấp {{ <icon name="tree-wcs" /> }} **Origin**. Giữ **X origin**, **Y origin** và **Z origin** bằng 0. Khi đó gốc tọa độ phôi G54 nằm ở đầu tự do của thanh, trên đường tâm A.

Gốc tọa độ phôi phải nằm trên đường tâm A. `tormach.cps` ghi mỗi đường cắt ở góc xoay cố định theo hệ tọa độ của chi tiết đã xoay, và điều đó chỉ đúng khi G54 Y0 và Z0 nằm trên đường mà chi tiết quay quanh. Trên máy:

- Đặt G54 X0 tại mặt đầu ở đầu tự do của thanh.
- Đặt G54 Y0 trên đường tâm: rà hai mặt bên của thanh và lấy điểm giữa.
- Đặt G54 Z0 trên đường tâm: chạm vào đỉnh thanh rồi trừ đi bán kính, 0.375 in. Z0 là tâm của thanh, không phải đỉnh của nó.
- Vạch một đường trên đỉnh thanh khi ở A0. Rãnh ngang phải cắt đúng đường đó.

## Công cụ

Nhấp {{ <icon name="tools" /> }} **Tools**, rồi **New...** và **New tool…**. Trình chỉnh sửa mở ra với một dao phay ngón. Tạo hai dao:

| Trường | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Lượng chạy dao (in/min) | 15 | 8 |

T1 là dao phay ngón đầu phẳng 1/4 in. Đầu phẳng của nó tạo mỗi mặt phẳng nông trong một lượt chạy dao. T2 là dao phay ngón đầu phẳng 1/8 in. Đường kính của nó bằng chiều rộng rãnh ngang. Giữ nguyên các tên đã lưu `EM 1/4` và `EM 1/8` trong bảng trên.

Chọn **Add tool** cho từng dao. Các dao được xuất thành T1 và T2, theo thứ tự trong danh sách. Nếu bảng dao của máy bạn dùng các số khác, hãy đặt **Tool number** trên mỗi dao (0 sẽ lấy số chưa dùng tiếp theo). Xem [Dao và thư viện dao](@/guide/set-up/tools.md).

## Năm nguyên công

Mỗi nguyên công là một {{ <icon name="op-slot" /> }} **Slot** từ nhóm **2D** trên ribbon: một lượt chạy dao thẳng giữa hai điểm được nhập. Với mỗi hàng trong các bảng bên dưới:

1. Thêm một **Slot**. Đặt **Tool** cho nó, và giữ **Source** là Stock (phôi).
2. Nhấp **Rename**, nhập tên và chọn **Apply name**.
3. Trên thẻ **Geometry**, nhập hai đầu mút trong mục **Manual** (**A X**, **A Y**, **B X**, **B Y**) và **Slot width**.
4. Trên thẻ **Heights**, đặt ba chiều cao và **Stepdown**. Với mỗi chiều cao, đặt **From** là **Top of stock** (đỉnh phôi) và nhập **Offset**.
5. Trên thẻ **Heights**, đánh dấu **Tilted plane (3+2)** cho bề mặt gia công ở góc xoay cố định và nhập **Tool axis A** cùng **Tool axis B**. Giữ **Plane origin X**, **Plane origin Y** và **Plane origin Z** bằng 0: khi đó gốc tọa độ của mặt phẳng nằm trên đường tâm A. Mặt phẳng tại A0 và rãnh ngang không cần nghiêng.
6. Trên thẻ **Feeds**, nhập **Feed** và **Plunge feed**.
7. Nhấp {{ <icon name="act-generate" /> }} **Generate**.

Góc xoay của từng nguyên công:

| Nguyên công | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Mặt phẳng A-90 | EM 1/4 | bật | -90 | 0 |
| Mặt phẳng A0 | EM 1/4 | tắt | | |
| Mặt phẳng A90 | EM 1/4 | bật | 90 | 0 |
| Mặt phẳng A180 | EM 1/4 | bật | 0 | 180 |
| Rãnh ngang A0 | EM 1/8 | tắt | | |

Đường cắt của từng nguyên công (inch):

| Nguyên công | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Mặt phẳng A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Mặt phẳng A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Mặt phẳng A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Mặt phẳng A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Rãnh ngang A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Giữ các thiết lập khác ở giá trị mặc định. Một nguyên công mới có **Coolant** đặt là Flood, nên chương trình ghi `M8`.

Ba điều sau giải thích các con số này:

- **Đỉnh phôi như nhau trên mọi bề mặt.** Nguyên công nghiêng đo các chiều cao của nó dọc theo trục dao, tính từ gốc tọa độ của mặt phẳng. Gốc tọa độ của mặt phẳng nằm trên đường tâm A và hộp phôi được đặt đối xứng quanh nó, nên đỉnh phôi cách đường tâm 0.375 in trên cả bốn bề mặt. Mỗi mặt phay phẳng dùng một độ lệch đáy khác nhau.
- **Hai đầu rãnh được nhập trong mặt phẳng nghiêng.** Với A-90, A90 và A 0 B 180, trục X của mặt phẳng là trục X của máy, chạy dọc theo thanh. Dùng khoảng X của bề mặt đó, với Y đặt bằng không ở cả hai đầu.
- **Bề mặt đối diện với mặt trên là A 0, B 180.** Trang này chỉ chấp nhận **Tool axis A** từ -90 đến 90; góc nằm ngoài `-90..90` bị từ chối, thông báo nêu đích danh góc đó và chỉ sang A 0, B 180. Hãy nhập A 0 và B 180 cho bề mặt đó. Phần kiểm tra máy và bộ hậu xử lý đọc tư thế này là A180.

Nguyên công nghiêng nhận hình học được nhập bằng số hoặc cả một mô hình. Nó từ chối bề mặt hoặc cạnh được chọn: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (mặt phẳng nghiêng chưa thể xoay phân độ cho phần được chọn; hãy chọn cả mô hình). Đó là lý do chi tiết này dùng các rãnh được nhập bằng số.

<a id="check-it"></a>

## Kiểm tra

Nhấp {{ <icon name="act-show-paths" /> }} **Paths** và xem từng đường chạy dao: một lượt chạy dọc theo mỗi bề mặt trong bốn bề mặt, và một lượt chạy ngang qua mặt trên.

Khi bạn hậu xử lý, CamCraft chạy các bước kiểm tra sau trên chương trình phân độ:

- **Kiểm tra máy.** Mỗi góc A phải nằm trong hành trình mà tệp mô tả máy khai báo.
- **Vùng quay khi phân độ.** Trước mỗi lần xoay phân độ, chương trình nâng Z lên đỉnh hành trình. Bước kiểm tra bảo đảm rằng mũi dao nằm ngoài bán kính mà phôi và chi tiết quét qua khi A quay, với khoảng dư 5 mm. Nó dùng `nose_to_axis` của tệp mô tả máy. Nó không biết mâm cặp của bạn hay chấu kẹp của mâm cặp. Nó cũng cần biết G54 nằm ở đâu so với đường tâm A. Nhấp vào hàng **Machine** của gá đặt và đánh dấu chọn **This setup states its WCS origin from the rotary pivot**. X, Y và Z ban đầu bằng 0: trong công việc này G54 Y0 Z0 nằm trên đường tâm A, nên hãy giữ nguyên. Nếu không có khai báo này, việc hậu xử lý bị từ chối (`rotary pivot not stated`).
- **Chuôi dao và bầu kẹp dao.** Chuôi dao và bầu kẹp dao của dao được đối chiếu với phôi và chi tiết dọc theo các chuyển động nghiêng.

Phần hiển thị phôi có thể cho thấy vật liệu được dao nghiêng lấy đi. Kết luận kiểm tra phôi không đánh giá chương trình nghiêng. Hình ảnh từ {{ <icon name="act-simulate" /> }} **Simulate** không phải là kiểm tra lẹm dao. **Deviate** và kết quả hậu xử lý báo rằng phôi chưa được đánh giá. Kết quả hậu xử lý ghi:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Đây là thông báo rằng phôi chưa được đánh giá. Nó không có nghĩa là đã đạt. Chương trình vẫn được xuất. Việc kiểm chứng cho chi tiết này là trình mô phỏng PathPilot và một lần chạy dao không cắt vào phôi, trình bày bên dưới. Xem [Kiểm tra](@/guide/multi-axis/checks.md).

## Hậu xử lý chương trình

Nhấp {{ <icon name="act-post" /> }} **Post** và lưu `first-4axis-part.nc`. Dòng trạng thái báo năm nguyên công và lặp lại cảnh báo "did not judge" (chưa đánh giá). Để có chú thích cho từng dòng lệnh, trước tiên hãy đánh dấu chọn **Explain G-code (add a comment to each block)** trên trang Post.

Chương trình bắt đầu theo đơn vị inch, đổi sang T1 và thực hiện lần xoay phân độ đầu tiên:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Đọc theo thứ tự sau:

- **Xoay phân độ.** `G53 G0 Z0` nâng Z lên đỉnh hành trình. Sau đó `G0 A-90` quay bàn, nằm riêng một dòng. Không có từ lệnh A nào trên chuyển động cắt.
- **Hai ghi chú** trước lần xoay phân độ đầu tiên cho người vận hành biết G54 phải nằm ở đâu, và cho biết chương trình không ghi mã kẹp (khóa) trục quay nào. MicroARC 4 không có cơ cấu kẹp (khóa) trục quay.
- **Đường cắt.** Sau khi xoay phân độ, Z là khoảng cách tính từ đường tâm. Tại A-90, tâm dao đi từ X-0.9 đến X-0.4 ở Z0.355. Lớp bề mặt ngoài của thanh ở Z0.375 là đỉnh phôi.
- Trục chính vẫn chạy. Bốn mặt phay phẳng dùng T1 ở 6000 rpm. Giữa các mặt này, chương trình không ghi `M5`, không ghi `S6000 M3` mới và không ghi `M9`. Chỉ có lần xoay phân độ nâng Z lên đỉnh hành trình.

Mỗi lần xoay phân độ đưa bề mặt tương ứng về phía dao. So sánh các điểm đầu cuối theo X và chiều cao Z trong hai dòng `G1` của mỗi mặt phay phẳng. Y luôn bằng không vì mỗi lượt chạy dao đi dọc giữa bề mặt của nó. Tư thế A 0, B 180 được xuất thành A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Rãnh ngang đổi sang T2. Việc thay dao bắt đầu bằng `G30`, và một lệnh `G30` không có từ lệnh trục toạ độ sẽ đưa mọi trục toạ độ về vị trí G30 đã lưu, kể cả A. Vì vậy nguyên công ghi lại góc phân độ của nó sau khi thay dao:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Rãnh được cắt xuống theo từng bước 0.010 in đến Z0.345, và chương trình kết thúc với Z ở đỉnh hành trình. Cuối chương trình không ghi `G30` và không có chuyển động A nào. Nguyên công cuối cùng ở A0, nên bàn vẫn ở A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Kiểm chứng trong trình mô phỏng PathPilot

Phần mô phỏng phôi của CamCraft không đánh giá chương trình này, vì vậy hãy chạy nó trong trình mô phỏng PathPilot trước khi chạy trên máy. PathPilot HUB của Tormach có trình mô phỏng 770MX.

1. Khởi động trình mô phỏng 770MX. Trong phần cài đặt của PathPilot, chọn microARC 4 làm trục quay thứ 4. Tài liệu microARC 4 của Tormach hướng dẫn các bước.
2. Nhập T1 và T2 vào bảng dao, mỗi dao kèm một chiều dài.
3. Đặt G54 sao cho chương trình có đủ chỗ: Z0 là tâm của thanh, và các đường cắt nằm ở khoảng Z0.36.
4. Nạp `first-4axis-part.nc` và chạy.

Kiểm tra các điểm sau:

- Chương trình nạp không có lỗi và chạy đến `M30`.
- Có năm dòng xoay phân độ, theo thứ tự sau: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` là dòng đứng trước mỗi lần xoay phân độ, và Z ở đỉnh hành trình khi A quay.
- A chỉ quay trên dòng riêng của nó. Vị trí A không thay đổi trong chuyển động `G1`.
- Ở mỗi góc A, mặt phay phẳng đúng theo khoảng X và chiều cao Z của bề mặt đó.

## Trên máy

Trình mô phỏng không cho thấy mâm cặp của bạn, chiều dài các dao của bạn hay chiều quay của bàn máy bạn. Thực hiện các bước sau theo đúng thứ tự:

1. **Kiểm tra chiều quay của A.** Trong MDI, khi dao đã ở cách xa an toàn, chạy `G0 A90` từ A0. Mặt bên của thanh đang hướng về phía bạn (mặt trước) phải quay lên trên. Nếu mặt sau quay lên, hãy dừng lại: chiều quay bị ngược so với bộ hậu xử lý này. Không chạy chương trình.
2. **Kiểm tra đai ốc ống kẹp so với mâm cặp.** Mặt phay phẳng A90 vươn xa nhất về phía mâm cặp. Tâm dao của nó tới X-1 ở Z0.357. Kiểm tra khoảng hở của đai ốc tại vị trí đó khi thanh nhô ra khỏi chấu kẹp 1.5 in.
3. **Kiểm tra vùng quay ở đỉnh Z.** Jog Z lên đỉnh (`G53 G0 Z0`) và bảo đảm rằng mũi dao và đai ốc không chạm thanh, mâm cặp và chấu kẹp trong suốt một vòng quay trọn của A. Bước kiểm tra vùng quay khi phân độ chỉ biết phôi và chi tiết.
4. **Nắm rõ vị trí G30 của bạn.** Mỗi lần thay dao đều đi đến vị trí G30 đã lưu, và A có thể quay tại đó. Giữ Z của G30 đã lưu ở đỉnh hành trình, và bảo đảm rằng dao không chạm chi tiết tại góc A đã lưu.
5. **Trước hết hãy chạy dao không cắt vào phôi.** Dời Z của G54 lên 1 in và chạy chương trình với mức điều chỉnh lượng chạy dao (feed override) và mức điều chỉnh chạy dao nhanh (rapid override) đều thấp, ở chế độ từng dòng lệnh (single block). Theo dõi từng dòng `G0 A`.
6. **Cắt.** Sau đó đưa Z của G54 về lại và cắt chi tiết. Luôn để tay trên nút tạm dừng lượng chạy dao (feed hold). Tại X-0.68 in, đo được 0.712 in giữa hai mặt phay phẳng A-90 và A90. Tại X-0.35 in, đo được 0.714 in giữa hai mặt phay phẳng A0 và A180.

<a id="what-the-post-refuses"></a>

## Những gì bộ hậu xử lý từ chối

`tormach.cps` xoay phân độ A giữa các nguyên công. Nó cũng xuất được nguyên công quay A trong khi cắt (4 trục liên tục, ví dụ Rotary Parallel): A tiếp tục đếm vượt quá 360, và các chuyển động làm quay A chạy ở `G93`. Nó từ chối các trường hợp sau, thông báo nêu đích danh trường hợp đó, và không ghi tệp nào:

| Trường hợp | Thông báo từ chối có chứa |
|---|---|
| A thay đổi bên trong một nguyên công, nhưng tệp mô tả máy không khai báo tốc độ quay của A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A cứ quay theo một chiều vượt quá hành trình của A (A tiếp tục đếm cộng dồn, PathPilot không quay vòng giá trị này về) | `A counts on through 360` |
| Độ nghiêng mà trục A quay quanh X không thể tạo ra (nghiêng theo B hoặc C) | `the A axis about X cannot reach it` |
| Góc A nằm ngoài hành trình trong tệp mô tả máy | `is beyond the A axis travel` |
| Cung tròn trong một nguyên công phân độ | `arc on an indexed A` ... `the indexed frame posts lines only` |

Đầu ra 4 trục liên tục cho microARC 4 được hỗ trợ. Bốn bài thử chuyển động viết tay trong trình mô phỏng PathPilot xác nhận cách hoạt động của bộ điều khiển. Chương trình liên tục do bộ hậu xử lý xuất ra vẫn cần được chạy trong trình mô phỏng và kiểm tra trên phần cứng. Hãy chạy chậm chương trình liên tục mà không cắt vào phôi trước khi dùng nó để cắt.

Các giới hạn khác của gia công phân độ hiện nay:

- Nguyên công khoan (Drill) không nhận độ nghiêng, nên lỗ trên bề mặt bên không phải là một chu trình khoan. Xem [Gia công phân độ](@/guide/multi-axis/indexed.md).
- Phần mô phỏng phôi không đánh giá chương trình nghiêng (xem ở trên).

## Hình ảnh cần bổ sung

Đã có thể chụp giao diện người dùng ở chế độ không màn hình (headless). Các hình minh họa sau của hướng dẫn vẫn cần được chụp và kiểm tra:

- Thanh, hộp phôi và gốc tọa độ phôi trên đường tâm A.
- Thẻ Heights với **Tilted plane (3+2)** được đánh dấu chọn cho Flat A90.
- Năm đường chạy dao khi bật **Paths**.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
