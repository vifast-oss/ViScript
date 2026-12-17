<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R193: Sóng 0.10-4 — Đồng bộ `examples.json` web & vá NIT review

- **Round:** R193 (nối R192)
- **Mốc mã:** `a05461cc` (`[ST-1255]` sync examples.json), `cf0cbc47` (`[ST-1256]` NIT u128/PowerShell); **sổ:** `[ST-00]` 0.10-4 (VD-934, QUEUE ST-1255/1256)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1255`, `ST-1256` **DONE**; `0.10-4` DONE; không đổi API/ABI/VBC1/SPEC; không bump/tag/push; `blocked: []`.

## 1. Bối cảnh

Review độc lập `0.10-2`/`0.10-3` (subagent `ses_d7a50732dffeWmdvAdsxkzCrGP`) kết luận **không có
BLOCKER/IMPORTANT**, còn 2 NIT an toàn: `str.repeat` trên 32-bit báo quá trần không kèm tổng
byte/cap; PowerShell completion chưa chuẩn hoá `$wordToComplete` nếu host cũ truyền `$null`.
Đồng thời `bin/vis-web-build --apply` phát hiện `web/server/static/examples.json` lệch byte với
`content/examples/log-analyzer.vis` do comment đổi `std.map`/`std.str` → `std/map`/`std/str` ở
sóng 0.10-1 (exit 5). Sóng `0.10-4` chỉ sửa đồng bộ web asset + 2 NIT, không đổi hành vi API.

## 2. Kết quả

- **`ST-1255` (`a05461cc`)**:
  - Cập nhật trường `code` của bài `log-analyzer` trong `web/server/static/examples.json` đúng
    từng byte với `web/server/static/content/examples/log-analyzer.vis` (chỉ 1 dòng JSON đổi).
  - Chạy lại `bin/vis-web-build --apply`: **PASS** (log `/home/ps/vislogs/web-build-apply-st1254.log`,
    sha256 `2b59f3eb…`; wasm `b5a3c676…`, thô 6.780.502 B, gzip-9 **2.014.134 B ≤ 2 MiB**, examples
    29, 5 ngữ × 108 khóa, node --check + liên kết nội bộ + SHA256SUMS đạt).
- **`ST-1256` (`cf0cbc47`)**:
  - `str.repeat`: tính `tong = (s.len() as u128).saturating_mul(n as u128)` và so trần
    `MAX_STR_BYTES` **trước** khi đổi `usize::try_from(n)`; nhờ vậy trên 32-bit thông điệp quá
    lớn vẫn có `(N byte > 10^7)` giống 64-bit, không còn nhánh generic mất thông tin.
  - PowerShell completion: thêm dòng `$wordToComplete = [string]$wordToComplete` trước khi dùng,
    phòng host cũ truyền `$null`; thêm assert trong `cli_it/help_cli.rs`.
  - Test cập nhật: `st1251_str_repeat_rong_khong_treo_va_qua_tran_van_trap` kiểm thêm
    `byte > 10^7`; `completion_ba_shell_va_loi_dung` kiểm chuẩn hoá `wordToComplete`.
- **Sổ:** `VD-934` (923 mục), `QUEUE` 1654 hàng (`ST-1255`/`ST-1256` DONE), `DECISIONS-INDEX`
  regenerate, `ACTIVE`/`STATE`/`ROADMAP` cập nhật; journal `2026-12-18-0.10-4-web-nits.md`.

## 3. Bằng chứng cổng

- `cargo test -p vis-runtime --lib st1251_str_repeat`: **PASS**.
- `cargo test -p vis-cli --test cli_it completion_ba_shell_va_loi_dung`: **PASS**.
- `bin/vis-web-build --apply`: **PASS** (log/sha như §2).
- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1255-final.log`).
- `bin/vis-state-check`, `bin/vis-docs-check`, `test/web-sync-check.py`, `report-check --all`: OK/PASS.

## 4. Thay đổi hành vi thấy được

Không đổi API/hành vi lập trình; `str.repeat` khác rỗng quá trần vẫn trap `VS0501` với thông điệp
có byte count trên mọi kiến trúc; PowerShell completion chịu `$wordToComplete = $null`; dữ liệu
`examples.json` khớp nguồn và web build tái lập được. Mặc định `vi` byte-identical.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD 461/29`, `API-CODES 59`, R8 `37/40`, max `src/` 848 dòng, `1654` hàng QUEUE (cuối
`ST-1256`), `VD-01..VD-934` (923 mục), tag `v0.9.0` giữ nguyên local (không retag, không
bump/tag `0.10.0`, không push). Báo cáo `R193-viscript.{md,json}` + license, journal
`2026-12-18-0.10-4-web-nits.md`.

## 6. Bước kế & chờ A0

- **Chờ A0:** `docs/SPEC.md:1387` (`hiện hành v0.8.0`) và `:1435` (`20 phương thức lõi`).
- **Tiếp theo:** tiếp tục rà soát/handoff tiền-1.0; chạy 3-OS native/soak và ký phát hành khi có
  phê duyệt push; không bump/tag `0.10.0`/`1.0.0` khi chưa được duyệt.
