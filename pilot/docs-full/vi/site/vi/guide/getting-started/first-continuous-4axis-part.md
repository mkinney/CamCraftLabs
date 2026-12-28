+++
title = "Chương trình 4 trục liên tục đầu tiên của bạn"
description = "Thiết lập, hậu xử lý và chạy thử không cắt vào phôi một chương trình Rotary Parallel trên Tormach 770MX và microARC 4, với trục quay A quay trong các chuyển động chạy theo lượng chạy dao."
weight = 7
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Hướng dẫn này thực hiện một công việc nhỏ từ đầu đến cuối trên máy **Tormach 770MX** có bàn xoay **microARC 4**: một lượt chạy dao Rotary Parallel dọc theo một thanh tròn. Đây là gia công 4 trục *liên tục*: trục quay A quay ngay trong nguyên công, và ở một số chuyển động theo lượng chạy dao, nó quay đồng thời với X, Y và Z. Đối với gia công *phân độ*, trong đó A dừng lại trước mỗi lần cắt, xem [Chi tiết 4 trục đầu tiên của bạn](@/guide/getting-started/first-4axis-part.md).

**Hãy chạy thử chương trình này trên không (không cắt vào phôi) trước khi dùng nó để cắt một thanh.** Hướng dẫn thực hiện một lần chạy trong trình mô phỏng PathPilot và một lần chạy không cắt vào phôi, không có thanh trong mâm cặp, rồi sau đó mới cắt. Hai lần chạy đó chứng minh điều mà một chương trình liên tục phải chứng minh trước tiên: bộ điều khiển đọc các từ lệnh A, các tốc độ tiến dao `G93` và lệnh trở về `G94` đúng như bộ hậu xử lý đã ghi.

Thanh kéo dài quá mô hình vào đến chấu kẹp của mâm cặp. Vì vậy Rotary Parallel chừa lại, không gia công mặt đầu phía mâm cặp của mô hình: một lượt chạy dao đi xuống mặt đầu đó sẽ là một đường cắt xuyên qua thanh. Xem [Mặt đầu phía mâm cặp](#the-chuck-side-end-face).

Phần xuất chuyển động liên tục của `tormach.cps` được viết dựa trên bốn chuyển động thử trong trình mô phỏng PathPilot. Chưa có chương trình hoàn chỉnh nào được chạy trong trình mô phỏng hay trên máy.

Bạn cần tệp mô tả máy `tormach-770mx-microarc4.mch` và bộ hậu xử lý `tormach.cps`. Cả hai đều được cung cấp kèm CamCraft, dưới dạng máy `Tormach 770MX + microARC 4` và bộ hậu xử lý `Tormach PathPilot`.

Các tệp đi kèm trong kho mã nguồn:

- `examples/first-continuous-4axis-part.camproj`: dự án đã hoàn thành.
- `examples/models/first-continuous-4axis-part.obj`: mô hình.
- `examples/first-continuous-4axis-part.nc`: chương trình mà dự án xuất ra qua bộ hậu xử lý. Mỗi đoạn trích mã G trên trang này đều được sao chép từ tệp này.

Mở dự án trong ứng dụng bằng **Open**, hoặc xuất chương trình từ [dòng lệnh](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Bài hướng dẫn này đặt mâm cặp ở phía bên trái của bàn máy. Đối với bàn xoay ở phía bên phải, xem [Bàn xoay ở phía bên phải của bàn máy](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Công việc và cách kẹp thanh

Phôi là một thanh tròn 3/4 in trong mâm cặp của microARC 4, với 2 in nhô ra khỏi chấu kẹp. Mô hình là một hình trụ trơn, đường kính 0.680 in và dài 1.25 in, ở đầu tự do của thanh. Một nguyên công, gồm một lượt chạy dao Rotary Parallel bằng dao phay cầu (loại dao phay ngón) 1/8 in, gia công tinh mô hình.

![Hình chiếu cạnh và hình chiếu đầu của thanh trong mâm cặp: G54 X0 ở mặt đầu tự do, Y0 và Z0 trên đường tâm A, và mô hình được vẽ bằng đường bao nét đứt.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Trục của thanh là trục toạ độ X, vì microARC 4 quay quanh X. Gốc tọa độ phôi G54 nằm ở đầu tự do của thanh, trên đường tâm A.

## Máy, bộ hậu xử lý và đơn vị

1. **Lắp máy.** Trong cây dự án của ứng dụng (browser), nhấp vào hàng **Machine**. Trong danh sách **Library**, chọn `Tormach 770MX + microARC 4`.
2. **Chọn bộ hậu xử lý.** Trong bảng duyệt dự án (browser) của CamCraft, nhấp vào hàng **Post** và chọn `Tormach PathPilot` trong danh sách.
3. **Đặt đơn vị.** Trên cùng trang đó, ở hàng **Program units**, chọn **Inches**. Chương trình này bắt đầu bằng `G20`.

Tệp mô tả máy khai báo bốn điều về trục quay A. Hãy so sánh từng điều với máy của bạn trước khi tin cậy một chương trình:

| Trong tệp mô tả máy | Giá trị | Thành phần sử dụng |
|---|---|---|
| Trục quay A quay quanh X | `axis` 1, 0, 0 | Trục mà nguyên công khớp được phải nằm trên đường này. Chữ cái địa chỉ được xuất ra là A. |
| Hành trình A | Không khai báo | Tệp đi kèm phần mềm cho phép số đếm góc A liên tục. Nó không cung cấp giới hạn vị trí A nào cho phép kiểm tra máy hay cho bộ hậu xử lý. |
| `nose_to_axis` | 10.6 (inch) | [Phép kiểm tra khoảng quay khi phân độ](@/guide/multi-axis/checks.md). Đây là khoảng cách theo catalogue từ đầu trục chính đến đường tâm A khi Z ở vị trí cao nhất. |
| A `max_normal_speed` | 360 (độ mỗi phút) | Bộ hậu xử lý giữ mỗi chuyển động quay của A không vượt quá tốc độ này. Tệp mô tả máy không có tốc độ A sẽ bị từ chối. |

Tốc độ A 360 độ mỗi phút là tốc độ mà trình mô phỏng PathPilot đã chạy trong các chuyển động thử. Đó không phải là số liệu của Tormach. Hành trình A không được khai báo cả trong tệp đi kèm phần mềm lẫn trong dự án ví dụ này. Điều này không xác minh các thiết lập của PathPilot hay dây cáp và đồ gá của máy. Nếu máy của bạn có giá trị khác, hãy sửa một bản sao của tệp mô tả máy: xem [Các loại máy](@/guide/check-and-post/machines.md).

## Mô hình, phôi và gốc tọa độ phôi

1. **Nhập mô hình.** Chọn **File** > **Import model…** và chọn `examples/models/first-continuous-4axis-part.obj`. Tệp OBJ không có đơn vị và CamCraft đọc các số trong đó là milimét. Trục của mô hình là trục X. Đầu tự do của nó ở X 0 và trục này đi qua Y 0, Z 0.
2. **Đặt phôi.** Mở menu của nhóm **Setup** (nhấp vào tên nhóm bên dưới các nút) và chọn {{ <icon name="tree-stock" /> }} **Stock**. Chọn **Box** và **Fixed size**. Nhập **Length (X)** 2, **Width (Y)** 0.75 và **Height (Z)** 0.75, sau đó, trong **Position and rotation**, **X center** -1, **Y center** 0 và **Z bottom** -0.375. Mỗi giá trị được áp dụng khi bạn rời ô của nó. Khối hộp này là đoạn thanh 2 in nhô ra khỏi chấu kẹp. Phôi dạng Cylinder luôn đứng dọc theo Z, nên nó không thể là một thanh nằm dọc theo X.
3. **Kiểm tra gốc tọa độ phôi.** Nhấp {{ <icon name="tree-wcs" /> }} **Origin**. Giữ **X origin**, **Y origin** và **Z origin** (các giá trị gốc tọa độ) ở 0.

Bạn không khai báo cho CamCraft bàn xoay nằm ở đâu. Một nguyên công dùng trục quay sẽ khớp trục tròn xoay (đường tâm của khối tròn xoay) từ mô hình, và trục tròn xoay đó phải nằm trên đường của trục quay A của máy. Sau đó bộ hậu xử lý quay từng điểm quanh gốc tọa độ phôi. Vì vậy G54 Y0 và Z0 phải nằm trên đường mà bàn xoay quay quanh. Trên máy:

- Đặt G54 X0 tại mặt đầu ở đầu tự do của thanh.
- Tìm đường tâm A theo Y: dùng đồng hồ so rà hai bên của một thanh tròn trong mâm cặp và lấy điểm giữa. Đặt G54 Y0 tại đó.
- Tìm đường tâm A theo Z: chạm vào đỉnh thanh và trừ đi bán kính của nó, 0.375 in. Đặt G54 Z0 tại đó. Z0 là tâm của thanh, không phải đỉnh thanh.
- Kiểm tra lại: quay A đi 180 độ và rà thanh bằng đồng hồ so một lần nữa. Nếu hai số đọc khác nhau thì thanh bị đảo trong mâm cặp, và một nửa độ chênh lệch là sai số của đường tâm bạn đã đặt.
- Đặt A về 0 tại vị trí bạn muốn. Công việc này không có đặc điểm nào đòi hỏi một góc cụ thể, nhưng chuyển động A đầu tiên của chương trình là tuyệt đối.

## Dao

Dùng dao phay cầu (loại dao phay ngón) 1/8 in. Đầu bo tròn của nó đi theo các điểm tiếp xúc hướng tâm của lượt chạy dao. Rotary Parallel cũng lập được đường chạy dao với dao phay ngón đầu phẳng hoặc dao phay góc R, nhưng chương trình như vậy chưa thể xuất qua bộ hậu xử lý: lượng phôi mà nó để lại chưa được đo. Đối với chi tiết mà bạn muốn cắt, hãy dùng dao phay cầu.

Nhấp {{ <icon name="tools" /> }} **Tools**, rồi **New...** và **New tool…**. Đặt **Type** thành **Ball nose** và nhập các giá trị sau:

| Trường | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Lượng chạy dao (in/min) | 8 |

Chọn **Add tool**. Tốc độ quay và các tốc độ tiến dao trong dự án này là số liệu của ví dụ. Chúng không phải là khuyến nghị cho máy, dao hay vật liệu của bạn.

Rãnh xoắn dài hơn bán kính của thanh, 0.375 in, vì dao đi xuống mặt đầu tự do đến đường tâm A. Xem [Kiểm tra chương trình](#check-it).

## Nguyên công

Thêm một nguyên công {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** từ nhóm **Multi-axis** trên ribbon. Đặt **Tool** của nó thành `BN 1/8`, tức dao phay cầu (loại dao phay ngón), và đặt **Source** là mô hình `first-continuous-4axis-part`. Nhấp **Rename**, nhập `Journal` và chọn **Apply name**. Sau đó đặt các giá trị sau:

| Thẻ | Thiết lập | Giá trị |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (tắt **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | bật |

Nhấp {{ <icon name="act-generate" /> }} **Generate**.

Các điểm sau giải thích những con số trên:

- **Chiều cao an toàn (clearance) là một bán kính.** Rotary Parallel đọc **Clearance Z** là khoảng cách tính từ trục của thanh. 0.875 in là vị trí cách 1/2 in bên ngoài bề mặt ngoài của thanh. Dao lùi ra đến bán kính này trước khi A quay giữa hai lượt chạy dao.
- **Mức trên và mức dưới bao trọn cả thanh.** **Bottom Z** là điểm thấp nhất mà dao chạm vào thanh ở tư thế thanh đang nằm. Ở -0.375, các lượt chạy dao đi trọn một vòng tròn quanh thanh. Nếu Bottom Z nằm phía trên đường tâm của thanh thì đường cắt chỉ giới hạn trong cung phía trên của thanh.
- **Dung sai và bước dịch dao ngang đều thô.** Chúng giữ cho chương trình ngắn (2871 dòng) để chạy lần đầu. Chúng không cho bề mặt tốt.

Các điểm sau phân biệt những nguyên công liên tục khác:

- **Rotary Contour** cắt các vòng quanh một thanh đứng theo trục của nó. Nó từ chối thanh nằm dọc theo X và chỉ bạn sang Rotary Parallel.
- **Rotary Offset** gia công thô theo các vòng tròn quanh thanh. Mỗi mức có cắt cần hai vòng quay của A. Tệp mô tả máy đi kèm phần mềm hiện cho phép số đếm góc A liên tục, nên việc từ chối do hành trình -360..360 trước đây không còn áp dụng. Hướng dẫn này dùng Rotary Parallel cho lượt gia công tinh. Ở đây chưa xác lập được lần chạy máy nào với Rotary Offset.
- Không có nguyên công nào quấn một bản vẽ (chữ hoặc một mảng rãnh) quanh hình trụ. Xem [4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kiểm tra

Nhấp {{ <icon name="act-show-paths" /> }} **Paths** và xem đường chạy dao. Hình bên dưới thể hiện từng chuyển động của chương trình đã xuất qua bộ hậu xử lý, với X chạy dọc theo thanh và góc A hướng lên phía trên trang.

![Từng chuyển động của chương trình, được trải phẳng: các lượt chạy dao theo lượng chạy dao đi dọc thanh ở một góc A, quay A ngang qua mặt đầu tự do, rồi chạy về ở một góc khác, với các chuyển động chạy nhanh ở đầu phía mâm cặp.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Các chuyển động theo lượng chạy dao tạo thành những lượt chạy dao dọc theo thanh. Mỗi lượt chạy dọc thanh ở một góc A. Ở đầu tự do, nó đi quá đầu của mô hình, quay A ngang qua mặt đầu, rồi chạy về ở một góc khác. Ở đầu phía mâm cặp, dao dừng tại X-1.25, lùi ra đến bán kính an toàn, quay A tại đó bằng các chuyển động chạy nhanh theo từng bước nhỏ, rồi đi vào trở lại.

**Mặt đầu tự do.** Ở đầu tự do, các lượt chạy dao đi quá mô hình 1/16 in (bán kính dao), và tại đó dao đi xuống mặt đầu đến đường tâm A: chương trình có các chuyển động theo lượng chạy dao tại X0.0625 với Z nhỏ hơn 0. Chỗ này là khoảng không, không có vật liệu, vì phôi kết thúc ở X0.

<a id="the-chuck-side-end-face"></a>

### Mặt đầu phía mâm cặp

Ở đầu phía mâm cặp, phôi còn kéo dài thêm 3/4 in quá mô hình, vào trong các chấu kẹp. Một lượt chạy dao đi xuống mặt đầu đó sẽ tạo thành một rãnh rộng 1/8 in từ lớp vỏ ngoài của thanh vào đến tâm, và chi tiết sẽ rời khỏi thanh. Rotary Parallel đọc phôi và chừa lại mặt đầu đó. Chương trình không có chuyển động ăn dao nào (ở tốc độ tiến dao) vượt quá X-1.25, và tại X-1.25 dao giữ ở bán kính của mô hình. Nguyên công nêu điều này trong một ghi chú, tính bằng milimét:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Quy tắc như sau. Ở nơi phôi kéo dài quá một đầu của mô hình hơn một đường kính dao, tâm của đầu cầu không đi quá đầu đó của mô hình. Một nửa đầu cầu đi quá đầu đó, và tại đó nó không cắt sâu hơn bề mặt của mô hình. Ở nơi phôi kết thúc cùng với mô hình, hoặc kéo dài thêm không quá một đường kính dao, mặt đầu được cắt đến đường tâm như ở đầu tự do.

Nguyên công có một ghi chú thứ hai. Ghi chú này cho biết các lượt chạy dao đi trọn một vòng tròn quanh thanh, nên máy phải quay chi tiết hết một vòng A đầy đủ:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft chỉ biết phôi mà bạn thiết lập. Hãy đặt chiều dài phôi bằng đoạn thanh nhô ra khỏi các chấu kẹp. Nếu phôi kết thúc ở nơi mô hình kết thúc, CamCraft coi chỗ đó là khoảng trống và chương trình sẽ cắt đứt thanh.

Khi bạn chạy hậu xử lý, CamCraft cũng thực hiện các kiểm tra sau:

- **Kiểm tra máy.** Nếu tệp mô tả máy có nêu hành trình của A, mỗi góc A phải nằm trong hành trình đó. Tệp đi kèm và ví dụ này không nêu hành trình A, nên kiểm tra này không đưa ra giới hạn vị trí nào cho A.
- **Kiểm tra hướng tâm.** Dao được kiểm tra lẹm dao so với mô hình khi nguyên công được tạo.

Phần hiển thị phôi có thể cho thấy việc bóc tách vật liệu trong khi chi tiết quay. Kết luận về phôi không đánh giá chương trình dùng trục quay. Hình ảnh từ {{ <icon name="act-simulate" /> }} **Simulate** không phải là kiểm tra lẹm dao. **Deviate** và kết quả hậu xử lý báo rằng phôi chưa được đánh giá. Kết quả hậu xử lý bắt đầu bằng:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Đây là thông báo rằng phôi chưa được đánh giá. Nó không có nghĩa là đạt. Chương trình vẫn được hậu xử lý. Xem [Các kiểm tra](@/guide/multi-axis/checks.md).

## Hậu xử lý chương trình

Nhấp {{ <icon name="act-post" /> }} **Post** và lưu `first-continuous-4axis-part.nc`. Chương trình bắt đầu giống như một chương trình phân độ: Z đi lên đỉnh hành trình, và A đi đến góc đầu tiên của nó trên một dòng riêng.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Sau chuyển động A đầu tiên, Z là khoảng cách tính từ đường tâm A. Lượt chạy dao đầu tiên ở Z0.3399, là bán kính của mô hình. Chuyển động không quay A là một chuyển động `G94` thông thường: từ F của nó tính bằng inch trên phút.

### Chuyển động quay A cùng với X, Y và Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Bộ hậu xử lý ghi `G93` ở chuyển động ăn dao (tốc độ tiến dao) đầu tiên quay A cùng với X, Y hoặc Z. `G93` là tốc độ tiến dao theo nghịch đảo thời gian: từ F không phải là vận tốc. Nó bằng 1 chia cho thời gian của chuyển động tính bằng phút, và mỗi dòng `G93` có từ F riêng.

- `F7.347` là 1/7.347 phút, khoảng 8.2 giây, cho một chuyển động dài 1.089 in. Đó chính là tốc độ tiến dao 8 in/min của nguyên công.
- Chuyển động ngắn có từ F lớn. `F812.641` là một chuyển động dài 0.07 giây. Từ F lớn trong `G93` không có nghĩa là tốc độ cao.

Bộ hậu xử lý dùng `G93` vì cách trình mô phỏng PathPilot đã xử lý chế độ còn lại. Trong `G94`, `G1 X4 A180 F20` mất 12 giây: bộ điều khiển chỉ áp dụng F cho khoảng cách X, Y, Z, còn A đi theo trong cùng khoảng thời gian đó (kết quả đọc Hub 2). Khi đó, một chuyển động có khoảng cách X, Y, Z nhỏ và góc quay A lớn sẽ làm A chạy nhanh đến mức mà khoảng cách ngắn cho phép. Với `G93`, bộ hậu xử lý nêu rõ thời gian của mỗi chuyển động. Trình mô phỏng đã chấp nhận `G93` và chạy `G93 G1 X4 A180 F5` trong 12 giây, tức là 1/5 phút (kết quả đọc Hub 3).

### Giới hạn tốc độ quay A, và chuyển động chỉ quay A

Bộ hậu xử lý cho mỗi chuyển động thời gian dài hơn trong hai thời gian: thời gian để dao đi dọc đường chạy dao của nó ở tốc độ tiến dao của nguyên công, và thời gian để A quay ở tốc độ quay A trong tệp mô tả máy. Cận chiều dài đường chạy dao bao gồm quỹ đạo cong tương đối so với chi tiết giữa các từ XYZ và A đã làm tròn. Việc làm tròn khiến chuyển động chậm hơn, không nhanh hơn.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Các chuyển động này nằm trên mặt đầu tự do, nơi đường chạy dao ngắn và góc quay A lớn. Tốc độ quay A quyết định thời gian: từ A186.086 đến A183.75 là 2.336 độ, và 2.336 x 154.109 là 360 độ trên phút.
- `G94` nằm trên một dòng riêng trước chuyển động không phải là chuyển động ăn dao (tốc độ tiến dao) `G93`.
- `G1 A182.334 F360` chỉ quay A. Nó vẫn ở `G94`, và từ F của nó tính bằng độ trên phút: trong trình mô phỏng, `G1 A180 F360` mất 30 giây (kết quả đọc Hub 4).
- `G93` nằm trên chuyển động tiếp theo có quay A cùng với X, Y hoặc Z.

### A tiếp tục đếm dồn

Cũng đoạn trích này đi qua 180 độ: A182.334, A180, A178.582. Bộ hậu xử lý không ghi A-177.666 cho góc trước 180. Trong trình mô phỏng, từ A350, chuyển động `G1 A10 F360` đã quay A ngược lại qua 340 độ và dừng ở 10 (kết quả đọc Hub 1): PathPilot đọc A như một số độ thuần túy. Nó không quay vòng về lại ở 360 và không đi theo đường ngắn. Vì vậy, mỗi từ A là góc gần nhất với từ trước đó, và số đếm tiếp tục vượt quá 180 và quá 360.

![Từ A của mỗi dòng trong chương trình: nó nằm trong khoảng -85.741 đến 265.687 độ; tỷ lệ của biểu đồ không phải là giới hạn của máy, và các dòng ở chế độ G93 được đánh dấu bên dưới.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Trong chương trình này, A nằm trong khoảng -85.741 đến 265.687 độ. Chương trình quay quá một giới hạn trong tệp mô tả máy tùy chỉnh sẽ bị từ chối. Tệp đi kèm không có giới hạn A nào như vậy. Bộ hậu xử lý không ghi lệnh quay gỡ về (unwind) bên trong một nguyên công.

### Kết thúc nguyên công

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` trở lại trước lần chạy dao nhanh cuối cùng, nên không nguyên công nào kết thúc ở `G93`. Chương trình kết thúc với Z ở đỉnh hành trình và A ở góc cuối cùng của nó, 265.686. Nguyên công tiếp theo của một chương trình dài hơn sẽ nâng Z và nêu A đầu tiên của riêng nó trong khoảng -180 đến 180.

<a id="what-the-post-refuses"></a>

## Những gì bộ hậu xử lý từ chối

`tormach.cps` từ chối các trường hợp sau, nêu rõ tên trường hợp trong thông báo, và không ghi tệp nào:

| Trường hợp | Thông báo từ chối có chứa |
|---|---|
| A thay đổi bên trong một nguyên công, nhưng tệp mô tả máy không khai báo tốc độ quay của A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A quay vượt quá hành trình A nêu trong tệp mô tả máy tùy chỉnh | `A counts on through 360 (PathPilot does not roll A over)` |
| Một cung tròn, một chu trình đóng gói hoặc một chuyển động dò mà sẽ làm quay A | `the post writes a turning A on straight G0 / G1 moves only` |
| Chuyển động quay A từ một điểm bắt đầu mà bộ hậu xử lý không biết | `its path and time cannot be judged` |
| Chuyển động quay A và không thể chia đủ nhỏ để giữ đúng trên đường chạy dao của nó | `still bows` |
| Độ nghiêng mà trục A quay quanh X không thể tạo ra (nghiêng theo B hoặc C) | `the A axis about X cannot reach it` |

Hàng áp chót nói về đường chạy dao giữa hai điểm. Máy di chuyển X, Y và Z theo đường thẳng trong khi A quay, nên dao không đi thẳng ngang qua chi tiết. Bộ hậu xử lý chia mỗi chuyển động như vậy thành các chuyển động ngắn hơn cho đến khi sai số nhỏ hơn 0.0002 in. Đó là lý do chương trình có nhiều dòng `G93` ngắn.

Việc từ chối không phải là lỗi trong dự án của bạn. Nó cho biết bộ hậu xử lý không thể ghi một chương trình an toàn cho trường hợp đó. Xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

## Kiểm chứng trong trình mô phỏng PathPilot

Hãy chạy chương trình trong trình mô phỏng PathPilot trước khi chạy trên máy. PathPilot HUB của Tormach có trình mô phỏng 770MX.

1. Khởi động trình mô phỏng 770MX. Trong phần cài đặt của PathPilot, bật trục quay thứ 4. Bốn chuyển động thử đã được chạy với PathPilot v2.14.4 và loại trục thứ 4 là `4" 4th Axis`. Tài liệu microARC 4 của Tormach hướng dẫn các bước cho máy.
2. Nhập T1 vào bảng dao, kèm theo chiều dài.
3. Đặt G54 sao cho chương trình có đủ chỗ: Z0 là đường tâm A, và dao đi từ Z0.875 xuống thấp hơn Z0 một chút.
4. Nạp `first-continuous-4axis-part.nc` và chạy.

Kiểm tra các điểm sau. Để báo cáo kết quả, hãy mở một issue mới kèm theo phiên bản CamCraft và PathPilot, chương trình đã dùng, và những gì bạn quan sát được:

- Chương trình nạp không báo lỗi ở dòng `G93` hay `G94` nào, và chạy đến `M30`.
- Tại dòng 2686, vị trí A là 180. Trên các dòng trước đó, A là 183.75 và 182.334. Trên các dòng tiếp theo, nó giảm xuống 178.582 và 176.25. Nó không đi qua 0.
- Vị trí A nằm trong khoảng -85.741 đến 265.687.
- Dòng 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, mất khoảng 8 giây.
- Sau chương trình, bộ điều khiển ở `G94`.

## Trên máy: chạy từng dòng lệnh, rồi chạy thử trên không, không cắt phôi

Trình mô phỏng không cho thấy mâm cặp, chiều dài dao hay chiều quay của bàn xoay (trục A) của bạn. Thiết lập gốc tọa độ phôi khi thanh đang kẹp trong mâm cặp, như trên. Sau đó tháo thanh ra, và thực hiện các bước sau theo đúng thứ tự.

1. **Kiểm tra chiều quay A.** Chỉ cho bước này, gá một thanh hoặc một kim chỉ vào mâm cặp. Trong MDI, với dao cách xa an toàn, chạy `G0 A90` từ A0. Mặt đang hướng về phía bạn (mặt trước) phải quay lên trên. Nếu mặt sau quay lên, hãy dừng lại: chiều quay bị đảo ngược đối với bộ hậu xử lý này. Không chạy chương trình.
2. **Để trống mâm cặp.** Chương trình đi đến X-1.25, còn chấu kẹp ở X-2. Bảo đảm rằng đai ốc ống kẹp không chạm thân mâm cặp và chấu kẹp tại vị trí X đó khi dao ở bán kính của thanh phôi.
3. **Nắm rõ vị trí G30 của máy.** Khi thay dao, máy đi đến vị trí G30 đã lưu, và trục A có thể quay tại đó. Giữ Z của vị trí G30 đã lưu ở đỉnh hành trình.
4. **Chạy đoạn đầu ở chế độ từng khối lệnh (single block).** Đặt mức chỉnh (override) của tốc độ tiến dao và chạy dao nhanh ở mức thấp. Chạy từng bước qua các dòng đến dòng `G93` đầu tiên (dòng 255). Quan sát rằng `G53 G0 Z0` nâng Z lên trước `G0 A44.604`, và mỗi lần chạy dao nhanh giữa hai lượt đều ở Z0.875.
5. **Chạy không cắt (air cut) toàn bộ chương trình.** Để trống mâm cặp và giữ các mức chỉnh (override) ở mức thấp, tay đặt sẵn trên nút tạm dừng tiến dao (feed hold) để có thể dừng tốc độ tiến dao. Quan sát vị trí trục A đi qua 180 ở gần dòng 2686 mà không bị nhảy.
6. **Chỉ cắt sau khi đã chạy không cắt đạt yêu cầu.** Nếu một bước ở trên không diễn ra đúng như mô tả, hãy dừng lại: không lắp thanh phôi vào mâm cặp để chạy chương trình này.

Nếu mọi bước đều diễn ra như mô tả, máy của bạn đọc được trục A liên tục, `G93` và `G94` đúng như bộ hậu xử lý ghi ra. Vui lòng ghi lại phiên bản PathPilot và kết quả trong một issue mới, kèm phiên bản CamCraft và chương trình đã dùng.

## Trước khi bạn cắt thanh phôi

Chương trình chừa lại mặt đầu ở phía mâm cặp, nên không cắt đứt thanh phôi. Chưa có chương trình liên tục hoàn chỉnh nào được cắt trên máy. Những điểm sau vẫn thuộc trách nhiệm của bạn:

- Phôi trong dự án phải đúng là thanh đang kẹp trong mâm cặp: bề ngang 3/4 in, nhô ra khỏi chấu kẹp 2 in, đầu tự do tại G54 X0. Nếu thanh dài hơn hoặc dày hơn, hãy thay đổi phôi và tạo lại.
- Lượt chạy dao lấy đi 0.035 in theo bán kính của thanh phôi trong một lần cắt. Lượt bắt đầu tại X-1.25 mở đầu bằng một lần ăn dao dọc trục vào lớp vỏ ngoài của thanh.
- Tốc độ và các giá trị tốc độ tiến dao là con số của ví dụ. Chúng không phải là khuyến nghị.
- Chạy lần cắt đầu tiên với các mức chỉnh (override) thấp, tay đặt sẵn trên nút tạm dừng tiến dao (feed hold) để có thể dừng tốc độ tiến dao.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
