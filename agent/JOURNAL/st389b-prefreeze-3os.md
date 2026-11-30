<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-389b — Pre-Freeze 3-OS Full Gate + `vis-release` thật / SHA256SUMS — Builder Agent 2 (2026-11-30, khung Cao điểm `VD-287`)

Phạm vi `VD-442 §2` / Sóng 78: **1 chu kỳ** gate 3 OS + WASI + staging phát hành thật trên cùng
một `H_code`. **Không** soak 24h, **không** fuzz 8h, **không** lặp 3× full gate (`VD-289`).
Không đụng repo chính, không merge/push/tag, **không tự tag `v1.0.0` GA**, không tự sửa mã để
che lỗi. Chỉ thêm journal này; log nằm ngoài repo tại `/home/ps/vislogs/st389b-*.log`.

**Nền đo (ghi rõ vì ST-389a CHƯA landed)**: worktree `/home/ps/viswt/st389b`, nhánh
`plan/st389b`, `HEAD = d0ea3dbc1e211057e89659e66a48422d75ea211b` (`[ST-00] VD-441`, d=0).
`agent/QUEUE.md` vẫn ghi `ST-389a` = **READY** (chưa bump `1.0.0-rc1 → 1.0.0`), workspace
`version = "1.0.0-rc1"`, `./vis --version = vis 1.0.0-rc1`. Mọi số dưới đây là của nền
`d0ea3dbc` (đã có ST-388a..d: fix flake 10053 + `vis-release` `.exe`/SHA256SUMS + dogfooding),
**không phải** `H_code 1.0.0` cuối cùng. Theo chỉ thị "nếu chưa landed thì ghi rõ nền đo" nên
không chờ vô hạn; khi ST-389a landed phải đo lại mốc GA.

Mọi log có sidecar `<log>.sha256` = `sha256sum` **toàn tệp** (đọc bằng `cat`, không suy từ kết
quả lệnh gọi). Với `mps`/`psvn`, exit là **nội dung tệp `.exit` ghi trên máy đích** do
`bin/vis-remote` đọc lại (`vis-remote-exit=N`, chốt `[exit=N]`); không dùng `$?` của ssh/
PowerShell. Toolchain ghim `/home/ps/.cargo/bin/cargo` **1.100.0**.

## 0. Trạng thái trước / sau trên máy từ xa

| Máy | Repo | HEAD trước (đã lưu) | HEAD lúc đo | DIRTY lúc đo | HEAD sau khôi phục | DIRTY sau | Log sync / restore (sha log cục bộ) |
|---|---|---|---|---|---|---|---|
| `mps` macOS arm64 | `/Users/mps/dvchd/ViScript` | `12cf227cd3956b9ab1591d9d3043940b28325ece` (detached, sạch) | `d0ea3dbc…`, Darwin 27.0.0 arm64 | **0** | `12cf227c…` | **0** | `st389b-mps-sync.log` `bc05c6abf5a5942480230482bb0cff89831a101f74669cef6c74063202728c68` · `st389b-mps-restore.log` `cf7e64991cfd452b692a16c80683b3c684f196b0cf5ec646992d7de4f2796eef` |
| `psvn` Windows x86_64 | `/c/Users/ps/viscript-moi` | `0dc9207aacdca9c84d7d728454897b838b2eecbf` (detached, sạch) | `d0ea3dbc…`, MINGW64_NT-10.0-26300 | **0** | `0dc9207a…` | **0** | `st389b-psvn-sync.log` `485c80cd5f5ea901dc03920accc4cf97221d3e0b53f6984ff63e3717f5bfd3d3` · `st389b-psvn-restore.log` `144b4ef801c4478be7243fe7cb1f009dc9aa8e2a48aab64c8234ab8102927434` |

Cả hai máy `fetch origin --prune`, `git cat-file -t d0ea3dbc = commit`, checkout/reset `--detach`
đúng HEAD, `clean -fd`; `--require-clean` đảm bảo cây sạch lúc đo (`NEW_STATUS=[]`,
`RESTORED_STATUS=[]`). Sync/gate/restore chạy **tuần tự** (không chồng gate), đúng yêu cầu
"lượt 1" và không đốt token polling.

## 1. Bảng exit code THẬT + SHA256

Exit cột "từ `.exit`" là nội dung tệp sidecar đọc lại, **không** `$?` giả.

| # | Máy / kiểm | Lệnh | Kết quả thật | Exit (từ `.exit`) | Log (local) | SHA256 log local | SHA256 log trên máy đích |
|---|---|---|---|---|---|---|---|
| 1 | `ps` · gate | `./vis-dev gate --fast` | **PASS** — `Summary [87.864s] 4002 tests run: 4002 passed, 4 skipped`; rustdoc/luật R1..R10/release/fixtures/L0/báo cáo đều OK | **0** | `st389b-ps-gate-fast.log` | `5df6863385a8ffcd022cde63f90883e6884351cf5419c61a4c65daf556db3859` | — |
| 2 | `ps` · targets | `./bin/vis-targets` | **PASS** — DAG 23 crate/5 tầng; core `PASS=47 EXPECTED_RED=0 FAIL=0`; sqlite `PASS=45 EXPECTED_RED=2 FAIL=0` | **0** | `st389b-ps-targets.log` | `8d1625034e3a39acbc9688327b7a92a07149ec4988e21ccd5c9775c20b3dcf2c` | — |
| 3 | `ps` · WASI | `./bin/vis-targets --wasm` | **PASS** — sem `390/390` (`coverage=100%` eligible), suite `28/28`, conformance **400 ca × 2 engine** (373 `.out` + 27 `.trap`), 0 hỏng | **0** | `st389b-ps-wasm.log` | `e856bc54f9c233cd30dce3dd72980d8adb74729b6fed4c0a2d43b17eced818d0` | — |
| 4 | `ps` · staging thật | `./bin/vis-release --out-dir /home/ps/vislogs/st389b-artifacts/vis-release --force` | **PASS** — `vis` (12 071 648 byte) + `LICENSE-APACHE` + `LICENSE-MIT` + `SHA256SUMS` (3 dòng); không `test-child` | **0** | `st389b-ps-release.log` | `da742a242b6abeb0bff42008e99881738f943e8a35967452be66f651da2855b4` | — |
| 5 | `ps` · checksum | `sha256sum -c SHA256SUMS` | **PASS** — `LICENSE-APACHE: OK`, `LICENSE-MIT: OK`, `vis: OK`; `SHA256SUMS` tự verify OK | **0** | `st389b-ps-release-verify.log` | `8459d948de6447ed4e20633e9feb6896c4a0e6d90faef488185d6d6b07c6aaf6` | — |
| 6 | `mps` · gate | `./vis-dev gate --fast` (qua `vis-remote mps --require-clean`) | **PASS** — `Summary [76.391s] 3973 tests run: 3973 passed (1 slow), 3 skipped`; `--- L0 test: OK`; `vis-remote-exit=0`, `[exit=0]` | **0** | `st389b-mps-gate.log` | `a6aea2594dfa2bcbb735091df0a4f73602f138a77e7e7c7e020aa9017378d1f8` | `a71bb32dbc9767a22aa99cbcf1c1bb01d41d0d4a57e7925563d3bd0e592d4a03` |
| 7 | `psvn` · gate — **lượt 1** | `./vis-dev gate --fast` (qua `vis-remote psvn --require-clean`) | **FAIL** — dừng ở `--- release: FAIL`, `# 6 mục sai` trong `test/release/run.sh`; `vis-remote-exit=1`, `[exit=1]`. **Không** có `Summary` L0 vì gate thoát trước bước test | **1** | `st389b-psvn-gate.log` | `e343cfa0a71657ab6ae943f63a3395c3185c193584382c03155d2f04c525fa6d` | `2e097bc91b7043c814a25a473870915a95242c04919f50ae9d0bc8324cd62e88` |

Sync/restore của `mps`/`psvn` cũng exit **0** từ `.exit` máy đích (xem §0). Tổng hợp đọc được
tại `/home/ps/vislogs/st389b-summary.txt`.

## 2. Cổng `ps` bổ sung

| Kiểm | Kết quả | Exit | Log | SHA256 |
|---|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (R1..R10) | 0 | `st389b-ps-rules.log` | `d87227d52f211696054b23dce2c15c900833a27f923613e16afb33c132295692` |
| `python3 test/report/check_report.py --all` | `report-check: PASS (39 báo cáo, 656 hàng QUEUE phủ đủ)` — đúng kỳ vọng; **sẽ thành 40/656 sau khi `R42` landed** (`ST-389d`) | 0 | `st389b-ps-report-check.log` | `51c40d454c8cbc167e86b2c4132d1b248b4523d79018554a5804a543547701d2` |
| `git diff --check` | sạch (trước khi thêm journal này) | 0 | `st389b-ps-diff-check.log` | `89379286037b7549b0d22056cf32c16cfb3212a2cee148b9ddbf004e6a07e4fc` |

Artifact staging trên `ps`: `SHA256SUMS` chứa
`cfc7749b…d30  LICENSE-APACHE`, `a9715834…dc34a5  LICENSE-MIT`,
`476c1a7b…469ae  vis`; `sha256sum` của chính `SHA256SUMS` =
`456822b567394e8f924f555e12e17671422415b936b3410f4b1e2ecf514edb78`.

## 3. `psvn` lượt 1 — finding packaging MỚI, KHÔNG phải flake `10053`

Gate `psvn` trả **exit 1 thật** từ tệp `.exit` trên máy đích. Lỗi nằm ở bước `release`
(`test/release/run.sh`), **không** phải `os error 10053` hay mạng/VM: không có dòng `10053`
nào trong log; fix `set_nonblocking(false)` của `ST-388a` không bị vi phạm. Không re-run để che
(theo chỉ thị), nên giữ nguyên một lượt duy nhất là bằng chứng.

Sáu mục sai (trích nguyên từ `st389b-psvn-gate.log`):

1. `not ok - artifact chỉ có vis + giấy phép + SHA256SUMS (thật: LICENSE-APACHE,LICENSE-MIT,SHA256SUMS,vis.exe)`
2. `not ok - SHA256SUMS chứa dòng cho vis (tên tương đối)`
3. `not ok - verify báo vis: OK`
4. `not ok - artifact windows KHÔNG có vis thường` (2 lần)
5. `not ok - SHA256SUMS windows chứa vis.exe (tên tương đối)` (2 lần)
6. `not ok - artifact MINGW KHÔNG có vis thường`

**Bằng chứng đây là stale expectation của `test/release/run.sh` trên host MINGW thật, không phải
lỗi sản phẩm** — ngay trong cùng log, mọi kiểm của `bin/vis-release` đều xanh:

- `staging --target windows exit 0 ... vis-release: PASS (không có test-child; SHA256SUMS verified))`
- `ok - artifact windows có vis.exe`; `ok - artifact windows KHÔNG có test-child.exe`
- `ok - artifact windows đúng danh sách (thật: LICENSE-APACHE,LICENSE-MIT,SHA256SUMS,vis.exe)`
- `ok - sha256sum -c SHA256SUMS exit 0 (thật: 0; LICENSE-APACHE: OK / LICENSE-MIT: OK / vis.exe: OK)`
- `staging host MINGW exit 0 ... vis-release: PASS`; `ok - artifact MINGW có vis.exe`;
  `ok - SHA256SUMS MINGW tự verify exit 0`; `ok - --force với test-child.exe ⇒ bị từ chối`.

Trích dẫn dòng kỳ vọng cũ trong `test/release/run.sh` (tại `d0ea3dbc`, do `ST-388b` thêm nhưng
viết theo giả định host Linux cho bước 5/6):

| Dòng | Kỳ vọng | Thực tế trên MINGW |
|---|---|---|
| `144` | `[ "$la" = "LICENSE-APACHE,LICENSE-MIT,SHA256SUMS,vis" ]` | host MINGW ⇒ `EXE_EXT=".exe"` áp dụng cho **mọi** lần gọi, kể cả staging host ⇒ `vis.exe` |
| `148` | `grep -q '  vis$' "$TMP/out/SHA256SUMS"` | dòng là `  *vis.exe` (`sha256sum` Git Bash ghi cờ binary-mode `*` trước tên) |
| `151` | `grep -q 'vis: OK'` | output là `vis.exe: OK` |
| `167`, `185` | `[ ! -e "$TMP/out-win/vis" ]` / `[ ! -e "$TMP/out-mingw/vis" ]` | MSYS `stat("vis")` tự resolve sang `vis.exe` ⇒ `-e` đúng dù tệp `vis` không tồn tại |
| `171` | `grep -q '  vis.exe$' "$TMP/out-win/SHA256SUMS"` | dòng là `  *vis.exe` (cùng cờ `*`), không khớp `  vis.exe$` |

Hai cơ chế MINGW đã đo riêng bằng `vis-remote psvn` (không đụng repo):

- `st389b-psvn-probe.log` sha `b1d1d7be83edb83943263ba160219ef9d86596b857082f71fc50e64bbd390245`:
  chỉ tạo `vis.exe`, `PROBE_STAT_VIS=EXISTS (MSYS resolves vis -> vis.exe)`; `ls -A` chỉ có `vis.exe`.
- `st389b-psvn-probe-crlf.log` sha `018aa6bb7e3e36b21b4217287c31bbf1439ed094633424de6bbd2cd10a47b147`:
  `sha256sum vis.exe > SHA256SUMS` sinh byte `20 2a 76 69 73 2e 65 78 65 0a` = `" *vis.exe\n"`
  ⇒ giải thích chính xác mục 5 (không phải CRLF).

**Kết luận finding**: packaging trên Windows vẫn đúng (`vis.exe` + 2 license + `SHA256SUMS` tự
verify), nhưng **cổng Windows đỏ ở lượt 1** do kỳ vọng của test lỗi thời trên host MINGW. Đây là
finding MỚI cần **A0 quyết định** (giao Builder sửa `test/release/run.sh` theo `EXE_EXT` + cờ `*`
của `sha256sum` MinGW rồi đo lại lượt 1 trên `psvn`). Không phải P0/P1 mã lõi, không phải flake
`10053` đã đóng ở `ST-388a`; nhưng **không được tuyên bố "3/3 lượt 1 PASS"** hay dùng kết quả này
để tag GA.

## 4. Caveat / trung thực

1. **Không giả xanh**: `psvn` lượt 1 exit **1** thật; `ps` + `mps` exit **0** thật. Không re-run,
   không lặp 3× full gate, không soak 24h, không fuzz 8h.
2. **Số test khác nhau giữa OS** (ps `4002`, mps `3973`, psvn không có `Summary` vì gate dừng ở
   `release` trước bước L0) là phạm vi test theo nền tảng, không phải hồi quy; không gộp số để
   tuyên bố "cùng 4002 trên 3 OS".
3. `vis-targets` là **CHECK biên dịch chéo**, không chạy thật trên Windows/wasm. WASI `400×2`
   đo thật trên `ps`; `coverage=100%` ở đây là **eligible-only** (390/390), không phải full support.
4. **Đĩa**: trước chuỗi **16 G** (check tay), lúc script bắt đầu **13 G**, cuối **9 G** — không
   chạm ngưỡng dừng `<5 G`, không `cargo clean`.
5. **Bất biến**: HEAD worktree vẫn `d0ea3dbc`, cây sạch trước khi thêm journal này; **KHÔNG** tag
   `v1.0.0` GA, không merge/push, không đụng `crates/`, `bin/`, `test/`, docs sản phẩm, sổ nợ hay
   `QUEUE.md`. `ST-389a` vẫn chưa landed ⇒ bản đo này là `1.0.0-rc1`, phải đo lại sau bump GA.

## 5. Kết luận phạm vi

Có bằng chứng exit-code thật cho 1 chu kỳ Pre-Freeze trên cả 3 OS cùng `d0ea3dbc`: gate `ps` PASS
4002, targets + WASI 400×2 PASS, `mps` gate PASS 3973, staging `vis-release` thật + SHA256SUMS
verify PASS trên `ps`, và **một finding packaging MINGW làm `psvn` gate FAIL**. Đây là tài liệu
kiểm chứng, không phải quyết định phát hành: quyền tag `v1.0.0` GA và xử lý finding thuộc A0
(`VD-442`).

Commit: `[ST-389b] journal: Pre-Freeze 3OS GA (psvn release FAIL 6 muc)`.
