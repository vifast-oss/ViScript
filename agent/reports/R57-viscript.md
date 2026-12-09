<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R57 — Báo cáo ViScript (Sóng 123 · `std.csv`)

- **Round:** R57
- **HEAD:** `ca0d2846`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-437a..b` trên `plan/std-csv` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 123 thêm `std.csv` RFC 4180: `parse` và `encode` dấu phẩy, quote kép, field chứa
`,`/`"`/CR/LF, chấp nhận CRLF hoặc LF, bỏ BOM UTF-8. `parse` trả `Err` **dữ liệu**
khi quote chưa đóng/quote giữa field/ký tự sau quote không hợp lệ; `encode` dùng CRLF
giữa hàng và **không** thêm CRLF cuối để roundtrip chính xác.

## 2. Kết quả A/B

Không đo hiệu năng (parser/encoder thuần, không đường nóng). `vis-diff 100k lech=0`;
1 ca CLI bơm cùng input cho interp và VM, so **từng byte** stdout.

## 3. Thay đổi

- **`Ty::ResultListListStrErr`** — `Result[list[list[str]], Error]`, render trong
  `sang_type`/`ten`, `api_dong_bang::kieu_ty`, và nhóm kiểu chỉ làm giá trị trả ở
  `helper::kiem_arg`. `MODULES` 17 → **18**.
- **`csv.parse(str)`** — RFC 4180: `""` là quote trong field; CRLF/LF; BOM bỏ qua;
  input rỗng ⇒ `[]`; dòng trống ⇒ một field rỗng; lỗi cấu trúc ⇒ `Err` dữ liệu.
- **`csv.encode(list[list[str]])`** — quote tối thiểu, nhân đôi `"`, CRLF giữa hàng,
  không CRLF cuối; kiểm runtime từng hàng/field là `list[str]`/`str`.
- **Wiring**: dispatch mới `dispatch/csv.rs`; route `stdlib.rs`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 66,6 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS lượt 1** (exit 0).

## 5. Ghi chú

- Delimiter cố định dấu phẩy; TSV/delimiter tuỳ ý để sóng sau nếu có nhu cầu.
- `parse` coi `a,b\r\n` là **một** hàng; dòng trống giữa tài liệu vẫn tạo hàng một field rỗng.
- `encode` không thêm newline cuối — người dùng tự thêm nếu cần ghi tệp.

## 6. Việc tiếp theo

- **Sóng 124 `plan/std-regex`**: `regex.is_valid/is_match/find/find_all/replace_first/
  replace_all/split` dùng ngoại lệ `regex-lite` đã duyệt; test biên mẫu hỏng/Unicode.
- Sau đó cân nhắc `std.proc` MVP và mốc **`v0.2.0`**.
