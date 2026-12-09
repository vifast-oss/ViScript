<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R66 — Báo cáo ViScript (Sóng 132 · helper `std.json`)

- **Round:** R66
- **HEAD:** `50270ec0`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-446a..b` trên `plan/std-json-helpers` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 132 thêm **8 helper `std.json`** trên enum dựng sẵn `Json`: `get_path` (dot-path
`a.b.0`, trả `Json?`), `as_str`, `as_int`, `as_float`, `as_bool`, `as_list`, `as_map`,
`is_null`. Thêm 4 biến thể `Ty` (`OptBool`, `OptJson`, `OptListJson`,
`OptMapStrJson`); `Ty::Json` chuyển sang kiểm đối số `Value::Enum("Json")`.
API-STD 268 → **276**, 21 module giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho cả 8 helper.

## 3. Thay đổi

- **`json.get_path(j, path) -> Json?`**: dot-path; path rỗng ⇒ gốc; segment rỗng/
  Array index âm/số 0 đứng đầu/ngoài biên ⇒ `None`; `Obj` tra khoá đúng chuỗi (kể cả
  `"0"`); sai kiểu/thiếu ⇒ `None`, không trap.
- **`json.as_str/as_bool`**, **`as_int`** (chỉ `Num(Int)`), **`as_float`** (nhận
  `Num(Int)` nới sang `f64` và `Num(Float)` hữu hạn; NaN/Inf ⇒ `None`),
  **`as_list`** (`list[Json]?`), **`as_map`** (`map[str, Json]?`), **`is_null`**.
- **Wiring**: `dispatch/json.rs` (tách khỏi `time_json.rs`), registry 8 hàng, router,
  helper, `api_dong_bang::kieu_ty`; `Ty::Json` kiểm enum `"Json"`.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` lượt 2).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS** 11 case × 5 engine.
- `API-STD`: **276 hàm / 21 module**; `stdid_tests` 276; `stdlib_ty` 276; `api_dong_bang` 3/3.

## 5. Ghi chú

- `psvn` lượt 1 flake `vs3_worker::spawn_shared_stress_rounds_read_only` (budget
  `used=4745/5000`); chạy đơn và chạy lại toàn bộ `gate --fast` đều PASS — flake stress
  dưới tải, không liên quan JSON helper. Cần theo dõi nếu tái diễn.
- `json.as_float` nới `Num(Int)` → `float` (IcEman đề xuất) để dùng thực tế; `as_int`
  vẫn strict, không ép `Num(Float)`.
- Dot-path không truy cập được khoá chứa `.`/rỗng; nếu cần, mở `json.pointer` ở sóng sau.

## 6. Việc tiếp theo

- **Sóng 133 (`plan/std-toml`)**: `toml.decode`/`toml.encode` (TOML subset thực dụng,
  tái dùng enum `Json`, cắt date/time), hướng `v0.3.0`.
