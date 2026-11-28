<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-357d — đính chính HEAD hiện hành stale → `c612a06f` (docs-only)

- **Nhánh** `plan/st357d`, worktree `/home/ps/viswt/st357d`. Đề bài ghi nền `main c612a06f`
  (`[ST-00] QUEUE: them 4 hang ST-357a..d (VD-375)`); HEAD checkout ban đầu là `a8cbfd9c`
  (`[ST-00] VD-374: chot Song 45 ... + VD-375 mo Song 46`) — **1 commit trước** nền đề bài.
  `c612a06f` là con trực tiếp của `a8cbfd9c` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm),
  **không** đụng 3 tệp docs ở đây. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng
  nền đề bài (`git rebase main`; HEAD là tổ tiên của `main` ⇒ ff thuần, **không** tạo merge
  commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng chạy tại HEAD `c612a06f`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st357d-{rules,report-check,diff-check}-*.log`)
  và 1 log tổng (`/home/ps/vislogs/st357d-20261128T212205Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/spect, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`e67943e1\` / docs \`e67943e1\``
(stale; đề bài viết `e67943e7` — lỗi gõ của cùng hash này). **Không** có lần nào ghi `a8cbfd9c`
hay `c612a06f`. Mỗi tệp đúng **2** hash, đều nằm trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`e67943e1\` / docs \`e67943e1\`` | `... \`c612a06f\` / \`c612a06f\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`e67943e1\` / docs \`e67943e1\`` | `... \`c612a06f\` / \`c612a06f\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`e67943e1\` / docs \`e67943e1\`` | `... \`c612a06f\` / \`c612a06f\`` |

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 13/182/3, gate **3965/3965**, **3955/3955**, **3955/3952**, 3942/3942,
  report-check 37/388, 37/396, 37/400, sổ 215 = 82 mở/114 đóng… — **đều giữ nguyên**, kể cả
  trong cùng dòng với HEAD vừa sửa. `ROADMAP.md:15` (`HEAD \`ba2d3e4f\`` trong link journal) là
  tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.
- `git diff --stat`: 3 tệp, 3 insertions / 3 deletions — chỉ đúng 3 hash trên.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st357d-rules-20261128T212225Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 528 hàng QUEUE | `st357d-report-check-20261128T212225Z.log` | `efef8e6c8cd23295674668c3014a56eb3905ea0a43dbe2fa65e49d4d5b4cc5a4` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st357d-diff-check-20261128T212225Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Log tổng `/home/ps/vislogs/st357d-20261128T212205Z.log` sha
`5ceb2e4127749561e042b62487394ab88cb3941f117507fac08e283078d39587`.
Đĩa đầu **15 G** / cuối **13 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`.
Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây).
Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài `c612a06f`
nên merge/cherry-pick vào `main` không xung đột.
