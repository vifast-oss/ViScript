<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-358d — đính chính HEAD hiện hành stale → `0027b0a1` (docs-only)

- **Nhánh** `plan/st358d`, worktree `/home/ps/viswt/st358d`. Đề bài ghi nền `main 0027b0a1`
  (`[ST-00] QUEUE: them 4 hang ST-358a..d (VD-377)`); HEAD checkout ban đầu là `f1411e3a`
  (`[ST-00] VD-376: chot Song 46 (dong #100/#102, #23 giu mo, so 11/184) + VD-377 mo Song 47`)
  — **1 commit trước** nền đề bài. `0027b0a1` là con trực tiếp của `f1411e3a` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm), **không** đụng 3 tệp docs ở đây. Đã **fast-forward con trỏ
  nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only 0027b0a1`; nhánh không có
  commit riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không**
  merge vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `0027b0a1`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st358d-{rules,report-check,diff-check}-20261128T213701Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/spect, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`3334304f\` / docs \`3334304f\``
(stale). Không có lần nào ghi `f1411e3a` hay `0027b0a1`. Mỗi tệp đúng **2** hash, đều nằm
trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`3334304f\` / docs \`3334304f\`` | `... \`0027b0a1\` / \`0027b0a1\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`3334304f\` / docs \`3334304f\`` | `... \`0027b0a1\` / \`0027b0a1\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`3334304f\` / docs \`3334304f\`` | `... \`0027b0a1\` / \`0027b0a1\`` |

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 11/184/3, gate **3965/3965** (chỉ xuất hiện trong QUEUE, không đụng),
  **3955/3955**, **3955/3952**, 3942/3942, report-check 37/388, 37/396, 37/400, sổ
  215 = 82 mở/114 đóng… — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD vừa sửa.
  `ROADMAP.md:15` (`HEAD \`ba2d3e4f\`` trong link journal) là tham chiếu lịch sử, **không**
  phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.
- `git diff --stat`: 3 tệp, 3 insertions / 3 deletions — chỉ đúng 6 hash trên (2 hash/tệp).

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st358d-rules-20261128T213701Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 532 hàng QUEUE | `st358d-report-check-20261128T213701Z.log` | `8a3eda706721d00ed608a48f832cc6af175edb497dec501ff60a96d1cd6b90d9` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st358d-diff-check-20261128T213701Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **14 G** / cuối **14 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`.
Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây).
Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài `0027b0a1`
nên merge/cherry-pick vào `main` không xung đột.
