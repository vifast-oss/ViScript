<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-359d — đính chính HEAD hiện hành stale → `aeaedfa3` (docs-only)

- **Nhánh** `plan/st359d`, worktree `/home/ps/viswt/st359d`. Đề bài ghi nền `main aeaedfa3`
  (`[ST-00] QUEUE: them 4 hang ST-359a..d (VD-379)`); HEAD checkout ban đầu là `57a1e312`
  (`[ST-00] VD-378: chot Song 47 (dong #101/#77, so 9/186) + VD-379 mo Song 48`)
  — **1 commit trước** nền đề bài. `aeaedfa3` là con trực tiếp của `57a1e312` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-359a..d`), **không** đụng 3 tệp docs ở đây
  (`git diff main -- <3 tệp>` sạch trước khi sửa). Đã **fast-forward con trỏ nhánh** trong
  worktree lên đúng nền đề bài (`git merge --ff-only aeaedfa3`; nhánh không có commit riêng
  ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không** merge vào
  `main`, **không** push/tag). Mọi cổng chạy tại HEAD `aeaedfa3`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st359d-{rules,report-check,diff-check}-20261128T215517Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`5e93be79\` / docs \`5e93be79\``
(stale). Không có lần nào ghi `57a1e312` trong 3 tệp. Mỗi tệp đúng **2** hash, đều nằm
trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`5e93be79\` / docs \`5e93be79\`` | `... \`aeaedfa3\` / \`aeaedfa3\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`5e93be79\` / docs \`5e93be79\`` | `... \`aeaedfa3\` / \`aeaedfa3\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`5e93be79\` / docs \`5e93be79\`` | `... \`aeaedfa3\` / \`aeaedfa3\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 9/186/3, gate **3965/3965**, **3955/3955**, **3955/3952**,
  3942/3942, report-check 37/388, 37/396, 37/400, sổ **215 = 9 mở / 186 đóng / 16 VS3 /
  2 không làm / 1 điều hướng** — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD vừa sửa.
  Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`, …) và link journal
  `VD-378` trong `ROADMAP.md:15` là tham chiếu lịch sử, **không** phải "HEAD hiện hành"
  ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st359d-rules-20261128T215517Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 536 hàng QUEUE | `st359d-report-check-20261128T215517Z.log` | `ca5799e9875b8fcbd8b6a1a4e794cc560b409844701a286a4e07857ba152503c` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st359d-diff-check-20261128T215517Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **14 G** / cuối **14 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`aeaedfa3` nên merge/cherry-pick vào `main` không xung đột.
