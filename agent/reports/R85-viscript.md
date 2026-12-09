<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R85 — Báo cáo ViScript (Sóng 151 · `str.chars`/`str.from_chars`)

- **Round:** R85
- **HEAD:** `5d9457ca`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-465a..b` trên `plan/std-str-chars` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 151 thêm 2 hàm Unicode đối xứng: `str.chars` (tách **scalar**, không grapheme) và
`str.from_chars` (ghép, đòi đúng 1 scalar/phần tử). API-STD 311 → **313**, module 26 giữ
nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. 4 unit (emoji, dấu kết hợp, phần tử sai) + 1 test CLI parity interp ≡ VM;
vis-diff 100k lech=0.

## 3. Thay đổi

- **`stdlib/str/chars.rs`** (mới): module `tach`/`ghep` + test; `from_chars` trả `Err` dữ liệu
  nêu chỉ số khi phần tử rỗng/nhiều scalar.
- **dispatch/registry/router**: 2 nhánh; `Ty::ListStr`/`Ty::ResultStrErr` tái dùng.
- `agent/API-STD.txt` regen 313/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4330/4330** @ `5d9457ca`; lần chạy đầu treo sau rustdoc, kill rồi chạy lại PASS).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 313; `stdlib_ty` 313; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **36/36 PASS**.

## 5. Ghi chú

- Clippy `module_inception` khi module cùng tên tệp (`chars::chars`) — đổi inner thành
  `tach`/`ghep`, alias giữ tên dispatch.
- `str.from_chars` **không** tự chuẩn hoá NFC/NFD; dấu kết hợp là scalar riêng (tài liệu hoá).

## 6. Việc tiếp theo

- **Sóng 152 (`plan/vi-du-json-unicode`)**: 2 ví dụ `json-cau-hinh.vis` + `chuoi-unicode.vis`,
  smoke 36 → 44 ca; không đổi API.
