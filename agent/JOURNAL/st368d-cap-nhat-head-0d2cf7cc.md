<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-368d — đính chính HEAD hiện hành stale → `0d2cf7cc` (docs-only)

- **Nhánh** `plan/st368d`, worktree `/home/ps/viswt/st368d`. Nền đề bài `main 0d2cf7cc`
  (`[ST-00] QUEUE: them 4 hang ST-368a..d (VD-398)`); HEAD checkout ban đầu là `60d5d028`
  (`[ST-00] VD-397: chot Song 56 ... + VD-398 mo Song 57`) — **1 commit trước** nền đề bài.
  `0d2cf7cc` là con trực tiếp của `60d5d028` và **chỉ** đổi `agent/QUEUE.md` (4 hàng
  `ST-368a..d`), **không** đụng 3 tệp docs ở đây. Đã **đưa con trỏ nhánh lên đúng nền đề bài
  `0d2cf7cc`** qua `git merge --ff-only` (nhánh không có commit riêng, fast-forward thuần;
  **không** tạo merge commit, **không** đụng repo chính, **không** merge vào `main`,
  **không** push/tag). Mọi cổng chạy tại HEAD `0d2cf7cc`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st368d-{rules,report-check,diff-check}.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự đóng nợ (#23/#57 giữ nguyên
  trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`45f91b5f\` / docs \`45f91b5f\``
(stale — HEAD merge trước VD-397/VD-398). Không có lần nào ghi `0d2cf7cc` làm "HEAD hiện
hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash (2 hash code/docs trên
cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`45f91b5f\` / docs \`45f91b5f\`` | `... \`0d2cf7cc\` / \`0d2cf7cc\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`45f91b5f\` / docs \`45f91b5f\`` | `... \`0d2cf7cc\` / \`0d2cf7cc\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`45f91b5f\` / docs \`45f91b5f\`` | `... \`0d2cf7cc\` / \`0d2cf7cc\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep 45f91b5f` trên 3 tệp sau sửa: **0** kết quả; `grep 0d2cf7cc`:
**3** dòng (1/tệp). Baseline **3973/3971** giữ nguyên.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 **5/190/3**; gate **3965/3965** (lịch sử), **3969/3969** (baseline
  cũ), **3971/3971** (baseline), **3973/3973** (baseline hiện hành), **3955/3955**,
  **3955/3952**, 3942/3942; report-check 37/388, 37/396, 37/400, 37/568, **37/572** (hiện
  hành); sổ **215 = 8 mở / 187 đóng / 16 VS3 / 2 không làm / 1 điều hướng** — **đều giữ
  nguyên**, kể cả trong cùng dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`,
  `12cf227c`, `304cb610`, `45f91b5f` ở journal/DECISIONS, …) và link journal `VD-397`/`VD-307`
  trong 3 tệp là tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #23/#57: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-368a..d` từ nền `0d2cf7cc` qua fast-forward): **không**
  sửa thêm; đề bài chỉ cho đính chính HEAD trong 3 tệp docs, **không** đụng QUEUE/DECISIONS/SPEC.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st368d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 572 hàng QUEUE phủ đủ | `st368d-report-check.log` | `b136d5bc9b7a03cb5fdbf77b82699aeaa584648ccfb170f95db8f9690b05ba11` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st368d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **7,5 G** / cuối **7,3 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`0d2cf7cc` nên merge/cherry-pick vào `main` không xung đột.
