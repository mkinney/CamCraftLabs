> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Thử nghiệm phay trong Milling Machine Simulator 2

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trò chơi Milling Machine Simulator 2 có một "Five-axis CNC mill" (máy phay CNC năm trục): một máy phay ngang có bố cục giống Grob G550. CamCraft có tệp mô tả máy cho nó và xuất chương trình cho nó bằng bộ hậu xử lý Fanuc. Hướng dẫn này cho bạn biết cách xuất chương trình, cách chạy chương trình trong trò chơi lần đầu tiên và những gì cần kiểm tra. Công việc này là issue #7522. Hãy cho chúng tôi biết tại đó những gì bạn thấy.

CamCraft chưa được chạy thử với trò chơi. Hãy coi mọi chương trình là chưa được kiểm thử cho đến khi bạn đã chạy bộ chương trình chạy dao không cắt vào phôi ở bên dưới.

## Máy

- **Tệp mô tả máy:** `Horizontal 5-axis A/B (G550-style, MMS2)` trong thư viện máy (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Các trục toạ độ:** trục chính nằm ngang, dọc theo Z. X nằm ngang, Y hướng lên trên. Bàn máy đặt trên một tay xoay lắc (A, quanh X, -45 đến +225 deg). Bàn xoay (B) nằm trên tay này và quay không giới hạn.
- **Tại A0 B0, bề mặt bàn hướng lên trên.** Khi đó B quay quanh đường thẳng đứng (Y). Tại A90, bề mặt bàn hướng về phía trục chính.
- **Hành trình:** X 510, Y 825, Z 1350 mm (các số mà trò chơi hiển thị).
- **Bộ điều khiển:** mã G kiểu Fanuc với chức năng điều khiển tâm mũi dao 5 trục (`G43.4`). Chương trình ghi vị trí mũi dao theo gốc tọa độ phôi, còn bộ điều khiển quay A và B và di chuyển X, Y và Z sao cho mũi dao luôn nằm trên đường chạy dao. Trò chơi đặt gốc tọa độ phôi tại A0 B0.

Các giá trị chưa biết được đánh dấu EXAMPLE trong tệp mô tả máy, hoặc không được nêu (xem "Các câu hỏi còn mở").

## Thiết lập công việc trong CamCraft

1. **Máy:** chọn `Horizontal 5-axis A/B (G550-style, MMS2)` cho gá đặt. Bộ hậu xử lý của máy này là `Fanuc`.
2. **Tùy chọn của bộ hậu xử lý:** trong các tùy chọn của bộ hậu xử lý Fanuc (nhóm "Behavior"), đặt **Tool offset words** thành **Mounted tool**. Trò chơi lấy chiều dài và bán kính của dao đang lắp trên trục chính, nên khi đó bộ hậu xử lý ghi `G43`, `G43.4` và `G41`/`G42` mà không có từ lệnh `H` và không có từ lệnh `D`. Với tùy chọn này, bộ hậu xử lý từ chối bù mòn dao: trò chơi áp dụng bù dao theo toàn bộ bán kính dao. Từ dòng lệnh: `--option toolOffsetWords=mounted`.
3. **Gốc tọa độ phôi (WCS):** X, Y và Z của chương trình phải trùng với X, Y và Z của trò chơi tại A0 B0. Xoay WCS của gá đặt sao cho:
   - WCS X chạy dọc theo X của máy (từ trái sang phải khi bạn đứng đối diện bàn máy);
   - WCS Y hướng lên trên, đi ra khỏi bề mặt bàn (với chi tiết được dựng mô hình có Z hướng lên, WCS Y là +Z của mô hình);
   - WCS Z hướng từ chi tiết về phía trục chính (nằm ngang).

   Kiểm tra bộ ba trục của WCS trong khung nhìn trước khi xuất chương trình qua bộ hậu xử lý. Khi đó, bề mặt trên của chi tiết được gia công tới ở A90. Một nguyên công 3 trục tại A0 B0 cắt bề mặt của chi tiết đang hướng về phía trục chính.
4. **Gốc tọa độ:** đặt gốc tọa độ WCS trên trục toạ độ B (tâm của bàn xoay) khi có thể, ví dụ tại tâm bề mặt trên của phôi. Phép kiểm tra xoay phôi đến góc cố định của riêng CamCraft giả định rằng đường trục A và đường trục B đi qua gốc tọa độ. Đầu ra `G43.4` không phụ thuộc vào điều đó: trò chơi giữ mũi dao theo gốc tọa độ phôi mà bạn đặt.

## Hậu xử lý

Xuất chương trình qua bộ hậu xử lý như thường lệ và lưu chương trình thành tệp `.nc`. Chương trình:

- bắt đầu bằng `%` và một số `O`, và ghi `G21` (mm);
- bật `G43.4` trước chuyển động nghiêng đầu tiên, và ghi A và B trên các dòng lệnh `G00`/`G01`; tốc độ tiến dao tính bằng mm/min (`G94`);
- ghi các góc A và B của máy (A dương quay bề mặt bàn về phía trục chính, xem "Các câu hỏi còn mở");
- cho phép B vượt quá 360 deg: B đi theo đường ngắn nhất từ góc trước đó, nên một lượt chạy dao đi qua B 180 sẽ tiếp tục đến 190, không quay ngược về -170;
- giữa các nguyên công, nâng Z bằng `G91 G28 Z0` và quay A và B về vị trí số không (zero). Nếu lúc đó B đang ở 270 hoặc 360, B quay ngược lại đúng chừng đó trong khi Z đang ở vị trí đã nâng.

CamCraft từ chối xuất chương trình qua bộ hậu xử lý, và nêu đích danh trường hợp bị từ chối, khi gặp:

- góc A nằm ngoài khoảng -45..225 deg;
- một lần cắt làm A hoặc B quay nhiều hơn hẳn so với mức thay đổi của trục dao trong lần cắt đó. Điều này xảy ra gần A90, nơi B không còn ý nghĩa: nếu một đường chạy dao đi qua đường tâm của bàn trong khi dao nằm dọc theo đường đó, B phải quay nửa vòng tại đó. Hãy chia đường chạy dao hoặc nghiêng dao lệch khỏi phương thẳng đứng;
- một chu trình cố định ở tư thế nghiêng (`G81`-`G89` khi đang dùng `G43.4`).

## Nạp chương trình vào trò chơi

Sao chép tệp `.nc` vào thư mục mà trò chơi đọc chương trình từ đó, rồi mở tệp trên máy phay năm trục. Trò chơi hiển thị các dòng lệnh trên màn hình của nó.

## Phép thử an toàn đầu tiên: bộ chương trình chạy dao không cắt vào phôi

Trước tiên hãy dùng các chương trình trong `docs/tester-kits/horizontal-ab-5axis-mms2/`. Chúng giữ mũi dao cách khối lập phương 100 mm ít nhất 10 mm và không bao giờ cắt. Đọc README của thư mục đó để biết mỗi chương trình làm gì.

1. Đặt một khối lập phương 100 mm lên bàn, căn tâm trên trục toạ độ B. Dùng dao có đường kính tối đa 10 mm và chiều dài tối đa 80 mm.
2. Tại A0 B0, đặt G54 vào tâm bề mặt trên của khối lập phương. **Trong lần chạy đầu tiên, đặt G54 Y cao hơn bề mặt này 100 mm.** Khi đó mọi chuyển động đều diễn ra ở độ cao 100 mm phía trên khối lập phương.
3. Chạy `indexed_faces.nc` ở chế độ **single block** với **mức override thấp cho tốc độ tiến dao và chạy dao nhanh**, nếu trò chơi có các chức năng này. Quan sát từng dòng lệnh trước khi bạn bắt đầu dòng tiếp theo.
4. Khi lần chạy đầu tiên đạt yêu cầu, đặt G54 Y trở lại bề mặt và chạy lại chương trình. Sau đó chạy `tcp_cone.nc` theo cách tương tự.

## Những điều cần kiểm tra

- **Chương trình nạp được.** Hãy cho chúng tôi biết nếu trò chơi từ chối `%`, dòng `O0001`, `G43 Z200.` không có `H`, hoặc bất kỳ dòng lệnh nào khác. Ghi rõ dòng đó.
- **Chiều +A.** Tại dòng lệnh `A90.` đầu tiên, bề mặt bàn phải quay về phía trục chính. Nếu nó quay ra xa, hãy dừng lại: dấu của A trong tệp mô tả máy không đúng với trò chơi.
- **Chiều +B.** Trong `indexed_faces.nc`, dòng lệnh `B90.` đưa bề mặt của khối lập phương vốn ở phía +X (tại A0 B0) đến đối diện trục chính. Nếu bề mặt -X quay tới, dấu của B bị sai.
- **Điều khiển tâm mũi dao.** Trong `tcp_cone.nc`, mũi dao phải giữ nguyên tại một điểm trong khi A và B quay. Trong `indexed_faces.nc`, bốn hình vuông chạy ở phía trên bề mặt trên (B0, B90, B180, B-90) phải nằm ở cùng một chỗ trên khối lập phương.
- **B tiếp tục quay tới.** B tăng dần đến 270 ở các mặt bên và đến 360 ở hình côn. B không được quay ngược lại tại 180.
- **Không va chạm.** CamCraft chỉ kiểm tra thân dao với khối lập phương. CamCraft không biết hình dạng của tay xoay lắc, bàn máy hay vỏ trục chính. Hãy quan sát các bộ phận này khi A nghiêng về phía -45 và về phía 90.

## Những gì CamCraft không kiểm tra ở đây

- `camcraft-sim` không đọc được chương trình có từ lệnh A và B, nên phần mô phỏng phôi không chạy trên các chương trình đó. Các bài kiểm thử của bộ chương trình thử kiểm tra thân dao với khối lập phương bằng mô hình riêng của chúng.
- Phép kiểm tra máy của CamCraft đánh giá hành trình A, nhánh khớp của mỗi chuyển động, và X, Y và Z đúng như chương trình ghi (vị trí mũi dao theo gốc tọa độ phôi). Phép kiểm tra này không đánh giá vị trí của các bàn trượt khi dùng `G43.4`: trò chơi chuyển vị trí mũi dao thành vị trí các bàn trượt, và CamCraft không biết tâm của các trục quay nằm ở đâu. Một chương trình đạt kiểm tra vẫn có thể chạm giới hạn bàn trượt trong trò chơi.

## Các câu hỏi còn bỏ ngỏ

Hãy trả lời các câu hỏi này tại #7522. Mỗi câu trả lời sẽ làm thay đổi tệp mô tả máy, và một số câu làm thay đổi chương trình.

1. Đường trục toạ độ A nằm ở đâu so với gốc tọa độ máy, và tâm bàn B nằm ở đâu? Mặt trên của bàn cao hơn tâm B bao nhiêu?
2. Bàn quay theo chiều nào với +A và với +B?
3. Tốc độ chạy dao nhanh và tốc độ tiến dao cao nhất của X, Y, Z (mm/min) và của A và B (deg/min) là bao nhiêu?
4. Việc thay dao diễn ra ở đâu? Z0 của máy nằm ở đâu: đó có phải là vị trí lùi dao, cách xa bàn máy không?
5. Trò chơi có từ chối hoặc bỏ qua từ lệnh `H` trên `G43`/`G43.4` và từ lệnh `D` trên `G41`/`G42` không?
6. Màn hình hiển thị B có quay về đầu tại 360 deg, hay vẫn giữ giá trị nhiều vòng (ví dụ 720)?
7. Tốc độ trục chính cao nhất là bao nhiêu, và có bao nhiêu ổ chứa dao?
8. Trò chơi có chấp nhận `%` và dòng số `O` ở đầu chương trình không?

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
