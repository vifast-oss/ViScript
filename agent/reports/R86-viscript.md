<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R86 — Báo cáo ViScript (Sóng 152 · ví dụ JSON cấu hình + Unicode)

- **Round:** R86
- **HEAD:** `32bcfc14`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-466a..b` trên `plan/vi-du-json-unicode` — không đổi API, VBC1,
  `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 152 thêm 2 ví dụ: `vi-du/json-cau-hinh.vis` (ghi/đọc cấu hình JSON qua tệp tạm, dọn
sạch) và `vi-du/chuoi-unicode.vis` (tách/ghép scalar, đảo chuỗi, palindrome). Smoke mở rộng
36 → **44 ca** (2 engine × 22), thêm nhánh `--no-strict-caps` cho ví dụ cần `std.fs`.

## 2. Kết quả A/B

Không đo hiệu năng. Smoke 44/44 PASS trên `ps` và `psvn` (interp ≡ VM).

## 3. Thay đổi

- **`vi-du/json-cau-hinh.vis`**: `fs.write_json` → `fs.read_json` → `json.get_path`/`as_str`
  → `json.encode` → `fs.remove`; ghi chú chạy `--no-strict-caps`.
- **`vi-du/chuoi-unicode.vis`**: `str.chars` tách scalar (đ/emoji), `from_chars` + `reverse`,
  palindrome `madam`/`abc`.
- **`test/vi-du-smoke.sh`**: `chay_nocap`/`expect_grep_nocap`; +8 ca, tổng 44.
- **`README.md`**: liệt kê 2 ví dụ.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps + psvn **4330/4330** @ `64c85450`; smoke chạy lại **44/44** @ `32bcfc14`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- Smoke `test/vi-du-smoke.sh`: **44/44 PASS** (ps + psvn; mẫu grep tránh emoji non-BMP).

## 5. Ghi chú

- Ví dụ `std.fs` **không** chạy được dưới strict caps mặc định; smoke tách hàm `nocap` thay vì
  nới strict cho toàn bộ (các ví dụ còn lại vẫn strict).
- `json.encode` in compact, khoá giữ thứ tự chèn của map.

## 6. Việc tiếp theo

- **Sóng 153 (`plan/std-map-invert`)**: `map.invert` (giá trị → khoá, trùng giá trị last-wins),
  API-STD 314/26.
