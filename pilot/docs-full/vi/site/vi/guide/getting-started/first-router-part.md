+++
title = "Chi tiết đầu tiên trên máy router"
description = "Lập chương trình cho một chi tiết từ vật liệu tấm trên Sienci AltMill 4x4 (grblHAL) và chuẩn bị tệp xuất cho các máy router RichAuto DSP A11 trong xưởng."
weight = 5
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Hướng dẫn này đi qua một công việc CNC router trên vật liệu tấm, từ gá đặt phôi đến tệp `.nc` đã được kiểm tra, dùng hồ sơ máy **Sienci AltMill 4x4** của CamCraft và bộ hậu xử lý **grblHAL** tích hợp sẵn (`assets/posts/grblhal.cps`), kèm ghi chú cho xưởng về các bộ điều khiển cầm tay **RichAuto DSP A11**.

Dự án đi kèm trong kho mã nguồn: `examples/first-router-part.camproj` (tấm giá đỡ `140 × 100 × 12 mm` đặt ở giữa phôi tấm `200 × 160 × 12 mm`). Bạn có thể mở dự án trong ứng dụng bằng **Open**, hoặc chạy không cần giao diện theo [hướng dẫn CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Hướng dẫn từng bước: từ bản vẽ 2D đến chương trình router

Các phần dưới đây trình bày chi tiết về chi tiết trong dự án đi kèm. Các bước tương tự áp dụng chung cho mọi chi tiết dạng tấm được cắt từ bản vẽ 2D:

1. **Thiết lập tấm phôi và máy.** Nạp máy router của bạn (ví dụ **Tormach 24R** hoặc **Sienci AltMill 4x4**), đặt phôi kiểu **Box** khớp với chiều dày và kích thước tấm của bạn trên trang **Stock**, rồi nhập biên dạng DXF 2D lên mặt trên của phôi.
2. **Cắt đường bao có chừa cầu vật liệu giữ chi tiết (tab).** Thêm một nguyên công **2D Contour** (phay biên dạng) trên chuỗi biên dạng ngoài, chọn một dao phay ngón đầu phẳng (ví dụ `EM-0400-2FL`), rồi trên tab **Passes** đặt **Tab count**, **Tab width** và **Tab height** để chi tiết vẫn được giữ trên tấm ở lượt chạy dao dưới cùng. Cầu giữ được bật khi `Tab count` lớn hơn `0`; không có công tắc bật tắt riêng. Nhấp **Generate** và kiểm tra đường chạy dao trong khung nhìn.
3. **Xuất mã và chạy không cắt.** Nhấp **Post** để ghi tệp G-code cho bộ điều khiển router của bạn. Luôn chạy thử khô, không cắt, phía trên tấm lót hy sinh (spoilboard) trước khi cắt vật liệu.

## Máy, phôi tấm và G54 ở góc

1. **Chọn hồ sơ máy router và bộ hậu xử lý.** Mở bộ chọn máy và chọn **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, trục chính `1200–24000 RPM`). Đặt bộ hậu xử lý là **grblHAL** (`grblhal.cps`). Xem [Máy](@/guide/check-and-post/machines.md) để biết CamCraft mô hình hóa máy router theo loại máy `mill` như thế nào.
2. **Khai báo phôi tấm (`Setup > Stock`).** Dùng phôi kiểu `Box` kích thước `200 × 160 × 12 mm` bao quanh mô hình `140 × 100 × 12 mm`. Như vậy còn lại một viền `30 mm` ở cả bốn cạnh để giữ tấm bằng kẹp quanh chu vi, vít đồng thau hoặc băng keo hai mặt trên tấm lót hy sinh MDF của bạn.
3. **Mô hình hóa các kẹp nếu chúng nằm gần đường cắt.** CamCraft chưa có công cụ tạo riêng cho tấm lót hy sinh, bàn hút chân không hay kẹp cho máy router — hãy mô hình hóa các kẹp thực tế dưới dạng đồ gá (xem [Gá kẹp](@/guide/set-up/workholding.md)) hoặc giữ chiều cao lùi dao an toàn phía trên đầu vít, bu lông.
4. **Đặt gốc tọa độ phôi ở góc (`G54`).** Trong **Setup > Origin**, đặt `G54` tại **góc trên phía trước bên trái** của phôi tấm (`X = -100`, `Y = -80`, `Z = 12` theo tọa độ tài liệu). Trong G-code được xuất ra (`G54`), mọi tọa độ X/Y đều dương và nằm trong `0..200 mm × 0..160 mm`. Các chiều sâu cắt là số âm so với mặt trên của tấm: đường biên dạng xuống tới `-12 mm`, còn mũi khoan xuống tới `-14.803 mm` để khoan thủng (phần đủ đường kính đi quá mặt dưới của phôi `12 mm` một đoạn `1 mm`, cộng thêm `1.803 mm` cho đầu mũi khoan `118°`). Cách này phù hợp với tấm dò Z ở góc hoặc khối đặt gốc tọa độ (zero puck) đặt trên tấm phôi. Xem [Đơn vị và tọa độ](@/guide/reference/units-and-coordinates.md) để biết thêm về hướng của WCS.

## Chọn dao (dao phay ngón đầu phẳng và mũi khoan)

Mở **Setup > Tools** và thêm hai dao từ catalog:

- **Dao phay ngón đầu phẳng (`EM-0600-4FL`):** đường kính `6 mm`, bán kính góc `0 mm`, chiều dài lưỡi cắt `15 mm`, đường kính chuôi dao `8 mm`, `9500 RPM`, tốc độ tiến dao `1800 mm/min`. Đầu dao phẳng cắt đáy hốc và biên dạng ngoài bằng cùng một dao. Luôn so sánh chiều dài lưỡi cắt sử dụng được với chiều dày tấm trước khi cắt biên dạng: ở đây lưỡi cắt `15 mm` vượt qua tấm `12 mm` còn dư, trong khi tấm `18 mm` sẽ đẩy chuôi dao `8 mm` to hơn tì vào thành phôi chưa cắt và khiến chương trình bị từ chối vì tầm với.
- **Mũi khoan (`DR-0600`):** mũi khoan xoắn `6 mm` (chiều dài lưỡi cắt `18 mm`, `7500 RPM`, tốc độ tiến dao `620 mm/min`) cho bốn lỗ lắp `Ø6.2 mm` ở góc. Mũi khoan xoắn khoan các lỗ xuyên trước khi các đường cắt phay làm chi tiết lỏng ra.

Trên gỗ khô, MDF hoặc ván ép, đặt **Coolant = Off** trong từng nguyên công để bộ hậu xử lý không bật tưới tràn dung dịch trơn nguội (`M8`). Xem [Dao](@/guide/set-up/tools.md) và [Gá đặt](@/guide/set-up/setups.md).

## Thứ tự cắt và các nguyên công

Sắp xếp thứ tự nguyên công từ trong ra ngoài để phần tấm xung quanh tiếp tục giữ cứng chi tiết cho đến tận đường cắt cuối cùng (xem [Thứ tự nguyên công](@/guide/check-and-post/order-of-operations.md) và [Nguyên công 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (tab Drill > Drill).** Nhấp **Detect holes** trên `router-part` để đưa vào bốn lỗ xuyên khi tấm còn nguyên vẹn hoàn toàn. Để **Cycle** ở `Auto` (`grblhal.cps` xuất chu trình khoan nhấp bẻ phoi `G73` khi đặt bước khoan nhấp `4 mm`), **Clearance** ở `Top of stock + 15 mm`, **Retract** ở `Top of stock + 5 mm`, và **Coolant = Off**. Các lỗ xuyên được phát hiện đã bao gồm đoạn khoan thủng `1 mm` của phần đủ đường kính (cộng thêm `1.803 mm` của đầu mũi khoan `118°`) bên dưới phôi `12 mm`: đáy khoan được xuất ra là `-14.803 mm` trong `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` cho lỗ đầu tiên). Kiểm tra chiều sâu này trước khi chạy khoan.
2. **`2D Pocket1` (tab 2D > Pocket).** Chọn bề mặt đáy của hốc lõm `50 × 30 × 4 mm` ở giữa, dùng `EM-0600-4FL`. Dùng chiến lược `Waterline`, **Entry = Helix** (vào dao theo đường xoắn ốc, bán kính `1.2 mm`), bước dịch dao ngang `3 mm`, chiều sâu cắt `2 mm`, tốc độ tiến dao khi ăn dao dọc trục `400 mm/min`, và **Coolant = Off** (tắt dung dịch trơn nguội).
3. **`2D Contour1` (tab 2D > Contour — làm sau cùng, có cầu giữ).** Chọn các chuỗi cạnh đáy ngoài của `router-part` để phay biên dạng, dùng cùng dao phay ngón đầu phẳng `EM-0600-4FL`, sao cho `Drill` -> `Pocket` -> `Contour` chỉ cần một lần thay dao thủ công (`T1 M6` -> `T2 M6`):
   - Giữ **Side = Outside** và bù dao bán kính ở chế độ **In computer** (`G40`).
   - Đặt **Top** là `Top of stock (0 mm)`, **Bottom** là `Bottom of stock (0 mm)`, và **Stepdown** là `4 mm` (ba lượt theo chiều sâu: `-4`, `-8`, `-12 mm`).
   - Trên tab **Passes**, đặt các cầu giữ: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Ở lượt cuối cùng tại chiều sâu đầy đủ, dao đi vượt lên qua bốn cầu giữ `8 mm` trên chu vi, nhờ đó tấm giá đỡ thành phẩm vẫn dính chắc vào tấm phôi thay vì bung ra và va vào dao.

## Mô phỏng, kiểm tra khoảng hở và xuất ra `.nc`

Nhấp **Simulate**, kéo xem lần lượt `Drill1` -> `2D Pocket1` -> `2D Contour1`, và kiểm tra **Deviate**:

- Kiểm tra rằng có `0` chỗ lẹm dao và xác nhận bốn cầu giữ trên chu vi vẫn nối với phần tấm thừa bên ngoài.
- Các góc lượn trong nhỏ `3 mm` vẫn chưa được cắt bên trong các góc hốc vuông sắc `90°` (đó là vật liệu thừa do dao phay ngón tròn `6 mm` để lại, không phải lẹm dao).
- Kiểm tra khoảng hở cho cả đường biên dạng (`-12 mm` Z trong `G54`) và đoạn khoan thủng (`-14.803 mm` Z: phần đủ đường kính đi quá `1 mm`, cộng thêm `1.803 mm` của đầu mũi khoan, bên dưới phôi `12 mm`). Xác nhận rằng tấm lót hy sinh cho phép ăn sâu đến mức này và mọi vít cũng như chi tiết kẹp chặt khác đều nằm ngoài đường chạy dao khoan và phay biên dạng trên toàn bộ chiều sâu cắt.

Nhấp **Post** (khi đang chọn **grblHAL**) để ghi `first-router-part.nc`. Một chương trình hợp lệ bắt đầu bằng phần đầu hệ mét của `grblhal.cps`, nâng dao bằng `G53 G0 Z0` trước mỗi `T<n> M6`, chạy `G54`, khoan nhấp `G73` cho `Drill1`, vào dao theo đường xoắn ốc cho `2D Pocket1`, các lượt chạy quanh chu vi có cầu giữ cho `2D Contour1`, và kết thúc gọn bằng `G53 G0 Z0` / `M30` (và không xuất dòng `G43`, `G49` hay `%` nào):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Các trường hợp từ chối thường gặp với máy router

Một số chốt kiểm tra an toàn bảo vệ công việc router trước khi tệp `.nc` được ghi (xem [Xuất mã và kiểm tra](@/guide/check-and-post/posting.md) và [Tra cứu các trường hợp từ chối](@/guide/reference/refusals.md)):

- **Bù bán kính dao `G41` / `G42`:** `grblhal.cps` từ chối bù dao kiểu Control hoặc Wear (bù mòn dao), và thông báo nêu đích danh chức năng này (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Giữ nguyên lựa chọn **In computer**.
- **Ta rô cứng (`G84`):** `grblhal.cps` từ chối các chu trình ta rô `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Thiếu chiều cao khoảng hở hoặc lùi dao / `AfterOperation::Home`:** `grblhal.cps` từ chối nguyên công không khai báo mặt phẳng khoảng hở hoặc mặt phẳng lùi dao, và từ chối hành động `Home` sau một nguyên công.
- **Giới hạn tốc độ trục chính:** các giá trị RPM trên `24000` (hoặc giá trị âm/không hữu hạn) bị từ chối khi đối chiếu với dải tốc độ trục chính của `Sienci AltMill 4x4`.
- **Đo dò trên grblHAL:** các nguyên công đo dò bị `grblhal.cps` từ chối.
- **Tầm với của chuôi dao và va chạm với bàn máy / đồ gá:** các đường cắt sâu vượt quá `flute_len` sử dụng được khi chuôi dao lớn hơn, hoặc các đường chạy dao va chạm với đồ gá hay giới hạn Z, sẽ không qua được bước kiểm tra và chặn việc xuất chương trình.

## Máy router trong xưởng dùng RichAuto DSP A11

CamCraft đi kèm bộ hậu xử lý `richauto.cps` dành riêng cho **RichAuto DSP A11**. Nó ghi ra các tệp `.mmg` theo hệ mét. Hồ sơ máy Laguna và Grizzly chưa được cung cấp; hãy cấu hình và kiểm tra một tệp mô tả máy cho máy router của bạn. Chương trình grblHAL ở trên không phải là chương trình RichAuto.

Bộ hậu xử lý RichAuto mặc định mỗi chương trình chỉ dùng một dao. Việc thay dao thủ công trong một chương trình đòi hỏi tùy chọn post `ReadT`, tay điều khiển được đặt ở Read T, và một tệp mô tả máy có khai báo việc thay dao thủ công. Hãy làm theo các bước chuẩn bị bộ điều khiển sau đây, lấy từ các sổ tay vận hành OEM công khai của RichAuto DSP A11:

- **Định dạng USB (`FAT16` / `FAT32`) và tên tệp `8.3`:** Định dạng ổ USB thành **`FAT32`** (hoặc `FAT16`; các ổ `2–8 GB` thường đáng tin cậy nhất — tránh exFAT hay NTFS) và đặt tên mọi tệp đúng chuẩn **`8.3`**, dùng chữ ASCII viết hoa, không có khoảng trắng (ví dụ `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Sao chép các chương trình lớn hơn vài trăm kilobyte từ `U-Disk` vào bộ nhớ trong của DSP (`512 MB`) trước khi nhấn khởi động, để việc USB mất kết nối không thể làm chuyển động dừng giữa chừng khi đang cắt.
- **Kiểm tra `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Đặt **`AbsCntr = Off`** để tâm cung tròn tương đối (`I`/`J`, khớp với `G91.1`) được sử dụng, thay vì hiểu `I`/`J` là tọa độ tâm tuyệt đối, điều này làm hỏng các cung nhỏ thành những đường tròn quét rộng.
  - Đối chiếu `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` và `Ign G40` với cách đấu dây của máy router trước khi cắt phôi.
- **Hiệu chuẩn đĩa chạm dao Z (`C.A.D Thickness`):** Dùng thước cặp đo chiều cao đĩa chạm dao bằng nhôm hoặc đồng thau, tính bằng milimét, và lưu đúng con số đó vào **`MENU -> Machine Setup -> C.A.D Thickness`**. Jog X và Y đến góc trước bên trái của tấm phôi (`G54` `(0, 0)`) rồi nhấn **`XY→0`** để đặt gốc tọa độ gia công X/Y. **`ORIGIN/OK`** quay về gốc tọa độ gia công hiện có; nó không đặt gốc tọa độ. Xem [sổ tay OEM RichAuto A11, mục 2.3 và 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Đặt đĩa nằm phẳng trên bề mặt tấm phôi, bên dưới dao (gắn kẹp tiếp mát nếu cần), rồi nhấn **`ON/OFF + MENU`** để tự động đặt gốc tọa độ Z (hoặc chạm dao bằng tờ giấy làm cữ và đặt gốc tọa độ Z thủ công).
- **Với thiết lập post mặc định, dùng một tệp `.mmg` cho mỗi dao.** Tạm loại bỏ (suppress) các nguyên công của dao còn lại trong CamCraft, chọn bộ hậu xử lý RichAuto DSP A11 và xuất một tệp **chỉ dùng một dao** cho mỗi dao cắt: `DRILL1.MMG` cho `DR-0600`, sau đó `MILL1.MMG` cho `EM-0600-4FL`. Kiểm tra chương trình và các thiết lập trên tay điều khiển về gốc tọa độ gia công dự định và khoảng hở trước khi **chạy thử trên không, không cắt vật liệu** phía trên phôi. Các điều kiện để thay dao thủ công trong một chương trình đã được nêu ở trên.

## Danh sách ảnh chụp màn hình cần có

Đã có tính năng chụp giao diện không cần màn hình (headless). Các hình sau đây của hướng dẫn vẫn cần được chụp và kiểm tra:

- Khối phôi (`200 × 160 × 12 mm`), mô hình giá đỡ và gốc tọa độ `G54` ở phía trước bên trái
- Đường vào dao nghiêng xoắn ốc của `2D Pocket1` và các lượt chạy dao theo mức Z đồng tâm bên trong hốc lõm ở giữa
- Đường chạy dao quanh chu vi của `2D Contour1`, cho thấy bốn cầu vật liệu `8 mm` giữ chi tiết ở lượt chạy dao cuối cùng
- Chế độ xem phần vật liệu bị cắt bỏ `Simulate` + `Deviate` của giá đỡ có cầu giữ đã hoàn thiện

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
