# ST-390a — PHA 1 · FIX THẬT MINGW: 6 mục sai → 0 mục sai (VD-444 §3 W1 / Sóng 79)

- **Khung VD-287**: 2026-11-30T23:19Z (~23:20 UTC = thấp điểm chính), nên viết/sửa bằng LLM;
  không chạy soak/fuzz dài, không lặp 3× full gate.
- **Worktree / nhánh**: `/home/ps/viswt/st390a`, `plan/st390a`, nền `main` `05ac7223`
  (version 1.0.0, ST-309 DONE, tag `v1.0.0-rc1`). **Không đụng repo chính, không merge/push/tag.**
- **Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`
  trên cả `ps` và `psvn` (`MINGW64_NT-10.0-26300`, bash 5.2.37(1)-release).
- **Env**: `PATH=/home/ps/.cargo/bin:$PATH`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/st390a-tmp` (ps) / `$HOME/vislogs/st390a-bk/tmp` (psvn, ngoài repo).
- **Đĩa**: 16G lúc bắt đầu → 11G sau gate `ps` (vẫn > ngưỡng dừng 5G).
- **Phạm vi mã**: đúng 2 tệp `test/release/run.sh`, `bin/vis-release`; không đụng
  `crates/*/src/`, API/VBC1/`Cargo.toml`; không thêm `#![allow]`.

## 1. TRƯỚC (ST-389b) — 6 mục sai trên `psvn`

Bằng chứng `/home/ps/vislogs/st389b-psvn-gate.log`
(sha256 `e343cfa0a71657ab6ae943f63a3395c3185c193584382c03155d2f04c525fa6d`):
`--- release: FAIL` · `# 6 mục sai` · `vis-remote-exit=1` · `[exit=1]`.

| # | dòng `run.sh` | `not ok` |
|---|---|---|
| 1 | 144 | `artifact chỉ có vis + giấy phép + SHA256SUMS (thật: …,vis.exe)` |
| 2 | 148 | `SHA256SUMS chứa dòng cho vis (tên tương đối)` |
| 3 | 151 | `verify báo vis: OK` (thực tế `vis.exe: OK`) |
| 4 | 167 | `artifact windows KHÔNG có vis thường` |
| 5 | 171 | `SHA256SUMS windows chứa vis.exe (tên tương đối)` |
| 6 | 185 | `artifact MINGW KHÔNG có vis thường` |

Nguyên nhân: (a) `EXE_EXT=.exe` áp cả staging thường khi `uname -s` là MINGW ⇒ kỳ vọng
hardcode `vis` sai; (b) `sha256sum` Git Bash in `<hash> *<tên>` (binary mode) chứ không
phải `<hash>  <tên>` ⇒ regex 2 dấu cách hỏng; (c) MSYS `stat("vis")` tự resolve sang
`vis.exe` ⇒ `[ ! -e …/vis ]` nói dối. Phân tích đầy đủ: `st390a-before.log`.

## 2. SAU — bảng exit code THẬT + sha256 (log ngoài repo `/home/ps/vislogs/`)

| # | Lệnh / host | Exit thật | Kết quả | Log | sha256 |
|---|---|---|---|---|---|
| 0 | repro trước (`./vis-dev gate --fast` trên psvn, ST-389b) | **1** (đọc từ `.exit`) | `--- release: FAIL`, 6 mục sai | `st389b-psvn-gate.log` | `e343cfa0a71657ab6ae943f63a3395c3185c193584382c03155d2f04c525fa6d` |
| 1 | `./test/release/run.sh` — `ps` native | **0** | `# release: PASS`, 0 `not ok` | `st390a-release-ps.log` | `c7323303c927828510be625be7d142d455049b1feedea12f6b4a95279047deee` |
| 2 | `./test/release/run.sh` — `ps` + `uname` giả MINGW (mô phỏng host Windows) | **0** | `# release: PASS`, 0 `not ok` | `st390a-release-ps-sim-mingw.log` | `b3073a1387cad0fa19bd8954defd97f3a479e6d978290350b4ac6c39cc60eff2` |
| 3 | `./vis-dev gate --fast` — `ps` | **0** | `--- release: OK`, gate PASS, 4002/4, rules OK, check_report PASS | `st390a-gate-ps.log` | `e99ae3ad84ab64bfb86f80a5411dc27d2e3d4fedf9357b350a45890b3a26b9c1` |
| 4 | `./test/release/run.sh` — **psvn thật** (2 tệp đã sửa, rồi restore) | **0** (đọc từ `.exit`) | `# release: PASS`, **0 mục sai**, restore sạch | `st390a-psvn-release.log` | `e93db077b6a765c079f3580203b4eda61719e5b3b00a38bf0dde7e2dd61126bb` |
| 5 | `./vis-dev gate --fast` — **psvn thật** (2 tệp đã sửa, rồi restore) | **0** (đọc từ `.exit`) | `--- release: OK`, gate PASS, 0 `not ok` | `st390a-psvn-gate.log` | `3dc437dcb3bea7e1e926f33de0e3b77e5a36f6dc8d743c23642bef69e3c8495a` |
| 6 | `./vis-dev rules` — `ps` | **0** | `--- rules: OK` | `st390a-rules-ps.log` | `812aacb207ff908a9cb21918892433eee01007dd72237017f6351a135a793414` |
| 7 | `python3 test/report/check_report.py --all` — `ps` | **0** | `report-check: PASS (40 báo cáo, 660 hàng QUEUE phủ đủ)` | `st390a-check-report-ps.log` | `61976498ee368dedfd7428bbbd476c6b30bb0f2022aa6dbc0975834663c9f11c` |
| 8 | dò môi trường psvn | **0** | `uname=MINGW64_NT-10.0-26300`, HEAD `0dc9207a`, cây sạch | `st390a-psvn-probe.log` | `319e005416fb45b0a69883c8618d612181b0c9c118eced3962ffc610e486c26c` |
| 9 | phân tích repro trước | — | 6 mục sai + nguyên nhân | `st390a-before.log` | `b5f31e58fb023deb5740f53957845df058867944775ccf5db8eebdbc5b5845fb` |

> Exit của các ca psvn là **mã đọc từ tệp `.exit` trên máy đích** qua `bin/vis-remote`
> (`vis-remote-exit=0` và `[exit=0]` trong log), không phải `$?` của ssh/PowerShell.
> Các ca psvn chạy bằng cách ghi tạm 2 tệp đã sửa vào repo psvn (vốn sạch), chạy phép kiểm,
> rồi **restore từ bản sao ngoài repo**; `git_status_after_restore=[]` và sha khớp bản gốc
> (`cd103384…` / `a34e4676…`). `applied_*_sha` khớp sha 2 tệp trong worktree này
> (`9d67d220…` / `7335adbc…`).

## 3. Cổng `ps` — khớp baseline

| Hạng mục | Kết quả | Bằng chứng |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, exit 0 | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |
| L0 test | **4002 passed / 4 skipped** | `Summary [59.046s] 4002 tests run: 4002 passed, 4 skipped` |
| `--- release: OK` | OK | dòng 232 của `st390a-gate-ps.log` |
| luật R1..R10 | OK | `--- luật R1..R10: OK` |
| check_report | PASS 40/660 | `report-check: PASS (40 báo cáo, 660 hàng QUEUE phủ đủ)` (QUEUE đã +4 hàng ST-390 sẵn ở nền `05ac7223`) |
| `git diff --check` | exit 0 | chạy sau cùng, sạch |

## 4. Cổng `psvn` — chứng minh triệt 6 mục sai

- `./test/release/run.sh`: **0 `not ok`**, `# release: PASS`, `ST390A_PSVN_RELEASE_RC=0`,
  `vis-remote-exit=0`, `[exit=0]`.
- `./vis-dev gate --fast`: `--- release: OK` (thay cho `--- release: FAIL` của ST-389b),
  `vis-dev gate --fast: PASS`, `vis-remote-exit=0`, `[exit=0]`.
- Cả hai ca đều restore sạch: `git_status_after_restore=[]`.

## 5. Điều chỉnh mã (đúng phạm vi 2 tệp)

- `test/release/run.sh`: thêm `HOST_EXE`/`HOST_BIN` theo `uname -s`; dùng `HOST_BIN` cho
  bước 5/6 (`-x`, danh sách artifact, regex SHA256SUMS, verify, ca âm sửa 1 byte);
  thay `[ ! -e …/vis ]` bằng `ls -A … | grep -qx 'vis'`; regex SHA256SUMS nhận `' [ *]'`.
  **Giữ nguyên** mọi kiểm bảo mật (cấm `test-child`, artifact lạ, guard `--out-dir`).
- `bin/vis-release:316`: `line.split("  ", 1)` → `line.split(None, 1)` + cắt `*` đầu tên tệp.

## 6. Kết luận

- **6 mục sai → 0 mục sai** trên `psvn`; `ps` vẫn PASS; gate 4002/4 không đổi.
- **PHA 1**: chờ A0 merge `a+b` (`ST-390a` + `ST-390b`) lên `main` trước khi mở PHA 2.
- Không tự tag GA, không merge/push, không đụng repo chính, không sửa QUEUE/docs ngoài journal này.
