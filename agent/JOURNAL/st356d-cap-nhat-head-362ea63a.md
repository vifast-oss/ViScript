<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-356d — đính chính HEAD hiện hành stale → `362ea63a` (docs-only)

- **Nhánh** `plan/st356d`, worktree `/home/ps/viswt/st356d`. Đề bài ghi nền `main 362ea63a`
  (`[ST-00] QUEUE: them 4 hang ST-356a..d (VD-373)`); HEAD checkout ban đầu là `4c596d25`
  (`[ST-00] VD-372: chot Song 44 (dong #55/#81, so 15/180) + VD-373 mo Song 45`) — **1 commit trước**
  nền đề bài. `362ea63a` là con trực tiếp của `4c596d25` và chỉ đổi `agent/QUEUE.md` (4 dòng
  thêm), **không** đụng 3 tệp docs ở đây. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng
  nền đề bài (`git merge --ff-only 362ea63a`; nhánh không có commit riêng ⇒ ff thuần, **không**
  tạo merge commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng chạy tại HEAD `362ea63a`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st356d-{rules,report-check,diff-check}-*.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/spect, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`f9e277e3\` / docs \`f9e277e3\``
(stale). Không có lần nào ghi `4c596d25`. Mỗi tệp đúng **2** hash, đều nằm trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f9e277e3\` / docs \`f9e277e3\`` | `... \`362ea63a\` / \`362ea63a\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`f9e277e3\` / docs \`f9e277e3\`` | `... \`362ea63a\` / \`362ea63a\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`f9e277e3\` / docs \`f9e277e3\`` | `... \`362ea63a\` / \`362ea63a\`` |

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 15/180/3, gate **3965/3965**, **3955/3955**, **3955/3952**, 3942/3942,
  report-check 37/388, 37/396, 37/400, sổ 215 = 82 mở/114 đóng… — **đều giữ nguyên**, kể cả
  trong cùng dòng với HEAD vừa sửa. `ROADMAP.md:15` (`HEAD \`ba2d3e4f\`` trong link journal) là
  tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.
- `git diff --stat`: 3 tệp, 3 insertions / 3 deletions — chỉ đúng 3 hash trên.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st356d-rules-20261128T210700Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 524 hàng QUEUE | `st356d-report-check-20261128T210700Z.log` | `4535b1cc6b4a961756aa1f707f7cd2a57775db0a8ff16853c286cd2140bc5e9e` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st356d-diff-check-20261128T210700Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Log tại `/home/ps/vislogs/st356d-*.log`. Đĩa đầu **15 G** / cuối **14 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`.
Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây).
Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài `362ea63a`
nên merge/cherry-pick vào `main` không xung đột.
