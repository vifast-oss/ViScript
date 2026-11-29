<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-378d — đính chính HEAD hiện hành stale → `f899b6a3` (docs-only)

- **Nhánh** `plan/st378d`, worktree `/home/ps/viswt/st378d`. Nền đề bài `main f899b6a3`
  (`[ST-00] QUEUE: them 4 hang ST-378a..d (VD-418)`, sau VD-417 `56ddd37a`); HEAD checkout
  ban đầu là `56ddd37a` — **1 commit trước** nền đề bài. `f899b6a3` **chỉ** đổi
  `agent/QUEUE.md` (4 hàng `ST-378a..d`, 608 → 612), **không** đụng 3 tệp docs ở đây. Đã
  **đưa con trỏ nhánh lên đúng nền đề bài `f899b6a3`** (`git reset --hard f899b6a3`, working
  tree sạch trước khi sửa; nhánh chưa có commit riêng; **không** tạo merge commit, **không**
  đụng repo chính `/home/ps/ViScript`, **không** merge vào `main`, **không** push/tag). Mọi
  cổng chạy tại HEAD `f899b6a3` ⇒ `report-check` thấy đúng **612** hàng QUEUE.
- **Lane**: docs-only, disjoint với `ST-378a/b/c`. **0** dòng mã sản phẩm, **0** test, **0** dep,
  **0** tệp `.rs` cấp 1 mới, **không** đụng `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC,
  **không** tự đóng nợ, **không** chạy cargo/gate/vis-diff (VD-289/VD-290). 3 log tại
  `/home/ps/vislogs/st378d-{rules,report-check,diff-check}.log`.

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`e343e1fa\` / docs \`e343e1fa\``
(stale — dòng "HEAD hiện hành" được thiết lập từ các vòng trước). Không có lần nào ghi
`f899b6a3` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa
hash (2 hash code/docs trên cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`e343e1fa\` / docs \`e343e1fa\`` | `... \`f899b6a3\` / \`f899b6a3\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`e343e1fa\` / docs \`e343e1fa\`` | `... \`f899b6a3\` / \`f899b6a3\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`e343e1fa\` / docs \`e343e1fa\`` | `... \`f899b6a3\` / \`f899b6a3\`` |

`git diff --stat` (trước journal): 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên
(2 hash/tệp), không đụng dòng nào khác. `grep e343e1fa` trên 3 tệp sau sửa: **0** kết quả;
`grep f899b6a3`: **1** kết quả/tệp (đều nằm trên dòng "HEAD hiện hành"). Baseline **3973/3973**
giữ nguyên (không xuất hiện trong 3 tệp này).

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: VD-142 (**0/195**, **16 VS3**, **3**), gate **3965/3969/3971** (mốc lịch
  sử), baseline **3973/3973**, **3955/3955**, **3955/3952**, **3942/3942**; report-check
  37/388, 37/396, 37/400, 37/604, 37/608 (mốc cũ) — **đều giữ nguyên**, kể cả trong cùng dòng
  với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `0e36a563`,
  `304cb610`, `8f6feec5`, `4fc9118d`, `3abe1115`, `56ddd37a`, `e343e1fa`, …) và link journal
  `VD-417`/`VD-307` trong 3 tệp là tham chiếu lịch sử, **không** phải "HEAD hiện hành" ⇒
  **không** đổi.
- **Nợ đang mở**: **không** tự đóng, **không** đổi sổ.
- `agent/QUEUE.md` (đã nhận 4 hàng `ST-378a..d` từ nền `f899b6a3`): **không** sửa thêm; đề bài
  chỉ cho đính chính HEAD trong 3 tệp docs.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st378d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 612 hàng QUEUE phủ đủ | `st378d-report-check.log` | `a0ae87ac23eaf201bfc7919e45e584c82ee5d00fb99c816807272a37aae373f9` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st378d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **13 G** / cuối **13 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`, không
cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở
đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`f899b6a3` nên merge/cherry-pick vào `main` không xung đột.
