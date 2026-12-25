> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Thử nghiệm bộ hậu xử lý Brother HS-70A

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Bộ hậu xử lý `brother-hs-wire.cps` ("Brother HS Wire EDM") và tệp mô tả máy `brother-hs70a.mch` ("Brother HS-70A") được viết dựa trên tài liệu hướng dẫn của Brother, không dựa trên một bộ điều khiển đang chạy (#7518). Chưa ai chạy chương trình do chúng xuất ra trên máy cắt dây EDM HS-70A. Trang này hướng dẫn người thử đầu tiên cách kiểm tra chương trình một cách an toàn, từng bước một, và những gì cần báo cáo.

Các nguồn và số trang của từng thông tin nằm trong `docs/decisions/7518-brother-hs-wire-post.md`.

## Bộ hậu xử lý ghi ra những gì

Một chày vuông 20 x 20 mm, xuất với các tùy chọn mặc định, cho ra chương trình sau (tệp mẫu chuẩn `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Lượng bù 0.165 mm ứng với bộ thông số ví dụ (dây 0.25 mm, khe hở 0.04 mm).

- `G92 X Y` có nghĩa là "dây hiện đang đứng tại điểm này". Bạn đưa dây đến đó trước khi khởi động chu trình (chạy jog, dò cạnh hoặc định tâm lỗ, dây thẳng đứng), như tài liệu vận hành HS-70A mô tả cho điểm bắt đầu gia công.
- Chương trình dừng (`M00`) để bạn xỏ dây và nạp bộ thông số, rồi dừng lần nữa để bạn cắt dây và lấy lõi phế ra.
- Không có từ lệnh `F`: bộ thông số quyết định tốc độ cắt.
- Không có `G41` / `G42`: lượng bù dây (bán kính dây cộng khe hở phóng điện) đã nằm sẵn trong đường chạy dao. Đặt lượng bù của bộ điều khiển bằng không, hoặc không gọi thanh ghi bù.
- Cung tròn là `G2` / `G3` với `I J` đo từ điểm đầu cung.

## Trước lần thử đầu tiên

1. Mở trình chỉnh sửa Machine cho "Brother HS-70A". Nhập hành trình X, Y, U và V của máy bạn. Tài liệu hướng dẫn không cho các giá trị này, nên tệp không có.
2. Thay các bộ thông số ví dụ `1` và `2`: đặt đường kính dây và khe hở phóng điện của bộ thông số mà bạn sẽ nạp tại bộ điều khiển. Lượng bù đường chạy dao bằng một nửa đường kính dây cộng khe hở. Với các số ví dụ, kích thước chi tiết sẽ sai.
3. Xuất chương trình cho một chày vuông 20 x 20 mm (Wire Contour – cắt biên dạng bằng dây, phía Punch, điểm bắt đầu cách hình vuông 10 mm về phía ngoài) trên một tấm phế liệu phẳng dày khoảng 10 mm.

## Bước 1 - kiểm tra chương trình trên màn hình của bộ điều khiển (không chuyển động)

1. Nạp tệp vào bộ điều khiển (xem các câu hỏi bên dưới để biết cách làm). Khóa bảo vệ dữ liệu phải ở vị trí OFF thì mới nạp hoặc sửa được chương trình.
2. Đọc chương trình trên màn hình PROGRAM. Chú ý các báo động khi bộ điều khiển đọc chương trình. Ghi lại số và nội dung của từng báo động.
3. Bật khóa máy ([M.LCK]) và chạy chương trình ở chế độ MEM. Các trục không chuyển động. Kiểm tra trên màn hình đồ họa hoặc màn hình vị trí rằng:
   - đường chạy dao là hình vuông 20 x 20, không phải 20 x 20 µm và không lớn gấp 1000 lần (câu hỏi về dấu chấm thập phân);
   - điểm bắt đầu đúng ở vị trí mà chú thích trong chương trình ghi;
   - chương trình dừng tại mỗi `M00`;
   - lượt chạy kết thúc tại `M02` mà không có báo động.
4. Tắt khóa máy.

## Bước 2 - chạy khô khi chưa xỏ dây

1. Nâng Z sao cho vòi phun trên cách hẳn tấm phôi một khoảng rộng rãi.
2. Không xỏ dây. Giữ nguồn gia công ([ELEC]) và nước ở trạng thái tắt.
3. Đưa các bộ dẫn hướng dây đến điểm bắt đầu.
4. Chạy chương trình ở chế độ MEM với tốc độ tiến dao chậm (chế độ chạy khô hoặc tốc độ bàn thấp nhất). Tại mỗi `M00`, nhấn lại [START].
5. Quan sát các bộ dẫn hướng dây đi theo hình vuông. Dừng bằng [HOLD] nếu vòi phun đến gần một đồ kẹp.

## Bước 3 - cắt hình vuông trên phế liệu

1. Dùng một bộ thông số nhẹ từ bảng thông số của riêng bạn (công suất thấp).
2. Xỏ dây tại điểm bắt đầu, dây thẳng đứng.
3. Chạy chương trình. Tại `M00` đầu tiên, nạp bộ thông số rồi nhấn [START].
4. Sau khi cắt xong, tại `M00` thứ hai, cắt dây và lấy lõi phế ra.
5. Đo hình vuông. Báo cáo kích thước bạn đo được cùng với dây, khe hở và lượng bù bạn đã dùng.

## Các tùy chọn hậu xử lý nên thử nếu bộ điều khiển từ chối một từ lệnh

| Tùy chọn | Mặc định | Thử khi |
|---|---|---|
| Định dạng số | Dấu chấm thập phân (`X12.5`) | Hình vuông nhỏ hơn 1000 lần hoặc bộ điều khiển từ chối dấu chấm: chọn Integer um (`X12500`) |
| Điểm bắt đầu | `G92 X Y` | Bộ điều khiển từ chối `G92`: chọn Work offset (gốc tọa độ phôi), đặt gốc tọa độ phôi tại bộ điều khiển |
| Ghi G21 / G20 | bật | Bộ điều khiển từ chối `G21` |
| Ghi dòng O | bật | Bộ điều khiển từ chối dòng `O` trong tệp |
| Gọi bộ thông số | Dừng `M00` và một ghi chú | Bạn xác nhận rằng `G210 U<n>` gọi được một bộ thông số đã lưu |
| Ký tự kết thúc dòng | LF | Việc truyền tệp cần CR LF |

## Các câu hỏi còn bỏ ngỏ

Vui lòng trả lời từng câu trong issue hoặc PR, kèm nội dung báo động nếu có.

1. HS-70A đọc dấu chấm thập phân (`X12.5`) hay số nguyên µm (`X12500`)?
2. Máy có chấp nhận `G21` và `G20` không?
3. Máy có chấp nhận `G92 X Y` không? Nếu không, mã nào đặt điểm bắt đầu?
4. Máy có chấp nhận `%` và dòng `O` trong tệp không?
5. Mã nào gọi một bộ thông số đã lưu (`G210 U<n>`)? Hay bạn chỉ đặt bộ thông số trên màn hình?
6. Với AWT: mã M nào xỏ dây (M522?) và mã M nào cắt dây?
7. Mã nào bật cắt côn, và từ lệnh nào cho góc? (Bộ hậu xử lý từ chối cắt côn cho đến khi biết được điều này.)
8. Xưởng của bạn có dùng `G41` / `G42 H<n>` (lượng bù dây của bộ điều khiển) không?
9. Bộ điều khiển có chấp nhận `M01` không? (Bộ hậu xử lý ghi `M00` cho mỗi lần dừng.)
10. Chương trình được chuyển vào bộ điều khiển bằng cách nào (Ethernet, RS-232C, đĩa mềm, USB)? Ký tự kết thúc dòng, tốc độ baud và parity nào?
11. Hành trình X, Y, U, V, Z và góc côn lớn nhất là bao nhiêu?
12. Chức năng vát mép/bo tròn góc có bật theo mặc định không?

Khi thử xong, hãy báo cáo bằng mẫu issue "Machine support report".

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
