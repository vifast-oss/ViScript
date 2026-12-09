<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R70 — Báo cáo ViScript (Sóng 136 · `json.pointer` + `json.merge_patch`)

- **Round:** R70
- **HEAD:** `b113a23e`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-450a..b` trên `plan/std-json-patch` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 136 thêm **JSON Pointer RFC 6901** (`json.pointer`) và **JSON Merge Patch RFC 7386**
(`json.merge_patch`) trên enum `Json`, bù đúng chỗ `json.get_path` dot-path không truy cập
được khoá chứa `.`/rỗng. API-STD 285 → **287**, module 24 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho pointer + merge.

## 3. Thay đổi

- **`crates/vis-core/src/json/patch.rs`** (mới): `pointer` (`""` ⇒ gốc, `~0`/`~1`, Array chỉ
  số chính tắc, sai ⇒ `None`) và `merge_patch` (patch không `Obj` ⇒ thay thế; `Obj` gộp đệ quy;
  `Null` ⇒ xoá khoá; không sửa gốc; chặn sâu 128).
- **Wiring**: `dispatch/json.rs` 2 nhánh kiểm `Json`; `Ty::OptJson`/`Ty::Json` tái dùng;
  `stdid_tests` 287; `stdlib_ty` 287; `api_dong_bang` 3/3; `agent/API-STD.txt` regen 287/24.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4285/4285 @ `b113a23e`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 287; `stdlib_ty` 287; `api_dong_bang` 3/3.

## 5. Ghi chú

- `merge_patch` theo RFC: `Null` trong patch **xoá** khoá (không ghi `null`); muốn đặt null
  thật cần cấu trúc khác (JSON không phân biệt).
- Thứ tự khoá đầu ra theo thứ tự chèn của `VisMap` (khoá cũ giữ vị trí, khoá mới cuối).

## 6. Việc tiếp theo

- **Sóng 137 (`plan/std-csv-delim`)**: `csv.parse_with`/`csv.encode_with` delimiter tuỳ chỉnh,
  API-STD 289/24.
