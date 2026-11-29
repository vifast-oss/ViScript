<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-384a — FIX THẬT harness: `mps` cap[Dir] trên symlink `/var/folders` (VD-430 §1) — Builder Agent 2 (2026-11-29)

Worktree `/home/ps/viswt/st384a`, nhánh `plan/st384a`, nền `main` **adc1d621**
(`[ST-00] QUEUE: them 4 hang ST-384a..d`). **KHÔNG** đụng repo chính, **KHÔNG** merge/push/tag,
**KHÔNG** mở `ST-309`. `H_code` đo = **47b22d5e5e85e712852e0b6731c6481fd50bd1e3**.

> **Kết luận**: FIX THẬT ở **1 tệp harness** `bin/vis-dev` — không đổi interp/VM, không
> `#![allow]`, không đổi API, không đụng logic bảo mật. Repro trước **exit 101 thật** trên
> `mps`; sau fix full gate `mps` **exit 0 thật**, **3960/3960 passed / 3 skipped**. `ps` gate
> **3989/3989**, rules OK, report-check **38/636**. Restore `mps` về HEAD cũ `12cf227c`, DIRTY=0.

## 1. Repro TRƯỚC (exit thật từ `.exit` trên máy đích)

- `vis-remote mps --check` exit 0 (Darwin 27.0.0 arm64 / macOS 27.0.1; `.exit` `true`=0, `false`=1).
- Sync `mps`: `12cf227c → 47b22d5e`, `DIRTY=0` (`st384a-mps-sync-before.log`, exit 0).
- Lệnh: `cargo test -p vis-cli --test cli_it vm_main_argv::argv_dau_cap_sau -- --exact --nocapture`
  → `/home/ps/vislogs/st384a-repro.log`; **exit từ tệp `.exit`** trên mps = **101**
  (`/Users/mps/vislogs/vis-remote-20261129T044134Z-867352.log.exit`), 0 pass / 1 fail.
- Lỗi: `VS0604[quyền] thiếu cap[Dir] cho /var/folders/jp/…/T/vis-st157-cap-sau-…/root/a.txt`.
  `assert_eq!(a, b)` (interp↔VM) **đã qua** ⇒ không lệch, không sửa VM/interp.
- Bằng chứng symlink (`st384a-mps-realpath.log`): `TMPDIR=<empty>` trong ssh;
  `realpath(/var/folders) = /private/var/folders`; Rust `std::env::temp_dir()` lấy
  `/var/folders/…/T/` từ `confstr(_CS_DARWIN_USER_TEMP_DIR)`.

**Nguyên nhân (đọc mã)**: `Quyen::tao` (`quyen/mod.rs:263-280`) canonicalize gốc cap ⇒
`/private/var/folders/…/root`; `goc_va_tuong_doi` (`quyen/mo.rs:38-53,60-121`, đường `openat`
đang dùng trên Darwin) chỉ chuẩn hoá từ vựng `.`/`..` ⇒ đường đọc `/var/folders/…/root/a.txt`
không `starts_with` gốc ⇒ `VS0604`. Sai lệch giữa **cap đã canonicalize** và **đường test raw**,
không phải lỗi phân quyền; sửa trong tầng quyền là cấm (đổi hành vi + logic bảo mật).

## 2. FIX (1 tệp)

`bin/vis-dev`: trên `uname -s = Darwin`, đặt `TMPDIR` tới **đường đã canonicalize**
(`cd … && pwd -P`; rỗng ⇒ `/private/tmp`), trước khi cổng khởi động tiến trình con. Linux/Windows
không đổi; không đè đường đã canonical của người dùng (chỉ bỏ symlink); không chạm `crates/`.

*Lược đồ đã thử và loại*: vá riêng `tam()` trong `vm_main_argv.rs` (canonicalize trên macOS) làm
ca đích xanh nhưng **lộ thêm** 2 ca cùng gốc (`host_conformance_suite`, `vd266_fs::…`) vốn bị
fail-fast che ⇒ vẫn exit 1. Fix harness một điểm ở `vis-dev` xử lý **mọi** test dùng `temp_dir()`,
nên đã revert vá tệp test (xác nhận `git status` chỉ còn `bin/vis-dev`).

## 3. Verify SAU trên `mps` (exit thật, KHÔNG `$?` giả)

| Mục | Giá trị |
|---|---|
| HEAD lúc đo | `47b22d5e5e85e712852e0b6731c6481fd50bd1e3` (`H_code`) |
| DIRTY lúc đo | **1** — đúng tệp `bin/vis-dev` (fix), mọi `crates/` nguyên vẹn |
| `TMPDIR` đầu vào | `<empty>` ⇒ fix tự có hiệu lực, không trợ giúp từ lệnh gọi |
| Kết quả | `--- L0 test: OK`, `vis-dev gate --fast: PASS` |
| Tổng | **3960 tests run: 3960 passed (1 slow), 3 skipped** |
| Exit từ `.exit` máy đích | **0** (`/Users/mps/vislogs/vis-remote-20261129T044634Z-983311.log.exit`) |
| Log cục bộ | `/home/ps/vislogs/st384a-mps-gate-after.log` |
| SHA256 log cục bộ | `f5cb02f30778592bc5f8f6e919471cb5bedf7678ae77d687326ba886482a9276` |
| SHA256 log máy đích | `88d410cc485d5d442b7a83fcb9a1bcb85030b68fdac09b72402a002cda7921fa` |

Restore: `git checkout -- bin/vis-dev` + `git reset --hard 12cf227cd3956b9ab1591d9d3043940b28325ece`,
`origin/main → 166e55b8`, `DIRTY=0` (`st384a-mps-restore.log`, exit 0).

## 4. Cổng trên `ps`

- `./vis-dev gate --fast` → **3989 passed / 4 skipped**, `GATE_RC=0`
  (`/home/ps/vislogs/st384a-ps-gate-fast.log`).
- `./vis-dev rules` → `--- rules: OK` (exit 0).
- `python3 test/report/check_report.py --all` → **PASS (38 báo cáo, 636 hàng QUEUE)**.
- `git diff --check` sạch; `bash -n bin/vis-dev` OK.

## 5. Bất biến & tài nguyên

Không tag, không push/merge, không mở `ST-309`, không soak/fuzz/lặp 3× gate (VD-289 §2).
Đĩa: đầu **17 G** → cuối **9,8 G** — trên ngưỡng dừng 5 G (không `cargo clean` trong lane).
Không giả xanh: mọi exit trên `mps` đọc từ tệp `.exit` trên máy đích; repro là bằng chứng ĐỎ thật.
