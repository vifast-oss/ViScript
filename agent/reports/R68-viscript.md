<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R68 — Báo cáo ViScript (Sóng 134 · `std.args`)

- **Round:** R68
- **HEAD:** `5c0de563`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-448a..b` trên `plan/std-args` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 134 thêm **`std.args`** (2 hàm thuần, không host): `args.parse(argv, spec)` trả cây
`Json` (`positionals`/`flags`/`values`) và `args.help(program, spec)` trả hướng dẫn tất định.
Spec dạng `long|short:kind=default` (`flag/str/int/float`), hỗ trợ `--`, `--k=v`, `--k v`,
`-sV`, `-s V`, gộp `-abc`, last-wins; số âm không khớp short đã khai báo ⇒ vị trí.
API-STD 278 → **280**, module 22 → **23**.

## 2. Kết quả A/B

Không đo hiệu năng. `vis-diff 100k lech=0`; CLI parity interp ≡ VM cho parse + help.

## 3. Thay đổi

- **`crates/vis-core/src/args.rs`** (mới): validate spec trước argv (tên/short/default/trùng),
  parse long/short/gộp/`--`, dựng `Json.Obj {positionals: Arr[Json.Str], flags, values}`;
  `help` căn cột theo ký tự, thứ tự spec, spec sai ⇒ `"Lỗi spec: …"`.
- **Wiring**: `dispatch/args.rs`, router, registry **2 hàng**, `MODULES`
  23; `stdid_tests` 280; `stdlib_ty` 280; `api_dong_bang` 3/3; `agent/API-STD.txt` regen.
- **Test**: 7 unit core (gồm golden help) + CLI parity interp ≡ VM.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (`ps`; `psvn` 4277/4277 @ `50e50517`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 280; `stdlib_ty` 280; `api_dong_bang` 3/3.

## 5. Ghi chú

- `positionals` là `Json.Arr` chứa `Json.Str` (không phải `Str` trần) để cả cây dùng được với
  `json.get_path/as_*` và `json.encode`.
- Token `-5`/`-1.5` chỉ là vị trí khi **không** có short tương ứng được khai báo; nếu spec có
  short `5` thì `-5` là option — quy tắc tất định, có test.
- `with_fields` không nằm trong sóng này; `std.log` là Sóng 135.

## 6. Việc tiếp theo

- **Sóng 135 (`plan/std-log`)**: `log.debug/info/warn/error` + `log.with_fields`, lọc
  `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`, ghi stderr qua `IoHost`, không timestamp.
