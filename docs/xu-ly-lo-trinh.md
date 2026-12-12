<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lộ trình học ViScript

Trang này xếp các tài liệu theo **thứ tự học** thay vì theo chủ đề. Nguyên tắc: đi từ cú pháp
tối thiểu → dữ liệu → lỗi/kiểu → hệ thống → dự án. Các trang tra cứu
([`thu-vien-chuan.md`](thu-vien-chuan.md), [`phuong-thuc-loi.md`](phuong-thuc-loi.md),
[`cli.md`](cli.md)) **không đọc tuần tự** — mở khi cần.

## 1. Cấp 0 — Chạy được chương trình đầu tiên (1–2 giờ)

| Trang | Học gì |
|---|---|
| [`getting-started.md`](getting-started.md) | Cài/chạy, `vis run/check`, biến, hàm, kiểu cơ bản |
| [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md) | 4 chương trình chạy được + bảng một dòng |
| [`cli.md`](cli.md) | `run/check/fmt/test/pkg/plugin` (tra khi cần) |
| [`../CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md) | Bảng đối chiếu Python/Rust/TS đầy đủ |

**Bài tập**: viết `xin_chao.vis` in tên từ `argv`, chạy `vis run xin_chao.vis -- An`.

## 2. Cấp 1 — Dữ liệu và cú pháp hằng ngày (1–2 ngày)

| Trang | Học gì | Prereq |
|---|---|---|
| [`xu-ly-ham.md`](xu-ly-ham.md) | `fn`, mặc định/named/variadic, lambda, HOF, pipe | Cấp 0 |
| [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md) | `for/while/loop`, range, snapshot | Cấp 0 |
| [`xu-ly-chuoi.md`](xu-ly-chuoi.md) | cắt/tách/thay/parse chuỗi | Cấp 0 |
| [`xu-ly-unicode.md`](xu-ly-unicode.md) | byte vs scalar, tiếng Việt, NFD, emoji | `xu-ly-chuoi` |
| [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md) | list, `map/filter/reduce`, COW | `xu-ly-ham` |
| [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md) | map/set, thứ tự chèn, toán tử set | `xu-ly-danh-sach` |
| [`xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md) | zip/chunk/group_by/binary_search/thống kê | `xu-ly-danh-sach` |

**Bài tập**: đọc danh sách điểm, lọc ≥ 5, tính trung bình, in xếp hạng.

## 3. Cấp 2 — Kiểu, lỗi, generic, module (2–3 ngày)

| Trang | Học gì | Prereq |
|---|---|---|
| [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md) | record, enum, `match` vét cạn, `Option/Result` | Cấp 1 |
| [`xu-ly-loi.md`](xu-ly-loi.md) | `?`, `else`, `??`, `?.`, trap vs `Err` | `xu-ly-kieu-va-match` |
| [`xu-ly-generic.md`](xu-ly-generic.md) | hàm/record/enum generic, giới hạn bound | Cấp 2 |
| [`xu-ly-trait.md`](xu-ly-trait.md) | `impl Trait`, `dyn`, supertrait | Cấp 2 |
| [`xu-ly-du-an.md`](xu-ly-du-an.md) | `vis.toml`, module `use ./`, `pub`, cap | Cấp 1 |

**Bài tập**: định nghĩa `Result` cho hàm chia, `match` mọi nhánh, tách module `toan.vis`.

## 4. Cấp 3 — Hệ thống và dữ liệu thật (3–5 ngày)

| Trang | Học gì | Prereq |
|---|---|---|
| [`xu-ly-tep.md`](xu-ly-tep.md) | `fs.*`, đường dẫn, `cap[Dir]` | Cấp 2 |
| [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md) | TOML/INI/dotenv, precedence | `xu-ly-tep` |
| [`xu-ly-json.md`](xu-ly-json.md) | `json.*`, `get_path`, NDJSON | Cấp 1 |
| [`xu-ly-csv.md`](xu-ly-csv.md) | `csv.parse/records/encode` | Cấp 1 |
| [`xu-ly-sqlite.md`](xu-ly-sqlite.md) | mở/query/transaction/`SqlValue` | Cấp 2 |
| [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) | UTC, format/parse, duration | Cấp 1 |
| [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md) | bytes, hex/base64, SHA/HMAC | Cấp 1 |
| [`xu-ly-regex.md`](xu-ly-regex.md) | regex-lite, nhóm bắt, thay `$1` | `xu-ly-chuoi` |
| [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md) | URL/query, TCP loopback | `xu-ly-tep` |
| [`xu-ly-http.md`](xu-ly-http.md) | HTTP client, header, timeout, TLS | `xu-ly-url-va-tcp` |
| [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md) | `async/await`, `Task`, `chan`, `stream` | Cấp 2 |

**Bài tập**: tải JSON từ HTTP, lưu SQLite, đọc lại và in báo cáo.

## 5. Cấp 4 — Dự án, kiểm thử, hiệu năng (3–5 ngày)

| Trang | Học gì | Prereq |
|---|---|---|
| [`xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md) | CLI đọc CSV → JSON, cấu trúc dự án, test | Cấp 2–3 |
| [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md) | `test fn`, fixture, `--shard/--jobs/--shuffle` | Cấp 1 |
| [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md) | fast-path chuỗi, O(n²), COW, `stream` | Cấp 1 |
| [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) | eager I/O, lô, CSV/NDJSON, transaction | Cấp 3 |
| [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) | cap, traversal, SQL `?`, TLS, secret | Cấp 3 |
| [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) | `vis explain`, trạng thái i18n | Cấp 0 |

**Bài tập**: đóng gói dự án mẫu, viết 5 `test fn`, chạy `vis test --shard 1/2`.

## 6. Cấp 5 — Tra cứu và đóng góp

- [`thu-vien-chuan.md`](thu-vien-chuan.md) — bảng API std + bảng mã lỗi.
- [`phuong-thuc-loi.md`](phuong-thuc-loi.md) — 62 phương thức lõi list/str/map/set/stream/chan/Span/Error.
- [`SPEC.md`](SPEC.md), [`SPEC-lex.md`](SPEC-lex.md) — đặc tả ngôn ngữ.
- [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md) — giới hạn hiện tại (đọc trước khi thiết kế lớn).
- [`../agent/DECISIONS.md`](../agent/DECISIONS.md) — quyết định thiết kế (VD-*).

## 7. Chuyển từ ngôn ngữ khác

Chọn đúng trang khi đã có nền:

- Python: [`xu-ly-tu-python.md`](xu-ly-tu-python.md).
- JavaScript/TypeScript: [`xu-ly-tu-javascript.md`](xu-ly-tu-javascript.md).
- Rust: [`xu-ly-tu-rust.md`](xu-ly-tu-rust.md).
- Java: [`xu-ly-tu-java.md`](xu-ly-tu-java.md).
- Go: [`xu-ly-tu-go.md`](xu-ly-tu-go.md).
- C/C++: [`xu-ly-tu-c.md`](xu-ly-tu-c.md).
- Kotlin: [`xu-ly-tu-kotlin.md`](xu-ly-tu-kotlin.md).
- C#/.NET: [`xu-ly-tu-csharp.md`](xu-ly-tu-csharp.md).
- Swift/iOS: [`xu-ly-tu-swift.md`](xu-ly-tu-swift.md).
- Câu hỏi nhanh: [`faq.md`](faq.md).

Bẫy chung: `True/False` hoa, truthiness, `0..n` nửa mở, `/` float, `append`→`push`,
`get(k,d)`→`get_or`, `??` chỉ Option, không `class`/`try`/macro.

> Học nhanh nhất: **viết chương trình nhỏ mỗi ngày** và chạy `vis check` + `vis test` ngay,
> thay vì đọc hết tài liệu trước.
