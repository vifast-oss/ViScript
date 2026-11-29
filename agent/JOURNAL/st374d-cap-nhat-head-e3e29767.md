<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-374d — đính chính HEAD hiện hành stale → `e3e29767` (docs-only)

- **Nhánh** `plan/st374d`, worktree `/home/ps/viswt/st374d`. Nền đề bài `main e3e29767`
  (`[ST-00] QUEUE: them 4 hàng ST-374a..d (VD-410)`, sau VD-409 `cf45daf6`/`efce0433`); HEAD
  checkout ban đầu là `efce0433` — **1 commit trước** nền đề bài. `e3e29767` **chỉ** đổi
  `agent/QUEUE.md` (4 hàng `ST-374a..d`), **không** đụng 3 tệp docs ở đây. Đã **đưa con trỏ
  nhánh lên đúng nền đề bài `e3e29767`** (stash 3 sửa docs → `git rebase e3e29767` fast-forward
  → `git stash pop`; nhánh chưa có commit riêng; **không** tạo merge commit, **không** đụng repo
  chính `/home/ps/ViScript`, **không** merge vào `main`, **không** push/tag). Mọi cổng chạy tại
  HEAD `e3e29767` ⇒ `report-check` thấy đúng **596** hàng QUEUE.
- **Lane**: docs-only, disjoint với `ST-374a/b/c`. **0** dòng mã sản phẩm, **0** test, **0** dep,
  **0** tệp `.rs` cấp 1 mới, **không** đụng `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC,
  **không** tự đóng nợ, **không** chạy cargo/gate/vis-diff (VD-289/VD-290). 3 log tại
  `/home/ps/vislogs/st374d-{rules,report-check,diff-check}.log`.

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`cf45daf6\` / docs \`cf45daf6\``
(stale — thiết lập bởi `efce0433`, sau VD-409). Không có lần nào ghi `e3e29767` làm "HEAD hiện
hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash (2 hash code/docs trên
cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`cf45daf6\` / docs \`cf45daf6\`` | `... \`e3e29767\` / \`e3e29767\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`cf45daf6\` / docs \`cf45daf6\`` | `... \`e3e29767\` / \`e3e29767\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`cf45daf6\` / docs \`cf45daf6\`` | `... \`e3e29767\` / \`e3e29767\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep cf45daf6` trên 3 tệp sau sửa: **0** kết quả; `grep e3e29767`:
**1** kết quả/tệp (đều nằm trên dòng "HEAD hiện hành"). Baseline **3973/3973** giữ nguyên
(không xuất hiện trong 3 tệp này).

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 (**0/195**, **16 VS3**, **3**), gate **3965/3969/3971** (mốc lịch
  sử), baseline **3973/3973**, **3955/3955**, **3955/3952**, **3942/3942**; report-check
  37/388, 37/396, 37/400, 37/592 (mốc cũ) — **đều giữ nguyên**, kể cả trong cùng dòng với HEAD
  vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `0e36a563`, `304cb610`,
  `514d382a`, `cf45daf6`, `efce0433`, …) và link journal `VD-409`/`VD-307` trong 3 tệp là
  tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở**: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-374a..d` từ nền `e3e29767`): **không** sửa thêm; đề bài
  chỉ cho đính chính HEAD trong 3 tệp docs.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st374d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 596 hàng QUEUE phủ đủ | `st374d-report-check.log` | `ca0a742ea632e49f617d36049bb2095efa313fcf03706c24e8114993ec945517` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st374d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **12 G** / cuối **11 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`, không
cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở
đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`e3e29767` nên merge/cherry-pick vào `main` không xung đột.
