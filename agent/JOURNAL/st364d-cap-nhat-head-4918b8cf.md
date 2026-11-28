<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-364d — đính chính HEAD hiện hành stale → `4918b8cf` (docs-only)

- **Nhánh** `plan/st364d`, worktree `/home/ps/viswt/st364d`. Nền đề bài `main 4918b8cf`
  (`[ST-00] QUEUE: them 4 hang ST-364a..d (VD-389, fix #66)`); HEAD checkout ban đầu là
  `f48930ce` (`[ST-00] VD-388: chot Song 52 (khong dong no, so 8/187) + VD-389 tai tro fix #66`)
  — **1 commit trước** nền đề bài. `4918b8cf` là con trực tiếp của `f48930ce` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-364a..d`), **không** đụng 3 tệp docs ở đây.
  Đã **đưa con trỏ nhánh lên đúng nền đề bài `4918b8cf`** (nhánh không có commit riêng ⇒
  fast-forward thuần qua `git merge --ff-only`; **không** tạo merge commit, **không** đụng
  repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `4918b8cf`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st364d-{rules,report-check,diff-check}-20261128T232358Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`b6e4a71c\` / docs \`b6e4a71c\``
(stale — HEAD merge cuối Sóng 52 trước VD-388/VD-389). Không có lần nào ghi `f48930ce` hay
`4918b8cf` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash:

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`b6e4a71c\` / docs \`b6e4a71c\`` | `... \`4918b8cf\` / \`4918b8cf\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`b6e4a71c\` / docs \`b6e4a71c\`` | `... \`4918b8cf\` / \`4918b8cf\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`b6e4a71c\` / docs \`b6e4a71c\`` | `... \`4918b8cf\` / \`4918b8cf\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 8/187/3, gate **3965/3965**, **3955/3955**, **3955/3952**,
  3942/3942, report-check 37/388, 37/396, 37/400, **37/556**, sổ **215 = 8 mở / 187 đóng /
  16 VS3 / 2 không làm / 1 điều hướng** — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD
  vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`, `b6e4a71c` ở
  `DECISIONS.md`/`DECISIONS-INDEX.md`/journal `VD-388`, …) và link journal `VD-388` trong
  `ROADMAP.md:15` là tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st364d-rules-20261128T232358Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 556 hàng QUEUE | `st364d-report-check-20261128T232358Z.log` | `bd3a443a6a7a2806ad62d23d10cc8a74442a396deba0c759ab3c7ea621856e45` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st364d-diff-check-20261128T232358Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **12 G** / cuối **11 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`4918b8cf` nên merge/cherry-pick vào `main` không xung đột.
