<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-342d — vệ sinh HEAD hiện hành stale: `3e291b74` → `ea84523a` (docs-only)

- **Nhánh** `plan/st342d`, worktree `/home/ps/viswt/st342d`. Checkout ban đầu tại
  `a9770812` (`[ST-00] VD-344: chot Song 30 (dong #35/#50, so 40/155) + VD-345 mo Song 31`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `ea84523a` =
  `[ST-00] QUEUE: them 4 hang ST-342a..d (VD-345)` (`merge-base = a9770812`; `ea84523a`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). Fast-forward
  bằng `git merge --ff-only main` — **không** tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#23`/`#57` vẫn mở theo `VD-344`), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (hàng `ST-342d` tại nền `ea84523a` vẫn ghi `HEAD hiện hành` tại thời điểm
  mở task, giữ nguyên theo phạm vi docs-only 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st342d-rules-20261128T173454Z.log`,
  `/home/ps/vislogs/st342d-report-20261128T173454Z.log`,
  `/home/ps/vislogs/st342d-diffcheck-20261128T173454Z.log`.
  Đĩa đầu/cuối **17 G → 15 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `ea84523a`, là con của `a9770812` (`[ST-00] VD-344 …`, nền worktree
ban đầu) ← `3e291b74` (`[REVIEW] merge ST-341b`, HEAD lúc các tệp docs ghi nhận). Cả
`a9770812` lẫn `ea84523a` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `3e291b74`
còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`a9770812` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** (theo VD-344 / ST-341b) — đã đúng ở mốc hiện hành ⇒ **giữ nguyên,
không sửa** (các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `40/155`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`3e291b74\` / docs \`3e291b74\`` | `code \`ea84523a\` / docs \`ea84523a\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `40/155`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (giữ `#9`/`#23`/`#57` mở; `#35`/`#50` đã đóng ở `VD-344`,
không sửa lại), **không** đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st342d-rules-20261128T173454Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 468 hàng QUEUE phủ đủ)` (exit **0**) | `st342d-report-20261128T173454Z.log` | `b867a26df618f0accbddf7136ab3b202cc94301fdcfd2b2a238d710c52d6baea` |
| `git diff --check` | sạch (exit **0**) | `st342d-diffcheck-20261128T173454Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **468** (= 464 + 4 `ST-342a..d`, khớp kỳ vọng QUEUE hàng `ST-342d`
sau fast-forward nền `ea84523a`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff`
(theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/468**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Hàng `ST-342d` trong QUEUE cũng ghi `HEAD hiện hành` tại thời điểm mở
task — không thuộc phạm vi 3 tệp, giữ nguyên. Không tự đóng nợ (đặc biệt `#9`/`#23`/`#57`),
không merge/push, không tag phát hành.
