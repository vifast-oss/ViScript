<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-381b — 1 chu kỳ kiểm đa nền trên cùng `H_code` (VD-424 §2) — Builder Agent 2 (2026-11-29)

Chạy trên worktree `/home/ps/viswt/st381b`, nhánh `plan/st381b`, HEAD
`2b79b257fe98c7a9a8d3a8154afa9e9a2df50521` (commit `[ST-00]` docs-only, nền `main`
`166e55b86eb443cefe84891bc157074a85a25369`). `git diff 2b79b257..166e55b8 -- crates bin test
Cargo.toml Cargo.lock` **rỗng** ⇒ cùng code `H_code`. Lane journal-only: **KHÔNG** đụng
`crates/`, `bin/`, docs, sổ, `QUEUE.md`; **KHÔNG** merge/push/tag; **KHÔNG** mở `ST-309`;
**KHÔNG** soak 4h/24h / fuzz 8h / lặp 3× full gate (VD-289 — đang ở chế độ Phát triển Kiến trúc).

Mọi log nằm ngoài repo: `/home/ps/vislogs/st381b-*.log`; sidecar `<log>.sha256` = `sha256sum`
**toàn tệp**. Cột SHA256 trong bảng là giá trị sidecar đó. (Ba log local còn có dòng chốt
`SHA256(phan output truoc dong nay)=…` theo mẫu `st375c`: băm phần output **trước** dòng chốt,
nên giá trị trong dòng chốt khác sidecar toàn tệp — cả hai đều thật, không sửa sau khi chốt.)
Mọi nền dùng cargo/rustc **1.100.0**, `CARGO_BUILD_JOBS=2`, `TMPDIR` đĩa riêng
(`/home/ps/vislogs/tmp-st381b`, `/Users/mps/tmp`, `/c/Users/ps/tmp`).

## Căn chỉnh `H_code` trên máy từ xa (không giả kết quả)

`bin/vis-remote <host> --check` OK cả hai máy — `mps` thật (Darwin 27.0.1 arm64) và `psvn` thật
(MINGW64_NT-10.0, x86_64). HEAD ban đầu của chúng là `12cf227c` / `0dc9207a` (code khác **116/117
tệp** so với `H_code`) ⇒ phải `git fetch origin main` + `git switch --detach 2b79b257…` trên từng
máy; `git status --porcelain` rỗng. Sau khi đo, **khôi phục đúng HEAD cũ** (`mps` `12cf227c…`,
`psvn` `0dc9207a…`), vẫn sạch. Log: `st381b-mps-sync.log`, `st381b-psvn-sync.log`,
`st381b-mps-restore.log`, `st381b-psvn-restore.log`.

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit | Log | SHA256 (toàn tệp) |
|---|---|---|---|---|---|---|
| 1 | `ps` Linux · gate | `./vis-dev gate --fast` | **PASS** — fmt OK, clippy OK, `--- rustdoc: OK`, R1..R10 OK, toolchain/release OK, `Summary 3989 tests run: 3989 passed, 4 skipped`, `L0 OK` (baseline **3989**) | **0** | `st381b-gate-fast.log` | `b7f2b42640ad20f504dae52041743950e6515b0e6161b2dc6e026375df607615` |
| 2 | `ps` Linux · targets | `./bin/vis-targets` | **PASS** — `vis-dag-check OK` 23 crate / 5 tầng / 0 cạnh cấm; core `PASS=47 EXPECTED_RED=0 FAIL=0`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` | **0** | `st381b-targets.log` | `2c3a94514ba87a20af9d2dbcf2fde3dcc2da973eac3e6f98adc6b97c40b7d0d1` |
| 3 | `ps` Linux · WASI smoke (đo lại) | `./bin/vis-targets --wasm` | **PASS** — sem `total=525 eligible=390 chay=390 excluded=135 pass=390 fail=0 coverage=100.0% target=85%`; suite **28/28**, 0 hỏng, runtime=node; conformance **400 ca × 2 engine (373 `.out` + 27 `.trap`)**, 0 hỏng | **0** | `st381b-wasm.log` | `e65a9ce5d2224087ddf6bcbe13319165d445a32de7841313b2ae9c707e79b904` |
| 4 | `mps` macOS · gate | `./vis-dev gate --fast` | **FAIL** — fmt OK (dòng 52), clippy OK (dòng 77), **`--- rustdoc: FAIL`** (dòng 159): 5 lỗi `unresolved link` tới `Probe::Co`, `Probe::Khong`, `Probe::KhongRo`, `probe`, `sandbox` trong `vis-host-linux/src/lib.rs` + `could not document vis-host-linux`. Dừng trước R1..R10/test | **1** | `st381b-mps-gate.log` | `06aef159cc5026e9af90cd37d3e123bf12dd3cc8524ced735a963041fbfb0671` |
| 5 | `mps` macOS · targets | `bin/vis-targets` (+ retry `set +u`) | **FAIL, hạ tầng** — máy **chưa cài** target `wasm32-unknown-unknown` / `x86_64-pc-windows-msvc` (`rustup target list --installed` chỉ có `aarch64-apple-darwin`, `aarch64-unknown-none`, `aarch64-unknown-uefi`, `riscv64gc-unknown-none-elf`, `wasm32-wasip1`, `x86_64-unknown-none`, `x86_64-unknown-uefi`) ⇒ core `PASS=2 RED=0 FAIL=45`; thêm `bin/vis-targets:123: flags[@]: unbound variable` trên bash **3.2.57** (`set -u` + mảng rỗng từ dòng 25). Retry vẫn FAIL cùng lý do | **1** | `st381b-mps-targets.log`, `st381b-mps-targets-retry.log` | `69976101c522e7fcb9f9cd10c29c6c715d377e30cdc31da98b8cb03305ba217b`, `f98aea37d9a5003330e94cc9356a7e3fb35c46396a3dbb490f27147460472920` |
| 6 | `psvn` Windows · gate | `./vis-dev gate --fast` | **FAIL** — fmt OK (dòng 55), clippy OK (dòng 80), **`--- rustdoc: FAIL`** (dòng 161) — **cùng 5 link hỏng** như `mps` + `could not document vis-host-linux`. Dừng trước R1..R10/test | **1** | `st381b-psvn-gate.log` | `c4d888280b12cb9bff45e4ab4bce1e6a09a4240f851ed5e730386f6324f4e8d0` |
| 7 | `psvn` Windows · targets | `bin/vis-targets` | **PASS** — DAG 23/5/0; core `PASS=47 RED=0 FAIL=0`; sqlite `PASS=46 EXPECTED_RED=1 FAIL=0` (1 ô từng đỏ nay xanh trên Windows — cần rà nợ #156; không tự đổi nhãn) | **0** | `st381b-psvn-targets.log` | `484979a59b37aad393a70b06a2d479b458807b007fa47da778baacc910e6f90c` |

## Ghi chú trung thực / caveat

1. **Chu kỳ KHÔNG xanh 3 OS — không giả.** `ps` xanh (exit 0); `mps` + `psvn` **exit 1** ở **rustdoc**.
   **Không phải lệch `H_code`/sync**: log của cả hai mang `HEAD=2b79b257fe98c7a9a8d3a8154afa9e9a2df50521`
   và `DIRTY=0` (dòng 45/46 trên `mps`, 48/49 trên `psvn`), `[exit=1]` đọc từ tệp `.exit` trên máy đích.
   Repo từ xa **ban đầu** lệch `H_code` (`12cf227c`/`0dc9207a`) nhưng đã được fetch + `switch --detach`
   sang đúng commit trước khi đo, rồi restore sau khi đo. Nguyên nhân thật đã kiểm chứng:
   `vis-host-linux/src/lib.rs` bắt đầu bằng `#![cfg(target_os = "linux")]` nhưng
   doc header lại link nội bộ tới `Probe::Co` / `Probe::Khong` / `Probe::KhongRo` / `probe` /
   `sandbox` — các item bị **cfg loại** trên Darwin/MINGW. Lệnh
   `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` do `ST-379a` khoá vào `bin/vis-dev`
   (Sóng 68) biến link hỏng thành exit ≠ 0. Trên Linux item tồn tại ⇒ cổng xanh oan; đây là điểm mù
   đa nền mà vòng lặp chỉ chạy `ps` không thấy được. **Không sửa trong lane này** (cấm đụng
   `crates/`/`vis-host-linux/`); đề xuất A0 mở task riêng (đổi intra-doc link thành code span, hoặc
   tách doc block theo `cfg`) rồi chạy lại đúng 3 OS.
2. **VD-289 tiêu chí thoát (3) "gate/clippy/rustdoc sạch 3 OS" CHƯA đạt.** `ST-381b` không tuyên bố
   đủ điều kiện mở `ST-309`; hồ sơ Go/No-Go (`ST-381d`) phải ghi rõ điều kiện chặn này.
3. Lỗi `vis-targets` trên `mps` là **hạ tầng máy/harness** (target chưa cài + bash 3.2), không phải
   bằng chứng hồi quy `H_code`; không tự cài target hay sửa script (ngoài phạm vi lane).
4. `vis-targets` là **CHECK biên dịch chéo**, không chạy thật trên Windows/wasm; dòng `coverage-note`
   nhắc WASI **`eligible only`**, KHÔNG tuyên bố full support. WASI `400×2` ở row 3 là số **đo lại**
   trong lượt này (không phải số cũ 2026-11-27).
5. Đĩa: `ps` đầu **17 G** → cuối **12 G** (> ngưỡng dừng 5 G); `mps` 17 Gi; `psvn` 15 G. Không dừng,
   không `cargo clean`. Không soak, không fuzz, không 3× full gate.
6. **Bất biến**: không tag, `ST-309` vẫn BLOCKED; không merge/push; không đụng mã/docs/sổ/`QUEUE.md`/
   `bin/`; chỉ thêm journal này + log ngoài repo. `mps`/`psvn` sạch trước và sau (đã restore HEAD cũ).
