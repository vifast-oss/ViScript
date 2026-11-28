<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-351d — vệ sinh HEAD hiện hành stale: `108b2848` → `2309f031` (docs-only)

- **Nhánh** `plan/st351d`, worktree `/home/ps/viswt/st351d`. Checkout ban đầu tại
  `53811fd2` (`[ST-00] VD-362: chot Song 39 (dong #37/#69, so 24/171) + VD-363 mo Song 40`),
  là **cha trực tiếp** của nền `main` hiện hành `2309f031` =
  `[ST-00] QUEUE: them 4 hang ST-351a..d (VD-363)`. Cây sạch (0 commit riêng) ⇒
  nhánh đã được đưa lên đúng nền đề bài bằng `git reset --hard 2309f031` (ff thuần túy;
  `2309f031` **không** đổi 3 tệp mục tiêu, chỉ `agent/QUEUE.md` ⇒ diff áp sạch,
  không merge commit). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st351d-rules.log`,
  `/home/ps/vislogs/st351d-report-check.log`, `/home/ps/vislogs/st351d-diffcheck.log`.
  Đĩa đầu **16 G** → cuối **15 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `2309f031` (sau VD-362 `53811fd2`). Cả `108b2848` lẫn
`53811fd2` được kiểm: `53811fd2` **không** xuất hiện trong 3 tệp; chỉ `108b2848`
(mốc HEAD lúc các tệp docs ghi nhận, VD-362 chốt Sóng 39) còn stale tại 3 dòng
"HEAD hiện hành" (mỗi dòng 2 token: code + docs). Sau sửa, `grep -o 108b2848`
trên cả 3 tệp = **0** và `grep -o 2309f031` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `24/171`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`, `304cb610`, … trong 3 tệp
cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`108b2848\` / docs \`108b2848\`` | `code \`2309f031\` / docs \`2309f031\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3955/3955`, `3955/3952`,
`3942/3942`, `24/171`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 24 mở / 171 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st351d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 504 hàng QUEUE phủ đủ)` (exit **0**) | `st351d-report-check.log` | `cb6d2189cf590f9ff2f81bd9505501b0fb1e556030bbab9d07c1e78f1af3ac2c` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st351d-diffcheck.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **504** hàng QUEUE = 500 tại nền `53811fd2` + 4 hàng
`ST-351a..d` của `2309f031` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/504**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `2309f031`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
