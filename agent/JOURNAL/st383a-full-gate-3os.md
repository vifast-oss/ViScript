<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-383a — Full gate thật 3-OS sau fix ST-382a (VD-428 §1) — Builder Agent 2 (2026-11-29)

Chạy trên worktree `/home/ps/viswt/st383a`, nhánh `plan/st383a`, HEAD
`47b22d5e5e85e712852e0b6731c6481fd50bd1e3` (`main` — commit `[ST-00]` QUEUE thêm 4 hàng
`ST-383a..d`, Sóng 72). Nền ban đầu của worktree là `d8c18958` (cha của `47b22d5e`); do
`check_report.py --all` ở HEAD đó in 628 hàng thay vì 632, lane đã **fast-forward sạch**
`git reset --hard 47b22d5e` trước khi chạy cổng `ps` để khớp đề bài. Lane **journal-only**:
**KHÔNG** đụng `crates/`, `bin/`, docs, sổ, `QUEUE.md`; **KHÔNG** merge/push/tag; **KHÔNG** mở
`ST-309`; **KHÔNG** soak/fuzz/lặp 3× full gate (VD-289 — chế độ Phát triển Kiến trúc).

> **Kết luận ngắn (KHÔNG giả xanh)**: full gate `./vis-dev gate --fast` tươi trên **cùng
> `H_code = 47b22d5e`** có bằng chứng thật là **`ps` xanh (baseline 3989, không chạy lại)**,
> **`mps` ĐỎ (exit 1)** và **`psvn` ĐỎ (exit 1)**. Tiêu chí (3) của VD-289 vì thế **chưa đạt
> 3/3 máy**; không được đọc là "full gate 3-OS sạch".

Mọi log nằm ngoài repo tại `/home/ps/vislogs/st383a-*.log`; sidecar `<log>.sha256` =
`sha256sum` **toàn tệp**. Exit code trong bảng **không** suy từ `$?` của lệnh gọi: được đọc lại
từ **tệp `.exit` trên máy đích** (`cat <remote-log>.exit` bằng một lần ssh riêng) và khớp với
dòng chốt `vis-remote-exit=N` / `[exit=N]` do `bin/vis-remote` ghi vào cuối log. Toolchain do
`vis-dev` tự chọn **1.100.0** trên cả 3 máy (cargo `/usr/bin` 1.93.1 trên PATH `ps` bị từ chối).

## 1. Kiểm máy & đồng bộ `H_code`

| Máy | `vis-remote <host> --check` | HEAD trước | HEAD sau sync | DIRTY sau sync | Ghi chú |
|---|---|---|---|---|---|
| `mps` (Darwin 27.0.0 arm64, macOS 27.0.1, 12 core) | **exit 0** — `.exit` `true`=0 / `false`=1 đọc từ tệp, `--check OK` | `12cf227c` (detached, `origin/main` stale `166e55b8`) | `47b22d5e` | **0** (sạch) | `git fetch origin main` → `166e55b8..47b22d5e`; `git reset --hard 47b22d5e` |
| `psvn` (MINGW64_NT-10.0-26300, x86_64, 6 core) | **exit 0** — `.exit` `true`=0 / `false`=1 đọc từ tệp, `--check OK` | `0dc9207aa` (detached, `origin/main` stale `166e55b8`) | `47b22d5e5` | **0** (sạch) | `git fetch origin main` → `166e55b86..47b22d5e5`; `git reset --hard 47b22d5e` |

`git cat-file -e 47b22d5e...^{commit}` trả **ABSENT** trên cả hai máy trước fetch ⇒ bắt buộc
fetch; sau fetch/reset cả hai báo `TARGET` khớp `47b22d5e` và `git status --porcelain` rỗng.
Log sync: `/home/ps/vislogs/st383a-{mps,psvn}-sync.log` (cả hai `[exit=0]`).

## 2. Exit code THẬT của full gate (log + sha)

| # | Máy | Lệnh | Kết quả thật | Exit từ `.exit` | Log cục bộ | SHA256 log cục bộ | SHA256 log trên máy đích |
|---|---|---|---|---|---|---|---|
| 1 | `mps` macOS | `./vis-dev gate --fast` | **ĐỎ** — `check` xanh (fmt/clippy/rustdoc/R1..R10/DAG/toolchain/release/build/doc-examples OK), L0 nextest **714/3960 chạy: 713 pass, 1 FAIL, 3 skip**; fail-fast bỏ 3246 ca | **1** | `st383a-mps-gate.log` | `628fbe873d7b743bd6c1d5913ab57356b7885436dfcbe0a98e6e312e6b28bd4c` | `fe5ab48f852387e72c32ff07e8b6073e1041e00cc3c7017baaa29f4a793eca8c` |
| 2 | `psvn` Windows | `./vis-dev gate --fast` | **ĐỎ** — `check` dừng ở bước `release`: fmt OK, clippy OK, rustdoc OK, R1..R10 OK, DAG OK, toolchain OK, rồi `--- release: FAIL` (11 mục sai); **không tới build/L0** | **1** | `st383a-psvn-gate.log` | `828ec871aa5fa24714363e9fcef9819126a6e5ddee15a5c8366001d020c7842b` | `dfae1ec41bbc910e03f31ef076c67be62beae4bbab438d8fd1a780e0af7fbe99` |

Đường dẫn log trên máy đích (để đối chiếu `sha256` + `.exit`):
- `mps`: `/Users/mps/vislogs/vis-remote-20261129T043249Z-772819.log` (+ `.exit` = `1`).
- `psvn`: `/c/Users/ps/vislogs/vis-remote-20261129T043249Z-772830.log` (+ `.exit` = `1`).

HEAD/DIRTY **tại thời điểm đo**: `mps` `47b22d5e` / **0**; `psvn` `47b22d5e5` / **0** — tức
hai máy chạy đúng `H_code` và cây sạch, không phải đo trên cây bẩn hay commit khác.

## 3. Chi tiết hai ca ĐỎ (đều là vấn đề môi trường/harness đa nền, KHÔNG liên quan tới fix doc-link)

**`mps` — `vis-cli::cli_it vm_main_argv::argv_dau_cap_sau`** (`crates/vis-cli/tests/cli_it/vm_main_argv.rs:112`):
```
assertion `left == right` failed: (2, [91,97,44,32,98,93,10],
  "h.vis:6:11: error VS0604: [quyền] thiếu `cap[Dir]` cho
   /var/folders/jp/.../T/vis-st157-cap-sau-16530-0/root/a.txt")
  left: 2, right: 0
```
`assert_eq!(a, b)` (interp ↔ VM) **đã qua** — cả hai đường cùng exit 2, nên **không phải lệch
interp/VM**. Đây là lỗi phân giải capability trên đường dẫn tạm của macOS: `/var/folders` là
symlink tới `/private/var/folders` (đo trực tiếp: `os.path.realpath("/var/folders")` =
`/private/var/folders`), binding cap ghi đường `/var/...` trong khi kiểm quyền chuẩn hoá về
`/private/var/...` ⇒ `VS0604`. `TMPDIR` rỗng trong phiên ssh nên Rust lấy temp mặc định của OS.

**`psvn` — `test/release/run.sh` (bước `release` trong `vis-dev check`)**:
```
not ok - vis-release --dry-run exit 0 (thật: 1)
not ok - staging exit 0 (thật: 1;
  vis-release: không canonical hoá được --out-dir '/tmp/tmp.hpNhRgDBdk/out'
  (cần python3 hoặc đường tuyệt đối) — từ chối)
```
`bin/vis-release:78-89` dùng `python3 -c 'os.path.realpath(...)'` rồi chỉ chấp nhận kết quả
khớp `/*`. Trên Windows, `python3` (`/c/Users/ps/.local/bin/python3`) trả
`C:\tmp\tmp.hpNhRgDBdk\out` (đo trực tiếp) ⇒ không khớp `/*` ⇒ bị từ chối. Lỗi **harness
đa nền trong script cổng**, không phải mã sản phẩm; phần còn lại của `check` (fmt/clippy/
rustdoc/luật/DAG/toolchain) đều xanh trên `psvn`.

ST-382a chỉ đổi 4 dòng doc-comment trong `vis-host-linux/src/lib.rs` (intra-doc link → code
span) để hết `unresolved link` trên Darwin/MINGW; **không** chạm fs/cap/release. Rustdoc đã
xanh cả 3 máy (`--- rustdoc: OK` trên `psvn`; `check` xanh trên `mps`) — tức fix đã landed và
có hiệu lực. Hai ca ĐỎ trên là độc lập với nội dung fix.

## 4. Caveat / kết luận trung thực

1. **KHÔNG tuyên bố full gate 3-OS xanh.** 2/3 máy ĐỎ với exit thật = 1. Đây là bằng chứng
   tươi có thật (không phải "CHỜ, không có bằng chứng tươi") — nhưng là bằng chứng **ĐỎ**.
2. **KHÔNG tự sửa lỗi trong lane này.** Việc vá `vis-release` (nhận drive path trên Windows)
   và cap-path macOS thuộc task FIX riêng; lane `ST-383a` chỉ đo và báo cáo. Không đọc các ca
   ĐỎ này là "pass với caveat" — chúng là fail thật.
3. **Chưa đủ 4/4 tiêu chí thoát `VD-289`.** Tiêu chí (3) (full gate 3-OS tươi sau fix) chưa
   đạt; tiêu chí (4) (bench yên tĩnh) do `ST-383b` đo. Không nâng Go, không tag, không mở
   `ST-309` — chỉ trình A0.
4. **Không chạy lại gate trên `ps`**: baseline `3989/3989` đã xanh (VD-427) và không có thay
   đổi mã sản phẩm trong lane này.
5. **Restore sau đo**: `mps` `git reset --hard 12cf227cd3956b9ab1591d9d3043940b28325ece`,
   `psvn` `git reset --hard 0dc9207aacdca9c84d7d728454897b838b2eecbf`; cả hai `origin/main`
   cũng đưa về `166e55b8`; `DIRTY_CNT=0` trên cả hai. Log restore:
   `/home/ps/vislogs/vis-remote-20261129T043507Z-{820803,820810}.log`.
6. **Đĩa**: đầu **17 G** → cuối vẫn > **10 G** (ngưỡng dừng 5 G không chạm); không
   `cargo clean`, không soak/fuzz.

## 5. Cổng tại `ps`

- `./vis-dev rules` → `--- rules: OK` (exit 0).
- `python3 test/report/check_report.py --all` → **PASS (38 báo cáo, 632 hàng QUEUE phủ đủ)**
  sau khi worktree fast-forward tới `47b22d5e` (ở `d8c18958` in 628).
- `git diff --check` → sạch (exit 0).
- Commit: `[ST-383a] journal: full gate 3OS sau fix`.
