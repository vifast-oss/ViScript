<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R56 — Báo cáo ViScript (Sóng 122 · `std.url`)

- **Round:** R56
- **HEAD:** `cc339651`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-436a..b` trên `plan/std-url` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 122 thêm `std.url` 4 hàm thuần Rust: `encode`, `decode`, `parse_query`,
`build_query`. Encode giữ đúng tập unreserved RFC 3986; decode **không** đổi `+`
(path semantics), còn query coi `+` là space và last-wins. `build_query` sắp khoá
để kết quả tất định — hữu ích cho cache/chữ ký.

## 2. Kết quả A/B

Không đo hiệu năng (4 hàm chuỗi, không nằm trên đường nóng). `vis-diff 100k
lech=0`; 1 ca CLI so interp ≡ VM **từng byte** cho cả 4 hàm.

## 3. Thay đổi

- **`url.encode(str) -> str`**: unreserved `A-Z a-z 0-9 - . _ ~` giữ nguyên; byte khác
  của UTF-8 ⇒ `%XX` chữ hoa.
- **`url.decode(str) -> Result[str, Error]`**: nghịch đảo percent; `%` thiếu/không hex
  hoặc byte sau giải mã không phải UTF-8 ⇒ `Err` dữ liệu. Không đổi `+`.
- **`url.parse_query(str) -> map[str,str]`**: tách `&`, `k=v` (thiếu `=` ⇒ giá trị rỗng),
  `+` ⇒ space, last-wins; cặp percent/UTF-8 hỏng giữ nguyên văn (lenient), bỏ đoạn rỗng.
- **`url.build_query(map[str,str]) -> str`**: sắp khoá tất định, encode key/value,
  giá trị rỗng vẫn giữ `k=`.
- **Wiring**: `MODULES` 16 → **17**; dispatch mới `dispatch/url.rs`; route `stdlib.rs`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình, 67,1 s).
- `./bin/vis-targets --wasm`: **PASS** (WASI conformance 400×2, 0 hỏng).
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `psvn` Windows gate: **PASS lượt 1** (exit 0).

## 5. Ghi chú

- `url.decode` cố ý **không** đổi `+`; script xử lý form/query nên dùng `parse_query`.
- `parse_query` lenient với cặp hỏng để không làm sập cả query string; tài liệu ghi rõ.
- `build_query` sắp theo khoá (BTreeMap) nên khác thứ tự gốc — đổi lấy tính tất định.

## 6. Việc tiếp theo

- **Sóng 123 `plan/std-csv`**: `csv.parse`/`csv.encode` RFC 4180 (quote, CRLF, field
  chứa dấu phẩy/quote/xuống dòng); thêm `Ty::ResultListListStrErr`.
- Sau đó `std.proc` MVP biểu thức và mốc **`v0.2.0`**.
