<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-384b — FIX THẬT harness `psvn vis-release` realpath drive prefix (VD-430 §2 / Sóng 73) — Builder Agent 2 (2026-11-29)

Worktree `/home/ps/viswt/st384b`, nhánh `plan/st384b`, nền **`adc1d621256f6989d85444a7a97a63bf6da19125`**
(`main` — `[ST-00] QUEUE: them 4 hang ST-384a..d`). Lane **1 tệp mã** (`bin/vis-release`);
**KHÔNG** đụng repo chính, **KHÔNG** merge/push/tag, **KHÔNG** mở `ST-309`, không
soak/fuzz/lặp 3× full gate (VD-289 — Phát triển Kiến trúc). Máy chủ đạo `ps` (Linux);
máy đích `psvn` (Windows/MINGW) chỉ đọc/ghi tạm rồi **restore nguyên trạng**.

> **Kết luận**: FIX xong. `psvn` full gate `./vis-dev gate --fast` **PASS**, exit code
> **0 đọc từ tệp `.exit` trên máy đích** — 3903 passed / 3 skipped (baseline Windows),
> `--- release: OK` (trước đó dừng `--- release: FAIL`, 11 mục sai). `ps` gate **3989/3989, 4 skipped**,
> exit 0. Guard bảo mật ST-314a **không bị nới**: negative control trên `psvn` vẫn chặn gốc
> repo / `$HOME` / ngoài `target/` / `/tmp`.

## 1. Repro TRƯỚC (trước khi sửa)

- Đọc `bin/vis-release:76-132` (log trích nguyên văn ở
  `/home/ps/vislogs/st384b-repro.log`, sha256 `5a795f96dba06ad70d874e386302152f193f113e99d9f830a0d9d2483e7b77aa`).
- Điểm hỏng: `python3 -c 'import os,sys; print(os.path.realpath(sys.argv[1]))'` rồi
  `case "$out_abs" in /*) ;; *) ... exit 1 ;; esac`. Trên Windows/MINGW, realpath trả
  `C:\tmp\...` ⇒ không khớp `/*` ⇒ từ chối **mọi** `--out-dir`, kể cả path hợp lệ.
- Repro tại chỗ bằng `python3` giả (mô phỏng MSYS → `C:\...`): `vis-release --dry-run`
  exit **1**, `test/release/run.sh` in **`# 11 mục sai`**, exit **1** — khớp với bằng chứng
  `ST-383a` (`agent/JOURNAL/st383a-full-gate-3os.md` §3) và VD-429 §1.
- **Phân tích chặn使用 naive fix**: nếu chỉ thêm nhánh `[A-Za-z]:*` vào rule `/*` thì
  `repo_abs` (`pwd -P` kiểu `/c/...`) không so khớp được `out_abs` (`C:\...`) ⇒ guard
  "gốc repo/tổ tiên" vô hiệu ⇒ `--out-dir "$VIS_ROOT" --force` có thể `rm -rf` cây nguồn.
  Vì vậy **không** làm vậy.

## 2. Sửa (1 tệp, không nới rule bảo mật)

`bin/vis-release` (duy nhất; `bash -n` sạch, `git diff --check` sạch):

1. Thêm `vis_release_canon()` — canonical hoá **bằng cùng một hàm cho cả 3 đường**
   `out_abs`, `repo_abs`, `home_abs` (trước đây `repo_abs`/`home_abs` dùng `pwd -P`).
   Nếu python có drive prefix `C:\...`/`C:/...` ⇒ đổi `\`→`/`, hạ chữ cái ổ đĩa, trả
   `/c/...`. `C:foo` (drive-relative) và UNC `\\server\...` **giữ nguyên** ⇒ vẫn bị rule
   `/*` từ chối. Không `#![allow]`, không đổi API, không bỏ `exit 1` nào.
2. Vòng lặp thư mục hệ thống chặn thêm dạng `/c$_d` (để `/tmp` → `/c/tmp` không lọt
   qua guard exact-match sau khi chuẩn hoá).

Lý do dùng **cùng một hàm cho cả 3 đường**: trên MINGW `mktemp -d` nằm ở `/tmp/...`
trong khi repo ở `/c/Users/...`; nếu chỉ chuẩn hoá `out_abs`, phép so sánh với
`repo_abs`/`home_abs` từ `pwd -P` lệch biểu diễn ⇒ guard "ngoài target/" hỏng
(đã bắt được trong mô phỏng MINGW trung thực lần 1: còn **1 mục sai**). Sau khi dùng
chung hàm, mô phỏng MINGW (`/home/ps/vislogs/st384b-verify-mingw.log`, sha256
`ee4b56e4f8d4ef5fe2664a06102a67f50b8ad074fda88cf85624862e2b6bf0da`) cho
**`# release: PASS`**, 24/24 mục ok + 4 negative control đều exit 1 đúng thông báo.

## 3. Verify SAU trên `psvn` (exit code THẬT, không `$?` giả)

| Bước | Log (`/home/ps/vislogs/`) | Kết quả |
|---|---|---|
| `--check` máy | `vis-remote-20261129T044654Z-985554-*.log` | MINGW64_NT-10.0-26300, 6 core, cargo/rustc 1.100.0; `.exit` true=0 / false=1 đọc từ tệp |
| Trạng thái trước | `st384b-psvn-pre.log` | HEAD `0dc9207aa`, origin/main `166e55b8`, DIRTY=0, sha file cũ `a34e4676…` |
| Sync `H_code` | `st384b-psvn-sync.log` | `git fetch origin main` → `adc1d621`; HEAD `adc1d621`, DIRTY=0 |
| Overlay fix | `st384b-psvn-overlay.log` | sha `bin/vis-release` trên **psvn** = `4e95dae430bb564d5eb40b9f65f0a5c9644844b50a3264f4aebf9f7def0a3ae1` **khớp máy local**; `bash -n` OK; DIRTY=1 (đúng 1 tệp — để chạy cổng trên cây có fix chưa commit) |
| `vis-release` + release test | `st384b-psvn-release-check.log` | realpath thật `C:\tmp\tmp.hpNhRgDBdk\out`; `--dry-run` exit **0**; `bash test/release/run.sh` ⇒ **`# release: PASS`**, exit **0** (trước: 11 mục sai) |
| **Full gate** | `st384b-psvn-release-after.log` | `./vis-dev gate --fast` **PASS**; 10/10 bước `--- …: OK` gồm `--- release: OK`; nextest **3903 passed / 3 skipped**; log cục bộ sha `aa54d4debb3ffebe52047c0d8c733163b9618821d51489d0e9a57602aaa7a61f` |
| Đọc `.exit` máy đích | `st384b-psvn-exit-read.log` | log đích `/c/Users/ps/vislogs/vis-remote-20261129T044832Z-1028649.log`, `.exit` = **`0`** (đọc bằng một lần ssh riêng, không qua `$?` PowerShell); sha log đích `ed3cb96cbc6fe764ccb29818dd11ed70fb0000955ee874df75b20ca09feca361` trùng `# sha256(log_tren_may_dich)` trong log local |
| Restore | `st384b-psvn-restore.log` | HEAD `0dc9207aa`, origin/main `166e55b8`, **DIRTY=0**, sha file về `a34e4676…` |

Negative control chạy trong mô phỏng MINGW (trước khi sang máy thật): gốc repo, `$HOME`,
`<repo>/crates`, `/tmp` ⇒ đều exit 1 với đúng thông báo (xem `st384b-verify-mingw.log`).

## 4. Cổng tại `ps`

- `./vis-dev rules` ⇒ `--- rules: OK`, exit 0.
- `python3 test/report/check_report.py --all` ⇒ **PASS (38 báo cáo, 636 hàng QUEUE phủ đủ)** —
  số 636 khớp nền `main` `adc1d621` (4 hàng `ST-384a..d` đã vào QUEUE); ở nền `b298adb`
  in 632, nên lane đã `git reset --hard adc1d621` rồi áp lại patch trước khi chạy cổng.
- `./vis-dev gate --fast` ⇒ **PASS**, **3989 passed / 4 skipped**, exit **0** —
  `/home/ps/vislogs/st384b-gate-ps-final.log`, sha256
  `963c140a60f5919bab9856f5da5880b1f4c247fb4f7f94748f804a9ce3d9a9e3`, 17/17 dòng
  `--- …: OK` (gồm `--- release: OK`), GATE_RC ghi trong log.
- `git diff --check` sạch; chỉ 1 tệp mã đổi.

## 5. Caveat / bất biến

- Trên `psvn`, fix được **overlay dưới dạng cây DIRTY=1 (1 tệp)** vì nhánh `plan/st384b`
  chưa push (lệnh cấm push/tag). Đây là chạy thật trên máy Windows với đúng mã fix, không
  phải đo trên cây commit khác; sha tệp được đối chiếu hai phía. Sau đo restore sạch.
- **Không tuyên bố 4/4 tiêu chí thoát VD-289** — lane này chỉ FIX một trong hai lỗi harness;
  lỗi còn lại (`mps` argv `cap[Dir]` symlink) thuộc `ST-384a`. Không tự nâng Go, không tag,
  không mở `ST-309`, không đuổi hash HEAD.
- Đĩa: đầu **17 G** → cuối **9,8 G** (> ngưỡng dừng 5 G); không `cargo clean`, không soak/fuzz.
- Commit: `[ST-384b] fix/hold: psvn vis-release realpath` (chỉ `bin/vis-release` + journal này).
