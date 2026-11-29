<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-367d — đính chính HEAD hiện hành stale → `fa6a694d` (docs-only)

- **Nhánh** `plan/st367d`, worktree `/home/ps/viswt/st367d`. Nền đề bài `main fa6a694d`
  (`[ST-00] VD-396: refine Song 56 (fix #99 that) + QUEUE ST-367a..d`); HEAD checkout ban đầu là
  `12a6904d` (`[ST-00] VD-394: chot Song 55 (khong dong no, so 6/189) + VD-395 mo Song 56`)
  — **1 commit trước** nền đề bài. `fa6a694d` là con trực tiếp của `12a6904d` và chỉ đổi
  `agent/DECISIONS-INDEX.md`, `agent/DECISIONS.md`, `agent/QUEUE.md` (4 hàng `ST-367a..d`),
  **không** đụng 3 tệp docs ở đây. Đã **đưa con trỏ nhánh lên đúng nền đề bài `fa6a694d`** qua
  `git merge --ff-only` (nhánh không có commit riêng, fast-forward thuần; **không** tạo merge
  commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng
  chạy tại HEAD `fa6a694d`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st367d-{rules,report-check,diff-check}.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự đóng nợ
  (#23/#57/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`f32daa0e\` / docs \`f32daa0e\``
(stale — HEAD merge cuối trước VD-394/VD-396). Không có lần nào ghi `fa6a694d` làm "HEAD hiện
hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash (2 hash code/docs trên
cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f32daa0e\` / docs \`f32daa0e\`` | `... \`fa6a694d\` / \`fa6a694d\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`f32daa0e\` / docs \`f32daa0e\`` | `... \`fa6a694d\` / \`fa6a694d\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`f32daa0e\` / docs \`f32daa0e\`` | `... \`fa6a694d\` / \`fa6a694d\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep f32daa0e` trên 3 tệp sau sửa: **0** kết quả; `grep fa6a694d`:
**3** dòng (1/tệp). Baseline **3971/3971** giữ nguyên.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 6/189/3, gate **3965/3965** (lịch sử), **3969/3969** (baseline cũ),
  **3971/3971** (baseline MỚI hiện hành), **3955/3955**, **3955/3952**, 3942/3942,
  report-check 37/388, 37/396, 37/400, **37/568**, sổ **215 = 82 mở / 114 đóng / 16 VS3 /
  2 không làm / 1 điều hướng** (và **8/187** hiện hành) — **đều giữ nguyên**, kể cả trong cùng
  dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`,
  `f32daa0e` ở journal/DECISIONS, …) và link journal `VD-394`/`VD-307` trong 3 tệp là tham chiếu
  lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #23/#57/#99: **không** tự đóng, **không** đổi sổ.
- Văn bản hàng `ST-367d` trong `QUEUE.md` (nếu có ghi HEAD) — **không** sửa: đề bài chỉ cho
  đính chính HEAD trong 3 tệp docs, **không** đụng `QUEUE.md`.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st367d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 568 hàng QUEUE | `st367d-report-check.log` | `145ce2149b2f895d6e45b473327723120c4573c225960a503d5fd3c0377b6cdf` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st367d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **9,8 G** / cuối **9,7 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`fa6a694d` nên merge/cherry-pick vào `main` không xung đột.
