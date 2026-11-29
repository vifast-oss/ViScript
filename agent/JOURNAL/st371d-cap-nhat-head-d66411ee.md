<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-371d — đính chính HEAD hiện hành stale → `d66411ee` (docs-only)

- **Nhánh** `plan/st371d`, worktree `/home/ps/viswt/st371d`. Nền đề bài `main d66411ee`
  (`[ST-00] QUEUE: them 4 hang ST-371a..d (VD-404)`, sau VD-403 `a202fc2d` + periodic
  `ba2c6371`); HEAD checkout ban đầu là `ba2c6371` — **1 commit trước** nền đề bài.
  `d66411ee` là con trực tiếp của `ba2c6371` và **chỉ** đổi `agent/QUEUE.md` (4 hàng
  `ST-371a..d`), **không** đụng 3 tệp docs ở đây. Đã **đưa con trỏ nhánh lên đúng nền đề bài
  `d66411ee`** (`git reset --hard d66411ee`, nhánh chưa có commit riêng; **không** tạo merge
  commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng
  chạy tại HEAD `d66411ee`.
- **Lane**: 3 tệp docs + journal này + 3 log (`/home/ps/vislogs/st371d-{rules,report-check,diff-check}.log`),
  **disjoint** với ST-371a/b/c. **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs`
  cấp 1 mới, **không** đụng `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự
  đóng nợ, **không** chạy cargo/gate/vis-diff (VD-289/VD-290).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`d07b1b63\` / docs \`d07b1b63\``
(stale — thiết lập bởi VD-403 `a202fc2d`, trước nền đề bài `d66411ee`). Không có lần nào ghi
`d66411ee` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa
hash (2 hash code/docs trên cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`d07b1b63\` / docs \`d07b1b63\`` | `... \`d66411ee\` / \`d66411ee\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`d07b1b63\` / docs \`d07b1b63\`` | `... \`d66411ee\` / \`d66411ee\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`d07b1b63\` / docs \`d07b1b63\`` | `... \`d66411ee\` / \`d66411ee\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep d07b1b63` trên 3 tệp sau sửa: **0** kết quả. Baseline
**3973/3971** giữ nguyên (không xuất hiện trong 3 tệp này).

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 **0/195/3**; gate **3965/3969/3971** (mốc lịch sử),
  **3973/3971** (baseline hiện hành), **3955/3955**, **3955/3952**, **3942/3942**;
  report-check 37/388, 37/396, 37/400, 37/580 (mốc cũ) — **đều giữ nguyên**, kể cả trong
  cùng dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`,
  `0e36a563`, `304cb610`, `d07b1b63` ở journal/DECISIONS/SO-NO, …) và link journal
  `VD-403`/`VD-307` trong 3 tệp là tham chiếu lịch sử, **không** phải "HEAD hiện hành"
  ⇒ **không** đổi.
- **Nợ đang mở**: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-371a..d` từ nền `d66411ee`): **không** sửa thêm;
  đề bài chỉ cho đính chính HEAD trong 3 tệp docs. Hàng `ST-371d` ghi "HEAD hiện hành
  `ba2c6371`" tại thời điểm VD-404 viết, nhưng đề bài chốt nền hiện hành là `d66411ee`
  ⇒ ưu tiên đề bài.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st371d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 584 hàng QUEUE phủ đủ | `st371d-report-check.log` | `6dbeb6d294830b47e6339aae3bb886a0de611d2d69932966cc4572810070e589` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st371d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **12 G** / cuối **12 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`d66411ee` nên merge/cherry-pick vào `main` không xung đột.
