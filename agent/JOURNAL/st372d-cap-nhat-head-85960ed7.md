<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-372d — đính chính HEAD hiện hành stale → `85960ed7` (docs-only)

- **Nhánh** `plan/st372d`, worktree `/home/ps/viswt/st372d`. Nền đề bài `main 85960ed7`
  (`[ST-00] QUEUE: them 4 hang ST-372a..d (VD-406)`, con trực tiếp của VD-405 `b6bb7562`);
  HEAD checkout ban đầu là `b6bb7562` — **1 commit trước** nền đề bài. `85960ed7` **chỉ** đổi
  `agent/QUEUE.md` (4 hàng `ST-372a..d`), **không** đụng 3 tệp docs ở đây. Đã **đưa con trỏ
  nhánh lên đúng nền đề bài `85960ed7`** (`git reset --hard 85960ed7`, nhánh chưa có commit
  riêng; **không** tạo merge commit, **không** đụng repo chính, **không** merge vào `main`,
  **không** push/tag). Mọi cổng chạy tại HEAD `85960ed7` ⇒ `report-check` thấy đúng **588** hàng
  QUEUE (ở `b6bb7562` chỉ thấy 584).
- **Lane**: 3 tệp docs + journal này + 3 log (`/home/ps/vislogs/st372d-{rules,report-check,diff-check}.log`),
  **disjoint** với ST-372a/b/c. **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs`
  cấp 1 mới, **không** đụng `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự
  đóng nợ, **không** chạy cargo/gate/vis-diff (VD-289/VD-290).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`5497929a\` / docs \`5497929a\``
(stale — thiết lập bởi VD-405 `b6bb7562`, trước nền đề bài `85960ed7`). Không có lần nào ghi
`85960ed7` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa
hash (2 hash code/docs trên cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`5497929a\` / docs \`5497929a\`` | `... \`85960ed7\` / \`85960ed7\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`5497929a\` / docs \`5497929a\`` | `... \`85960ed7\` / \`85960ed7\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`5497929a\` / docs \`5497929a\`` | `... \`85960ed7\` / \`85960ed7\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep 5497929a` trên 3 tệp sau sửa: **0** kết quả. Baseline
**3973/3971** giữ nguyên (không xuất hiện trong 3 tệp này).

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 (**0/195**, **16 VS3**), gate **3965/3969/3971** (mốc lịch sử),
  **3973/3971** (baseline hiện hành), **3955/3955**, **3955/3952**, **3942/3942**;
  report-check 37/388, 37/396, 37/400, 37/584 (mốc cũ) — **đều giữ nguyên**, kể cả trong
  cùng dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`,
  `0e36a563`, `304cb610`, `5497929a`, …) và link journal `VD-405`/`VD-307` trong 3 tệp là
  tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở**: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-372a..d` từ nền `85960ed7`): **không** sửa thêm;
  đề bài chỉ cho đính chính HEAD trong 3 tệp docs. Hàng `ST-372d` ghi "HEAD hiện hành
  `b6bb7562`" tại thời điểm VD-406 viết (trước khi `85960ed7` tồn tại), nhưng đề bài chốt
  nền hiện hành là `85960ed7` ⇒ ưu tiên đề bài.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st372d-rules.log` | `82bce0e99a8e1df542dd49e921923e8c3328941c26f23f6bf5ca3a4f7d9151f4` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 588 hàng QUEUE phủ đủ | `st372d-report-check.log` | `7d157aa67f2ef71d9219a9ca71eeb7cb3ceb1b63ecf831d86bfa33fa25d41609` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st372d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **12 G** / cuối **8,3 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`85960ed7` nên merge/cherry-pick vào `main` không xung đột.
