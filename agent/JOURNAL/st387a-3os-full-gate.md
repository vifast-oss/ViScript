<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-387a — 3-OS full gate + packaging dry-run rc1 — Builder Agent 2 (2026-11-30, khung Cao điểm `VD-287`)

Chạy trên worktree `/home/ps/viswt/st387a`, nhánh `plan/st387a`, HEAD/base
`e5294ccdaca5ddd6968453c1f3297e329b37b206` (`[ST-00] VD-436`, version `1.0.0-rc1`,
`v0.6.0` đã tag). Phạm vi `VD-437 §1` / Sóng 76: **1 chu kỳ ngắn** gate 3 OS + WASI +
packaging dry-run trên **cùng `H_code`**. **Không** soak 24h, **không** fuzz 8h,
**không** lặp 3× full gate (`VD-289`, chế độ Phát triển Kiến trúc). **Không** đụng repo
chính, **không** merge/push/tag, **không** tự tag `v1.0.0-rc1`, **không** đụng `ST-309`
(giữ `BLOCKED`). Chỉ thêm journal này; log nằm ngoài repo tại `/home/ps/vislogs/st387a-*.log`.

Mọi log có sidecar `<log>.sha256` = `sha256sum` **toàn tệp** (đọc bằng `cat`, không suy từ
kết quả lệnh gọi). Với `mps`/`psvn`, **exit code là nội dung tệp `.exit` ghi trên máy đích**
do `bin/vis-remote` đọc lại (`vis-remote-exit=N`, chốt `[exit=N]`); **không** dùng `$?` của
ssh/PowerShell. Toolchain do `vis-dev` tự ghim `/home/ps/.cargo/bin/cargo` **1.100.0**
(cargo `/usr/bin` 1.93.1 bị từ chối).

## 0. Trạng thái trước / sau trên máy từ xa

| Máy | Repo | HEAD trước (đã lưu) | HEAD lúc đo | DIRTY lúc đo | HEAD sau khôi phục | DIRTY sau | Log sync / restore (sha256) |
|---|---|---|---|---|---|---|---|
| `mps` macOS arm64 | `/Users/mps/dvchd/ViScript` | `12cf227cd3956b9ab1591d9d3043940b28325ece` (detached, sạch) | `e5294ccd…`, Darwin 27.0.0 arm64 | **0** | `12cf227c…` | **0** | `st387a-mps-sync.log` `78cc33031ce9deeb7ce16cc6e5de885fa57439b553fd89d2e3da4d62e014a197` · `st387a-mps-restore.log` `d0c4a09828af7283acc86dbaf7a9bab59943643ef306b4703953b7d11ae66b9e` |
| `psvn` Windows x86_64 | `/c/Users/ps/viscript-moi` | `0dc9207aacdca9c84d7d728454897b838b2eecbf` (detached, sạch) | `e5294ccd…`, MINGW64_NT-10.0-26300 | **0** | `0dc9207a…` | **0** | `st387a-psvn-sync.log` `4f6fb66d6688084d38f818efe9e21ab9bb14047564d5bd2643e9a827495bcdea` · `st387a-psvn-restore.log` `c7a0e2b29681ce261a63d7165dd06cb96159331a230b95ada198d005e7b2c71f` |

Cả hai máy fetch `origin` (`166e55b8..e5294ccd`, tag `v0.6.0` mới), `git cat-file -t` xác nhận
`commit`, checkout/reset `--detach` đúng HEAD, `clean -fd`; `vis-remote --require-clean`
đảm bảo cây sạch tại thời điểm đo. Sau gate cả hai được checkout/reset về HEAD gốc, status rỗng.

## 1. Bảng exit code thật + SHA256

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit | Log (local) | SHA256 (sidecar) |
|---|---|---|---|---|---|---|
| 1 | `ps` Linux · gate | `./vis-dev gate --fast` | **PASS** — rustdoc OK, luật R1..R10 OK, release OK, L0 OK, `Summary [68.995s] 3997 tests run: 3997 passed, 4 skipped` | **0** | `st387a-ps-gate-fast.log` | `d68760755b7f6aa042d58a3c4678ab7b458ea4e67565cbcaa54a4b153c6b8d64` |
| 2 | `ps` Linux · targets | `./bin/vis-targets` | **PASS** — `vis-dag-check OK — 23 crate / 5 tầng, 0 cạnh cấm`; core `PASS=47 EXPECTED_RED=0 FAIL=0`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` | **0** | `st387a-ps-targets.log` | `c9b15e4470600d39f3156b5d125c42fc4e2bf1cd7f2b0dd3d02e4b2b3523f889` |
| 3 | `ps` Linux · WASI | `./bin/vis-targets --wasm` | **PASS** — `vis-wasm-sem total=525 eligible=390 chay=390 excluded=135 pass=390 fail=0 coverage=100.0% target=85%`; conformance **400 ca × 2 engine** (373 `.out` + 27 `.trap`), 0 hỏng | **0** | `st387a-ps-wasm.log` | `d2fc4bcc909880439e8c864453b4fdae265281e1966840073437ccf77f858ac0` |
| 4 | `mps` macOS · gate | `./vis-dev gate --fast` (qua `vis-remote mps --require-clean`) | **PASS** — `--- rustdoc: OK`, `--- luật R1..R10: OK`, `--- release: OK`, `--- L0 test: OK`, `Summary [75.516s] 3968 tests run: 3968 passed (1 slow), 3 skipped`; `vis-remote-exit=0`, `[exit=0]` | **0** | `st387a-mps-gate.log` | `9ee8fbec2cb1a3f88994a3d562680fa83a71aa1d718f9146f22061ba62ea126b` |
| 5 | `psvn` Windows · gate — **lượt 1** | `./vis-dev gate --fast` (qua `vis-remote psvn --require-clean`) | **FAIL** — `Summary [82.918s] 1949/3911 tests run: 1948 passed, 1 failed, 3 skipped`; ca `vis-conformance::lib_api_it host_parity::net_http::net_client_toi_server_rust_parity` fail: `os error 10053` (WSAECONNABORTED) ở lần đọc đầu của VM; `--- L0 test: FAIL`; `vis-remote-exit=1`, `[exit=1]` | **1** | `st387a-psvn-gate.log` | `9d1bad0fa8b8a83400b570184937aa699966913cc1489556912fab22cc709ec5` |
| 6 | `psvn` Windows · gate — **lượt 2** (một lần re-run, sau khi `mps` xong) | `./vis-dev gate --fast` (qua `vis-remote psvn --require-clean`) | **PASS** — `Summary [146.627s] 3911 tests run: 3911 passed, 3 skipped`; `--- L0 test: OK`; `vis-remote-exit=0`, `[exit=0]` | **0** | `st387a-psvn-gate-rerun.log` | `ee6b2810600ed3852727aa659ff49fe2698c1e8d9e60c941b6f1e6d830b0fd4e` |
| 7 | `ps` Linux · packaging | `./bin/vis-release --dry-run` | **PASS** — `vis-release: dry-run — release-bins: vis; KHÔNG có test-child` (không build/stage) | **0** | `st387a-ps-release-dryrun.log` | `d99eb80681bd9cd5af34d3e65448445edd51a56a0fb6294ba0dc767d2a5a21e8` |

SHA256 của **log trên máy đích** (do `vis-remote` tự ghi ở khối `KET`, đối chiếu riêng):
`mps` `f53fa8d382a0f8414aab431f269324fb0ef9e3fefdaf5714d255ebc662efff4b`;
`psvn` lượt 1 `6fbf3ac0fa9a3404b5945e1f5c51f6d0333897169c257390f2982f58961f6e7b`;
`psvn` lượt 2 `652ef778db0844feb5a0ffb3de0d3cf4f32aaf4aeb4e01884991ca0d13678a9f`.

## 2. Cổng `ps` (bổ sung)

| Kiểm | Kết quả | Exit | Log | SHA256 |
|---|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` | 0 | `st387a-ps-rules.log` | `9f20d967fc12ef409ad46aeca6524390c64938d496acd94542d0692e793ae3cc` |
| `python3 test/report/check_report.py --all` | `PASS (38 báo cáo, 648 hàng QUEUE phủ đủ)` | 0 | `st387a-ps-report-check.log` | `f51d4d91ca0f93e61c6c04a637960ba0de1465968c71e514208d3238637aaa63` |
| `git diff --check` | sạch (xem dòng chốt dưới) | 0 | — | — |

`./vis --version` = `vis 1.0.0-rc1`; `./vis version --json` = `{"name":"vis","version":"1.0.0-rc1"}`.

## 3. Caveat / trung thực

1. **Không tuyên bố "3/3 xanh lượt đầu".** `psvn` lượt 1 **exit 1 thật**; chỉ sau **một** lần
   re-run (tổng 2 lượt, không phải 3× full gate) mới exit 0. Lỗi là `os error 10053` trên
   loopback, **trùng finding đã ghi ở `agent/JOURNAL/review-st315d-parity-win.md` §`net_client_toi_server_rust_parity`**
   (10/10 lượt riêng PASS sau vá `accept` bỏ qua lỗi tạm); lượt 1 chạy đồng thời với gate
   `mps` và chuỗi `ps` ⇒ tải cao. **Đây là bằng chứng flake môi trường, không phải bằng chứng
   mã Windows sạch tuyệt đối** — giữ cả hai log, để A0/Agent 1 quyết nếu cần đo lại trong điều
   kiện yên tĩnh hơn.
2. **Số test khác nhau giữa 3 OS** (Linux 3997, macOS 3968, Windows 3911) là phạm vi test
   theo nền tảng, không phải hồi quy; mỗi lượt đều `passed = run`, 0 fail (riêng lượt 1 Windows
   có 1 fail như mục trên). Không gộp số để tuyên bố "cùng 3997 trên 3 OS".
3. **`vis-targets` là CHECK biên dịch chéo**, không chạy thật trên Windows/wasm. `WASI 400×2`
   được đo thật trên `ps`; `coverage=100%` ở đây là **eligible-only** (390/390 eligible), không
   phải FULL support của mọi chương trình wasm.
4. **SHA256SUMS: KHÔNG có.** `find . -iname '*sha256sums*'` (cả `target/`) không trả tệp nào;
   `vis-release` không sinh tệp tổng kiểm (`bin/vis-release` chỉ build/stage `vis` + 2 LICENSE,
   xác nhận bởi `test/release/run.sh`). `--dry-run` không build/stage ⇒ **không có artifact để
   đối chiểu checksum**. Đây là **N/A**, không phải "đã kiểm SHA256SUMS PASS".
5. **Đĩa**: đầu **16 G** → cuối **7,8 G** (ngưỡng dừng `<5 G` — **không chạm**, không dừng,
   không `cargo clean`). Không soak 24h, không fuzz 8h, không lặp 3× gate.
6. **Bất biến**: HEAD worktree vẫn `e5294ccd`, cây sạch trước khi thêm journal này; **KHÔNG**
   tag `v1.0.0-rc1` (`git tag --list v1.0.0-rc1` rỗng), `ST-309` vẫn `BLOCKED`; không merge/
   push; không đụng `crates/`, `bin/`, docs sản phẩm, sổ nợ hay `QUEUE.md` của lane khác.

## 4. Kết luận phạm vi

Đã có bằng chứng exit-code thật cho 1 chu kỳ ngắn rc1 trên cả 3 OS trên **cùng `H_code`**
(3 gate + targets + WASI 400×2 + packaging dry-run). Đây là **tài liệu kiểm chứng**, không phải
quyết định phát hành: quyền tag `v1.0.0-rc1` và đóng `ST-309` thuộc A0 (`VD-434/437`).

Commit: `[ST-387a] journal: 3OS full gate + packaging rc1`.
