<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-353d — vệ sinh HEAD hiện hành stale: `c2e62b26` → `3eaf8343` (docs-only)

- **Nhánh** `plan/st353d`, worktree `/home/ps/viswt/st353d`. Checkout ban đầu tại
  `542323da` (`[ST-00] VD-366: chot Song 41 (dong #103/#105/#106, so 19/176) + VD-367 mo Song 42`),
  là **cha trực tiếp** của nền `main` hiện hành `3eaf8343` =
  `[ST-00] QUEUE: them 4 hang ST-353a..d (VD-367)`. Cây sạch (0 commit riêng) ⇒
  nhánh đã được đưa lên đúng nền đề bài bằng `git rebase main` (ff thuần túy;
  `3eaf8343` **không** đổi 3 tệp mục tiêu, chỉ `agent/QUEUE.md` ⇒ diff áp sạch,
  không merge commit). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st353d-rules.log`,
  `/home/ps/vislogs/st353d-report-check.log`, `/home/ps/vislogs/st353d-diff-check.log`.
  Đĩa đầu **12 G** → cuối **16 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `3eaf8343` (sau VD-366 `542323da`). Cả `c2e62b26` lẫn
`542323da` được kiểm: `542323da` **không** xuất hiện trong 3 tệp; chỉ `c2e62b26`
(mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng "HEAD hiện hành"
(mỗi dòng 2 token: code + docs). Sau sửa, `grep -o 'c2e62b26\|542323da'` trên
cả 3 tệp = **0** và `grep -o 3eaf8343` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `VD-142`: `19/176`, `3965/3965`,
`3955/3955`, `3955/3952`, `3942/3942`, `82/114`, `37 báo cáo / 396 hàng QUEUE`,
`37/400`, `400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`,
`304cb610`, … trong 3 tệp cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`c2e62b26\` / docs \`c2e62b26\`` | `code \`3eaf8343\` / docs \`3eaf8343\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `19/176`, `3955/3955`,
`3955/3952`, `3942/3942`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 19 mở / 176 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st353d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 512 hàng QUEUE phủ đủ)` (exit **0**) | `st353d-report-check.log` | `c2904bef4342f9deb7011f4acd6c383d1ed61358eacddce7c295e5d10b06607e` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st353d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **512** hàng QUEUE = 508 tại nền `999f1db8` + 4 hàng
`ST-353a..d` của `3eaf8343` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/512**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `3eaf8343`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
