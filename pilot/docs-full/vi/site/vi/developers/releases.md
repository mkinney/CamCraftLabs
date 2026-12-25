+++
title = "Bản phát hành"
description = "Phiên bản, issue, pull request và việc chốt bản phát hành."
weight = 4
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Phiên bản

Số phiên bản tuân theo đánh số phiên bản ngữ nghĩa (semantic versioning), suy ra từ các commit trong phạm vi của đợt chốt (Conventional Commits: `feat:`, `fix:`, `docs:`, v.v.). Phạm vi này chạy từ tag trước đó đến điểm tách, cộng thêm các bản sửa lỗi được sao chép vào đợt chốt:

| Các commit trong phạm vi của đợt chốt | Bản phát hành |
|---|---|
| một thay đổi phá vỡ tương thích (`feat!:`, `fix!:` hoặc dòng chân trang `BREAKING CHANGE:`) | major (là minor khi số major đang là 0) |
| bất kỳ `feat` nào | minor |
| chỉ có `fix`, `perf` hoặc `refactor` | không có bản phát hành riêng; được đưa vào bản minor tiếp theo |
| chỉ có `docs`, `test`, `ci`, `build` hoặc `chore` | không phát hành |

Chỉ các bản phát hành minor và major mới được chốt, dưới dạng tag `vX.Y.0`.

## Từ issue đến main

Công việc được theo dõi bằng các issue trên GitHub, được chọn theo độ ưu tiên từ `P1` đến `P9`, số thấp hơn làm trước (`P1` đầu ra không an toàn hoặc sai, sập chương trình hoặc mất dữ liệu; `P2` `main` bị hỏng hoặc lỗi hồi quy không có cách khắc phục tạm; `P3` hành vi sai nhưng có cách khắc phục tạm; `P4` đến `P9` công việc đã lên kế hoạch, cải tiến, trau chuốt và các ý tưởng để sau), và được đánh trọng số theo công sức (`effort:low` đến `effort:max`).

1. **Nhận** issue bằng một bình luận trước khi viết mã.
2. **Tạo nhánh** từ `main` mới nhất (`issue/<N>-<short-name>`).
3. **Sửa** lỗi kèm một bài kiểm thử cố định thay đổi đó, và ghi lại mọi quyết định đã đưa ra vào `docs/decisions/<N>-<slug>.md`.
4. **Cho qua cổng kiểm thử** bằng `cargo xtask gate quick`.
5. **Mở một pull request nháp** nêu rõ đã thay đổi gì, đã kiểm thử thế nào, phần nào chưa được chạy thử, có một dòng `Changelog:`, và kết thúc bằng `Fixes #N` (hoặc `Refs #N` đối với công việc mới làm một phần).
6. PR được đánh dấu sẵn sàng khi đã đạt các cổng kiểm thử, sau đó được **duyệt** bởi một người duyệt không viết ra nó. `main` được bảo vệ: mọi thay đổi đều vào nhánh này qua pull request, chỉ bằng merge commit.

Một PR loại `fix`, `perf`, `refactor` hoặc `feat` được hợp nhất ngay khi kết quả duyệt không còn vấn đề, kể cả PR có thay đổi phá vỡ tương thích. Một số thay đổi còn phải chờ người bảo trì, chẳng hạn thay đổi nới lỏng một quy tắc dành cho các tác tử, và một số pull request từ bên ngoài.

## Chốt bản phát hành

Một đợt chốt đi lần lượt qua các bước: tách, qua cổng kiểm thử, gắn tag, hợp nhất trở lại. `main` vẫn tiếp tục nhận hợp nhất trong khi đợt chốt diễn ra.

1. **Danh sách của đợt chốt.** Người bảo trì quyết định đợt chốt gồm những issue và pull request đang mở nào. Mỗi pull request trong danh sách mà đợt chốt phải chờ, kể cả những cái có thay đổi phá vỡ tương thích, được hợp nhất vào `main` trước.
2. **Điểm tách.** Nhánh `release/vX.Y.0` bắt đầu tại một commit của `main`. Nhánh này nhận các commit phát hành và bản sao của các bản sửa lỗi thuộc đợt chốt. Các commit phát hành: `cargo xtask decisions --version X.Y.0` gom các tệp quyết định vào `RECOMMENDED.md`; ghi chú phát hành, các dòng `CHANGELOG.md`, bản kê người đóng góp và các ảnh chụp chuẩn đối chiếu được viết ra; sau đó `cargo xtask release --version X.Y.0 --no-tag --skip-gate` commit việc tăng số phiên bản. Một bản sửa lỗi mà đợt chốt cần thì được hợp nhất vào `main` trước, rồi được sao chép bằng `git cherry-pick -x`.
3. **Cổng phát hành.** Workflow `cut.yml`, giai đoạn `gate`, chạy bậc cổng release trên nhánh phát hành bằng một runner tự vận hành.
4. **PR phát hành** `chore(release): X.Y.0`, từ nhánh phát hành vào `main`. PR này được review trước khi gắn tag và được giữ lại cho đến khi tag tồn tại.
5. **Gắn tag.** `cut.yml`, stage `tag`, gắn tag `vX.Y.0` cho commit mới nhất của nhánh phát hành (tip) đã qua cổng kiểm tra và tag `split/vX.Y.0` cho điểm tách, rồi khởi chạy `release.yml`. Workflow đó build các gói phát hành, công bố bản phát hành trên GitHub cùng các tệp đính kèm, đồng thời build và công bố trang web này từ cùng một cây mã nguồn đã gắn tag.
6. **Merge ngược lại.** Sau khi gắn tag, pull request phát hành được merge vào `main` bằng một merge commit.

Mỗi bản phát hành ghi đè lên trang web, nên trang web luôn là tài liệu của bản phát hành mới nhất; các phiên bản cũ hơn vẫn nằm trên [trang phát hành](https://github.com/NeoTech/Camcraft/releases).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
