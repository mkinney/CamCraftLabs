+++
title = "Máy, động học và TCP"
description = "Máy kiểu bàn-bàn, đầu-đầu và đầu nghiêng, những giới hạn trục toạ độ nào được áp dụng, và mỗi bộ hậu xử lý làm gì với các chuyển động nghiêng."
weight = 1
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Tệp mô tả máy cho CamCraft biết điều gì

Cây `parts` trong tệp mô tả máy khai báo mọi trục toạ độ theo đúng thứ tự mà nó chuyển động. Một bộ phận máy kiểu trục quay mang hướng `axis` (đường thẳng mà nó quay quanh), giá trị `travel` tính bằng độ, và các bộ phận máy nằm bên dưới nó trong cây. Từ đó suy ra ba điều:

- **Máy có nghiêng dao không?** CamCraft trả lời câu hỏi này bằng hình học. Máy có thể nghiêng nếu có trục quay nào đó khai báo một hướng không phải là cột Z. Bàn C (trục toạ độ dọc theo Z) không nghiêng gì cả. Trục quay không khai báo hướng được tính là không nghiêng gì cả: khả năng phải được khai báo, không bao giờ được tự giả định.
- **Trục quay xoay phôi hay xoay dao?** Trục quay có đầu máy nằm bên dưới nó trong cây thì xoay dao; trục quay không có đầu máy bên dưới thì xoay phôi. [Kiểm tra vùng quét khi xoay phân độ](@/guide/multi-axis/checks.md) chỉ áp dụng cho các trục quay xoay phôi.
- **Giới hạn nào được áp dụng?** Hành trình của mỗi trục quay được đánh giá theo từng chuyển động, còn các trục tịnh tiến được đánh giá theo hành trình riêng của chúng.

## Máy kiểu bàn, đầu và đầu nghiêng

- **Kiểu bàn-bàn hoặc chỉ có bàn (bàn xoay nghiêng đỡ hai đầu hoặc bàn trục thứ 4).** Trục quay xoay phôi. Các tệp `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` và `haas-vf2-hrt210.mch` đi kèm, mỗi tệp có một bàn A quay quanh X. Tệp ví dụ về bàn xoay nghiêng đỡ hai đầu `ac-trunnion-mach4.mch` có trục A quay quanh X mang một mâm xoay C; các con số trong đó là số tự đặt ra. Chi tiết nằm trên bàn xoay, vì vậy gốc tọa độ phôi phải nằm trên đường tâm của trục quay (xem [Gia công xoay phân độ](@/guide/multi-axis/indexed.md)).
- **Kiểu đầu-đầu hoặc đầu nghiêng.** Các trục quay mang trục chính, nên chi tiết đứng yên. `tilthead.mch` là loại này: A quay quanh X, rồi đến B quay quanh Y, rồi đến đầu máy, mỗi trục giới hạn trong -120..120 độ.
- **Máy tiện phay (đầu dao động lực).** `millturn.mch` có trục toạ độ C quay quanh Z. Đó là trục quay của trục chính dùng cho gia công bằng đầu dao động lực và gia công quay, không phải trục nghiêng.

Vì sao điều này quan trọng:

- **Tầm với.** Kiểm tra máy đánh giá các góc trục quay đã giải được so với hành trình của chúng, và các chuyển động tịnh tiến so với hành trình của các trục đó.
- **Giới hạn nào được áp dụng.** Máy có trục quay duy nhất quay quanh X được đánh giá thông qua trục dao: tư thế được khai báo như A0 B180 được đọc thành A180 tương ứng. Với chuỗi được hỗ trợ gồm A quay quanh X và B quay quanh Y, CamCraft giải các góc khớp theo đúng thứ tự mà tệp mô tả máy khai báo. Bộ hậu xử lý, kiểm tra hành trình và phát lại đều dùng cùng lời giải đó.
- **Điểm kỳ dị và đổi nhánh.** Bộ giải A/B được hỗ trợ giữ trạng thái khớp trước đó và từ chối chuyển động cắt đòi hỏi phải lật nhánh. Đây không phải là mô hình động lực học trục quay của mọi bộ điều khiển. Hãy chạy kiểm chứng chương trình trong phần mô phỏng của bộ điều khiển và kiểm tra các giới hạn thực tế của máy.

## TCP, RTCP và không có TCP

TCP (còn gọi là RTCP hoặc TCPM) là chế độ của bộ điều khiển trong đó điểm được lập trình là mũi dao, và bộ điều khiển di chuyển các trục tịnh tiến để giữ mũi dao trên đường chạy dao trong khi các trục quay đang xoay. Nếu không có chế độ này, chương trình phải chứa sẵn các chuyển động tịnh tiến bù. `tormach.cps` và `haas.cps` tính các chuyển động đó cho bàn A quay quanh X. `mach4.cps` hỗ trợ gia công xoay phân độ trên bàn xoay nghiêng đỡ hai đầu AC; nó từ chối chuyển động quay đồng thời.

Bộ hậu xử lý đọc `machine.rtcp` từ tệp mô tả máy (đúng khi có trục quay khai báo một hướng lệch khỏi Z) và thực hiện như sau:

| Hậu xử lý | Chuyển động nghiêng |
|---|---|
| `fanuc.cps` | Khi `machine.rtcp` đúng, kích hoạt `G43.4 H<tool>` một lần cho mỗi dao và ghi các từ lệnh trục quay theo kiểu modal. Từ chối (cảnh báo được đếm, việc xuất mã bị chặn) các trường hợp: nghiêng trên máy không có trục quay nghiêng, chữ cái trục mà máy không khai báo trục quay nào cho nó, nghiêng bên trong một nhóm chu trình đóng gói (canned cycle), và trục quay duy nhất được khai báo theo -X. |
| `doosan-dnm.cps` | Đi theo cùng nhánh `G43.4` khi `machine.rtcp` đúng. Khi nó sai, nhánh không có TCP chỉ xoay phân độ bàn A: nhánh này cần các mã kẹp và nhả kẹp trục quay được khai báo trong máy hoặc trong tùy chọn bộ hậu xử lý, và từ chối các từ lệnh B hoặc C. |
| `tormach.cps` | Không có TCP. Bàn A quay quanh X được xoay phân độ giữa các nguyên công; trục A xoay bên trong một nguyên công được ghi ở chế độ `G93` cùng với các chuyển động X Y Z do bộ hậu xử lý tính. Xem [Gia công xoay phân độ](@/guide/multi-axis/indexed.md) và [4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Không có TCP. Bàn A quay quanh X được xoay phân độ giữa các nguyên công; trục A xoay bên trong một nguyên công được ghi ở chế độ `G93` cùng với các chuyển động X Y Z do bộ hậu xử lý tính; mọi kiểu nghiêng khác đều bị từ chối. Xem [Gia công xoay phân độ](@/guide/multi-axis/indexed.md) và [4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Không có TCP. Xoay phân độ bàn xoay nghiêng đỡ hai đầu AC kiểu bàn-bàn với dữ liệu tâm xoay đã đo. Từ chối chuyển động trục quay đồng thời. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Từ chối mọi chuyển động nghiêng: các bộ hậu xử lý này không có đầu ra RTCP. |
| `carvera.cps` | Từ chối mọi chuyển động nghiêng: bộ hậu xử lý này là loại 3 trục. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Bộ hậu xử lý cho máy tiện; `fanuc-lathe.cps` xử lý các đoạn gia công bằng đầu dao động lực theo trục C, và từ chối các từ lệnh A/B. |

Một chuyển động nghiêng bị từ chối là một cảnh báo được đếm và chặn việc xuất mã, nên nó không thể lặng lẽ lọt vào tệp.

### Khi bộ điều khiển của bạn không có TCP

Hãy dùng bộ hậu xử lý hỗ trợ đúng cấu hình thực tế của máy. Khi không có TCP, `tormach.cps` và `haas.cps` hỗ trợ gia công liên tục với A quay quanh X, còn `mach4.cps` chỉ hỗ trợ gia công AC xoay phân độ. Không được mở rộng các chế độ đó sang bố trí trục quay khác.

Trên nhánh không có TCP của `doosan-dnm.cps`, lần xoay phân độ đầu tiên được ghi tường minh ngay cả khi đó là A0, kể cả sau khi thay dao. Bộ hậu xử lý cần các mã kẹp và nhả kẹp trục quay đã được khai báo. Hãy kiểm tra các yêu cầu của bộ hậu xử lý đã chọn trước khi dùng đầu ra của nó.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
