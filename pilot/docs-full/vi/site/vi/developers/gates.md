+++
title = "Cổng kiểm thử"
description = "Ba bậc cổng kiểm thử, chạy cục bộ bằng cargo xtask gate."
weight = 3
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Các bài kiểm thử chạy cục bộ, trên mọi hệ điều hành, qua một lệnh duy nhất từ crate `xtask/` của workspace: `cargo xtask gate <tier>`. Có ba bậc, nên một thay đổi không bao giờ bị giữ lại vì hàng giờ chạy các bài kiểm thử không liên quan. Một làn nhẹ riêng phục vụ việc duyệt mã.

| Bậc | Khi nào | Chạy những gì | Mục tiêu |
|---|---|---|---|
| `quick` | mọi thay đổi | chỉ các tệp nhị phân kiểm thử và hàm kiểm thử mà phần diff chạm tới, ở chế độ debug | 5 phút trở xuống |
| `batch` | trước một loạt commit | mọi bộ kiểm thử debug trừ các bộ chạy chậm, các bộ kiểm thử giao diện, và clippy | 20 phút trở xuống |
| `release` | khi chốt bản phát hành | tất cả, kể cả các làn kiểm thử nặng bị bỏ qua, ở chế độ release | lâu bao nhiêu cũng được |

`cargo xtask gate light` chạy các phiên bản nhẹ tương ứng của các bài kiểm thử nặng (dữ liệu kiểm thử nhỏ hơn hoặc tập rút gọn) ở chế độ release, vào lúc duyệt mã và hợp nhất.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Nhật ký được ghi vào `gate-logs/<tier>-<timestamp>/`. Các script `scripts/gate.ps1` (PowerShell) và `scripts/gate.sh` (bash) là các lớp bọc mỏng chuyển tiếp sang `cargo xtask gate`. Bản thân lệnh `cargo xtask gate` giống nhau trên Windows, macOS và Linux.

## Kiểm thử phần thay đổi, không phải mọi thứ

Một bản sửa lỗi được chứng minh bằng các bài kiểm thử cố định hành vi của nó, chạy từng bài một. Cả một bộ kiểm thử chỉ chạy khi thay đổi chạm tới phần mà bộ đó bao phủ; phần đầu tệp của mỗi bộ ghi tên các mô-đun mà bộ đó bao phủ (bản đồ cổng của nó), và `quick` chọn các bộ kiểm thử từ những bản đồ đó.

## Các bài kiểm thử nằm ở đâu

- `crates/app/tests/`: các bài kiểm thử ứng dụng và lệnh, với dữ liệu kiểm thử dùng chung trong `tests/common/`.
- `crates/ui/tests/`: các bài kiểm thử giao diện khởi động ứng dụng thật; chạy chúng với thư mục làm việc là `crates/ui`.
- Mỗi crate còn lại mang các bài kiểm thử riêng của nó. Các đầu ra chuẩn đối chiếu của đường chạy dao và mã G nằm trong `tests/golden/`.
- Các bài kiểm thử chạy lâu hơn khoảng một phút ở chế độ debug được đánh dấu `#[ignore]`, có ghi tên làn kiểm thử nặng của chúng, và chạy ở bậc release.
- Ảnh chụp pixel của giao diện chỉ chạy ở bậc release. Một pull request không bao giờ thay đổi tệp PNG ảnh chụp; các bài kiểm thử cấu trúc khẳng định những gì mỗi ảnh chụp bảo vệ, dưới dạng văn bản đúng trên mọi hệ điều hành.

## GitHub Actions

Số phút Actions được cấp theo ngân sách, và một pull request không tự khởi chạy lượt chạy nào. Mỗi lần push lên `main` sẽ chạy bậc batch trên một runner tự vận hành (`post-merge.yml`). `release.yml` biên dịch và công bố một bản phát hành (cùng trang web này) từ một tag `vX.Y.0`. Một lượt chạy thông thường được khởi chạy thủ công trên một nhánh chỉ biên dịch để kiểm tra và không công bố gì; một lượt chạy được khởi chạy thủ công trên một tag `vX.Y.0` thì có công bố, giống như giai đoạn tag của `cut.yml`. Một lượt chạy `site_only` từ một nhánh `site/*` triển khai trang web mà không tạo bản phát hành. Quy trình chốt bản phát hành (`cut.yml`) và trình chạy kiểm thử pull request (`pr-test.yml`) được khởi chạy thủ công và dùng các runner tự vận hành.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
