<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-369d — đính chính HEAD hiện hành stale → `6667c2d9` (docs-only)

- **Nhánh** `plan/st369d`, worktree `/home/ps/viswt/st369d`. Nền đề bài `main 6667c2d9`
  (`[ST-00] QUEUE: them 4 hang ST-369a..d (VD-400)`, sau VD-399 `a044b1e3`); HEAD checkout
  ban đầu là `a044b1e3` — **1 commit trước** nền đề bài. `6667c2d9` là con trực tiếp của
  `a044b1e3` và **chỉ** đổi `agent/QUEUE.md` (4 hàng `ST-369a..d`), **không** đụng 3 tệp
  docs ở đây. Đã **đưa con trỏ nhánh lên đúng nền đề bài `6667c2d9`** qua
  `git merge --ff-only main` (nhánh chưa có commit riêng, fast-forward thuần; **không** tạo
  merge commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng chạy tại HEAD `6667c2d9`.
- **Lane**: 3 tệp docs + journal này + 3 log (`/home/ps/vislogs/st369d-{rules,report-check,diff-check}.log`),
  **disjoint** với ST-369a/b/c. **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs`
  cấp 1 mới, **không** đụng `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự
  đóng nợ (#31/#150/#186 giữ nguyên), **không** chạy cargo/gate/vis-diff (VD-289/VD-290).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`81709444\` / docs \`81709444\``
(stale — HEAD trước VD-399). Không có lần nào ghi `6667c2d9` làm "HEAD hiện hành" trong
3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash (2 hash code/docs trên cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`81709444\` / docs \`81709444\`` | `... \`6667c2d9\` / \`6667c2d9\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`81709444\` / docs \`81709444\`` | `... \`6667c2d9\` / \`6667c2d9\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`81709444\` / docs \`81709444\`` | `... \`6667c2d9\` / \`6667c2d9\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep 81709444` trên 3 tệp sau sửa: **0** kết quả; `grep 6667c2d9`:
**3** dòng (1/tệp). Baseline **3973/3971** giữ nguyên.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 **3/192/3**; gate **3965/3969/3971** (mốc lịch sử),
  **3973/3973** (baseline hiện hành), **3955/3955**, **3955/3952**, **3942/3942**;
  report-check 37/388, 37/396, 37/400, 37/568, 37/572 (mốc cũ) — **đều giữ nguyên**, kể
  cả trong cùng dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`,
  `12cf227c`, `0e36a563`, `304cb610`, `81709444` ở journal/DECISIONS/SO-NO, …) và link
  journal `VD-399`/`VD-307` trong 3 tệp là tham chiếu lịch sử, **không** phải "HEAD hiện
  hành" ⇒ **không** đổi.
- **Nợ đang mở** #31/#150/#186: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-369a..d` từ nền `6667c2d9` qua fast-forward): **không**
  sửa thêm; đề bài chỉ cho đính chính HEAD trong 3 tệp docs.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st369d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 576 hàng QUEUE phủ đủ | `st369d-report-check.log` | `c550dbd045e2e0d51b79f27be66e6d2a9e5e3b0ce183cc6ffd5087341c83b952` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st369d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **7,3 G** / cuối **6,1 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`6667c2d9` nên merge/cherry-pick vào `main` không xung đột.
