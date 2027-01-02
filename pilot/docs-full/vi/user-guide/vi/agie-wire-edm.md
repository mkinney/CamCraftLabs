> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Xuất chương trình cho công việc trên Agie Classic Cut 2S

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

CamCraft ghi trực tiếp biên dạng danh nghĩa, bản kê tài nguyên và tập lệnh chi tiết. Công việc được mở ra với số bước ăn mòn bằng không. Nó yêu cầu thép khuôn dập nguội (vật liệu 0001), dây Berco Cut 0.25 mm và độ nhẵn tinh mục tiêu Ra 0.30 µm. Hãy kiểm tra công nghệ gia công đang có hiệu lực trên bộ điều khiển đã lắp đặt trước khi gán bất kỳ bước cắt nào. Bộ điều khiển tính các lượng bù và các lượt cắt tinh. Bản xem trước đường tâm dây của CamCraft dùng khe hở gia công tinh đại diện là 0.005 mm.

## Xuất chương trình từ không gian làm việc cắt dây EDM

1. Lắp **AGIECUT Classic 2S (template)** làm máy của gá đặt. Trong trình chỉnh sửa máy, mở **EDM** và thêm một bộ thông số cắt (condition) có ID **AGIE_QN2**, vai trò **rough** (gia công thô), đường kính dây **0.25 mm** và khe hở xem trước **0.005 mm**. Áp dụng thay đổi này cho máy đã lắp. Chọn **Agie Wire EDM (AgieVision)** trong danh sách chọn bộ hậu xử lý.
2. Định nghĩa phôi hình chữ nhật thẳng theo các trục toạ độ, có kích thước trên hình chiếu bằng tối đa 350 × 250 mm. Chọn chiều dày phôi 15, 20, 40 hoặc 80 mm. Phôi và gốc tọa độ gia công gộp lại phải nằm gọn trong phạm vi đó. Kiểm tra điểm chuẩn gia công đã thiết lập và hành trình trục toạ độ khả dụng trên Agie Control. CamCraft từ chối các hồ sơ máy có khai báo giới hạn hành trình X hoặc Y, vì bản xem trước của nó không thể kiểm tra toàn bộ đường chạy dao lưu sẵn trên bộ điều khiển theo giới hạn đó. Đặt gốc tọa độ gia công đầu tiên, không xoay, trên mặt trên của phôi. Vị trí XY của nó xác định tọa độ của công việc.
3. Dùng một chi tiết gia công đã dựng mô hình và tạo một **Wire Contour**. Đối với hai đến chín chày trên cùng một phôi, làm theo mục **Nhóm các chày được giữ cố định** bên dưới. Đối với một lỗ mở của cối, làm theo mục **Chọn lỗ mở của cối** bên dưới. Đối với hai lỗ mở trên một tấm, làm theo mục **Gộp hai lỗ mở của cối trên một tấm** bên dưới. Đối với chày, chọn toàn bộ mô hình chày. Dùng chày có các cạnh thẳng, thành thẳng đứng và hai đầu phẳng nằm tại các mặt phẳng của phôi. Các bề mặt nghiêng góc được hỗ trợ. Chừa ít nhất 0.4 mm phôi xung quanh đa giác danh nghĩa. Các góc nhọn có thể cần nhiều phôi hơn: bộ hậu xử lý còn kiểm tra giao điểm của hai đường bề mặt đã bù và vùng dây quét qua tại góc đó. CamCraft kiểm tra từng góc bằng lượng bù gia công thô đã đo cho chiều dày phôi đã chọn. Phần lề phôi đã bao gồm bán kính dây 0.125 mm. Một số biên dạng lõm vào được hỗ trợ. Một góc trong hẹp sẽ không đạt nếu lượng bù gia công thô cho chiều dày phôi đã chọn để lại hơn 0.002 mm tại đỉnh danh nghĩa. Các đoạn ngắn và các bề mặt nằm sát nhau sẽ không đạt nếu các đường chạy dao gia công thô kề nhau có thể chạm nhau. Chày phải có một bề mặt ngoài thẳng cho phép đoạn vào dao nằm hoàn toàn ở phía phần bỏ đi. Các thân khối bổ sung, biên dạng con được chọn riêng, lỗ và bậc đều bị từ chối. Chọn dây 0.25 mm và bộ thông số cắt **AGIE_QN2**. Đặt các mặt phẳng gia công tại mặt trên và mặt dưới của phôi, và chỉ định cách giữ chày. Thiết lập giữ này xác nhận rằng chày được đỡ khi nó được cắt rời. Giữ dây thẳng đứng. Cắt côn, bốn trục, burnout, các lượt cắt tinh chỉ định riêng, cầu vật liệu giữ chi tiết và mô hình đồ gá không được hỗ trợ.
4. Đặt tâm của một lỗ xỏ dây 2 mm khoan sẵn trong phần bỏ đi. Toàn bộ lỗ phải nằm bên trong phôi. Bảo đảm đường tiếp cận vuông góc đến phần bên trong của một bề mặt thẳng, với đoạn vào dao dài ít nhất 3 mm và ít nhất 3 mm bề mặt thẳng ở mỗi bên của điểm vào dao. Tạo nguyên công.
5. Mở **Post**, chọn **One program** (một chương trình) và giữ nguyên các thiết lập chung của bộ hậu xử lý ở giá trị mặc định. Trong **Wire EDM technology**, đặt **Separation cut length (mm)** thành **1.0**. Với biên dạng kín, nếu giá trị này bằng không thì đoạn cắt tách rời chưa được xác định và việc xuất chương trình bị chặn. Đối với đường cắt đứt hở, xem **Hậu xử lý một đường cắt đứt hở thẳng**. Chiều dài này áp dụng cho đoạn tách rời mà Agie Control tạo ra. Kiểm tra vị trí của đoạn đó, các lượt cắt tinh và trình tự cắt rời trong bản xem trước công việc của bộ điều khiển. Nhập thư mục cha và một **Job folder name** (tên thư mục công việc) mới, chẳng hạn `PUNCH40`. Dùng tối đa tám chữ cái in hoa hoặc chữ số, bắt đầu bằng một chữ cái. Bộ hậu xử lý ghi ra toàn bộ thư mục sau khi kiểm tra hợp lệ. Để giữ lại công việc trước đó, hãy đặt tên khác cho công việc mới.

### Chọn lỗ mở của cối

Dùng một tấm được giữ lại dày 20 mm, có một lỗ mở xuyên, hai mặt đầu phẳng và thành thẳng đứng. Các chiều dày tấm khác bị từ chối: bộ điều khiển chỉ mới kiểm tra chu trình cắt cối ở 20 mm. Trong thẻ **Geometry** của Wire Contour, chọn **Edges** rồi nhấp đúp vào một cạnh của viền trên lỗ mở để lấy toàn bộ viền, hoặc Ctrl+nhấp hay Shift+nhấp từng cạnh nối liền của nó. Đặt phía dây là **Die** và đặt **Freed piece captured** khi gá đặt giữ được phần lõi được cắt rời. CamCraft so sánh viền đã chọn với lỗ mở trên suốt chiều cao của tấm. Hốc kín, cạnh ngoài hoặc viền không đầy đủ đều bị từ chối.

Các góc bo tròn của một khối đặc (mô hình STEP) được viết thành các cung. CamCraft đọc lại từng cung từ lưới của mô hình, như Wire Contour làm, và đối tượng ISO có cùng các dòng `G03` như đối với bản vẽ của lỗ mở. Khi đó các điều kiện của **Lỗ cối từ một chuỗi DXF gồm các đoạn thẳng và cung** được áp dụng. Nếu các cung không thể viết được, CamCraft dùng các mặt vát làm thành vách thẳng, và thông báo từ chối cũng nêu rõ lý do vì sao các cung không được viết.

Một lỗ mở bằng các thành vách thẳng phải lồi. Bộ điều khiển bù đường cắt cối về phía trong lỗ mở, vì vậy mỗi góc của lỗ mở là một góc trong của tấm. Một góc sẽ không đạt nếu lượng bù gia công thô của hàng 20 mm (0.245 mm) để lại hơn 0.002 mm tại đỉnh danh nghĩa. Góc vuông không đạt. Các mặt vát của một lưới, như ở hai đầu được chia mặt của ví dụ, thì đạt khi chúng đủ dài để giữ các góc gia công thô của chúng tách xa nhau. Chừa ít nhất 0.4 mm tấm và phôi giữa mỗi thành và cạnh phôi.

Đặt toàn bộ lỗ xỏ dây 2 mm bên trong lỗ mở. CamCraft cho dây vào thành thẳng gần nhất có đoạn vào dao từ lỗ dài ít nhất 3 mm và có ít nhất 3 mm thành thẳng ở mỗi bên của đường vào dao vuông góc. Điểm vào dao cách mỗi thành còn lại ít nhất 0.4 mm. Đối tượng ISO liệt kê lỗ mở danh nghĩa theo chiều ngược kim đồng hồ tính từ điểm vào dao, và tập lệnh gá đặt khai báo phía cối (`c_die`).

### Gộp hai lỗ mở của cối trên một tấm

Dùng một tấm được giữ lại có đúng hai lỗ mở xuyên, một gá đặt, phôi dày 20 mm và cùng một bộ thông số cắt dây **AGIE_QN2** cho cả hai nguyên công. Tấm phải là mô hình duy nhất, không có bản vẽ nào được đặt vào. Tạo một **Wire Contour** cho mỗi lỗ mở. Chọn viền trên của từng lỗ mở, nhập lỗ xỏ dây riêng của nó bên trong lỗ mở đó và xác nhận việc giữ phần lõi của nó. Mỗi lỗ mở phải đáp ứng các quy tắc của mục **Chọn lỗ mở của cối** ở trên. Chừa một dải tấm trống theo phương X hoặc Y giữa hai vùng cắt. Vùng cắt của mỗi nguyên công bao gồm lỗ mở, lỗ xỏ dây của nó, đoạn vào dao 3 mm, góc gia công thô xa nhất và bán kính dây 0.125 mm. Tạo cả hai nguyên công và xuất vào một thư mục công việc mới có tên dài tối đa bảy ký tự. CamCraft từ chối chày và cối trong cùng một nhóm, cùng một lỗ mở được chọn hai lần, tấm có số lỗ mở khác và AGIE_BERCO_RA035.

Chạy ví dụ gốc có hai lỗ mở từ thư mục gốc của dự án.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Thư mục `DUODI20` chứa hai tệp ISO, một tệp SBR và một tệp SBL. Nguyên công bên trái `CUT1` xỏ dây tại X−35.5 Y0. Nguyên công bên phải `CUT2` xỏ dây tại X24.5 Y0. Cả hai nguyên công đều khai báo phía cối (`c_die`) và tham chiếu đến cùng một cấp chất lượng CCB030. Gán hàng TECCUT cho từng nguyên công.

Trong lần kiểm tra ngoại tuyến trên bộ điều khiển, mỗi nguyên công hiển thị **Matrijs** và `CCB030[4]` sau TECCUT, với các lượng bù 0.245, 0.155, 0.140 và 0.134 mm về phía trong lỗ mở của nó. Phép kiểm tra hình thức (formal check) không báo lỗi nào. Trên đồ thị mô phỏng, lượt cắt chính của cả hai lỗ mở được cắt trước, sau đó đến hai đoạn tách rời 1 mm, rồi ba lượt cắt tinh của `CUT1` và ba lượt cắt tinh của `CUT2`. Không có chuyển động cắt nào đi ngang qua tấm giữa hai lỗ mở. Đỡ cả hai phần lõi trước khi bộ điều khiển cắt rời từng đoạn tách rời. Kiểm tra từng lượng bù vào phía trong và việc cắt rời cả hai phần lõi trong bản xem trước của bộ điều khiển trước khi chạy công việc.

<a id="qn2-offsets-by-stock-thickness"></a>

### Lượng bù QN2 theo chiều dày phôi

Agie Control đã tính các lượng bù tâm dây này trên các bề mặt ngoài thẳng của một chày hình chữ nhật mẫu dựng riêng để thử. Tất cả kích thước tính bằng milimét. Công việc AgieVision gửi hình học danh nghĩa. Công nghệ lưu sẵn trên bộ điều khiển áp dụng từng lượng bù. Phần xem lại của bộ hậu xử lý nêu các lượng bù của chiều dày đã chọn. Kiểm tra chúng trên bộ điều khiển trước GRAFICHECK và FORMALCHECK.

| Chiều dày phôi | Gia công thô | Cắt tinh 1 | Cắt tinh 2 | Cắt tinh 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Phép kiểm tra khoảng hở làm tròn lên tổng của lượng bù gia công thô và bán kính dây đến phần mười milimét kế tiếp. Với bốn chiều dày này, kết quả là 0.4 mm trên bề mặt thẳng. Tại góc nhọn, bộ hậu xử lý kiểm tra riêng phần mũi nhọn giao nhau (miter) cho chiều dày đó. Các chiều dày khác bị từ chối. Chúng cần số đo riêng trên bộ điều khiển.

### Yêu cầu Ra 0.35 µm cho một chày 20 mm

Đối với một chày hình đa giác kín bằng thép khuôn dập nguội dày 20 mm, bạn có thể yêu cầu chất lượng **CCB035** thay cho CCB030. Thêm một điều kiện máy đã lắp với ID **AGIE_BERCO_RA035**, vai trò **rough** (gia công thô), đường kính dây **0.25 mm** và khe hở xem trước **0.005 mm**. Chọn **AGIE_BERCO_RA035** trong trường điều kiện của Wire Contour. Tệp dự án lưu lại lựa chọn này. Công việc yêu cầu **Ra 0.35**, **Te 1.50** và **Tkm 1.00**, với tùy chọn tốc độ (**Snelheid** trên bộ điều khiển) được bật và hai tùy chọn còn lại bị tắt. Công việc không gán sẵn công nghệ nào: sau khi nhập, phần gia công hiển thị **CCB035[0]**. Tất cả các tệp khác của công việc giống như với CCB030.

Trên bộ điều khiển ngoại tuyến, phần đầu TECCUT của yêu cầu này hiển thị **TYPE:VS**, và TECCUT chọn sẵn công nghệ Ra 0.35 **`estbca25nsn060b035020`**. Hãy nhận diện công nghệ theo tên này. Số ở cột TECCUT đầu tiên là khoảng cách so khớp, thay đổi theo yêu cầu; đó không phải số hàng. Khi đã gán công nghệ này, phần gia công có **5 lượt chạy dao** (lượt cắt chính và bốn lượt cắt tinh) với các lượng bù sau: **0.234, 0.189, 0.154, 0.139 và 0.129 mm**. Lượt cắt tinh cuối chạy theo chiều của lượt cắt chính và kết thúc trên bề mặt biên dạng. Nếu phần đầu, công nghệ được chọn sẵn, số lượt chạy dao hoặc các lượng bù khác đi, hãy dừng lại và không cắt. Ra là giá trị yêu cầu; chỉ một lần cắt thật mới đo được bề mặt.

CamCraft từ chối AGIE_BERCO_RA035 đối với các chiều dày phôi khác, lỗ cối, đường cắt đứt hở, nhóm chày và đường tròn DXF hoặc hình đường đua (racetrack). Không tệp nào được ghi. Hãy dùng AGIE_QN2 cho các công việc đó.

Chạy `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` vào một thư mục `FINE20` mới.

### Yêu cầu dây cắt Cobra Cut D 0.25 mm cho một chày 40 mm

Đối với một chày hình đa giác kín bằng thép khuôn dập nguội dày 40 mm, bạn có thể dùng dây cắt Cobra Cut D 0.25 mm. Thêm một điều kiện máy đã lắp với vai trò **rough** (gia công thô), đường kính dây **0.25 mm** và khe hở xem trước **0.005 mm**, rồi chọn nó trong trường điều kiện của Wire Contour. Mỗi điều kiện yêu cầu một tên chất lượng riêng:

| Điều kiện | Chất lượng | Yêu cầu | Số lượt chạy dao | Lượng bù tính bằng mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, ba tùy chọn bị tắt | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, ba tùy chọn bị tắt | 3 | 0.245, 0.165, 0.140 |

Cả chi tiết và phần gia công đều đặt dây **Cobra Cut D 0.25**. Công việc giữ đường cắt tách rời 1 mm. CamCraft dùng lượng bù đầu tiên của chất lượng đó cho các phép kiểm tra khoảng hở khi gia công thô. Các lượng bù này lấy từ hai công việc ngoại tuyến tổng hợp. Chúng là các giá trị chuyển động; chỉ một chi tiết thật mới đo được bề mặt. Trước khi gán TECCUT, hãy kiểm tra rằng bộ điều khiển hiển thị Cobra Cut D 0.25, chất lượng đã yêu cầu và số lượt chạy dao. Nếu có một mục khác đi, hãy dừng lại và không cắt.

CamCraft từ chối AGIE_COBRA_RA030 và AGIE_COBRA_RA070 đối với các chiều dày phôi khác, lỗ cối, đường cắt đứt hở, nhóm chày và đường tròn DXF hoặc hình đường đua (racetrack). Không tệp nào được ghi.

## Thử chày tổng hợp

Từ thư mục gốc của dự án, chạy tập lệnh được cung cấp bằng một bản dựng CLI CamCraft cục bộ cho máy tính để bàn.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Tập lệnh nhập một chày hình chữ nhật nguyên bản 40 × 20 × 20 mm, đặt nó trong phôi 80 × 60 × 20 mm và đặt điểm xỏ dây tại X−30 Y0. Lệnh gọi bộ hậu xử lý của nó chọn đường cắt tách rời bằng `options: {separationLengthMm: 1.0}`. Mặt trên của phôi là Z0 trong công việc. Thư mục `PUNCH40` chứa biên dạng danh nghĩa trong `PUNCH40.ISO`, tham chiếu nhập của nó trong `PUNCH40.SBR`, còn chi tiết, điểm bắt đầu và chất lượng yêu cầu nằm trong `PUNCH40.SBL`. Đích đã tồn tại sẽ bị từ chối. Sửa tên đầu ra trong tập lệnh để tạo một công việc khác.

Đối với đường vào dao xiên, chạy `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` với một đích `POLY20` mới. Chày ngũ giác này có một bề mặt vào dao nghiêng theo tỷ lệ 3:4. Từ lỗ xỏ dây tại X−20.5 Y6, dây tiến đến X−12.5 Y0 theo phương vuông góc với bề mặt đó, tại điểm giữa của nó.

Chạy `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` cho một bề mặt vào dao 7:10. Công việc `SLOPE20` giữ lỗ khoan tại X−20.5 Y6. Đường vào dao vuông góc của nó rơi vào giữa các tọa độ ISO năm chữ số thập phân. CamCraft có thể dịch điểm vào dao tối đa 0.00001 mm về phía phế liệu mà vẫn giữ nguyên đoạn dẫn vào, chỗ dành cho đường cắt tách rời và khoảng hở của lượt gia công thô. Cả hai công việc đều mở ra với số bước ăn mòn bằng không, giống như công việc hình chữ nhật.

Chạy `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` cho một rãnh khuyết lõm vào rộng 20 mm, sâu 1 mm. Công việc `NOTCH20` đi vào tại X−20 Y0 từ lỗ tại X−30 Y0. Đỉnh danh nghĩa của rãnh khuyết nằm tại X0 Y9. Công việc mở ra với số bước ăn mòn bằng không, giống như các công việc khác.

Chạy `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` cho một lỗ cối. Tập lệnh chọn toàn bộ mép trên của một tấm 60 × 60 × 20 mm trong phôi 70 × 70 × 20 mm. Lỗ 38 cạnh có các thành thẳng tại X±12.5 và hai đầu bán nguyệt ghép từ các mặt phẳng nhỏ. Công việc `DIE20` đi vào thành tại X−12.5 Y0 từ lỗ tại X−5.5 Y0. Nó mở ra với số bước ăn mòn bằng không. Tập lệnh gá đặt của nó là gá đặt của chày nhưng ở phía cối.

## Nhóm các chày được giữ cố định

Dùng một gá đặt với phôi 20 mm và từ hai đến chín chày được dựng mô hình đầy đủ. Tạo một **Wire Contour** cho mỗi chày. Chọn mô hình chày, phía dây **Punch** và cùng một dụng cụ cắt dây cùng điều kiện **AGIE_QN2** cho tất cả. Cho mỗi nguyên công một lỗ xỏ dây riêng, và xác nhận riêng cho từng chày rằng chày đó được giữ cố định khi bị cắt rời. Mỗi mô hình phải là chày của một nguyên công. Một mô hình khác, một bản vẽ được đặt vào, một lỗ cối, một đường cắt đứt hở hoặc một nguyên công thứ mười đều bị từ chối.

Giữ một dải trống dọc theo X hoặc Y giữa các vùng cắt hoàn chỉnh của mọi cặp chày, kể cả hai chày không liền kề nhau trong chương trình. Vùng của mỗi chày gồm khối đặc, lỗ xỏ dây, đoạn dẫn vào 3 mm, góc gia công thô xa nhất của hàng 20 mm và bán kính dây 0.125 mm. CamCraft từ chối công việc khi hai vùng không tách rời nhau, và thông báo nêu tên hai phần gia công đó. Phép kiểm tra này có thể từ chối một số bố trí lồng nhau hoặc chéo vốn an toàn.

Chọn một tên công việc mới gồm tối đa bảy chữ cái và chữ số. Bộ hậu xử lý thêm một chữ số vào tên cho mỗi đối tượng ISO, ví dụ `PAIR201.ISO` và `PAIR202.ISO`. Một tệp SBR duy nhất liệt kê tất cả đối tượng ISO, và một tệp SBL duy nhất có một nhóm với các phần gia công `CUT1`, `CUT2` và tiếp tục như vậy theo thứ tự trong chương trình. Tất cả phần gia công dùng gốc tọa độ của phôi và một chất lượng yêu cầu duy nhất. Mỗi phần gia công mở ra với số bước ăn mòn bằng không. Gán TECCUT cho từng phần gia công. Trong phần xem trước của bộ điều khiển, hãy kiểm tra trình tự của các lượt cắt biên dạng và đường cắt tách rời, cùng với lỗ xỏ dây của từng phần gia công. Bộ điều khiển có thể hoàn tất các lượt cắt biên dạng của tất cả chày trước khi bắt đầu các đường cắt tách rời của chúng.

Chạy ví dụ nguyên bản từ thư mục gốc của kho mã:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Chày hình chữ nhật bên trái bắt đầu tại X-30 Y0. Chày năm cạnh bên phải bắt đầu tại X1 Y0. Sao chép cả bốn tệp của thư mục `PAIR20` cùng nhau.

Ví dụ ba chày ghi một công việc `TRIO20` gồm năm tệp. Ví dụ dạng lưới đặt chín chày hình chữ nhật với bước 32 mm trên phôi 120 × 100 × 20 mm và ghi mười một tệp vào thư mục `NINE20`. Mỗi chày bắt đầu cách tâm của nó 13 mm về bên trái.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Hậu xử lý một đường cắt đứt hở thẳng

Dùng thép khuôn dập nguội 20 mm, Berco Cut 0.25 mm và AGIE_QN2. Dựng mô hình khối đặc được giữ lại thành một lăng trụ cao bằng toàn bộ phôi. Chọn cạnh thành thẳng song song với X hoặc Y chạm tới các bề mặt đối diện của phôi hình chữ nhật. Trong **Geometry**, chọn **Left** hoặc **Right** sao cho mạch cắt nằm ở phía phế liệu khi đi dọc theo chuỗi đã chọn. Bỏ chọn **Start hole stated**. Bộ hậu xử lý AgieVision kéo dài mỗi đầu của đường cắt danh nghĩa thêm 4 mm ra khoảng trống ngoài phôi. Nó dùng một đường tiếp cận vuông góc riêng ở mỗi đầu.

Kẹp độc lập cả hai phần được tạo thành. Giữ các kẹp nằm ngoài toàn bộ đường chạy dao của dây, các đoạn đuôi 4 mm và cả hai đường tiếp cận 3 mm. Lượt gia công thô cắt rời phần phôi thừa trước ba lượt cắt tinh tiếp theo. Nếu chỉ có bộ hứng thì phần phôi cắt rời vẫn có thể xê dịch. Đặt tâm phôi vào trung điểm của các hành trình X và Y đã lắp đặt. Trong **Passes**, xác nhận **Both pieces clamped through all passes** và **Stock centered in installed XY travel**. Bộ hậu xử lý kiểm tra các đoạn đuôi ngoài phôi, các điểm tiếp cận, gốc tọa độ phôi và vùng bao của dây so với hành trình 350 × 250 mm đã định tâm. Nó dùng lượng bù gia công thô của hàng 20 mm (0.245 mm) cộng với bán kính dây 0.125 mm. Dùng khoảng hở chạy ra từ 3.6 mm trở xuống.

Chọn **Agie Wire EDM (AgieVision)**, đặt **Separation cut length (mm)** bằng không và chọn một thư mục đầu ra mới. Bộ điều khiển đổi chiều chạy ngang qua chi tiết luân phiên giữa các lượt liên tiếp. Sau TECCUT, bốn lượt chạy dao của hàng 20 mm được bù 0.245, 0.155, 0.140 và 0.134 mm về phía phế liệu. Xem lại phép kiểm tra chính thức và bốn lượt cắt được vẽ ra trước khi gia công.

Chạy một trong hai ví dụ nguyên bản từ thư mục gốc của kho mã:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Các ví dụ chọn hai phía đối diện của phôi tổng hợp 80 × 60 × 20 mm. Mỗi ví dụ ghi một công việc AgieVision, tên là `LOWER20` hoặc `UPPER20`. Mỗi công việc mở ra với số bước ăn mòn bằng không và không có đường cắt tách rời. Công việc bên trái có phía `c_left` và công việc bên phải có `c_right`. Điểm vào dao `stp1` và điểm ra dao `stp2` nằm cách các bề mặt đối diện của phôi 4 mm ra phía ngoài và cách đường cắt 3 mm về phía phế liệu. Gán hàng TECCUT tương ứng trên bộ điều khiển trước khi kiểm tra chính thức.

## Chày từ đường tròn DXF hoặc hình đường đua (racetrack)

Tạo phôi hình hộp dày 20 mm, nhập một biên dạng DXF và đặt nó lên mặt trên của phôi. Tạo một chày **Wire Contour** thẳng đứng có giữ phần cắt rời. Trong **Geometry**, chọn chuỗi khép kín của đường bao chày. Chuỗi phải là một `CIRCLE` của DXF, hoặc một hình rãnh (racetrack) gồm hai đoạn thẳng và hai đối tượng `ARC` nửa đường tròn tiếp tuyến có cùng bán kính. Các cạnh thẳng phải dài ít nhất 6 mm. Các hình học khác của bản vẽ phải nằm ngoài vùng cắt.

Bộ tạo đường chạy và các luật dây dùng một đa giác bao lấy mỗi cung tròn thực trong phạm vi 0.000025 mm. Đối tượng ISO của AgieVision chứa các cung danh nghĩa: các khối lệnh `G03` với tâm cung chính xác dưới dạng giá trị tương đối `I` và `J`. Bộ điều khiển tự áp dụng lượng bù dây của nó. Script gá đặt là script của chày được dựng mô hình.

Công việc AgieVision có các giới hạn sau:

- Hình rãnh có các cạnh thẳng song song với X hoặc Y. Đặt lỗ xỏ dây bên ngoài một cạnh thẳng, cách ít nhất 3 mm, và cạnh đó phải còn ít nhất 3 mm ở mỗi bên của đường vào dao vuông góc.
- Đường tròn có bán kính từ 6 đến 15 mm. Đặt lỗ xỏ dây trên một bán kính nằm ngang hoặc thẳng đứng, ở ngoài đường tròn ít nhất 3 mm. Đối tượng ISO bắt đầu tại điểm đó của đường tròn và có hai nửa đường tròn. Bộ điều khiển thực hiện đoạn tách rời 1 mm dọc theo đường tròn.
- Các tâm, bán kính và điểm đầu cuối của cung phải nằm trên lưới ISO năm chữ số thập phân.
- Phôi phải còn ít nhất 0.4 mm bên ngoài mỗi điểm cực trị của cung, và toàn bộ lỗ phải nằm bên trong phôi. Phần còn lại của bản vẽ phải nằm bên ngoài chính vùng đó.

Lỗ cối có cung tròn, các chiều cao phôi khác và các nhóm đều bị từ chối. Chạy các ví dụ gốc từ thư mục gốc của kho mã, mỗi ví dụ với một thư mục đích mới:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Công việc `RACE20` có một hình rãnh R10, được dời đi và xoay 90 độ, với tâm các đầu tròn tại X−6 Y1 và X10 Y1. Công việc `CIRCLE20` có một đường tròn R10 với lỗ tại X−17 Y0. Công việc `NORTH15` có một đường tròn R15 với lỗ tại X0 Y22.

## Chày từ một vòng DXF lồi gồm các đoạn thẳng và cung tiếp tuyến

Một chuỗi DXF khép kín gồm các đối tượng `LINE` và `ARC` không phải là đường tròn hay hình rãnh cũng có thể làm chày. Chọn chuỗi như đối với hình rãnh. Áp dụng các điều kiện sau:

- Mỗi điểm nối phải tiếp tuyến, và vòng phải lồi: mỗi cung quay ngược chiều kim đồng hồ quanh chày, tối đa 180 độ. Các cung có thể có bán kính khác nhau từ 0.5 đến 20 mm.
- Vòng có ít nhất một cạnh thẳng và nhiều nhất 128 đoạn.
- Ít nhất một cạnh thẳng song song với X hoặc Y. Đặt lỗ xỏ dây bên ngoài cạnh đó, cách ít nhất 3 mm, và cạnh đó phải còn ít nhất 3 mm ở mỗi bên của đường vào dao vuông góc. Các cạnh khác có thể xiên.
- Tất cả các điểm nối và tâm cung phải nằm trên lưới ISO năm chữ số thập phân. Bộ hậu xử lý kiểm tra bình phương bán kính chính xác ở cả hai đầu của mỗi cung và hướng tiếp tuyến tại mỗi điểm nối theo đơn vị lưới.
- Phôi phải còn ít nhất 0.4 mm bên ngoài mỗi điểm cực trị của vòng, và toàn bộ lỗ phải nằm bên trong phôi. Phần còn lại của bản vẽ phải nằm bên ngoài chính vùng đó.

Bộ tạo đường chạy và các luật dây dùng một đa giác có tối đa 2,048 (hai nghìn không trăm bốn mươi tám) đỉnh, bao lấy mỗi cung tròn thực trong phạm vi 0.000025 mm. Đối tượng ISO của AgieVision giữ nguyên từng điểm đầu cuối và tâm cung danh nghĩa. Bộ điều khiển tự áp dụng lượng bù dây của nó cho mỗi cung và mỗi đoạn thẳng.

Chạy các ví dụ gốc từ thư mục gốc của kho mã, mỗi ví dụ với một thư mục đích mới:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Công việc `ROUND20` có bốn cung ở góc với bán kính xen kẽ 6 và 4 mm, và lỗ tại X0 Y−21. Công việc `THREEARC` có ba cung R5 quét khoảng 143.13, 126.87 và 90 độ, một cạnh thẳng xiên, và lỗ tại X12 Y−12.

## Lỗ cối từ một chuỗi DXF gồm các đoạn thẳng và cung

Một chuỗi DXF khép kín gồm các đối tượng `LINE` và `ARC` có thể là một lỗ cối trong tấm dày 20 mm. Lỗ có thể có phần lõm ngược (reentrant): các phần của tấm có thể nhô vào trong lỗ. Đặt phía dây là **Die**, chọn chuỗi như đối với chày, đặt lỗ xỏ dây bên trong lỗ cối và đặt **Freed piece captured**. Áp dụng các điều kiện sau:

- Mỗi cung nối tiếp tuyến với các đoạn kề nó. Chỉ hai thành thẳng mới có thể gặp nhau tại một góc sắc (không bo tròn).
- Góc sắc (không bo tròn) tại chỗ tấm nhô vào lỗ cối được chấp nhận: bộ điều khiển cho dây đi vòng quanh góc đó. Góc sắc phía trong của tấm không đạt nếu lượng bù gia công thô (0.245 mm) để lại hơn 0.002 mm tại đỉnh. Hãy dùng góc lượn tại đó.
- Cung quay ngược chiều kim đồng hồ trong lỗ cối đi ngược chiều kim đồng hồ (góc lượn phía trong của tấm) phải có bán kính lớn hơn lượng bù gia công thô, 0.245 mm. Bộ điều khiển không từ chối cung nhỏ hơn: nó bỏ cung đó khỏi mỗi lượt cắt có lượng bù lớn hơn bán kính cung, và cắt thành góc sắc (không bo tròn). CamCraft từ chối cung đó. Tất cả các cung có bán kính từ 0.5 đến 20 mm.
- Các thành không kề nhau phải cách nhau hơn hai lần lượng bù gia công thô cộng với góc gia công thô dài nhất, khoảng 1 đến 1.2 mm.
- Ít nhất một thành thẳng song song với X hoặc Y. Đặt lỗ ở phía trong lỗ cối, cách thành đó ít nhất 3 mm, và thành đó phải còn ít nhất 3 mm ở mỗi bên của đường vào dao vuông góc. Toàn bộ lỗ 2 mm cách mọi thành hơn 1 mm, và đường dẫn vào thẳng cách mọi thành khác hơn 0.4 mm. CamCraft đi vào thành gần nhất thỏa các điều kiện đó.
- Tất cả các điểm nối và tâm cung phải nằm trên lưới ISO năm chữ số thập phân, với bình phương bán kính bằng nhau ở cả hai đầu của mỗi cung. Bộ điều khiển dời tâm của cung có hai bán kính chênh nhau một chút và không vẽ đường chạy dao nào khi chúng chênh nhau nhiều hơn.
- Chừa lại ít nhất 0.4 mm vật liệu tấm giữa mỗi thành và điểm cực trị của cung trên lỗ cối với mép phôi. Các hình học khác của bản vẽ không được chạm hoặc đi vào lỗ cối.

Đối tượng ISO liệt kê lỗ cối danh nghĩa theo chiều ngược kim đồng hồ từ điểm vào dao, bằng các khối lệnh `G01`, `G02` và `G03` cùng tâm tương đối `I`/`J`. Script gá đặt là gá đặt cối (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Công việc `REENT20` có các góc R2, một răng với hai đỉnh nhọn trên thành bên phải, một lưỡi nhô với đầu tròn R4 trên thành phía trên, và lỗ tại X0 Y−7. Trên một bản sao ngoại tuyến của phần mềm điều khiển, công việc được nhập với số bước bằng không, nhận được hàng TECCUT cho 20 mm và đạt FORMALCHECK. Đồ thị cho thấy lượt gia công thô nằm bên trong lỗ cối, một cung đồng tâm cho mỗi góc lượn, một đoạn chuyển hướng lượn tròn quanh mỗi đỉnh răng và đoạn tách rời 1 mm trước điểm vào dao.

## Mở công việc trong Agie Control

Giữ tất cả các tệp trong thư mục công việc ở cùng một chỗ. Một nhóm chày có một đối tượng ISO cho mỗi mục gia công (work): nhập từng đối tượng. Trong trình quản lý tệp của bộ điều khiển, mở **Imp/exp** và nhập đối tượng ISO vào **ISO Sys**. Sau đó nhập SBL vào **SBL Sys**, giữ tệp SBR tương ứng bên cạnh SBL. Trong danh sách phôi, chọn **New workpiece → Script Files**, chọn SBL đã nhập và xác nhận bằng **OK**.

Chọn phôi vừa được tạo. Sau khi nhập lại, phôi tạo trước đó có thể vẫn giữ các bước gia công của nó. Đối chiếu hình học ISO và lỗ xỏ dây của mục gia công mới với gá đặt. Kiểm tra rằng mục gia công mới hiển thị **[0]**. Lúc này **FORMALCHECK** phải báo công nghệ chưa được xác định.

1. Mở **Work Details** trên mục gia công mới. Kiểm tra thép **0001**, dây **Berco Cut 0.25**, chiều cao phôi bạn đã chọn (**15**, **20**, **40** hoặc **80 mm** cho chày, **20 mm** cho cối) và chất lượng gia công đang có hiệu lực. Các giá trị **CCB030** được yêu cầu là **Ra 0.30**, **Te 1.50** và **Tkm 1.00**, với ba tùy chọn bị tắt. Đối với **CCB035**, Ra được yêu cầu là **0.35** và tùy chọn tốc độ được bật. Kiểm tra hai tùy chọn mà bộ điều khiển hiển thị. Một chất lượng có sẵn trong máy mang cùng tên có thể chứa các giá trị khác.
2. Nếu có giá trị hiển thị nào khác, hãy dùng **Quality → Define** trên mục gia công này để chọn các giá trị được yêu cầu. Xác nhận các thiết lập đang có hiệu lực trước khi tiếp tục.
3. Mở **Technology**, chọn **TECCUT** và chọn **Assign** trên hàng phù hợp. Xem xét các bước được tạo ra. Các lượng bù gia công thô và cắt tinh sửa phải khớp với hàng của chiều dày phôi đã chọn trong [lượng bù QN2 theo chiều dày phôi](#qn2-offsets-by-stock-thickness), theo đúng thứ tự đó. Phần xem lại của bộ hậu xử lý nêu cùng bốn lượng bù đó. Riêng với **CCB035**, thay vào đó hãy kiểm tra tên công nghệ và năm lượng bù trong mục **Yêu cầu Ra 0.35 µm cho một chày 20 mm**. Tấm cối và đường cắt đứt hở luôn dày 20 mm, nên chúng dùng hàng 20 mm. Đối với phôi 20 mm, các lượng bù là **0.245, 0.155, 0.140 và 0.134 mm**.
4. Chạy **FORMALCHECK**. Xem xét các lỗi và cảnh báo. Lưu chi tiết và chạy **GRAFICHECK**. Kiểm tra chuẩn XY và hành trình đã cài đặt, đường tiếp cận từ lỗ và phần bù dao: bên ngoài đối với chày, bên trong đối với lòng cối. Kiểm tra đoạn cắt tách rời 1 mm, trình tự cắt sửa và việc đỡ để chày hoặc lõi phế được nhả ra. CamCraft không ra lệnh tạm dừng để thao tác thủ công trước đoạn cắt tách rời.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=vi&commit=485ba2026fa8702e87091060be95f53cab10e857) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=vi&commit=485ba2026fa8702e87091060be95f53cab10e857).
