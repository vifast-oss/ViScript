<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-366d — đính chính HEAD hiện hành stale → `10a7f651` (docs-only)

- **Nhánh** `plan/st366d`, worktree `/home/ps/viswt/st366d`. Nền đề bài `main 10a7f651`
  (`[ST-00] QUEUE: them 4 hang ST-366a..d (VD-393)`); HEAD checkout ban đầu là `24c28ece`
  (`[ST-00] VD-392: chot Song 54 (dong #9 FIX THẬT, so 6/189, baseline 3971) + VD-393 mo Song 55`)
  — **1 commit trước** nền đề bài. `10a7f651` là con trực tiếp của `24c28ece` và chỉ đổi
  `agent/QUEUE.md` (4 dòng thêm, các hàng `ST-366a..d`), **không** đụng 3 tệp docs ở đây.
  Đã **đưa con trỏ nhánh lên đúng nền đề bài `10a7f651`** qua `git merge --ff-only`
  (nhánh không có commit riêng, cây sạch ⇒ fast-forward thuần; **không** tạo merge commit,
  **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng chạy
  tại HEAD `10a7f651`.
- **Lane**: journal này + 3 log (`/home/ps/vislogs/st366d-{rules,report,diffcheck}.log`).
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`/sổ, **không** đụng QUEUE/DECISIONS/SPEC, **không** tự đóng nợ
  (#9/#23/#57/#99 giữ nguyên trạng thái), **không** chạy cargo/gate/vis-diff (VD-289).

## 1. Kiểm tra — HEAD stale

`grep 'HEAD hiện hành'` trên 3 tệp cho thấy cả 3 ghi `code \`555ec528\` / docs \`555ec528\``
(stale — HEAD merge cuối Sóng 53 trước VD-392/VD-393). Không có lần nào ghi `24c28ece` hay
`10a7f651` làm "HEAD hiện hành" trong 3 tệp. Mỗi tệp đúng **1** dòng "HEAD hiện hành" chứa hash
(2 hash code/docs trên cùng 1 dòng):

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`555ec528\` / docs \`555ec528\`` | `... \`10a7f651\` / \`10a7f651\`` |
| `agent/STATE.md` | 32 | `HEAD hiện hành: code \`555ec528\` / docs \`555ec528\`` | `... \`10a7f651\` / \`10a7f651\`` |
| `agent/ROADMAP.md` | 12 | `HEAD hiện hành code \`555ec528\` / docs \`555ec528\`` | `... \`10a7f651\` / \`10a7f651\`` |

`git diff --stat`: 3 tệp, **3 insertions / 3 deletions** — chỉ đúng 6 hash trên (2 hash/tệp),
không đụng dòng nào khác. `grep 555ec528` trên 3 tệp sau sửa: **0** kết quả.

## 2. Giữ nguyên (VD-142 / đề bài cấm sửa)

- **Số liệu lịch sử**: 6/189/3, gate **3965/3965** (lịch sử), **3969/3969** (baseline cũ),
  **3971/3971** (baseline MỚI hiện hành), **3955/3955**, **3955/3952**, 3942/3942,
  report-check 37/388, 37/396, 37/400, **37/564**, sổ **215 = 82 mở / 114 đóng / 16 VS3 /
  2 không làm / 1 điều hướng** (và **8/187** hiện hành) — **đều giữ nguyên**, kể cả trong cùng
  dòng với HEAD vừa sửa. Các hash lịch sử (`ba2d3e4f`, `0dc9207a`, `12cf227c`, `304cb610`,
  `555ec528` ở journal/DECISIONS, …) và link journal `VD-392`/`VD-307` trong 3 tệp là tham chiếu
  lịch sử, **không** phải "HEAD hiện hành" ⇒ **không** đổi.
- **Nợ đang mở** #9/#23/#57/#99: **không** tự đóng, **không** đổi sổ.
- Văn bản hàng `ST-366d` trong `QUEUE.md:2437` ghi "HEAD hiện hành `24c28ece`" (mô tả trạng thái
  tại VD-392, khi hàng được tạo) — **không** sửa: đề bài chỉ cho đính chính HEAD trong 3 tệp
  docs, **không** đụng `QUEUE.md`.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (rc 0; tự chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0) | `st366d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** — 37 báo cáo / 564 hàng QUEUE | `st366d-report.log` | `0183228f1e51a720dc663d151b131d227c8466afcb0dfbb9dc0e540aff4a5f29` |
| `git diff --check` | **sạch** (rc 0, log rỗng 0 byte) | `st366d-diffcheck.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Đĩa đầu **7,9 G** / cuối **7,0 G** (> ngưỡng dừng 5 G; `df -h /home/ps`).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`,
không cargo. Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Commit này chỉ docs-only (3 HEAD hiện hành + journal), nằm thẳng trên nền đề bài
`10a7f651` nên merge/cherry-pick vào `main` không xung đột.
