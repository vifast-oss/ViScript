<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-352d — vệ sinh HEAD hiện hành stale: `6026c99a` → `999f1db8` (docs-only)

- **Nhánh** `plan/st352d`, worktree `/home/ps/viswt/st352d`. Checkout ban đầu tại
  `b6ebdde9` (`[ST-00] VD-364: chot Song 40 (dong #94/#97, so 22/173) + VD-365 mo Song 41`),
  là **cha trực tiếp** của nền `main` hiện hành `999f1db8` =
  `[ST-00] QUEUE: them 4 hang ST-352a..d (VD-365)`. Cây sạch (0 commit riêng) ⇒
  nhánh đã được đưa lên đúng nền đề bài bằng `git rebase main` (ff thuần túy;
  `999f1db8` **không** đổi 3 tệp mục tiêu, chỉ `agent/QUEUE.md` ⇒ diff áp sạch,
  không merge commit). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st352d-rules.log`,
  `/home/ps/vislogs/st352d-report-check.log`, `/home/ps/vislogs/st352d-diff-check.log`.
  Đĩa đầu **16 G** → cuối **15 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `999f1db8` (sau VD-364 `b6ebdde9`). Cả `6026c99a` lẫn
`b6ebdde9` được kiểm: `b6ebdde9` **không** xuất hiện trong 3 tệp; chỉ `6026c99a`
(mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng "HEAD hiện hành"
(mỗi dòng 2 token: code + docs). Sau sửa, `grep -o 6026c99a` trên cả 3 tệp = **0**
và `grep -o 999f1db8` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `22/173`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`, `304cb610`, … trong 3 tệp
cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`6026c99a\` / docs \`6026c99a\`` | `code \`999f1db8\` / docs \`999f1db8\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3955/3955`, `3955/3952`,
`3942/3942`, `22/173`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 22 mở / 173 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st352d-rules.log` | `4cec4ac64e2a0d4e19d711353813467d4690e63c00714fe9cac113e071a1aa63` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 508 hàng QUEUE phủ đủ)` (exit **0**) | `st352d-report-check.log` | `b853cfe46ca8f21a21ff30206d0391e08703774635d7a1fbfe63bb7bf98e8000` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st352d-diff-check.log` | `fc81ad274059f2c11e11919bd7917d3cb983ca6112ed1485c747dd6f55350b02` |

`report-check` báo **508** hàng QUEUE = 504 tại nền `b6ebdde9` + 4 hàng
`ST-352a..d` của `999f1db8` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/508**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `999f1db8`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
