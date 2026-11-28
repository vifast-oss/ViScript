<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-360d — đính chính HEAD hiện hành stale → `1bdecfc4` (docs-only)

- **Nhánh** `plan/st360d`, worktree `/home/ps/viswt/st360d`. Nền đề bài `main 1bdecfc4`
  (`[ST-00] QUEUE: them 4 hang ST-360a..d (VD-381)`); HEAD checkout ban đầu là `e7858891`
  (`[ST-00] VD-380: chot Song 48 (dong #154, #9 giu mo, so 8/187) + VD-381 mo Song 49`)
  — **1 commit trước** nền đề bài. `1bdecfc4` là con trực tiếp của `e7858891` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-360a..d`), **không** đụng 3 tệp docs ở đây
  (`git diff main -- <3 tệp>` sạch trước khi sửa). Đã **fast-forward con trỏ nhánh** trong
  worktree lên đúng nền đề bài (`git merge --ff-only 1bdecfc4`; nhánh không có commit riêng
  ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không** merge vào
  `main`, **không** push/tag). Mọi cổng chạy tại HEAD `1bdecfc4`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st360d-{rules,report-check,diff-check}-20261128T221054Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`f585c8e1\` / docs \`f585c8e1\``
(stale, mốc chốt `VD-380`). Không có lần nào ghi `e7858891` hay `1bdecfc4` trong 3 tệp.
Mỗi tệp đúng **2** hash, đều nằm trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f585c8e1\` / docs \`f585c8e1\`` | `... \`1bdecfc4\` / \`1bdecfc4\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`f585c8e1\` / docs \`f585c8e1\`` | `... \`1bdecfc4\` / \`1bdecfc4\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`f585c8e1\` / docs \`f585c8e1\`` | `... \`1bdecfc4\` / \`1bdecfc4\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 8/187/3, gate **3965/3965**, **3955/3955**, **3955/3952**,
  3942/3942, report-check 37/388, 37/396, 37/400, sổ **215 = 8 mở / 187 đóng / 16 VS3 /
  2 không làm / 1 điều hướng** — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD vừa sửa.
  Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`, …) và link journal
  `VD-380` trong `ROADMAP.md:15` là tham chiếu lịch sử, **không** phải "HEAD hiện hành"
  ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st360d-rules-20261128T221054Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 540 hàng QUEUE | `st360d-report-check-20261128T221054Z.log` | `490398c0710caecb55ce0870ceee0356319c73e8024c1719764558ef88d3e273` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st360d-diff-check-20261128T221054Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **14 G** / cuối **14 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`1bdecfc4` nên merge/cherry-pick vào `main` không xung đột.
