<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-355d — đính chính HEAD hiện hành stale → `f9710a4a` (docs-only)

- **Nhánh** `plan/st355d`, worktree `/home/ps/viswt/st355d`. Đề bài ghi nền `main f9710a4a`
  (`[ST-00] QUEUE: them 4 hang ST-355a..d (VD-371)`); HEAD checkout ban đầu là `f2f7d6f1`
  (`[ST-00] VD-370: chot Song 43 ... + VD-371 mo Song 44`) — **1 commit trước** nền đề bài.
  `f9710a4a` là con trực tiếp của `f2f7d6f1` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm),
  **không** đụng 3 tệp docs ở đây. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng
  nền đề bài (`git merge --ff-only f9710a4a`; nhánh không có commit riêng ⇒ ff thuần, **không**
  tạo merge commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng chạy tại HEAD `f9710a4a`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st355d-{rules,report-check,diff-check}.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/spect, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`87fda4e7\` / docs \`87fda4e7\``
(stale, cũ hơn cả `f2f7d6f1`). Mỗi tệp đúng **2** lần, đều nằm trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`87fda4e7\` / docs \`87fda4e7\`` | `... \`f9710a4a\` / \`f9710a4a\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`87fda4e7\` / docs \`87fda4e7\`` | `... \`f9710a4a\` / \`f9710a4a\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`87fda4e7\` / docs \`87fda4e7\`` | `... \`f9710a4a\` / \`f9710a4a\`` |

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 17/178/3, gate **3955/3955**, **3955/3952**, 3942/3942, 3965/3965,
  report-check 37/388, 37/396, 37/400, sổ 215 = 82 mở/114 đóng… — **đều giữ nguyên**, kể cả
  trong cùng dòng với HEAD vừa sửa. `ROADMAP.md:15` (`HEAD \`ba2d3e4f\`` trong link journal) là
  tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.
- `git diff --stat`: 3 tệp, 3 insertions / 3 deletions — chỉ đúng 3 hash trên.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st355d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 520 hàng QUEUE | `st355d-report-check.log` | `b220ccefc7629a35ac1f033fab47cf0e3e80bc09a2b3c3c8824e931dafe383ac` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st355d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Log tại `/home/ps/vislogs/st355d-*.log`. Đĩa đầu/cuối **15 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`.
Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây).
Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài `f9710a4a`
nên merge/cherry-pick vào `main` không xung đột.
