<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-361d — đính chính HEAD hiện hành stale → `a5556a1a` (docs-only)

- **Nhánh** `plan/st361d`, worktree `/home/ps/viswt/st361d`. Nền đề bài `main a5556a1a`
  (`[ST-00] QUEUE: them 4 hang ST-361a..d (VD-383)`); HEAD checkout ban đầu là `8de6ea91`
  (`[ST-00] VD-382: chot Song 49 (khong dong no, so 8/187) + VD-383 mo Song 50`)
  — **1 commit trước** nền đề bài. `a5556a1a` là con trực tiếp của `8de6ea91` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-361a..d`), **không** đụng 3 tệp docs ở đây
  (`git diff main -- <3 tệp>` sạch trước khi sửa). Đã **đưa con trỏ nhánh lên đúng nền đề bài
  `a5556a1a`** (nhánh không có commit riêng ⇒ tương đương fast-forward thuần; dùng
  `git reset --hard` trên cây sạch nên không mất dữ liệu; **không** tạo merge commit,
  **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng chạy
  tại HEAD `a5556a1a`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st361d-{rules,report-check,diff-check}-20261128T222802Z.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** đụng sổ nợ/QUEUE/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#66/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`2926050c\` / docs \`2926050c\``
(stale). Không có lần nào ghi `8de6ea91` hay `a5556a1a` trong 3 tệp.
Mỗi tệp đúng **2** hash, đều nằm trên dòng "HEAD hiện hành":

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`2926050c\` / docs \`2926050c\`` | `... \`a5556a1a\` / \`a5556a1a\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`2926050c\` / docs \`2926050c\`` | `... \`a5556a1a\` / \`a5556a1a\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`2926050c\` / docs \`2926050c\`` | `... \`a5556a1a\` / \`a5556a1a\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 8/187/3, gate **3965/3965**, **3955/3955**, **3955/3952**,
  3942/3942, report-check 37/388, 37/396, 37/400, 37/544, sổ **215 = 8 mở / 187 đóng / 16 VS3 /
  2 không làm / 1 điều hướng** — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD vừa sửa.
  Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`, …) và link journal
  `VD-380`/`VD-382` trong `ROADMAP.md:15` là tham chiếu lịch sử, **không** phải "HEAD hiện hành"
  ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#66/#99: **không** tự đóng, **không** đổi sổ.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st361d-rules-20261128T222802Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 544 hàng QUEUE | `st361d-report-check-20261128T222802Z.log` | `3b4300bbcd1f11ae595071260797e43291fe55714ff0995c42a161551950078e` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st361d-diff-check-20261128T222802Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **14 G** / cuối **12 G** (> ngưỡng dừng 5 G).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`a5556a1a` nên merge/cherry-pick vào `main` không xung đột.
