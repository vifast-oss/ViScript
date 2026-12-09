<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R65 — Báo cáo ViScript (Sóng 131 · `std.bytes`)

- **Round:** R65
- **HEAD:** `62365877`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-445a..b` trên `plan/std-bytes` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 131 thêm **`std.bytes` 10 hàm trên kiểu `bytes` thật** (`Value::Bytes` /
`Type::Bytes`), không dùng `list[int]`: `len`, `slice`, `concat`, `from_str`, `to_str`,
`hex`, `list`, `starts_with`, `ends_with`, `index_of`. Thêm `Ty::Bytes` để chữ ký
stdlib biểu diễn đúng kiểu. API-STD 258 → **268**, 20 → **21 module**.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho cả 10 hàm.

## 3. Thay đổi

- **`bytes.len(b) -> int`**, `slice(b, start, end) -> bytes` (nửa mở kiểu Python:
  âm tính từ cuối, clamp, `start >= end` ⇒ rỗng), `concat(a, b) -> bytes`.
- **`bytes.from_str(s) -> bytes`** (UTF-8), `bytes.to_str(b) -> Result[str, Error]`
  (UTF-8 **nghiêm ngặt**, lỗi ⇒ `Err`).
- **`bytes.hex(b) -> str`** (chữ thường, vô lỗi), `bytes.list(b) -> list[int]`
  (cầu nối API byte-as-list cũ).
- **`bytes.starts_with/ends_with(a, b) -> bool`**, `bytes.index_of(a, b) -> int?`
  (dãy con; mẫu rỗng ⇒ `Some(0)`).
- **Wiring**: `Ty::Bytes` (`sang_type`, `ten`), 10 hàng registry, `dispatch/bytes.rs`,
  router, `helper::kiem_sig` nhánh `Value::Bytes`, `api_dong_bang::kieu_ty`;
  `crypto::hex_lower` thành `pub(crate)`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps` + `psvn` @ `62365877`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `API-STD`: **268 hàm / 21 module**; `stdid_tests` 268; `stdlib_ty` 268; `api_dong_bang` 3/3.

## 5. Ghi chú

- Thiết kế ban đầu của cặp subagent giả định `bytes = list[int]`; Iceman phát hiện
  `Value::Bytes`/`Type::Bytes` đã tồn tại ⇒ chuyển sang kiểu `bytes` thật, tránh
  thêm variant và giữ `Value` 32 B.
- `bytes.slice` clamp thay vì `Result` (không thêm `Ty::ResultBytesErr`); dữ liệu byte
  luôn hợp lệ nên `hex` vô lỗi.
- `bytes.index_of` tìm **dãy con** (khác `list.index_of` tìm phần tử); đã ghi rõ trong SPEC.

## 6. Việc tiếp theo

- **Sóng 132 (`plan/std-json-helpers`)**: 8 helper `std.json`
  (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null`).
- Nợ: `std.proc` kill process-group; `install.sh --from-dir` chọn theo target;
  regex cache mẫu; edge test URL/CSV/regex.
