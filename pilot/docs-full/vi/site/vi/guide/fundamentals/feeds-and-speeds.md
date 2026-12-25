+++
title = "Lượng chạy dao và tốc độ"
description = "Tốc độ cắt, lượng ăn dao mỗi răng, mức tiếp xúc dao và hiện tượng mỏng phoi, cùng nơi CamCraft lưu trữ và giới hạn chúng."
weight = 1
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Lượng chạy dao và tốc độ là hai con số quyết định một lát cắt có nhanh, sạch và an toàn cho dao và máy hay không: dao quay nhanh bao nhiêu, và di chuyển nhanh bao nhiêu.

## Các nguyên tắc

**Surface speed** là tốc độ lưỡi cắt di chuyển qua vật liệu tại đường kính ngoài của dao. Nó phụ thuộc vào vật liệu gia công và vật liệu dao, không phụ thuộc vào kích thước dao. **Lượng ăn dao mỗi răng** (lượng chạy dao mỗi răng, `fz`) là lượng vật liệu mà mỗi me cắt lấy đi trong một vòng quay. Quá ít thì dao chà xát thay vì cắt và làm mòn lưỡi cắt; quá nhiều thì lưỡi cắt bị quá tải.

Hai công thức chuyển chúng thành thông số cài đặt máy:

- tốc độ trục chính: `n = Vc x 1000 / (pi x D)`, với `Vc` tính bằng m/min, `D` tính bằng mm và `n` tính bằng rpm (theo đơn vị inch, `n = Vc x 12 / (pi x D)` với `Vc` tính bằng feet mỗi phút và `D` tính bằng inch);
- tốc độ tiến dao: `vf = fz x z x n`, với `z` là số me cắt.

**Mức tiếp xúc dao.** Mức tiếp xúc hướng tâm (`ae`, bước dịch dao ngang) là phần đường kính đang cắt theo phương ngang; mức tiếp xúc dọc trục (`ap`, chiều sâu cắt) là độ sâu cắt. Chiều sâu dọc trục lớn kết hợp với mức tiếp xúc hướng tâm nhỏ là cách thông thường để tận dụng toàn bộ chiều dài lưỡi cắt.

**Hiện tượng mỏng phoi.** Khi mức tiếp xúc hướng tâm nhỏ hơn một nửa đường kính, mỗi me cắt rời khỏi vùng cắt trước khi lấy được phoi có chiều dày đầy đủ. Phoi thực tế mỏng hơn `fz`. Với lát cắt vai vuông góc, tỷ số là `2 x sqrt(r - r^2)`, với `r = ae / D`. Để giữ chiều dày phoi mong muốn khi bước dịch dao ngang nhỏ, hãy tăng lượng chạy dao lập trình theo nghịch đảo của tỷ số đó. Việc bù này có giới hạn: ở bước dịch dao ngang rất nhỏ, hệ số tăng vọt, nên nó bị chặn lại.

**Lượng chạy dao khi ăn dao dọc trục và khi vào dao nghiêng.** Ăn dao dọc trục đặt tải lên dao theo phương trục, nơi dao phay ngón yếu nhất và phoi không thoát ra được, nên tốc độ tiến dao khi ăn dao dọc trục thấp hơn nhiều so với khi cắt. Vào dao theo đường nghiêng hoặc đường xoắn ốc trải việc đi xuống ra trên một đường chạy dao dài hơn.

**Đọc tình trạng cắt.** Âm thanh đều và ổn định là đúng. Tiếng rít hoặc rung rền nghĩa là tốc độ hoặc mức tiếp xúc dao bị sai. Phoi phải thoát ra thành những phoi xoắn sạch, màu đồng đều. Phoi xanh hoặc sẫm màu khi cắt thép, hoặc phoi chảy, dính hàn vào nhau khi cắt nhôm, nghĩa là quá nhiều nhiệt so với lượng chạy dao. Đây là những dấu hiệu cho các lát cắt đầu tiên, không phải con số.

**Máy kém cứng vững hơn** cần giảm mức tiếp xúc dao và giảm lượng chạy dao trước khi cần giảm tốc độ. Giảm mức tiếp xúc hướng tâm thường là thay đổi đầu tiên.

## CamCraft làm gì

Trên tab **Feeds** của một nguyên công:

- **Spindle speed** được hiển thị và chỉnh sửa theo rpm, hoặc theo tốc độ cắt tính qua đường kính dao: m/min trong tài liệu dùng milimét, feet bề mặt mỗi phút (SFM) trong tài liệu dùng inch. Giá trị tốc độ được lưu trên dao.
- **Feed** và **Plunge feed** là hai con số riêng biệt trên nguyên công.
- **Climb milling** là một ô đánh dấu (xem [Chiến lược đường chạy dao](@/guide/fundamentals/toolpath-strategy.md)).
- Nhóm **Cutting data** chứa vật liệu phôi của tài liệu, vật liệu lưỡi cắt của dao (HSS hoặc hợp kim cứng) và số me cắt. Khi cả ba đã được khai báo, **Suggested** hiển thị rpm và lượng chạy dao khởi đầu tính từ các công thức trên. Không có gì thay đổi cho đến khi bạn nhấp **Apply suggestion**, và việc áp dụng là một bước có thể hoàn tác.
- `camcraft-tools speeds` từ chối đường kính dao bằng không, âm, không hữu hạn hoặc lớn hơn 1000 mm, và đường kính nhỏ đến mức tốc độ trục chính hoặc lượng chạy dao bị tràn số. Khi đó lệnh không in ra con số nào. Thông báo từ chối nêu tên vật liệu dao và đường kính. Lệnh chấp nhận đường kính lớn hơn 0 và tối đa 1000 mm. **Suggest feeds and speeds** của thư viện dao cũng từ chối đường kính không lớn hơn không.
- Các con số đề xuất lấy từ một bảng nhỏ tích hợp sẵn gồm các nhóm vật liệu phôi, bao gồm kim loại, nhựa và vật liệu gốc gỗ cho router, với giá trị khởi đầu thận trọng. Chúng là điểm khởi đầu, không phải giới hạn. Đề xuất tuân theo giới hạn trục chính của máy trong gá đặt. Khi chưa gắn máy nào, đề xuất tuân theo giới hạn của tệp mô tả máy mặc định, cũng là tệp mà bộ hậu xử lý dùng để kiểm tra gá đặt, nên rpm đề xuất xuất mã được. Khi đó phần ghi chú cho biết điều này ("no machine is mounted on this setup: the post checks it against the default machine file" (chưa gắn máy nào trên gá đặt này: bộ hậu xử lý kiểm tra nó theo tệp mô tả máy mặc định)). Bảng không bao quát mọi loại dao: khi không thể đề xuất, nó nói rõ điều đó và nêu tên loại dao.
- Việc bù mỏng phoi chỉ được áp dụng khi nguyên công khai báo tải tiếp xúc tối ưu. Phá thô thích ứng có khai báo giá trị này.
- Dao tiện có thể khai báo tốc độ cắt không đổi và lượng chạy dao mỗi vòng; khi đó bộ hậu xử lý ghi chế độ tốc độ cắt không đổi kèm giới hạn rpm tối đa.

**Các giới hạn CamCraft áp đặt.** Đề xuất bị chặn trong dải tốc độ trục chính và mức trần lượng chạy dao mà máy đang gắn khai báo, và mỗi lần bị chặn đều được nêu tên trong đề xuất. Độc lập với điều đó, cổng kiểm tra chương trình từ chối xuất mã cho nguyên công có dao chạy trên hoặc dưới rpm mà máy khai báo, và nguyên công có công suất trục chính ước tính vượt công suất máy khai báo (chỉ khi máy, vật liệu, số me cắt và mức tiếp xúc dao đều được khai báo; CamCraft không đưa ra khẳng định nào dựa trên con số chưa được khai báo).

Gá đặt có quay phôi cũng có thể khai báo **giới hạn rpm của đồ gá kẹp** (định mức của mâm cặp hoặc ống kẹp). Ở chế độ tốc độ cắt không đổi, mức trần rpm trở thành giá trị thấp nhất trong các giới hạn của máy, của dao và của đồ gá kẹp. Ở chế độ rpm không đổi, nguyên công vượt giới hạn đó bị từ chối và được nêu tên, chứ không bị hạ xuống mức giới hạn, vì lát cắt đã được lập kế hoạch ở tốc độ đó. Điều này bao gồm cả việc tiện chi tiết gá trên trục chính của máy phay, vốn đòi hỏi định mức của ống kẹp. Phay thông thường không quay phôi. Xem [Gá đặt](@/guide/set-up/setups.md) và [Đồ gá kẹp](@/guide/set-up/workholding.md).

CamCraft không đo âm thanh hay màu phoi và không mô phỏng độ cứng vững của máy. Lát cắt đầu tiên là lúc bạn biết các con số có phù hợp hay không.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
