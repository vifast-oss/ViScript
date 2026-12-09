<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R84 — Báo cáo ViScript (Sóng 150 · `fs.read_json`/`fs.write_json`)

- **Round:** R84
- **HEAD:** `e4e4c17d`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-464a..b` trên `plan/std-fs-json` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 150 thêm 2 helper đọc/ghi JSON qua tệp: `fs.read_json` (strict, cùng cửa
`json.decode`) và `fs.write_json` (compact, từ chối NaN/inf). API-STD 309 → **311**,
module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: map phẳng, cây JSON lồng number/bool/null,
JSON hỏng ⇒ `Err`, NaN ⇒ `Err`; vis-diff 100k lech=0.

## 3. Thay đổi

- **`fs_net/dispatch.rs`**: 2 nhánh tái dùng `decode_strict_boc`/`json_strict`; lỗi
  parse/mã hoá/IO ⇒ `Err` dữ liệu, thiếu host ⇒ `VS0604`.
- **`dispatch/fsnet.rs`**: đăng ký id mới vào router vét cạn.
- **`host_parity`**: bảng 81 → **83 hàm host**, thêm lời gọi thật trong `SRC_FS`, golden
  tempdir cập nhật (`walk_n = 11` do `w.json`).
- Registry/router/counts 311; `agent/API-STD.txt` regen 311/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4325/4325** @ `e4e4c17d`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 311; `stdlib_ty` 311; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **36/36 PASS**.

## 5. Ghi chú

- `write_json` nhận mọi `Value` JSON-encodable (`Ty::Var(0)`), không chỉ enum `Json` — nhờ vậy
  viết trực tiếp `{"a": 1}` được; `read_json` trả enum `Json` như `json.decode`.
- Bài học: mỗi hàm host mới phải cập nhật **cả** bảng `HOST_69` (nay 83), script `SRC_FS` và
  golden stdout — không chỉ registry.

## 6. Việc tiếp theo

- **Sóng 151 (`plan/std-str-chars`)**: `str.chars`/`str.from_chars`, API-STD 313/26.
