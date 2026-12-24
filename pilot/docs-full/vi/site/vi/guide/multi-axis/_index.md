+++
title = "Đa trục"
description = "Gia công đa trục phân độ và đồng thời: CamCraft làm gì cho từng loại, cách thiết lập và những gì được kiểm tra."
sort_by = "weight"
weight = 5
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Gia công đa trục bổ sung các trục quay vào ba trục tịnh tiến. Phần này trình bày bốn loại gia công đa trục, CamCraft làm gì cho từng loại, bạn cần thiết lập những gì, và nó kiểm tra gì trước khi chương trình được hậu xử lý. Phần này mô tả chương trình trên `main` và nói rõ chỗ nào chưa có tính năng.

| Loại | Các trục quay | CamCraft gọi là | Trang |
|---|---|---|---|
| 4 trục phân độ (3+1) | Một trục quay xoay đến góc cố định, sau đó cắt 3 trục | Mặt phẳng nghiêng (gia công 3+2) chỉ với góc A | [Gia công phân độ](@/guide/multi-axis/indexed.md) |
| 5 trục phân độ (gia công 3+2) | Hai trục quay giữ một hướng cố định, sau đó cắt 3 trục | Mặt phẳng nghiêng (gia công 3+2) với A và B | [Gia công phân độ](@/guide/multi-axis/indexed.md) |
| 4 trục liên tục | Một trục quay xoay trong khi cắt | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 trục liên tục](@/guide/multi-axis/continuous-4-axis.md) |
| 5 trục đồng thời | Tất cả các trục chuyển động cùng lúc | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 trục đồng thời](@/guide/multi-axis/simultaneous-5-axis.md) |

Đọc trước [Máy, động học và TCP](@/guide/multi-axis/machines-and-tcp.md): tệp mô tả máy bạn gắn vào quyết định điều gì được phép, và bộ hậu xử lý bạn chọn quyết định các chuyển động nghiêng có được xuất mã hay không. Danh sách [các kiểm tra](@/guide/multi-axis/checks.md) cho biết điều gì bị từ chối và điều gì chỉ bị cảnh báo.

## Các máy đi kèm có trục toạ độ dạng trục quay

Trong các tệp mô tả máy ở `assets/machines/`, có sáu tệp khai báo một trục toạ độ dạng trục quay. Mọi máy đi kèm còn lại đều là máy 3 trục (hoặc máy tiện).

| Tệp mô tả máy | Trục quay | Ghi chú |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + bàn xoay) | A quay quanh X, hành trình từ -360000 đến 360000 degrees, không có `nose_to_axis` | Bàn xoay A. Đi cặp với `doosan-dnm.cps`. Catalogue không cho số liệu khoảng cách từ mũi trục chính đến trục quay, nên mọi nguyên công đều bị từ chối cho đến khi gá đặt tự khai báo giá trị của nó (`SetSetupNoseToAxis`). Máy 3 trục thông thường là `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A quay quanh X, không khai báo giới hạn hành trình A, `nose_to_axis` 10.6 inches | Bàn xoay A. Đi cặp với `tormach.cps`, bộ hậu xử lý này xoay phân độ A và xuất chuyển động A quay bên trong một nguyên công (`G93`). Tệp khai báo tốc độ quay của A là 360 degrees mỗi phút. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A quay quanh X (`table_rh`), không khai báo giới hạn hành trình A, `nose_to_axis` 457.6 mm | Bàn xoay A. Đi cặp với `haas.cps`, bộ hậu xử lý này xoay phân độ A và xuất chuyển động A quay bên trong một nguyên công (`G93`). Tệp khai báo tốc độ quay của A là 4500 degrees mỗi phút. Máy 3 trục thông thường là `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 trục đầu nghiêng) | A quay quanh X và B quay quanh Y, mỗi trục từ -120 đến 120 degrees, mang theo đầu máy | Nghiêng kiểu đầu–đầu. Đây là máy 5 trục trong bộ này. |
| `ac-trunnion-mach4.mch` (5 trục bàn xoay nghiêng đỡ hai đầu AC (Mach4, ví dụ)) | A quay quanh X, từ -120 đến 30 degrees, mang theo C quay quanh Z, từ -720 đến 720 degrees | Bàn xoay nghiêng đỡ hai đầu kiểu bàn–bàn cho `mach4.cps`, không có điều khiển theo mũi dao. Đây là ví dụ: mọi con số đều là tự đặt, vì vậy hãy thay các hành trình, điểm xoay của A và độ lệch của C bằng giá trị đo được trên máy của bạn. |
| `millturn.mch` (5 trục đa nhiệm) | C quay quanh Z, từ -360 đến 360 degrees | Máy tiện phay (đầu dao động lực); trục toạ độ C không làm nghiêng gì cả. |

Để thêm một trục quay vào tệp mô tả máy của riêng bạn, hãy làm theo [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): khai báo thành phần trục quay cùng hướng `axis` của nó, `travel` tính bằng độ, và (đối với bàn làm xoay phôi) `nose_to_axis` của nó.

## Trang liên quan

- Một công việc phân độ hoàn chỉnh trên Tormach 770MX và microARC 4, từ mô hình đến chương trình đã hậu xử lý, có trong [Chi tiết 4 trục đầu tiên của bạn](@/guide/getting-started/first-4axis-part.md).
- Một công việc gia công liên tục trên cùng máy đó, từ mô hình đến chương trình đã hậu xử lý và một lần chạy không cắt, có trong [Chương trình 4 trục liên tục đầu tiên của bạn](@/guide/getting-started/first-continuous-4axis-part.md).
- Tài liệu tham khảo cho từng nguyên công đa trục có trong [Nguyên công đa trục](@/guide/multi-axis/operations-multiaxis.md).
- Ý nghĩa của từng loại máy đối với các gá đặt và nguyên công có trong [Các loại máy](@/guide/check-and-post/machines.md).
- Nếu việc hậu xử lý bị từ chối, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
