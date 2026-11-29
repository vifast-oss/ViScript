<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-383c — 4 tiêu chí thoát `VD-289` theo kết quả Sóng 72 (VD-428 §3)

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st383c`, nhánh `plan/st383c`, nền `main` `47b22d5e` theo brief. HEAD thực lấy bằng `git rev-parse --short HEAD` = `d8c18958` (**KHÔNG** gõ hash cứng, **KHÔNG** đuổi HEAD — `VD-419 §2.3`). **Disjoint** với `ST-383a/b/d`: **0 dòng** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`. Không đụng repo chính, không merge/push, không tag.
> **Giới hạn quyền (`VD-428 §3` / `VD-419`)**: Builder **chỉ cập nhật bảng tiêu chí**. **KHÔNG tự nâng Go**, **KHÔNG tự mở `ST-309`**, **KHÔNG tự tuyên bố thoát `VD-289`**, **KHÔNG đuổi hash HEAD**. Mọi hash dẫn lại ở đây là hash **lịch sử đã chốt** trong `DECISIONS.md`/`JOURNAL/`; HEAD hiện hành chỉ lấy bằng `git rev-parse --short HEAD` tại thời điểm viết.
> **Căn cứ**: `VD-427` (chốt Sóng 71 — FIX rustdoc 3-OS, vẫn **2/4**), `VD-428 §3` (giao rà Sóng 72), `VD-419 §2.3/§2.4/§4`, `ST-381c` (4 tiêu chí thoát), `ST-382c` (re-verify 3-OS), `ST-382d` (Go/No-Go Sóng 71), `SO-NO.md §8`.

## 1. Kiểm tra điều kiện tiên quyết: `ST-383a/b` đã commit chưa?

**Kết luận: CHƯA.** Cả hai lane mã của Sóng 72 (`ST-383a` full gate 3-OS, `ST-383b` bench) **chưa có commit nào** — không trên `main`, cũng không trên nhánh/worktree riêng.

- `git -C /home/ps/ViScript log --oneline -3` tại thời điểm viết:
  - `47b22d5e` — `[ST-00] QUEUE: them 4 hang ST-383a..d (Song 72)` (**commit QUEUE duy nhất**, không có mã/journals kết quả).
  - `d8c18958` — `[ST-00] VD-427: chot Song 71 (FIX rustdoc 3OS, so 0/195) + VD-428 mo Song 72`.
  - `e72a9432` — `[REVIEW] merge ST-382a fix: doc-link vis-host-linux song OS`.
- `git log --oneline --all --grep='ST-383'` → **chỉ** trả `47b22d5e` (commit QUEUE). `git branch -a` có `plan/st383a..d`, nhưng **tip của cả 4 nhánh đều = `d8c18958`**; `git worktree list` cho thấy 4 worktree `st383a/b/c/d` cùng HEAD `d8c18958` và `status` **sạch** — không có commit của riêng lane nào.
- `find /home/ps/ViScript/agent/JOURNAL /home/ps/viswt -iname '*383*'` → **0 tệp**; `agent/QUEUE.md` liệt kê `ST-383a/b/c/d` ở trạng thái **READY**, không hàng nào `DONE`.
- **Hệ quả bắt buộc**: ghi **"chờ kết quả `ST-383a/b`, giữ **2/4** như `VD-427`"**. **KHÔNG tự nâng Go** — không có exit code/số đo thật mới của a/b để điền vào bảng. Bảng §2 vì thế giữ nguyên bằng chứng thật đã chốt của Sóng 71 (`VD-427`) và đánh dấu rõ ô nào đang chờ.

> **Ghi chú nền (minh bạch)**: worktree `st383c` nhận nhiệm vụ ở đúng nền brief `d8c18958` (tip = `plan/st383c`); tôi **không** fast-forward lên `47b22d5e` của `main` vì brief chỉ yêu cầu đọc log `main`, không đụng repo chính. `47b22d5e` chỉ khác `d8c18958` ở commit QUEUE thêm 4 hàng; không đổi baseline `3989`, không đổi sổ nợ.

## 2. Bảng 4 tiêu chí thoát `VD-289` — trạng thái THẬT tại thời điểm viết

| # | Tiêu chí | Trạng thái | Bằng chứng / trích dẫn (số thật) |
|---|---|---|---|
| **1** | Sổ `SO-NO.md` giữ **`0 mở`** | **ĐẠT** ✅ | `agent/SO-NO.md §8`: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (chốt `VD-403`, giữ nguyên qua `VD-422`/`VD-423`/`VD-425`/`VD-427`). Lane này **không** đụng sổ, không đóng/add nợ. |
| **2** | **`≥3/4` luồng mã thật trên 2 sóng liên tiếp** (`VD-419 §2.4`) | **ĐẠT** ✅ | **Sóng 68** `VD-422`: **3/4** — (a) automation `cargo doc -D warnings` khoá trong `bin/vis-dev`, (b) VM `CallBuiltin` pre-resolved (gate **3974**, +1 test, diff `lech=0`), (c) worker reuse có **đo thật** `5,39×`/`6,77×` (measurement/HOLD, không đạt `≤1,8×`), (d) `SPEC.md §12` đồng bộ. **Sóng 69** `VD-423`: **4/4** — 3 FIX thật `int()`/`float()` + `Shape.Circle(r)` + LSP completion, baseline `3974 → 3989`. Điều (2) nguyên bản `VD-419 §4` (Sóng 68+69 DONE, gate PASS, `vis-diff 100k lech=0`, rustdoc trong `bin/vis-dev`, `SPEC.md §12` đồng bộ) **đã đáp ứng**. **Sóng 71** `VD-427`: 3 luồng mã (a fix 5 doc-link, b audit cfg-gated, c re-verify) + d docs **đã landed** (merge cuối `e72a9432`) — không làm mất tư cách đã đạt. **Sóng 72**: a/b **chưa commit** nên **không cộng thêm** vào đếm số. |
| **3** | **full gate 3-OS tươi** (gate/clippy/rustdoc sạch trên 3 OS, cùng `H_code`) | **CHƯA ĐẠT** ❌ — *doc sạch 3 OS ✓, full gate chưa tươi* | **`ps` (Linux)**: gate fresh `/home/ps/vislogs/final-s71/gate-fresh.log` — `--- fmt: OK`, `--- clippy: OK`, `--- rustdoc: OK`, **3989 passed / 4 skipped**, `GATE_RC=0` (`VD-427`). **`mps`/`psvn`**: `ST-382a` (landed `e72a9432`) đổi 5 intra-doc link trong `vis-host-linux/src/lib.rs` thành code span (không `#![allow]`); repro trước **exit 101** cả 3 OS → `RUSTDOCFLAGS='-D warnings' cargo doc` **exit 0 cả 3 OS** (`st382a-doc-{ps,mps,psvn}.log`), **nhưng `mps`/`psvn` dùng crate tái dựng từ source đã fix**, không phải full gate trên máy đó. `ST-382c`: `ps` gate/targets/WASI exit 0 trên nền `bb631b8e` (**trước fix landed**), `mps`/`psvn` chỉ connectivity OK ⇒ re-verify = **CHỜ**. Bằng chứng full gate 3-OS gần nhất vẫn là `VD-307` (Windows @`0dc9207a`, macOS @`12cf227c`, cùng mã nguồn) — **không phải `H_code` hiện hành**. **Chờ `ST-383a`** nộp exit code thật + sha log. |
| **4** | **bench không hồi quy** | **CHƯA ĐẠT** ❌ | `ST-381a` (`VD-425 §1`) có nền A thật (`st379b-vis-A`, sha `1d9e9288…`, dựng từ `ea850c59`) và B (`2b79b257`, sha `d104bb94…`), 4 lượt đan xen + lượt pin CPU; **kết quả nhiễu**: Δ đảo chiều giữa các lượt (writebench interp `+37,5%` lượt chính, `−56%` lượt pin), load `2,63 → 9,75`. Kết luận trung thực: **không đo được khác biệt có ý nghĩa** — KHÔNG tuyên bố cải thiện, cũng KHÔNG khẳng định hồi quy; tiêu chí "không hồi quy" vì thế **chưa được chứng minh** bằng số sạch. `vis-diff 100k lech=0`; gap đã biết `ST-379c` worker reuse (`5,39×`/`6,77×` > `1,8×`) là nợ đo được, **không phải** hồi quy do sửa. `VD-428 §2` giao `ST-383b`: pin CPU, **≥5 lần lặp**, ghi loadavg thật, so A/B; nếu vẫn nhiễu ⇒ kết luận "không đo được khác biệt có ý nghĩa", **không** tuyên bố hồi quy/cải thiện. **Chờ `ST-383b`** nộp số đo. |

**Tổng: 2/4 đạt — y hệt `VD-427`.** Sóng 72 **chưa làm thay đổi con số nào** vì `ST-383a/b` chưa commit, chưa có log full gate 3-OS tươi hay số bench mới. Tiêu chí 3 và 4 vẫn là điểm nghẽn; đây là **khoảng trống bằng chứng tươi**, không phải khẳng định hệ thống hỏng vĩnh viễn.

## 3. Kết luận đề xuất gửi A0

- Giữ nguyên **`ST-309` = `BLOCKED`**, **không tag** `v0.6.0`/`v1.0.0-rc1`, **không** tuyên bố thoát `VD-289`. **Không tự nâng Go** (`VD-428 §3`).
- Chờ **`ST-383a`** nộp log + sha của full gate thật trên `mps` + `psvn` sau fix `ST-382a` (exit code thật; nếu máy không có/sync không được ⇒ ghi "chờ", **không giả xanh**) và **`ST-383b`** nộp số bench A/B sạch (pin CPU, ≥5 lần lặp, loadavg thật).
- Khi đó **`ST-383d`** lập hồ sơ Go/No-Go cuối trình A0/người dùng chốt. **Chỉ A0** mới quyết định mở lại `ST-309`/tag; Builder không tự làm bước nào.
- **Diễn giải nhất quán**: tiêu chí 3 hiện **"doc sạch 3 OS ✓ nhưng full gate 3-OS chưa tươi ✗"** (`VD-427`), nên không được tính là đạt dù `cargo doc -D warnings` đã xanh trên cả 3 OS; tiêu chí 4 cần **số A/B có kiểm soát** hoặc chấp thuận có điều kiện của A0, không được suy từ `vis-diff lech=0`.

## 4. Snapshot hiện hành (không gõ hash HEAD cứng)

- **HEAD worktree** `git rev-parse --short HEAD` = `d8c18958`; **HEAD `main`** `git rev-parse --short HEAD` = `47b22d5e`. Cả hai lấy thật tại thời điểm viết; **không đuổi HEAD** (`VD-419 §2.3`).
- **Sổ nợ**: **0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng = 215** (`SO-NO.md §8`). Không đóng nợ, không thêm số nợ.
- **Baseline test**: **3989 passed / 4 skipped** (`VD-427`, Sóng 71); R8 **39/40**. Lane docs-only này **không chạy cargo/gate/vis-diff**.
- **Sóng 72**: `VD-428` mở `ST-383a/b/c/d`; `a` (full gate 3-OS) / `b` (bench) là 2 lane mã **chưa commit**; `c` là lane docs này; `d` hồ sơ Go/No-Go cuối. `ST-309` giữ `BLOCKED`.
- **Chế độ**: `VD-289`/`VD-419` tiếp diễn — không soak 4h/24h, không fuzz 8h, không lặp 3× full gate, không tuyên bố phát hành.
- **Đĩa**: `df -h /home/ps` = **17 G trống** (> ngưỡng dừng 5 G) ⇒ **không** HOLD vì disk.

## 5. Cổng đã chạy (lát docs-only)

| Lệnh | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` (trong worktree `st383c`) | **OK** (`--- rules: OK`, `# [exit=0]`, HEAD `d8c18958`) | `/home/ps/vislogs/st383c-rules.log` |
| `python3 test/report/check_report.py --all` (trên `main`, nguồn QUEUE 632 hàng) | **PASS — 38 báo cáo / 632 hàng QUEUE phủ đủ**, `# [exit=0]`, HEAD `47b22d5e` | `/home/ps/vislogs/st383c-check-report.log` |
| `git diff --check` (sau `git add -N` để soi cả tệp journal mới) | **OK** (`# [exit=0]`, không whitespace error) | `/home/ps/vislogs/st383c-git-diff-check.log` |

Không chạy soak/fuzz/3× full gate (`VD-289` chế độ Phát triển Kiến trúc), không tự khởi động `psvn`/`mps`. `check_report.py` chạy trên `main` vì QUEUE nguồn sự thật tại `47b22d5e` đã có 4 hàng `ST-383a..d` (632); trên nền worktree `d8c18958` con số là 628 — **632 là số thật trên nền đã chốt của `main`**, không gõ lại từ brief.

## 6. Bất biến

- **1 tệp docs-only** — `agent/JOURNAL/st383c-tieu-chi-song72.md`. **0 tệp** `crates/`, `vis-host-linux/`, `bin/`, `test/`, `docs/SPEC*.md`.
- **0** thay đổi `QUEUE.md` / `SO-NO.md` / `R40`; **0** merge/push; **0** tag; không đụng repo chính.
- **KHÔNG** tự mở `ST-309`, **KHÔNG** tự nâng Go, **KHÔNG** đuổi hash HEAD (`VD-419 §2.3`).
- Mọi hash lịch sử trong tệp (`e72a9432`, `d8c18958`, `47b22d5e`, `bb631b8e`, `0dc9207a`, `12cf227c`, `ea850c59`, `2b79b257`, `1d9e9288`, `d104bb94`, …) được trích từ `DECISIONS.md`/`JOURNAL/` hoặc lấy từ `git rev-parse` thật; **không** gõ hash HEAD cứng vào kết luận.
- Commit duy nhất trên `plan/st383c`: `[ST-383c] journal: tieu chi VD-289 Song 72` (**không** push).
