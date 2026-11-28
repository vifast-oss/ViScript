<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-348d — vệ sinh HEAD hiện hành stale: `8d0701a5` → `5aa4eff4` (docs-only)

- **Nhánh** `plan/st348d`, worktree `/home/ps/viswt/st348d`. Checkout ban đầu tại
  `703e2f43` (`[ST-00] VD-356: chot Song 36 (dong #80/#74, so 30/165) + VD-357 mo Song 37`),
  là **cha trực tiếp** của nền `main` hiện hành `5aa4eff4` =
  `[ST-00] QUEUE: them 4 hang ST-348a..d (VD-357)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git reset --hard 5aa4eff4`
  (tương đương fast-forward thuần túy; `5aa4eff4` chỉ thêm 4 hàng QUEUE
  `ST-348a..d`, **không** đổi 3 tệp mục tiêu nên diff vẫn áp sạch; chuyển sang
  `reset` thay vì `merge --ff-only` để tuân lệnh "KHÔNG merge"). **Không** merge
  vào `main`, **không** push, **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st348d-rules-20261128T190621Z.log`,
  `/home/ps/vislogs/st348d-report-20261128T190621Z.log`,
  `/home/ps/vislogs/st348d-diffcheck-20261128T190621Z.log`. Đĩa cuối **15 G**
  (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `5aa4eff4` (sau VD-356 `703e2f43`). Cả `703e2f43` lẫn
`8d0701a5` được kiểm: `703e2f43` **không** xuất hiện trong 3 tệp; chỉ `8d0701a5`
(`[REVIEW] merge ST-347b`/mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng
"HEAD hiện hành" (mỗi dòng 2 token: code + docs). Sau sửa, `grep -c 8d0701a5` trên
cả 3 tệp = **0** và `grep -c 5aa4eff4` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `30/165`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`, `304cb610`,
… trong 3 tệp cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`8d0701a5\` / docs \`8d0701a5\`` | `code \`5aa4eff4\` / docs \`5aa4eff4\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3955/3955`, `3955/3952`,
`3942/3942`, `30/165`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 30 mở / 165 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st348d-rules-20261128T190621Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 492 hàng QUEUE phủ đủ)` (exit **0**) | `st348d-report-20261128T190621Z.log` | `cbb2d5cd0ce7b2fc0760d2ae678ed7e29a90eed2c1b9ff5d236e785846b92b71` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st348d-diffcheck-20261128T190621Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **492** hàng QUEUE = 488 tại nền `cf6c5902` + 4 hàng
`ST-348a..d` của `5aa4eff4` (khớp nền hiện hành và kỳ vọng `37/492` ở hàng
`ST-348d`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `QUEUE.md` trên `main` (`5aa4eff4`) ghi hàng `ST-348d` với "HEAD hiện hành
  `703e2f43`" (mốc Agent 0 viết hàng trước khi tạo commit `[ST-00]` thêm 4 hàng).
  Builder **không** đụng sổ nợ theo lệnh — chỉ A0 chốt nếu cần.
- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/492**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.
