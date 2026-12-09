<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R80 — Báo cáo ViScript (Sóng 146 · `std.semver`)

- **Round:** R80
- **HEAD:** `117ff01f`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-460a..b` trên `plan/std-semver` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 146 thêm **module `std.semver`** (2 hàm): `is_valid` kiểm cú pháp SemVer 2.0.0 và
`compare` trả `-1/0/1` theo thứ tự ưu tiên (bỏ qua build metadata). API-STD 302 → **304**,
module 25 → **26**.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: 2 test (7 ca cú pháp/Err + 5 ca dãy prerelease);
6 unit core gồm dãy mẫu semver.org §11; vis-diff 100k lech=0.

## 3. Thay đổi

- **`vis-core/src/semver.rs`**: parser SemVer 2.0.0 (không leading zero, identifier
  `[0-9A-Za-z-]`, prerelease số không leading zero, core `u64`) + `compare` theo §11.
- **`dispatch/semver.rs`**: 2 nhánh; `compare` lỗi ⇒ `Err` dữ liệu (không trap).
- Registry/router/MODULES 26; `agent/API-STD.txt` regen 304/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn **4315/4315** @ `117ff01f`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 304; `stdlib_ty` 304; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **24/24 PASS**.

## 5. Ghi chú

- `major/minor/patch` vượt `u64` ⇒ **không hợp lệ** (SemVer không đặt trần, nhưng đây là
  giới hạn tài liệu hoá; đủ cho mọi phiên bản thực tế).
- `compare` coi `1.2.3` = `1.2.3+build` (đúng §10); prerelease **thấp hơn** bản phát hành.

## 6. Việc tiếp theo

- **Sóng 147 (`plan/std-math-int`)**: `math.gcd/lcm/is_prime`, API-STD 307/26.
