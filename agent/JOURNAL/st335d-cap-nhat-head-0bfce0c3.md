<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-335d — vệ sinh HEAD hiện hành stale: `f776c89b` → `0bfce0c3` (docs-only)

- **Nhánh** `plan/st335d`, worktree `/home/ps/viswt/st335d`. Checkout ban đầu tại
  `b43a02e5` (`[ST-00] VD-330: chot Song 23 (dong #6, giu #9/#57) + VD-331 mo Song 24`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `0bfce0c3` =
  `[ST-00] QUEUE: them 4 hang ST-335a..d (VD-331)` (`merge-base = b43a02e5`; `0bfce0c3`
  chỉ thêm 4 hàng QUEUE, **không** đổi 3 tệp mục tiêu). **Không** đụng repo chính,
  **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở theo `VD-330`), **không** mở task/code lát mới, **không**
  cập nhật QUEUE.
- **Môi trường**: log `/home/ps/vislogs/st335d-rules.log`,
  `/home/ps/vislogs/st335d-report-check.log`, `/home/ps/vislogs/st335d-diff-check.log`.
  Đĩa đầu/cuối **20 G → 20 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `0bfce0c3`, là con của `b43a02e5` (`[ST-00] VD-330 …`, nền worktree
ban đầu) ← `f776c89b` (`[REVIEW] merge ST-334a journal: #6 het han can A0`, HEAD lúc các
tệp docs ghi nhận). Cả `b43a02e5` lẫn `0bfce0c3` đều **không** xuất hiện trong 3 tệp;
chỉ `f776c89b` còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs).
Không có token `b43a02e5` nào cần sửa trong 3 tệp.

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f776c89b\` / docs \`f776c89b\`` | `code \`0bfce0c3\` / docs \`0bfce0c3\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `50/145`,
`51/144`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 50 mở / 145 đóng`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không
phải "HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ
nợ (giữ `#9`/`#57` mở), **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st335d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 440 hàng QUEUE phủ đủ)` (exit **0**) | `st335d-report-check.log` | `9a3ac55ab19dae53d6103a4f38acf9b4fdb4ba8ab5f6693defbd2e32f8a1780c` |
| `git diff --check` | sạch (exit **0**) | `st335d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **440** (= 436 + 4 `ST-335`, khớp kỳ vọng QUEUE của ST-335d). **Không**
chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/440**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Không tự đóng nợ (đặc biệt `#9`/`#57`), không merge/push, không tag phát hành.
