+++
title = "Các kiểm tra cho gia công đa trục"
description = "Tầm với và hành trình, dung sai nghiêng, va chạm của dao và đầu kẹp dao, xoay phân độ, và những gì bị từ chối hoặc chỉ bị cảnh báo."
weight = 5
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Bất cứ điều gì bị một kiểm tra đánh dấu là không an toàn đều chặn việc hậu xử lý. Các kiểm tra dưới đây chạy cho gia công đa trục. Mỗi mục cho biết nó kiểm tra được gì và không kiểm tra được gì.

## Kiểm tra máy: tầm với và hành trình theo từng trục toạ độ

Trước khi một chương trình được hậu xử lý, kiểm tra máy đối chiếu các chuyển động đã lưu đệm của mọi nguyên công với tệp của máy đang gắn, mỗi vấn đề một câu. Đối với chuyển động nghiêng và chuyển động trục quay, nó thông báo:

- chuyển động làm nghiêng dao nhưng máy không khai báo trục quay nghiêng nào;
- chuyển động ra lệnh cho một chữ cái trục quay mà máy không khai báo trục toạ độ tương ứng;
- góc được lệnh nằm ngoài hành trình của trục quay đó (nó in ra phạm vi);
- một trục quay đơn lẻ quanh X không thể đạt tới tư thế đó, xét theo trục dao;
- lệnh quay C của trục chính trên máy không có trục toạ độ C, hoặc nằm ngoài hành trình của nó.

Máy không khai báo hành trình cho một trục toạ độ nào thì trục đó không được kiểm tra hành trình ("the unstated-limit law" (quy tắc giới hạn không khai báo)). Hãy đối chiếu các con số trong tệp mô tả máy của bạn với sổ tay của máy. Nếu số lỗi vượt quá giới hạn của báo cáo, phần còn lại chỉ được đếm số lượng.

Khi từ chối do hành trình trên máy AC, thông báo nêu lệnh di chuyển gốc của chương trình, để bạn có thể tìm ra nó trong đường chạy dao.

## Dung sai góc nghiêng

Các quy tắc tầm với coi dao là thẳng đứng khi độ nghiêng của nó so với +Z nằm trong khoảng 1e-9 radian (`UPRIGHT_TILT_RAD`). Vì vậy, một lệnh di chuyển chỉ bị nghiêng do nhiễu số thực (khoảng 1e-10 độ, như một gá đặt đã xoay có thể tạo ra) được đánh giá là thẳng đứng và không gây ra báo va chạm sai của đầu kẹp dao. Độ nghiêng thực lớn hơn mức đó sẽ đi theo nhánh xử lý đường chạy dao cho dao nghiêng.

## Va chạm của chuôi dao, đầu kẹp dao và đồ gá

Dọc theo các lệnh di chuyển nghiêng, bộ kiểm chứng xét chuôi dao và đầu kẹp dao của dao với phôi chưa cắt và chi tiết, đồng thời xét các dải đồ gá với dao, tại tư thế của từng lệnh di chuyển. Một lần chạm được báo là chuôi dao chạm (một lần cho mỗi lệnh di chuyển). Shank avoid trên các nguyên công 5 trục đưa tư thế ra khỏi lần chạm như vậy, trong phạm vi hình nón Max tilt, trước khi nó được báo.

Nguyên công Rotary Flow trên trục quay A đang xoay không còn bị từ chối sai với thông báo "spindle housing strikes a fixture" (vỏ trục chính va vào đồ gá) khi tư thế hướng tâm đi qua đường xích đạo của đường trục toạ độ A.

## Phát lại mô phỏng trên máy có trục quay làm xoay phôi

Trên máy có trục quay làm xoay phôi (ví dụ bàn A), phần phát lại mô phỏng vẽ đúng động học thực. Chi tiết, phôi và gá kẹp quay quanh đường trục toạ độ quay đã khai báo. Dao vẫn thẳng đứng. Các bản dựng trước vẽ dao bị lắc quanh chính mũi của nó. Đây chỉ là thay đổi về hiển thị: không có phép kiểm tra nào đọc nó. Phôi đã dựng theo vết cắt, mà phần phát lại hiển thị thay cho khối hộp phôi đơn giản, cũng quay theo phôi gia công, nên khối hộp, chi tiết và phôi đã cắt dựng theo vết nằm trong cùng một hệ, thay vì phôi đứng yên tại chỗ trong khi chi tiết quay.

## Phát lại mô phỏng trên máy có đầu nghiêng

Trên máy có đầu nghiêng, trong đó trục quay này mang trục quay kia, bộ hậu xử lý ghi ra và phép kiểm tra hành trình đánh giá các góc khớp mà chuỗi nghiêng giải ra. Phần phát lại mô phỏng đọc cùng lời giải đó: dải trục quay và thời gian các chặng dùng góc khớp, và phần hiển thị trên thanh điều khiển phát lại nêu các góc đó, không phải các chữ A và B của luồng lệnh. Máy không có chuỗi nghiêng thì không thay đổi. Đây chỉ là hiển thị và ước tính thời gian; các từ lệnh được xuất ra không thay đổi.

<a id="index-swing"></a>

## Khoảng quét khi xoay định vị

Trước khi trục quay làm xoay phôi (bàn A hoặc B) xoay định vị, bộ hậu xử lý lùi dao về Z an toàn của máy. Sau đó, bước kiểm tra chặn của bộ hậu xử lý kiểm tra rằng ở độ cao đó, mũi dao nằm ngoài bán kính mà phôi, các chi tiết và gá kẹp quay cùng trục quay quét quanh đường trục của trục quay, với khoảng dư 5 mm. Nếu khoảng hở quá nhỏ, việc xuất chương trình bị từ chối và thông báo nêu đích danh lỗi này.

- Nó cần giá trị `nose_to_axis` của trục quay (khoảng cách từ đầu mũi trục chính đến đường tâm tại Z an toàn) trong tệp mô tả máy. Giá trị không được khai báo hoặc không hợp lệ sẽ bị từ chối, vì bước kiểm tra chặn không thể chứng minh rằng khi xoay sẽ không chạm.
- Nó đo vùng quét từ điểm chốt xoay của gá đặt: một điểm trên đường trục của trục quay (với hai trục quay cùng làm xoay phôi, đó là điểm hai đường trục giao nhau). Gá đặt khai báo gốc tọa độ WCS của nó nằm ở đâu so với điểm chốt đó: gốc tọa độ WCS trừ đi điểm chốt, tính bằng mm dọc theo các trục toạ độ của tài liệu. `[0, 0, 0]` khai báo rằng gốc tọa độ nằm ngay trên điểm chốt.
  - **Trên trang gá đặt.** Nhấp vào hàng **Machine** của gá đặt. Bên dưới các hàng đường tâm trục quay, **WCS origin from the rotary pivot** hiển thị `not stated` cho đến khi gá đặt khai báo con số này. Đánh dấu chọn **This setup states its WCS origin from the rotary pivot**: con số bắt đầu ở X 0, Y 0, Z 0 (gốc tọa độ nằm trên điểm chốt), và trang cho biết điều đó. Nhập X, Y hoặc Z khác vào các ô, theo đơn vị của tài liệu. Mỗi thay đổi là một bước hoàn tác, và bỏ dấu chọn sẽ xóa con số. Ô nhập từ chối văn bản không phải là số hữu hạn và con số vượt quá 100000 mm, đồng thời nêu lý do; con số giữ nguyên như cũ.
  - **Qua MCP.** `set_setup_wcs_from_pivot` nhận `[x, y, z]`, và `null` xóa con số. Tọa độ không hữu hạn hoặc vượt quá 100000 mm, và lệnh gọi không thay đổi gì, đều bị từ chối. `get_rotary_stack` đọc lại con số dưới dạng `stated_wcs_from_pivot`.

  Phép kiểm tra phôi quét so với bề mặt lắp đặt và các đồ gá cố định (bên dưới) dùng cùng điểm chốt đó. Bộ hậu xử lý từ chối gá đặt không khai báo gì (`rotary pivot not stated`): giá trị tính theo gốc tọa độ WCS có thể quá cao hoặc quá thấp khi gốc tọa độ phôi nằm trên mặt trên của phôi hoặc trên một tấm.
- Nó đánh giá đường trục quay nằm ngang (A quanh X, B quanh Y). Đường trục thẳng đứng (C) giữ nguyên mọi độ cao. Đường trục xiên bị từ chối và thông báo nêu đích danh.
- Nó không áp dụng cho trục quay mang đầu máy (đầu nghiêng).

Bước kiểm tra chặn cũng kiểm tra phôi quét so với bề mặt lắp đặt của trục quay và các đồ gá cố định. Giá trị `axis_to_table` của máy khai báo khoảng cách từ đường tâm trục quay đến bề mặt lắp đặt của nó. Va chạm khiến việc xuất chương trình bị từ chối. Chiều cao bề mặt lắp đặt không được khai báo, hoặc kết cấu thép cố định mà phép kiểm tra bán kính không thể đánh giá, sẽ cho kết quả "not judged" (không đánh giá) có nêu tên. Hãy tự kiểm tra các khoảng hở đó; "not judged" không có nghĩa là đã đạt an toàn.

## Bị từ chối hay chỉ cảnh báo

| Điều kiện | Kết quả |
|---|---|
| Nghiêng trên máy không có trục quay nghiêng | Bị phép kiểm tra máy và bộ hậu xử lý từ chối |
| Góc trục quay nằm ngoài hành trình của máy | Bị từ chối |
| Nghiêng ngoài các chế độ xoay định vị hoặc đồng thời mà bộ hậu xử lý đã chọn hỗ trợ | Bị bộ hậu xử lý từ chối; cảnh báo được đếm sẽ chặn việc xuất chương trình |
| Khoảng hở khi quét xoay định vị quá nhỏ, hoặc `nose_to_axis` không được khai báo | Bị từ chối, có nêu đích danh |
| Chuôi dao hoặc đầu kẹp dao lấn vào chi tiết hoặc phôi | Cảnh báo chặn việc xuất chương trình |
| Mô phỏng phôi của một chương trình có đặt tư thế | "Not judged" (không đánh giá), có nêu đích danh: bộ mô phỏng dạng cột không thể đánh giá dao nghiêng, nên không xác nhận là đạt |
| Phôi quét so với bề mặt lắp đặt đã khai báo hoặc đồ gá cố định mà bước kiểm tra chặn đánh giá được | Va chạm khiến việc xuất chương trình bị từ chối; hình học không xác định cho kết quả "not judged" (không đánh giá) |
| Thân trục chính đã khai báo so với hình học đồ gá | Va chạm được phát hiện sẽ chặn việc xuất chương trình |
| Trục chính hoặc toàn bộ thân máy so với chi tiết và phôi | Không được kiểm tra bởi phép kiểm tra trục chính với đồ gá |

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
