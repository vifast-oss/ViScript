<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R191: Sóng 0.10-2 — Vá lỗi biên runtime, PowerShell completion & catalog 5 ngữ

- **Round:** R191 (nối R190)
- **Mốc mã:** `1c5069d7` (`[ST-1251]` runtime), `94c87b28` (`[ST-1252]` PowerShell completion), `69d74cb8` (`[ST-1253]` catalog 5 ngữ); **sổ/docs:** `cc5b405b` (`[ST-00]` VD-932/QUEUE ST-1251..1253)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1251`, `ST-1252`, `ST-1253` **DONE**; `0.10-2` DONE; không đổi API/ABI/VBC1/SPEC; không bump/tag/push; `blocked: []` (A0-owned SPEC items ở §6).

## 1. Bối cảnh

Recon đọc-only 0.9 (subagent `ses_d7a839bb2ffejZEhxBinjivzrJ`) rà các tính năng vừa land ở 0.9 và
chỉ ra các lỗi biên sửa được mà không đổi hợp đồng công khai: `str.repeat("", n)` còn treo với `n`
khổng lồ/cắt `as usize` trên wasm32; `csv.encode_records` âm thầm biến giá trị cột sai kiểu thành
ô rỗng; `proc.spawn_with` thiếu tag `[proc.spawn.bad-arg]` cho `args` sai kiểu;
`sqlite.transaction` nuốt lỗi `db_in_transaction` và kiểm giao dịch lồng sai do `hop_nhat_fs` bọc
`Result`; nhiều chỗ cast `i64 → usize` cắt trên 32-bit gây panic/wrap; PowerShell completion lặp
lệnh/gợi ý sai cờ; 9 mẫu catalog Tier-1 lọt placeholder tiếng Việt sang en/ja/zh/ko.

## 2. Kết quả theo lát

- **`ST-1251` (`1c5069d7`) — Runtime bugfix:**
  - `str.repeat`: `n < 0` vẫn trap; `s` rỗng trả `""` ngay (không loop/cấp phát); dùng
    `usize::try_from(n)` trước khi nhân `s.len()`/`repeat`, tránh cắt 32-bit và giữ trap
    “quá lớn” cho chuỗi khác rỗng.
  - `csv.encode_records`: `None` (thiếu khoá) vẫn `""`; `Some(Str)` giữ; giá trị cột khác `str`
    trả `Err(Error)` dữ liệu (`giá trị cột ... phải là str, gặp ...`) thay vì mất dữ liệu.
  - `proc.spawn_with`: lỗi `argv_kq` (phần tử `args` sai kiểu) gắn tag
    `[proc.spawn.bad-arg]`; **không đổi** `proc.run`/các hàm proc khác (đã hoàn nguyên thay đổi
    nháp đầu tiên chỉ chạm `ProcRun`).
  - `sqlite.transaction`: khớp trực tiếp `Result<bool,String>` của `db_in_transaction`; lỗi host
    ⇒ trả `Err(Error)`/trap quyền như cũ **trước** `BEGIN`/callback; phát hiện đúng giao dịch
    lồng (`Ok(true)`) — trước đây `hop_nhat_fs` bọc `Ok(bool)` nên nhánh `Value::Bool(true)`
    không bao giờ khớp.
  - `i64 → usize` 32-bit: thay `as usize` bằng `usize::try_from(...).unwrap_or(usize::MAX)` (hoặc
    `ok()`) cho `list.get_or`, `list.chunk`, `list.chunks_exact` (`list/math.rs`),
    `list.windows`, `list.take`/`drop`, `list.remove_at` (trap khi vượt), `csv.column`,
    `bytes.get`, method `list.get`, `stream.take`/`skip`, command `take`.
  - Thêm 4 test trong `crates/vis-runtime/src/stdlib/st1245_tests.rs`: `st1251_str_repeat_*`,
    `st1251_csv_encode_records_*`, `st1251_proc_spawn_with_*`, `st1253_tron_i64_qua_usize_*`
    (kèm nhánh host lỗi + giao dịch lồng trong test `sqlite.transaction`).
- **`ST-1252` (`94c87b28`) — PowerShell completion:**
  - Script sinh ra phân biệt `vis <TAB>` (đang gõ lệnh đầu) với `vis run <TAB>`/`vis pkg <TAB>`
    (đã hoàn tất lệnh đầu); bỏ lặp 5 lệnh `help/--help/--version/-h/-V`; `vis pkg` chỉ trả
    `$pkg + $flags['pkg']` khi chưa hoàn tất lệnh con; lọc bằng
    `StartsWith($wordToComplete, OrdinalIgnoreCase)` thay `-like "$wordToComplete*"` để `*`/`[`
    không bị hiểu là wildcard.
  - Thêm assert trong `crates/vis-cli/tests/cli_it/help_cli.rs::completion_ba_shell_va_loi_dung`.
- **`ST-1253` (`69d74cb8`) — Catalog 5 ngữ:**
  - Sửa 9 dòng `t0150`, `t0212`, `t0285`, `t0402`, `t0411`, `t0427`, `t0428`, `t0576`, `t0580`:
    chỉ đổi cột `en/ja/zh/ko` (`mặc_định` → `default_value`, `--tên` → `--name`,
    `fn tên(...)` → `fn name(...)`, `giá_trị` → `value`, `ten:` → `name:`); cột `vi` giữ nguyên
    byte-identical.
  - Thêm test `st1254_catalog_khong_lot_tieng_viet_sang_ngu_khac` trong
    `crates/vis-diag/tests/messages.rs`: render đủ 625 khoá × 4 ngữ và cấm ký tự tiếng Việt có
    dấu.
- **Sổ:** `VD-932` (921 mục), `QUEUE` 1651 hàng (`ST-1251..1253` DONE), `DECISIONS-INDEX` +
  `ACTIVE`/`STATE`/`ROADMAP` cập nhật; nhật ký `2026-12-18-0.10-2-va-loi-bien-runtime.md`.

## 3. Bằng chứng cổng

- `cargo test -p vis-runtime --lib`: **411/411 PASS** (bao gồm 4 test mới + `sqlite.transaction`).
- `cargo test -p vis-diag`: **22 + 17 test PASS** (gồm `st1242_*` + `st1254_*`).
- `cargo test -p vis-cli --test cli_it completion_ba_shell_va_loi_dung`: **PASS**.
- `./bin/vis-state-check`, `./bin/vis-docs-check --root .`, `python3 test/web-sync-check.py`,
  `python3 test/report/check_report.py --all`: **OK/PASS**.
- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1251-final.log`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (`tong=100000`, `chay=94611`, seed
  `3523158054`, 80,7 s; log `/home/ps/vislogs/visdiff-st1251.log`, sha256 `2c2ca6c4…`).
- WASI/wasm32: `cargo check --target wasm32-wasip1 -p vis-runtime`: **PASS**;
  `bin/vis-wasm-suite --build --runtime node`: **30/30 PASS**
  (`/home/ps/vislogs/wasi-suite-st1251.log`); `bin/vis-wasm-sem --runtime node`: **390/390
  pass, coverage 100%** (`/home/ps/vislogs/wasi-sem-st1251.log`).

## 4. Thay đổi hành vi thấy được

Không đổi chữ ký/API/ABI/VBC1/lock/Value/SPEC. Các lỗi biên chuyển từ treo/mất dữ liệu/panic
sang hành vi tất định: `str.repeat("", n)` trả rỗng ngay; `csv.encode_records` báo `Err(Error)`
khi giá trị cột sai kiểu; `proc.spawn_with` trả Err có tag `[proc.spawn.bad-arg]` cho args sai
kiểu; `sqlite.transaction` trả `Err` khi kiểm trạng thái lỗi và phát hiện giao dịch lồng; các
chỉ số `i64` lớn không wrap trên 32-bit; PowerShell completion gợi ý đúng; catalog non-Vi không
còn placeholder tiếng Việt. Mặc định `vi` giữ nguyên byte-identical.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD 461/29`, `API-CODES 59`, R8 `37/40`, max `src/` 848 dòng (`crates/vis-host-native/src/async_net/mod.rs`),
`1651` hàng QUEUE (cuối `ST-1253`), `VD-01..VD-932` (921 mục), tag `v0.9.0` giữ nguyên local
(không retag, không bump/tag `0.10.0`, không push). Báo cáo `R191-viscript.{md,json}` + license,
journal `2026-12-18-0.10-2-va-loi-bien-runtime.md`.

## 6. Bước kế & chờ A0

- **Chờ A0:** hai câu SPEC cũ `docs/SPEC.md:1387` (`hiện hành v0.8.0`) và `:1435` (`20 phương
  thức lõi` — Option 10 + Result 13 = 23 nếu xác nhận).
- **Tiếp theo:** cân nhắc optional `--lang` cho suggestion title CLI/LSP (audit #8) và chạy lại
  WASI `/` 3-OS khi được phép push; không bump/tag `0.10.0`/`1.0.0` khi chưa được duyệt.
