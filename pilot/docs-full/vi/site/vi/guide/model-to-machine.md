+++
title = "Từ mô hình đến máy"
description = "Một chi tiết đi từ mô hình 3D đến máy đang chuyển động như thế nào: CAD, CAM, bộ hậu xử lý, bộ điều khiển và máy, cùng vị trí của tệp mô tả máy (.mch) và bộ hậu xử lý (.cps) trong chuỗi đó."
weight = 0
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này trả lời những câu hỏi mà người dùng mới hỏi đầu tiên. Bộ hậu xử lý (post) là gì? Nó khác tệp mô tả máy ra sao? Bộ hậu xử lý nào phù hợp với bộ điều khiển của tôi? Tôi mang tệp nào từ chương trình CAD sang? In 3D nằm ở đâu? Mỗi mục đều có liên kết đến trang trình bày chi tiết.

<a id="the-five-steps"></a>

## Năm bước

Một chi tiết đi qua năm bước. Mỗi bước chuyển giao một thứ cho bước tiếp theo.

| Bước | Chức năng | Ví dụ | Chuyển giao |
|---|---|---|---|
| 1. **CAD** | Vẽ hình dạng. Nó không biết gì về dao hay máy. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Thiết lập phôi, gá kẹp, dao và nguyên công. Tạo đường chạy dao, sau đó kiểm tra lẹm dao và va chạm. | CamCraft | Dữ liệu CL (bên trong dự án), lưu dưới dạng `.cc` |
| 3. **Post** | Chuyển đường chạy dao trung tính thành phương ngữ mã G của một bộ điều khiển: từ lệnh, định dạng số, phần đầu chương trình, thay dao, dung dịch trơn nguội. | Các bộ hậu xử lý `.cps` đi kèm CamCraft | Mã G (`.nc` và các phần mở rộng khác) |
| 4. **Bộ điều khiển** | Đọc mã G từng dòng và điều khiển các động cơ. Mỗi hãng dùng phương ngữ riêng và từ chối những gì nó không hiểu. | PathPilot, Mach3 và Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Chương trình đang chạy, cùng các giá trị bù (offset) của người vận hành |
| 5. **Machine** | Các trục, trục chính hoặc dây, bộ thay dao, bàn xoay. Kích thước và giới hạn của máy quyết định những gì làm được. | Tormach, Sienci AltMill, Haas | Phoi (hoặc tia lửa) |

CamCraft đảm nhận bước 2 và bước 3. Một chương trình CAD đảm nhận bước 1. Bước 4 và bước 5 thuộc về xưởng: bộ điều khiển đi kèm với máy.

Bộ hậu xử lý chỉ là một trình dịch, không hơn. Nếu đường chạy dao sai, bộ hậu xử lý sẽ viết ra mã sai đúng y như vậy. Vì thế CamCraft kiểm tra chương trình trước khi xuất qua bộ hậu xử lý. Xem [Xuất qua bộ hậu xử lý](@/guide/check-and-post/posting.md) và [Đặc điểm riêng của bộ hậu xử lý và máy](@/guide/fundamentals/post-and-machine.md).

## Lập trình hội thoại: lối tắt ngay tại máy

**Lập trình hội thoại** bỏ qua các bước từ 1 đến 3. Tại bộ điều khiển, người vận hành điền vào một biểu mẫu cho một công việc đơn giản (phay mặt đầu một khối, phay hốc hình chữ nhật, khoan một vòng tròn lỗ bu lông, cắt ren) và bộ điều khiển tự viết mã G. Không có mô hình CAD, không có CAM và không có bộ hậu xử lý.

- **Phù hợp cho:** các chi tiết làm nhanh một lần và hình dạng đơn giản. Cách này nhanh ngay tại máy và không cần máy tính.
- **Hãy dùng CAD và CAM cho:** hình dạng 3D thực sự, nhiều nguyên công, chi tiết lặp lại, và bất cứ thứ gì bạn muốn mô phỏng và kiểm tra lẹm dao trước khi cắt.

Ví dụ về bộ điều khiển hội thoại là PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS và phần hội thoại của bộ điều khiển cắt dây Sodick. Nhiều xưởng dùng cả hai: hội thoại cho việc làm nhanh, CAM cho phần còn lại. CamCraft không thay thế bộ điều khiển hội thoại.

## Các loại máy CNC

Năm bước này giống nhau với mọi loại máy. Điều thay đổi là cách máy bóc vật liệu, và do đó là những nguyên công, tệp mô tả máy và bộ hậu xử lý mà bạn cần. [Các loại máy](@/guide/check-and-post/machines.md) liệt kê những gì mỗi loại cho phép.

| Loại | Bóc vật liệu bằng | Máy ví dụ | Trong CamCraft |
|---|---|---|---|
| Máy phay (3 trục) | dao quay, chi tiết cố định | Tormach 770MX và 1100MX, Haas VF-2, Makera Carvera, máy phay LinuxCNC | Có |
| Máy phay có trục toạ độ thứ 4 hoặc thứ 5 | dao cắt cộng với bàn xoay hoặc đầu nghiêng | Tormach có microARC 4 | Có: 3+1, 4 trục và 5 trục (xem [Đa trục](@/guide/multi-axis/_index.md)) |
| Router | trục chính tốc độ cao chạy trên một bàn phẳng lớn | Sienci AltMill, Tormach 24R | Có |
| Máy tiện | dao cố định, chi tiết quay | Tormach 8L, 15L, 15LX | Có: tiện (xem [Tiện](@/guide/operations/operations-turning.md)) |
| Plasma | hồ quang điện xuyên qua kim loại tấm | Tormach 1300PL | Có (xem [Plasma](@/guide/operations/operations-plasma.md)) |
| Cắt tia nước | tia nước áp lực cao trộn hạt mài | Tệp mô tả máy cắt tia nước do bạn tự viết | Nguyên công Waterjet Profile và bộ hậu xử lý `waterjet-iso.cps`. Không có tệp mô tả máy cắt tia nước nào đi kèm. Xem [Cắt tia nước](@/guide/operations/operations-waterjet.md). |
| Cắt dây EDM | tia lửa điện từ một sợi dây mảnh, chi tiết ngâm trong nước | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Có: Wire Contour. Các bộ hậu xử lý cho cắt dây được liệt kê trong [Xuất qua bộ hậu xử lý](@/guide/check-and-post/posting.md#post-processors). Xem [EDM](@/guide/operations/operations-edm.md). |
| EDM xung định hình | tia lửa điện từ một điện cực đã tạo hình | Mọi máy xung định hình dùng từ lệnh kiểu ISO | Một mẫu chung `sinker-edm.mch` và bộ hậu xử lý `sinker-iso.cps`. Bạn tự điền các mã EDM của máy. |

## In 3D đi theo một con đường khác

Để **in** một chi tiết thay vì cắt gọt nó, chuỗi quy trình là **CAD, rồi STL (hoặc 3MF), rồi phần mềm cắt lớp, rồi máy in**. Phần mềm cắt lớp chia mô hình thành các lớp và viết mã G cho máy in. Việc này **nằm ngoài phạm vi của CamCraft**. CamCraft tạo đường chạy dao để cắt gọt, không tạo các lớp để in.

- **Phần mềm cắt lớp mã nguồn mở:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Phần mềm cắt lớp thương mại:** Simplify3D. Cho máy in resin: Lychee Slicer và Chitubox.

Hầu hết nhà sản xuất máy in đều giới thiệu một trong các phần mềm này. Hãy dùng phần mềm có sẵn cấu hình cho máy in của bạn.

<a id="design-files-native-and-neutral"></a>

## Tệp thiết kế: định dạng gốc và định dạng trung gian

Mỗi chương trình CAD lưu tệp **gốc** của riêng nó. Tệp này chứa toàn bộ lịch sử tính năng (các phác thảo, đùn khối và bo tròn mà bạn vẫn chỉnh sửa được). Tệp **trung gian** như STEP chỉ chứa hình dạng cuối cùng, nên chương trình nào cũng đọc được.

| Tệp | Nguồn | Loại | Mở được trong CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Gốc | Có, mở trực tiếp |
| `.step`, `.stp` | Mọi chương trình CAD (xuất ra) | Trung gian, chỉ có hình dạng | Có, mở trực tiếp |
| `.f3d` | Fusion | Gốc | Không. CamCraft từ chối tệp này và nêu đích danh nó trong thông báo. Hãy xuất STEP, hoặc chuyển đổi bằng Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Gốc | Không. Hãy xuất STEP, hoặc chuyển đổi bằng Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Gốc | Không. Hãy xuất STEP, hoặc chuyển đổi bằng Dutchman. |
| `.stl`, `.obj` | In 3D, bản quét | Chỉ có tam giác | Có, nhưng không có đường cong hay bề mặt thực. Xem [Lần chạy đầu tiên](@/guide/getting-started/first-run.md). |
| `.dxf` | Bản vẽ 2D | Biên dạng 2D | Có, dưới dạng biên dạng trên phôi. Xem [Đặt biên dạng DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logo, biển hiệu | Đồ họa vector 2D | Có, dưới dạng biên dạng trên phôi, qua các lệnh `import_svg` của MCP và script. Cửa sổ ứng dụng trên máy tính chưa có mục menu SVG. |

Có hai cách để đi từ chương trình CAD của người khác:

- **Xuất STEP.** Cách này chỉ giữ lại hình dạng, và dùng được ở mọi nơi.
- **Chuyển đổi bằng Dutchman.** Cách này giữ lại lịch sử chỉnh sửa được trong SolidCraft.

**Dutchman** là một trình chuyển đổi riêng từ tệp CAD gốc sang thiết kế SolidCraft. Nó đọc tệp gốc của một số chương trình CAD và ghi ra một thiết kế SolidCraft (`.sc`). Nó giữ các tính năng chỉnh sửa được ở những chỗ ánh xạ được, và giữ hình dạng cuối cùng ở những chỗ không ánh xạ được. Sau đó SolidCraft chỉnh sửa thiết kế và CamCraft gia công chi tiết theo thiết kế đó. Dutchman đang ở giai đoạn phát triển ban đầu: hãy kiểm tra kết quả của nó để biết những gì đã được chuyển sang. Nó không thuộc CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Ai đảm nhận những bước nào

| Bộ phần mềm | CAD | CAM | Hậu xử lý | Bộ điều khiển | Máy | Ghi chú |
|---|---|---|---|---|---|---|
| SolidCraft và CamCraft | Có | Có | Có | | | Hai ứng dụng. CamCraft mở trực tiếp `.sc` và STEP, đồng thời đi kèm các bộ hậu xử lý riêng. |
| Fusion | Có | Có | Có | | | Một ứng dụng cho thiết kế, CAM và bộ hậu xử lý. |
| SolidWorks và một trình bổ trợ CAM | Có | Có | Có | | | CAD từ SolidWorks. CAM và bộ hậu xử lý từ trình bổ trợ. |
| Tormach và PathPilot | | | | Có | Có | Nhà sản xuất máy cung cấp bộ điều khiển kèm theo. PathPilot dựa trên LinuxCNC. |
| Mach3 hoặc Mach4 | | | | Có | | Chương trình điều khiển chạy trên PC cho nhiều máy dành cho người chơi nghiệp dư và máy cải tạo. Cần có một bo mạch điều khiển chuyển động. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Tệp mô tả máy và bộ hậu xử lý: mỗi thứ trả lời câu hỏi gì

Cả hai tệp đều mô tả phía máy, nhưng dành cho những đối tượng đọc khác nhau. **Tệp mô tả máy** dành cho CamCraft. **Bộ hậu xử lý** dành cho bộ điều khiển.

**Tệp mô tả máy (`.mch`): "Về mặt vật lý, máy này làm được gì?"**

- Hành trình và giới hạn của các trục toạ độ (X, Y, Z, trục quay A và B, dây U và V).
- Động học: trục quay nằm ở đâu và trục toạ độ đó quay theo chiều nào.
- Dải tốc độ trục chính và công suất, cùng giới hạn lượng chạy dao.
- Sức chứa của bộ thay dao.
- Với cắt dây EDM: các mã EDM và dữ liệu dây của máy.
- CamCraft đề xuất bộ hậu xử lý nào cho máy này, khi tệp có ghi rõ.

CamCraft dùng tệp này để lập đường chạy dao và kiểm tra. CamCraft từ chối đường chạy dao mà máy không với tới được. **Show work envelope** vẽ hành trình của máy thành một đường bao trong khung nhìn. Một ví dụ là `assets/machines/tormach-770mx-microarc4.mch`. Xem [Các loại máy](@/guide/check-and-post/machines.md).

**Bộ hậu xử lý (`.cps`): "Bộ điều khiển này muốn chương trình được viết thế nào?"**

- Các từ lệnh G, M và T, và bộ điều khiển chấp nhận những từ nào.
- Định dạng số (dấu thập phân, số chữ số, inch hoặc mm).
- Phần đầu chương trình, thay dao, dung dịch trơn nguội và kết thúc chương trình.
- Cung tròn (I/J hoặc R), chu trình có sẵn và các gốc tọa độ phôi.
- Những đặc điểm riêng của từng biến thể mã, chẳng hạn Heidenhain Klartext so với DIN/ISO.

Một ví dụ là `assets/posts/tormach.cps`. Xem [Xuất qua bộ hậu xử lý](@/guide/check-and-post/posting.md#post-processors).

Một bộ hậu xử lý có thể phục vụ nhiều máy. Ví dụ, nhiều tệp mô tả máy dùng chung bộ hậu xử lý Tormach PathPilot. Một máy cần bộ hậu xử lý đúng với ngôn ngữ mà bộ điều khiển của nó dùng. Chỉ có tệp mô tả máy không có nghĩa là đã có bộ hậu xử lý tương ứng.

## Dao: thứ thứ ba mà bộ hậu xử lý cần

Ngoài chi tiết và máy, CAM cần các **dao cắt** của bạn: đường kính, số me, bán kính góc, chiều dài và đầu kẹp dao. Bộ điều khiển có **bảng dao** riêng: số thứ tự của từng hốc dao, cùng các chiều dài và đường kính mà nó đã đo. **Số hiệu** dao liên kết hai bên với nhau. Bộ hậu xử lý viết `T5 M6`, và bộ điều khiển tra cứu dao số 5.

| Trong CamCraft | Nhập và xuất |
|---|---|
| **Danh mục** tích hợp sẵn gồm các dao thông dụng để chọn | `.camtools`: thư viện riêng của CamCraft, có đầu kẹp dao |
| **Thư viện** của bạn: lưu dao và dùng lại giữa các dự án | `.csv`: bảng dao của Tormach PathPilot |
| **Đầu kẹp dao**: chọn từ thư viện đầu kẹp dao, hoặc vẽ biên dạng đầu kẹp dao | `.TCM`: thư viện dao của Hurco WinMax |
| **Số hiệu dao** mà bạn đặt cho khớp với các hốc dao trên máy | |

Khi nhập bảng dao của bộ điều khiển, các số hiệu dao trong đó được nhập theo, nên các chương trình được xuất ra sẽ gọi đúng dao. Xem [Dao và thư viện dao](@/guide/set-up/tools.md) để biết các bước, các chế độ nhập và các giới hạn.

## Những gì đưa vào và lấy ra khỏi CamCraft

| | Nhập | Xuất |
|---|---|---|
| **Mô hình chi tiết** | STEP, `.sc`, STL, OBJ | Được giữ trong dự án |
| **Biên dạng** | DXF, SVG | Được giữ trong dự án |
| **Tools** | `.camtools`, `.csv` của PathPilot, `.TCM` của Hurco, mô hình thân dao | `.camtools`, `.csv` của PathPilot, `.TCM` của Hurco |
| **Machine** | Tệp mô tả máy `.mch` | Được chỉnh sửa và lưu trong dự án |
| **Fixtures** | Mô hình ê tô và đồ gá. Xem [Gá kẹp phôi](@/guide/set-up/workholding.md). | |
| **Program** | | Mã G qua bộ hậu xử lý đã chọn, và phiếu công nghệ |
| **Dự án** | `.cc` (tệp cũ hơn: `.camproj`) | `.cc` (mọi thứ ở trên trong một tệp; tệp `.camproj` vẫn mở được) |

## Các cặp máy và bộ hậu xử lý

Các tệp mô tả máy và bộ hậu xử lý này đi kèm CamCraft. Tệp mô tả máy chỉ là điểm khởi đầu: hãy đối chiếu hành trình, dao và khoảng hở trong tệp với máy của bạn. [Xuất qua bộ hậu xử lý](@/guide/check-and-post/posting.md#post-processors) có danh sách đầy đủ.

| Máy | Bộ điều khiển | Tệp mô tả máy | Hậu xử lý | Trạng thái |
|---|---|---|---|---|
| Tormach 770MX có microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Đi kèm |
| Máy plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Đi kèm |
| Sienci AltMill 2x4, 4x4 và 4x8 | grblHAL | `sienci-altmill-4x4.mch` và hai kích thước còn lại | `grblhal.cps` | Đi kèm |
| Máy phay Haas | Haas | `haas-vf2.mch` và các tệp khác | `haas.cps` | Đi kèm |
| Máy phay dùng bộ điều khiển Heidenhain | Heidenhain TNC (DIN/ISO) | Không có tệp riêng | `heidenhain.cps` | Đi kèm |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Đi kèm |
| Máy phay LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Đi kèm |
| Máy phay Mach3 | Mach3 | Các mẫu thời Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Đi kèm. Hãy chọn bộ hậu xử lý theo cách thủ công và kiểm tra bộ điều khiển đang lắp trên máy. |
| Máy phay Mach4 | Mach4 | Không có tệp riêng | `mach4.cps` | Đi kèm |
| Máy cắt dây EDM Sodick ALC400G | **Chưa được xác nhận.** Bộ hậu xử lý được viết cho Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Đi kèm. Hãy chọn bộ hậu xử lý theo cách thủ công. Chưa xác nhận được rằng bộ điều khiển của ALC400G tương thích với bộ hậu xử lý Mark 21. |
| Máy cắt dây EDM Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Đi kèm. Chỉ dùng milimét. Trước khi cắt, hãy thay các giá trị công nghệ mẫu (bộ thông số cắt, chiều cao dẫn hướng dây) bằng giá trị của bộ điều khiển của bạn. |
| Máy cắt dây EDM Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Bản nháp, chưa được kiểm chứng trên bộ điều khiển. Hãy nhập các hành trình và thay các bộ thông số cắt mẫu. Đọc `docs/user-guide/brother-hs70a-first-test.md` trước lần cắt đầu tiên. |

## Tôi nên chọn bộ hậu xử lý nào?

1. **Tìm bộ điều khiển của bạn.** Xem màn hình khởi động hoặc nhãn máy của bộ điều khiển để biết hãng và model: ví dụ Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL hoặc Sodick LN2W. Chỉ biết nhãn hiệu máy là chưa đủ: cùng một model máy router có thể được giao kèm các bộ điều khiển khác nhau.
2. **Dùng loại khớp chính xác.** Nếu CamCraft có bộ hậu xử lý cho bộ điều khiển đó, hãy dùng nó. Dùng tệp mô tả máy tương ứng khi có.
3. **Nếu không, chọn phương ngữ gần nhất.** Hầu hết máy phay kiểu Fanuc đọc được mã của bộ hậu xử lý Fanuc. LinuxCNC và PathPilot là họ hàng gần. Siemens và Heidenhain có bộ hậu xử lý riêng.
4. **Trước tiên chạy không cắt.** Lần đầu thử một bộ hậu xử lý, hãy chạy dao trong khoảng không, không cắt vào phôi (trục chính tắt, Z nâng cao). Ghi lại mọi dòng lệnh mà bộ điều khiển từ chối hoặc cảnh báo.
5. **Vẫn không có loại phù hợp?** Hãy hỏi trên [CamCraft Discord](https://discord.gg/bBWjkAgX5) hoặc mở một issue. Cho biết model bộ điều khiển và các thông báo của nó. Mô tả bộ điều khiển yêu cầu gì. Không gửi chương trình do phần mềm CAM khác tạo ra.

<a id="at-the-machine"></a>

## Tại máy

Chương trình đã được viết xong. Có ba việc cần làm tại bộ điều khiển trước khi bạn cắt kim loại.

1. **Nạp chương trình.** Dùng USB, thư mục chia sẻ trên mạng hoặc DNC. Một số máy nhận thẻ SD. PathPilot, Mach4 và LinuxCNC mở tệp trực tiếp. Bộ điều khiển công nghiệp có thể cần số chương trình hoặc tên tệp theo quy định.
2. **Thiết lập gốc tọa độ phôi và chiều dài dao.**
   - **Gốc tọa độ phôi** (`G54` và các mã khác) cho biết gốc tọa độ của chi tiết nằm ở đâu. Tìm nó bằng đầu dò cạnh hoặc đầu dò đo.
   - **Chiều dài dao** được xác định bằng cách chạm dao, hoặc đo bằng thiết bị cài dao, rồi lưu vào bảng dao của bộ điều khiển theo từng số hiệu dao.
   - Phiếu gia công của CamCraft cho biết chương trình cần gốc tọa độ nào và những dao nào. Xem [Phiếu gia công](@/guide/set-up/setups.md#setup-sheets).
3. **Chạy thử kiểm chứng.** Cho **chạy không cắt** phía trên chi tiết (chạy thử khô). Sau đó chạy ở chế độ **single block** với **feed override** (chỉnh tốc độ tiến dao) giảm thấp cho những chuyển động đầu tiên, và để tay gần nút feed hold. Kiểm tra lần ăn dao dọc trục đầu tiên và mọi lần thay dao trước khi để chương trình tự chạy. Xem [Chạy thử kiểm chứng](@/guide/fundamentals/proving-out.md).

## Bạn có thể giúp CamCraft hỗ trợ máy của bạn như thế nào

Phần lớn máy và bộ hậu xử lý mới đến từ những chủ máy cho chúng tôi biết bộ điều khiển của họ làm gì. Kết quả kiểm tra trên máy thật là bằng chứng tốt nhất chúng tôi có thể có.

**Hãy chia sẻ:**

- **Máy và bộ điều khiển của bạn:** hãng, model, model bộ điều khiển và phiên bản phần mềm, lấy từ màn hình khởi động hoặc nhãn máy.
- **Tài liệu của nhà sản xuất:** sách hướng dẫn lập trình hoặc vận hành và danh sách mã G, M, T của nhà sản xuất máy hoặc bộ điều khiển, dưới dạng PDF hoặc liên kết.
- **Bộ điều khiển của bạn chấp nhận những gì**, theo cách nói của bạn. Ví dụ: "it alarms on G21" (nó báo động khi gặp mã này), "it wants Z0 before threading" (nó yêu cầu đưa trục Z về không trước khi cắt ren), "arcs need R, not I/J" (cung tròn cần R, không phải I/J).
- **Nguyên văn thông báo báo động**, và dòng lệnh gây ra từng thông báo.
- **Kết quả chạy không cắt và chạy thử khô** của các chương trình CamCraft mà chúng tôi gửi cho bạn.
- **Các thông số của máy bạn:** hành trình, dải tốc độ trục chính, sức chứa của bộ thay dao, cách bố trí trục quay, độ cao đầu dẫn hướng.

**Vui lòng không chia sẻ:**

- Chương trình do phần mềm CAM khác tạo ra.
- Tệp bộ hậu xử lý của các sản phẩm CAM khác.
- Ảnh chụp màn hình hoặc tài liệu của phần mềm CAM khác.
- Bất cứ thứ gì thuộc diện NDA (thỏa thuận bảo mật), hoặc tệp mà bạn không được phép chuyển tiếp.

CamCraft được xây dựng theo phương pháp phòng sạch (clean-room). Nó có thể học từ tài liệu của nhà sản xuất máy và từ cách máy của bạn hoạt động. Nó không bao giờ học từ mã nguồn hay đầu ra của sản phẩm CAM khác.

Hãy gửi đến [CamCraft Discord](https://discord.gg/bBWjkAgX5), hoặc mở một issue trên [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Những từ bạn sẽ nghe

Các thuật ngữ này cũng có trong [bảng thuật ngữ](@/guide/reference/glossary.md).

| Thuật ngữ | Nghĩa |
|---|---|
| **STEP** (`.step`, `.stp`) | Định dạng mô hình 3D trung lập mà hầu hết chương trình CAD và CAM đọc được. |
| **Tệp gốc** (`.f3d`, `.sldprt`) | Tệp riêng của một chương trình CAD, kèm lịch sử các đối tượng dựng hình (feature) có thể chỉnh sửa. |
| **Dutchman** | Bộ chuyển đổi từ tệp CAD gốc sang thiết kế SolidCraft. |
| **`.sc`** | Tệp thiết kế SolidCraft. CamCraft mở trực tiếp tệp này. |
| **Dữ liệu CL** | Vị trí dao cắt (cutter location): danh sách trung lập các vị trí dao mà CAM tạo ra trước mọi bộ hậu xử lý. |
| **G-code** | Chương trình dạng văn bản mà bộ điều khiển chạy, mỗi dòng một chuyển động hoặc một lệnh. |
| **Phương ngữ** | Biến thể G-code riêng của một bộ điều khiển. Hai bộ điều khiển có thể hiểu khác nhau về cùng một từ lệnh. |
| **Work offset** (`G54` và các mã khác) | Vị trí của gốc tọa độ chi tiết trên bàn máy, do người vận hành thiết lập tại máy. |
| **Bù dao** (`H`, `D`) | Chiều dài và bán kính đo được của dao, lưu trong bộ điều khiển theo số hiệu dao. |
| **Số ổ dao hoặc số hiệu dao** | Số `T` mà chương trình gọi. Nó phải khớp với dao được lắp ở vị trí đó trên máy. |
| **Single block** | Bộ điều khiển chạy một dòng lệnh rồi chờ. Đây là cách an toàn để chạy từng bước một chương trình mới. |
| **Chạy thử khô hoặc chạy không cắt** | Chạy chương trình mà không cắt, để phát hiện báo động và chuyển động sai một cách an toàn. |

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
