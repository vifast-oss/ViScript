<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-384c — Re-verify 3OS: CHỜ 2 fix landed (VD-430 §3) — Builder Agent 2 (2026-11-29)

Chạy trên worktree `/home/ps/viswt/st384c`, nhánh `plan/st384c`, HEAD
`adc1d621256f6989d85444a7a97a63bf6da19125` (= `main` — commit `[ST-00] QUEUE: them 4
hang ST-384a..d`, Sóng 73). Worktree ban đầu ở `b298adb4` (cha của `adc1d621`); lane đã
`git merge --ff-only adc1d621` (chỉ đổi đúng 1 tệp `agent/QUEUE.md`, **docs-only**, không
đổi mã) để chạy cả 3 phép đo trên đúng nền đề bài và để `check_report.py --all` in 636
hàng. Lane **journal-only**, disjoint với a/b/d: **KHÔNG** đụng `crates/`, `bin/`, docs,
sổ, `QUEUE.md` của lane khác; **KHÔNG** merge/push/tag; **KHÔNG** mở `ST-309`; **KHÔNG**
soak/fuzz/lặp 3× full gate (VD-289 — chế độ Phát triển Kiến trúc).

> **Kết luận ngắn (KHÔNG giả xanh)**: `ST-384a`/`ST-384b` **CHƯA landed**. Vì vậy **không
> thể re-verify**, và **KHÔNG tuyên bố 3-OS sạch**. Ba phép đo dưới đây là **baseline `ps`
> để đối chiếu**, chạy trên nền chưa fix. `mps`/`psvn` **không chạy** theo đúng điều kiện
> VD-430 §3 / đề bài ("chỉ chạy nếu fix landed + máy ping được") ⇒ kết quả re-verify 2
> máy đó ghi **CHỜ**, không có exit thật của chu kỳ sau fix, không suy `$?` giả.

Mọi log nằm ngoài repo tại `/home/ps/vislogs/st384c-*.log`; sidecar `<log>.sha256` là
`sha256sum` **toàn tệp**. Dòng chốt `# [exit=N]` do chính runner ghi vào cuối log từ `$?`
**thật** của lệnh được đo (không phải `$?` của lệnh gọi, không phải suy diễn). Toolchain
do `vis-dev` tự chọn `/home/ps/.cargo/bin/cargo` **1.100.0** (cargo `/usr/bin` 1.93.1 trên
PATH bị từ chối); `CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0`.

## 1. Kiểm tra fix landed — trung thực

| Kiểm tra | Kết quả tại lúc bắt đầu | Kết quả tại lúc chốt journal |
|---|---|---|
| `git -C /home/ps/ViScript log --oneline -5` | đỉnh `main` = `adc1d621` (**chỉ** `[ST-00]` QUEUE) | không đổi: `adc1d621`, `b298adb4`, `1e77db0c`, … — **KHÔNG** có commit fix |
| `git -C /home/ps/ViScript log --oneline --all --grep=ST-384` | chỉ `adc1d621` (QUEUE scaffold) | thêm `01e6e7e1 [ST-384d] journal: Go/No-Go Song 73` (chỉ trên `plan/st384d`, **không phải fix a/b**, chưa trên `main`) |
| `plan/st384a` / `plan/st384b` | cả hai `b298adb4` | `plan/st384a` = `587fdd96 [ST-384a] fix/hold: mps cap[Dir] symlink` (2 tệp: journal + `bin/vis-dev`, **chỉ trên nhánh a**); `plan/st384b` vẫn `adc1d621` (**0 commit fix**) |
| Kết luận | `ST-384a`/`ST-384b` **CHƯA landed** | **vẫn CHƯA landed trên `main`** (`adc1d621` không đổi); fix a đang ở dạng `fix/hold` trên nhánh riêng, fix b chưa có ⇒ vẫn **không thể re-verify** |

Hai lỗi cần fix (theo VD-429/VD-430 và journal `st383a-full-gate-3os.md`) vẫn là:
`mps` test `vm_main_argv::argv_dau_cap_sau` thiếu `cap[Dir]` cho symlink
`/var/folders → /private/var/folders` (exit 1), và `psvn` `vis-release` dùng
`os.path.realpath` trả `C:\tmp\...` không khớp rule `/*` (exit 1, 11 mục sai ở bước
`release`). Chưa có bằng chứng nào **trên `main`** cho thấy 2 lỗi đó đã được vá: fix a
chỉ tồn tại dạng `fix/hold` trên `plan/st384a`, fix b chưa có commit nào.

## 2. Exit code THẬT + SHA (baseline `ps`, trước fix)

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit | Log | SHA256 (toàn tệp) |
|---|---|---|---|---|---|---|
| 1 | `ps` Linux · gate | `./vis-dev gate --fast` | **PASS** — `--- rustdoc: OK`, `--- luật R1..R10: OK`, `Summary [56.193s] 3989 tests run: 3989 passed, 4 skipped`, `--- L0 test: OK`, `vis-dev gate --fast: PASS` | **0** | `st384c-gate-fast.log` | `771406427ee6f900fbf7f097c397bf04ca41f934d50c4aa062502991fe2564b3` |
| 2 | `ps` Linux · targets | `./bin/vis-targets` | **PASS** — `core (vis-cli --no-default-features): PASS=47 EXPECTED_RED=0 FAIL=0`; `sqlite (vis-cli default): PASS=45 EXPECTED_RED=2 FAIL=0`; DAG 23 crate / 5 tầng / 0 cạnh cấm | **0** | `st384c-targets.log` | `da0f75583c854c463e2508a45c751ce5aade96bc0d6b98c29dea36b05c8f3cd0` |
| 3 | `ps` Linux · WASI | `./bin/vis-targets --wasm` | **PASS** — sem `total=525 eligible=390 chay=390 excluded=135 pass=390 fail=0 coverage=100.0% target=85%`; suite **28 ca, 0 hỏng, runtime=node**; conformance **400 ca × 2 engine (373 `.out` + 27 `.trap`), 0 hỏng** | **0** | `st384c-wasm.log` | `0868a83909a62aabd63c2fd8ea9237ab34cb9d600f06be1f96f2f76f92645076` |
| 4 | `mps` macOS · re-verify | `./vis-dev gate --fast` | **CHỜ** — fix chưa landed ⇒ **không chạy** (đề bài: chỉ chạy nếu fix landed + ping được). Không có log/exit của lane này | **không có** | — | — |
| 5 | `psvn` Windows · re-verify | `./vis-dev gate --fast` | **CHỜ** — lý do như `mps`; không chạy `vis-release`, không chạy gate | **không có** | — | — |

Rows 1–3 khớp baseline `3989/3989`, core `47/0/0`, sqlite `45/2/0`, WASI `390/390`,
`suite 28/28`, `conformance 400×2` của `ST-381b`/`VD-425`/`ST-383b` — nhất quán với việc
chạy trên cùng nền `adc1d621` (chưa fix). `vis-targets` là **CHECK biên dịch chéo**, không
chạy thật trên Windows/wasm; `coverage-note` nhắc WASI **`eligible only`**, không tuyên bố
full support. Cột `vis-release aarch64-apple-darwin` trong log là mốc có sẵn từ `mps`,
không phải phép đo của lane này.

## 3. Bằng chứng ĐỎ cũ (chỉ để đối chiếu, KHÔNG phải của lane c)

Bảng dưới trích từ `agent/JOURNAL/st383a-full-gate-3os.md` (Sóng 72) — lane này **chỉ đọc**,
không tạo/sửa. Đây là exit thật đọc từ tệp `.exit` trên máy đích của `ST-383a`, trên `H_code
= 47b22d5e`, **trước** 2 fix:

| Máy | Ca đỏ | Exit thật (từ `.exit`) |
|---|---|---|
| `mps` | `vis-cli::cli_it vm_main_argv::argv_dau_cap_sau` — `VS0604 thiếu cap[Dir]` cho `/var/folders/...` (interp↔VM đã parity, assert_eq qua) | **1** |
| `psvn` | `test/release/run.sh` — `vis-release --dry-run` exit 1 do realpath trả `C:\tmp\...` | **1** |

Không được dùng bảng này để tuyên bố chu kỳ sau fix; nó chỉ xác nhận **tại sao** cần
`ST-384a/b` và tại sao A0 phải giữ No-Go cho tới khi có re-verify thật.

## 4. Caveat / kết luận trung thực

1. **KHÔNG tuyên bố 3-OS sạch cho chu kỳ re-verify.** Điều kiện tiên quyết (2 fix landed)
   không thỏa; rows 1–3 là baseline `ps`, rows 4–5 là **CHỜ**. Đây không phải "đã xanh với
   caveat" mà là **chưa đo được chu kỳ sau fix**.
2. **Báo A0: giữ No-Go.** Tiêu chí (3) của VD-289 (full gate 3-OS tươi sau fix, exit thật từ
   `.exit` mỗi máy) **chưa đạt**. Không nâng Go, không tự tag, không mở `ST-309`, không
   đuổi hash HEAD (VD-419 §2.3). Việc cập nhật hồ sơ Go/No-Go thuộc `ST-384d`; lane này
   chỉ cung cấp baseline + tình trạng chưa landed để A0 đối chiếu.
3. **KHÔNG tự sửa lỗi trong lane này.** Việc vá cap path macOS / rule drive prefix Windows
   thuộc `ST-384a`/`ST-384b`; lane `c` không đụng mã dù có thấy ca đỏ cũ.
4. **Fast-forward docs-only**: worktree chuyển `b298adb4 → adc1d621` bằng `git merge
   --ff-only` (chỉ `agent/QUEUE.md`, +4 hàng); vì thế `check_report.py --all` in **636**
   hàng thay vì 632 như ở nền cũ. Không sửa `QUEUE.md` trong lane journal-only này.
5. **Đĩa**: đầu **17 G** → lúc chốt **9,8 G** (siblings đang build nặng). **Vẫn > ngưỡng
   dừng 5 G** nên không dừng; không `cargo clean`; không soak/fuzz/3× full gate. Nếu đĩa
   tụt dưới 5 G thì dừng mọi phép đo theo đề bài.
6. **Bất biến**: không merge/push/tag; không đụng `crates/`, `bin/`, docs, sổ, `QUEUE.md`
   của lane khác; chỉ thêm journal này + log/sha ngoài repo. Không gọi LLM polling chờ fix
   landed (VD-287 cấm vòng lặp polling trong giờ cao điểm; hiện là cuối tuần thấp điểm
   nhưng vẫn không chờ vô hạn).

## 5. Cổng

- `./vis-dev rules` → `--- rules: OK` (exit **0**; log `st384c-rules.log`).
- `python3 test/report/check_report.py --all` → **PASS (38 báo cáo, 636 hàng QUEUE phủ
  đủ)** (exit **0**; log `st384c-check-report.log`).
- `git diff --check` → sạch (exit **0**; log `st384c-git-diff-check.log`).
- Commit: `[ST-384c] journal: re-verify 3OS`.
