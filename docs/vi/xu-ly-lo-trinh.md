<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lộ trình học ViScript

## Mục tiêu

Tài liệu này đề xuất một lộ trình học ViScript theo trình tự từ thấp đến cao, nhằm giúp người học tiếp cận ngôn ngữ một cách có hệ thống: bắt đầu từ cú pháp tối thiểu, tiến tới xử lý dữ liệu, mô hình hóa kiểu và lỗi, làm việc với hệ thống và dữ liệu thực, rồi đến tổ chức dự án, kiểm thử và tối ưu hiệu năng.

Mục tiêu của lộ trình không phải là liệt kê đầy đủ mọi API, mà là xác định thứ tự học hợp lý, các điều kiện tiên quyết và tiêu chí hoàn thành cho từng giai đoạn.

## Phạm vi

- Tài liệu áp dụng cho ViScript v0.46.0.
- Lộ trình bao gồm sáu giai đoạn học chính (từ Cấp 0 đến Cấp 5) và một nhánh bổ sung dành cho người đã có nền tảng từ ngôn ngữ khác.
- Tài liệu liên kết tới các trang hướng dẫn, tra cứu và đặc tả trong cùng bộ tài liệu; các trang tra cứu không được thiết kế để đọc tuần tự.
- Tài liệu không thay thế đặc tả ngôn ngữ, bảng tra cứu API chuẩn, hay tài liệu giới hạn hiện tại của ngôn ngữ. Khi cần chi tiết chính xác về cú pháp, ngữ nghĩa hoặc API, người đọc cần đối chiếu tài liệu tham chiếu tương ứng.

## Lộ trình học theo giai đoạn

### Cấp 0 — Chương trình tối thiểu (ước lượng 1–2 giờ)

**Mục đích:** thiết lập môi trường chạy và nắm được vòng lặp cơ bản `chạy → kiểm tra → sửa`.

| Tài liệu | Nội dung trọng tâm | Điều kiện tiên quyết |
|---|---|---|
| [`getting-started.md`](guide/getting-started.md) | Cài đặt/chạy chương trình, `vis run`/`vis check`, biến, hàm, kiểu cơ bản | Không |
| [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md) | Bốn chương trình mẫu chạy được và bảng tra cứu nhanh | Không |
| [`cli.md`](cli.md) | Các lệnh `run`, `check`, `fmt`, `test`, `pkg`, `plugin` (tra cứu khi cần) | Không |
| [`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md) | Bảng đối chiếu nhanh với Python/Rust/TypeScript | Không |

### Cấp 1 — Dữ liệu và cú pháp thường dùng (ước lượng 1–2 ngày)

**Mục đích:** sử dụng thành thạo các cấu trúc dữ liệu và cú pháp xuất hiện trong đa số chương trình hằng ngày.

| Tài liệu | Nội dung trọng tâm | Điều kiện tiên quyết |
|---|---|---|
| [`xu-ly-ham.md`](xu-ly-ham.md) | Khai báo `fn`, tham số mặc định/tham số có tên/variadic, lambda, hàm bậc cao, pipe | Cấp 0 |
| [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md) | `for`/`while`/`loop`, range, snapshot khi duyệt | Cấp 0 |
| [`xu-ly-chuoi.md`](xu-ly-chuoi.md) | Cắt, tách, thay thế, phân tích chuỗi | Cấp 0 |
| [`xu-ly-unicode.md`](xu-ly-unicode.md) | Byte và scalar, tiếng Việt, chuẩn hóa NFD, emoji | `xu-ly-chuoi` |
| [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md) | Danh sách, `map`/`filter`/`reduce`, cơ chế sao chép khi ghi (COW) | `xu-ly-ham` |
| [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md) | `Map`/`Set`, thứ tự chèn, phép toán tập hợp | `xu-ly-danh-sach` |
| [`xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md) | `zip`/`chunk`/`group_by`/`binary_search` và các phép thống kê cơ bản | `xu-ly-danh-sach` |

### Cấp 2 — Kiểu, lỗi, generic và mô-đun (ước lượng 2–3 ngày)

**Mục đích:** mô hình hóa dữ liệu rõ ràng, xử lý lỗi có chủ đích và tổ chức mã nguồn thành mô-đun.

| Tài liệu | Nội dung trọng tâm | Điều kiện tiên quyết |
|---|---|---|
| [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md) | Record, enum, `match` vét cạn, `Option`/`Result` | Cấp 1 |
| [`xu-ly-loi.md`](xu-ly-loi.md) | `?`, `else`, `??`, `?.`, phân biệt trap và `Err` | `xu-ly-kieu-va-match` |
| [`xu-ly-generic.md`](xu-ly-generic.md) | Hàm/record/enum generic, ràng buộc bound | Cấp 2 |
| [`xu-ly-trait.md`](xu-ly-trait.md) | `impl Trait`, `dyn`, supertrait | Cấp 2 |
| [`xu-ly-du-an.md`](xu-ly-du-an.md) | `vis.toml`, mô-đun `use ./`, `pub`, capability | Cấp 1 |

### Cấp 3 — Hệ thống và dữ liệu thực (ước lượng 3–5 ngày)

**Mục đích:** làm việc với tệp, cấu hình, định dạng dữ liệu, mạng, cơ sở dữ liệu và tác vụ bất đồng bộ.

| Tài liệu | Nội dung trọng tâm | Điều kiện tiên quyết |
|---|---|---|
| [`xu-ly-tep.md`](xu-ly-tep.md) | `fs.*`, đường dẫn, capability `cap[Dir]` | Cấp 2 |
| [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md) | TOML/INI/dotenv, thứ tự ưu tiên cấu hình | `xu-ly-tep` |
| [`xu-ly-json.md`](xu-ly-json.md) | `json.*`, `get_path`, NDJSON | Cấp 1 |
| [`xu-ly-csv.md`](xu-ly-csv.md) | `csv.parse`/`records`/`encode` | Cấp 1 |
| [`xu-ly-sqlite.md`](xu-ly-sqlite.md) | Mở cơ sở dữ liệu, truy vấn, transaction, `SqlValue` | Cấp 2 |
| [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) | UTC, định dạng/phân tích thời gian, duration | Cấp 1 |
| [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md) | Bytes, hex/base64, SHA/HMAC | Cấp 1 |
| [`xu-ly-regex.md`](xu-ly-regex.md) | Regex-lite, nhóm bắt, thay thế `$1` | `xu-ly-chuoi` |
| [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md) | URL/query, TCP loopback | `xu-ly-tep` |
| [`xu-ly-http.md`](xu-ly-http.md) | HTTP client, header, timeout, TLS | `xu-ly-url-va-tcp` |
| [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md) | `async`/`await`, `Task`, `chan`, `stream` | Cấp 2 |

### Cấp 4 — Dự án, kiểm thử và hiệu năng (ước lượng 3–5 ngày)

**Mục đích:** hoàn thiện kỹ năng vận hành dự án nhỏ: tổ chức mã, kiểm thử, quan sát hiệu năng và xử lý dữ liệu lớn hơn.

| Tài liệu | Nội dung trọng tâm | Điều kiện tiên quyết |
|---|---|---|
| [`xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md) | CLI đọc CSV → JSON, cấu trúc dự án, kiểm thử | Cấp 2–3 |
| [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md) | `test fn`, fixture, `--shard`/`--jobs`/`--shuffle` | Cấp 1 |
| [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md) | Fast-path chuỗi, độ phức tạp O(n²), COW, `stream` | Cấp 1 |
| [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) | I/O eager, xử lý theo lô, CSV/NDJSON, transaction | Cấp 3 |
| [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) | Capability, traversal, tham số SQL `?`, TLS, quản lý secret | Cấp 3 |
| [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) | `vis explain`, trạng thái chẩn đoán đa ngôn ngữ | Cấp 0 |

### Cấp 5 — Tra cứu và mở rộng

**Mục đích:** tra cứu chính xác khi triển khai hoặc khi cần đối chiếu ngữ nghĩa.

| Tài liệu | Nội dung trọng tâm |
|---|---|
| [`thu-vien-chuan.md`](thu-vien-chuan.md) | Bảng API thư viện chuẩn và bảng mã lỗi |
| [`phuong-thuc-loi.md`](phuong-thuc-loi.md) | Phương thức lõi của list/str/map/set/stream/chan/Span/Error |
| [`SPEC.md`](../SPEC.md), [`SPEC-lex.md`](../SPEC-lex.md) | Đặc tả ngôn ngữ |
| [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md) | Giới hạn hiện tại (nên đọc trước khi thiết kế hệ thống lớn) |

### Nhánh bổ sung — Chuyển từ ngôn ngữ khác

Nhánh này dành cho người đã có kinh nghiệm lập trình và muốn ánh xạ nhanh sang ViScript. Nên chọn một tài liệu phù hợp với nền tảng hiện có, sau đó quay lại lộ trình chính ở cấp tương ứng.

- Python: [`xu-ly-tu-python.md`](xu-ly-tu-python.md).
- JavaScript/TypeScript: [`xu-ly-tu-javascript.md`](xu-ly-tu-javascript.md).
- Rust: [`xu-ly-tu-rust.md`](xu-ly-tu-rust.md).
- Java: [`xu-ly-tu-java.md`](xu-ly-tu-java.md).
- Go: [`xu-ly-tu-go.md`](xu-ly-tu-go.md).
- C/C++: [`xu-ly-tu-c.md`](xu-ly-tu-c.md).
- Kotlin: [`xu-ly-tu-kotlin.md`](xu-ly-tu-kotlin.md).
- C#/.NET: [`xu-ly-tu-csharp.md`](xu-ly-tu-csharp.md).
- Swift/iOS: [`xu-ly-tu-swift.md`](xu-ly-tu-swift.md).
- Câu hỏi thường gặp: [`faq.md`](faq.md).

Các khác biệt cần lưu ý sớm: `True`/`False` viết hoa, không dùng truthiness theo kiểu ngôn ngữ động, `0..n` là nửa mở, phép `/` cho kết quả số thực, `append` tương ứng `push`, `get(k,d)` tương ứng `get_or`, `??` chỉ áp dụng cho `Option`, và ngôn ngữ không có `class`/`try`/macro.

## Tiêu chí hoàn thành từng giai đoạn

Các tiêu chí dưới đây mang tính thực hành; người học nên hoàn thành bài tập tối thiểu trước khi chuyển cấp.

### Cấp 0
- Cài đặt và chạy được chương trình ViScript đầu tiên.
- Thực hiện được vòng lặp cơ bản: chạy bằng `vis run`, kiểm tra bằng `vis check`, sửa lỗi và chạy lại.
- Bài tập gợi ý: viết `xin_chao.vis` nhận tên từ `argv`, chạy lệnh `vis run xin_chao.vis -- An`.

### Cấp 1
- Viết được hàm có tham số và giá trị trả về; sử dụng được danh sách, map/set và các phép biến đổi dữ liệu cơ bản.
- Hiểu được khác biệt giữa xử lý chuỗi theo byte và theo scalar khi gặp dữ liệu Unicode.
- Bài tập gợi ý: đọc danh sách điểm, lọc các giá trị lớn hơn hoặc bằng 5, tính trung bình và in kết quả xếp hạng.

### Cấp 2
- Mô hình hóa được dữ liệu bằng record/enum và xử lý nhánh bằng `match` vét cạn.
- Phân biệt được lỗi biểu diễn bằng `Result`/`Option` với lỗi dừng chương trình (trap), và sử dụng được `?`, `else`, `??`, `?.` đúng ngữ cảnh.
- Tổ chức được mã thành mô-đun với `use ./` và `pub`; hiểu cơ chế capability ở mức cơ bản.
- Bài tập gợi ý: định nghĩa hàm chia trả về `Result`, xử lý mọi nhánh bằng `match`, tách logic sang mô-đun `toan.vis`.

### Cấp 3
- Đọc/ghi được tệp và cấu hình với ràng buộc capability phù hợp.
- Xử lý được ít nhất một định dạng dữ liệu thực (`json`, `csv` hoặc `sqlite`) và một luồng nhập/xuất mạng hoặc thời gian/bytes theo nhu cầu bài toán.
- Viết được chương trình bất đồng bộ cơ bản với `async`/`await`, `Task`, `chan` hoặc `stream` khi bài toán yêu cầu.
- Bài tập gợi ý: tải dữ liệu JSON qua HTTP, lưu vào SQLite, đọc lại và in báo cáo.

### Cấp 4
- Đóng gói được một dự án nhỏ có cấu trúc rõ ràng, có kiểm thử tự động.
- Chạy được kiểm thử với các tùy chọn phân mảnh/chạy song song/xáo trộn khi cần (`--shard`, `--jobs`, `--shuffle`).
- Nhận biết được các vấn đề hiệu năng cơ bản (độ phức tạp, cấp phát lặp, chiến lược xử lý dữ liệu lớn) và các rủi ro bảo mật thường gặp.
- Bài tập gợi ý: đóng gói dự án mẫu, viết 5 `test fn`, chạy `vis test --shard 1/2`.

### Cấp 5
- Biết cách tra cứu nhanh API thư viện chuẩn, phương thức lõi, đặc tả và giới hạn ngôn ngữ.
- Có khả năng đối chiếu tài liệu khi gặp hành vi không rõ, thay vì suy đoán API hoặc ngữ nghĩa.

## Tài nguyên thực hành

- **Môi trường và lệnh:** [`getting-started.md`](guide/getting-started.md), [`cli.md`](cli.md).
- **Tra cứu nhanh cú pháp:** [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md), [`../CHEAT-SHEET-ViScript.md`](../../CHEAT-SHEET-ViScript.md).
- **Thực hành theo chủ đề:** các tài liệu `xu-ly-*.md` trong thư mục `docs/` tương ứng với từng giai đoạn.
- **Dự án mẫu và kiểm thử:** [`xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md), [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).
- **Tra cứu API và ngữ nghĩa:** [`thu-vien-chuan.md`](thu-vien-chuan.md), [`phuong-thuc-loi.md`](phuong-thuc-loi.md), [`SPEC.md`](../SPEC.md), [`SPEC-lex.md`](../SPEC-lex.md).
- **Chuyển ngôn ngữ:** các tài liệu `xu-ly-tu-*.md` và [`faq.md`](faq.md).

Khuyến nghị phương pháp học: ưu tiên viết chương trình nhỏ mỗi ngày và kiểm chứng ngay bằng `vis check` cùng `vis test`, thay vì chỉ đọc tuần tự toàn bộ tài liệu.

## Giới hạn/cách sử dụng tài liệu

- Lộ trình này là tài liệu định hướng, không phải đặc tả đầy đủ của ngôn ngữ hay thư viện chuẩn.
- Các trang tra cứu như [`thu-vien-chuan.md`](thu-vien-chuan.md), [`phuong-thuc-loi.md`](phuong-thuc-loi.md) và [`cli.md`](cli.md) nên được dùng theo nhu cầu tra cứu, không nên đọc tuần tự từ đầu đến cuối.
- Khi thiết kế chương trình lớn hoặc phụ thuộc vào hành vi biên, cần đối chiếu thêm [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md) và đặc tả ngôn ngữ.
- Trước khi áp dụng mẫu mã, cần xác nhận lệnh CLI và API tồn tại trong phiên bản ViScript đang sử dụng; không suy đoán cú pháp hoặc API ngoài tài liệu và đặc tả.
- Các ước lượng thời gian theo giai đoạn chỉ mang tính tham khảo và phụ thuộc vào nền tảng của người học.

## Tham chiếu

- [Bắt đầu nhanh](guide/getting-started.md)
- [CLI](cli.md)
- [Bảng tra cứu nhanh](xu-ly-cheat-sheet.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
- [Phương thức lõi](phuong-thuc-loi.md)
- [Đặc tả ngôn ngữ](../SPEC.md)
- [Đặc tả từ vựng](../SPEC-lex.md)
- [Hạn chế ngôn ngữ](han-che-ngon-ngu.md)
- [Chẩn đoán đa ngữ](chan-doan-da-ngu.md)
- [Câu hỏi thường gặp](faq.md)
