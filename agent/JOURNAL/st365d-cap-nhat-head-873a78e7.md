<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-365d — đính chính HEAD hiện hành stale → `873a78e7` (docs-only)

- **Nhánh** `plan/st365d`, worktree `/home/ps/viswt/st365d`. Nền đề bài `main 873a78e7`
  (`[ST-00] QUEUE: them 4 hang ST-365a..d (VD-391)`); HEAD checkout ban đầu là `572bacd2`
  (`[ST-00] VD-390: chot Song 53 (dong #66 FIX THẬT, so 7/188, baseline 3969) + VD-391 mo Song 54`)
  — **1 commit trước** nền đề bài. `873a78e7` là con trực tiếp của `572bacd2` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-365a..d`), **không** đụng 3 tệp docs ở đây.
  Đã **đưa con trỏ nhánh lên đúng nền đề bài `873a78e7`** qua `git reset --hard` (nhánh không
  có commit riêng, cây sạch ⇒ fast-forward thuần; **không** tạo merge commit, **không** đụng
  repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `873a78e7`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st365d-{rules,report,diffcheck}.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`6450bb33\` / docs \`6450bb33\``
(stale — HEAD merge cuối Sóng 53 trước VD-390/VD-391). Không có lần nào ghi `572bacd2` hay
`873a78e7` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash:

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`6450bb33\` / docs \`6450bb33\`` | `... \`873a78e7\` / \`873a78e7\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`6450bb33\` / docs \`6450bb33\`` | `... \`873a78e7\` / \`873a78e7\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`6450bb33\` / docs \`6450bb33\`` | `... \`873a78e7\` / \`873a78e7\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep 6450bb33` trên 3 tệp sau sửa: **0** kết quả.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 7/188/3, gate **3965/3965** (lịch sử), **3969/3969** (baseline hiện hành),
  **3955/3955**, **3955/3952**, 3942/3942, report-check 37/388, 37/396, 37/400, **37/556**,
  sổ **215 = 8 mở / 187 đóng / 16 VS3 / 2 không làm / 1 điều hướng** — **đều giữ nguyên**, kể cả
  trong cùng dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`,
  `304cb610`, `6450bb33` ở journal/DECISIONS, …) và link journal `VD-390` trong 3 tệp là tham
  chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#99: **không** tự đóng, **không** đổi sổ.
- Văn bản hàng `ST-365d` trong `QUEUE.md` ghi "HEAD hiện hành `572bacd2`" (mô tả trạng thái tại
  VD-390, khi hàng được tạo) — **không** sửa: đề bài chỉ cho đính chính HEAD trong 3 tệp docs.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st365d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 560 hàng QUEUE | `st365d-report.log` | `4cdb257517ec4f151bab20569c5314b7afc7d1f486294be2380a006a0f2e5307` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st365d-diffcheck.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **7,4 G** / cuối **12 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`873a78e7` nên merge/cherry-pick vào `main` không xung đột.
