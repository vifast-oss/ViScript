<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-354d — vệ sinh HEAD hiện hành stale: `7dc282d3` → `eb6fe82a` (docs-only)

- **Nhánh** `plan/st354d`, worktree `/home/ps/viswt/st354d`. Checkout ban đầu tại
  `c06b51d8` (`[ST-00] VD-368: chot Song 42 (dong #107, #99 giu mo, so 18/177) + VD-369 mo Song 43`),
  là **cha trực tiếp** của nền `main` hiện hành `eb6fe82a` =
  `[ST-00] QUEUE: them 4 hang ST-354a..d (VD-369)`. Cây sạch (0 commit riêng) ⇒
  nhánh đã được đưa lên đúng nền đề bài bằng `git rebase main` (ff thuần túy;
  `eb6fe82a` **không** đổi 3 tệp mục tiêu, chỉ `agent/QUEUE.md` +4 hàng ⇒ diff áp
  sạch, không merge commit). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (`#9`/`#23`/`#57`/`#99` giữ nguyên trạng thái mở theo lệnh),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st354d-rules.log`,
  `/home/ps/vislogs/st354d-report-check.log`, `/home/ps/vislogs/st354d-diff-check.log`.
  Đĩa đầu **16 G** → cuối **16 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `eb6fe82a` (sau VD-368 `c06b51d8`). Cả `7dc282d3` lẫn
`c06b51d8` được kiểm: `c06b51d8` **không** xuất hiện trong 3 tệp; chỉ `7dc282d3`
(mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng "HEAD hiện hành"
(mỗi dòng 2 token: code + docs). Sau sửa, `grep` của `7dc282d3|c06b51d8` trên
cả 3 tệp = **0** và `grep -o eb6fe82a` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `VD-142`: `18/177`, `3965/3965`,
`3955/3955`, `3955/3952`, `3942/3942`, `82/114`, `37 báo cáo / 396 hàng QUEUE`,
`37/400`, `400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`,
`304cb610`, … trong 3 tệp cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`7dc282d3\` / docs \`7dc282d3\`` | `code \`eb6fe82a\` / docs \`eb6fe82a\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `18/177`, `3955/3955`,
`3955/3952`, `3942/3942`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 18 mở / 177 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57`/`#99` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st354d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 516 hàng QUEUE phủ đủ)` (exit **0**) | `st354d-report-check.log` | `0b48cb077d020f01fd8c4bbe386535df519593eb1b686865fb49f3b59290deb6` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st354d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **516** hàng QUEUE = 512 tại nền `c06b51d8` + 4 hàng
`ST-354a..d` của `eb6fe82a` (khớp nền hiện hành sau rebase). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/516**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`/`#99`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `eb6fe82a`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
