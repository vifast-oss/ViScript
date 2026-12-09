<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R67 — Báo cáo ViScript (Sóng 133 · `std.toml` + hotfix flake budget)

- **Round:** R67
- **HEAD:** `8ad05377`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-447a..c` trên `plan/std-toml` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 133 thêm **`std.toml`** (2 hàm, parser/encoder thuần trong `vis-core`, 0 dependency):
`toml.decode(str) -> Result[Json, Error]`, `toml.encode(Json) -> Result[str, Error]`.
Subset TOML 1.0 thực dụng: bảng `[a.b]`, mảng bảng `[[a]]`, dotted key, key trần/chuỗi,
basic/literal/multiline string, số thập phân/hex/oct/bin có `_`, float `inf/nan`, bool,
array đa dòng + trailing comma, inline table, comment. Date/time **cắt có chủ đích** ⇒ `Err`.
API-STD 276 → **278**, module 21 → **22**.

Sóng 133b sửa **flake** `vs3_worker::spawn_shared_stress_rounds_read_only` khối D: kỳ vọng
`used == limit` sai với budget lease chunk 256 (đơn vị dư được hoàn sau khi cạn); test nay
khẳng định bất biến `used+remaining==limit`, `Ok == used`, `exhausted`, bound dư 3×255.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho `std.toml`.

## 3. Thay đổi

- **Parser** (`crates/vis-core/src/toml/parse.rs`): state machine dòng/tiêu đề; canonical key
  có chỉ số mảng để chống trùng bảng; bảng inline **sealed** không mở rộng; `[a]` sau `[[a]]`
  ⇒ lỗi; leading zero cấm; date/time/chuỗi hỏng ⇒ lỗi dữ liệu.
- **Encoder** (`crates/vis-core/src/toml/encode.rs`): root `Obj`, khoá sắp tất định; bảng lồng
  `[a.b]`; mảng toàn `Obj` ⇒ `[[a]]`; string escape; float hữu hạn thêm `.0`; `Null` ⇒ `Err`.
- **Wiring**: `dispatch/toml.rs`, router, registry 2 hàng + `MODULES` thành **22** (thêm
  `"toml"`); `api_dong_bang`, `stdid_tests` 278, `stdlib_ty` 278, `agent/API-STD.txt` regen.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` final `8ad05377` 4269/4269).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 278; `stdlib_ty` 278; `api_dong_bang` 3/3.

## 5. Ghi chú

- Flake `psvn` lặp lại 2 sóng (S132/S133) cùng một test; đã truy nguyên về **ngữ nghĩa
  budget lease**, không phải lỗi sản phẩm, và sửa kỳ vọng test (`VD-531`).
- `toml.encode` không round-trip byte-for-byte (mất comment/thứ tự gốc, `[[a]]` chỉ suy ra từ
  mảng toàn object) — tài liệu hoá; `toml.decode(encode(j))` giữ **giá trị**.
- Dot-path của `json.get_path` không truy cập khoá chứa `.`; muốn chỉnh sâu nên dùng
  `toml.decode` rồi `json.as_map`/`as_list`.

## 6. Việc tiếp theo

- **Sóng 134 (`plan/std-args`)**: `args.parse`/`args.help` (spec `long|short:kind=default`,
  trả cây `Json`, không host), hướng `v0.3.0`/Chặng 3.
- Sau đó: `std.log` (mức log + `VIS_LOG_LEVEL`/`VIS_LOG_FORMAT`) và `std.http` server.
