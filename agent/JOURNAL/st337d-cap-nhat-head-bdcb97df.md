<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-337d — vệ sinh HEAD hiện hành stale: `2d2eb8e9` → `bdcb97df` (docs-only)

- **Nhánh** `plan/st337d`, worktree `/home/ps/viswt/st337d`. Checkout ban đầu tại
  `e5411058` (`[ST-00] VD-334: chot Song 25 … + VD-335 mo Song 26`); cây sạch,
  **0** commit riêng ⇒ fast-forward lên nền `main` `bdcb97df` =
  `[ST-00] QUEUE: them 4 hang ST-337a..d (VD-335)` (`merge-base = e5411058`; `bdcb97df`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). **Không** đụng
  repo chính, **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở theo `VD-334`), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (hàng `ST-337d` tại nền `bdcb97df` vẫn ghi `HEAD hiện hành e5411058` —
  số tại thời điểm mở task, giữ nguyên theo phạm vi docs-only 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st337d-rules-20261128T162138Z.log`,
  `/home/ps/vislogs/st337d-report-20261128T162138Z.log`,
  `/home/ps/vislogs/st337d-diffcheck-20261128T162138Z.log`.
  Đĩa đầu/cuối **19 G → 19 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `bdcb97df`, là con của `e5411058` (`[ST-00] VD-334 …`, nền worktree
ban đầu) ← `2d2eb8e9` (`[REVIEW] merge ST-336c`, HEAD lúc các tệp docs ghi nhận). Cả
`e5411058` lẫn `bdcb97df` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `2d2eb8e9`
còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`e5411058` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** (theo VD-334 journal, log `final-main-st336c-gate.log`) — đã
đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa** (các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `49/146`, `82/114`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`2d2eb8e9\` / docs \`2d2eb8e9\`` | `code \`bdcb97df\` / docs \`bdcb97df\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `49/146`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 49 mở / 146 đóng`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không
phải "HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ
nợ (giữ `#9`/`#57` mở), **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st337d-rules-20261128T162138Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 448 hàng QUEUE phủ đủ)` (exit **0**) | `st337d-report-20261128T162138Z.log` | `e6a52074cb35552ffba6c6dfe3f20716c745ad5d2a8f1e814608fbb9d623c447` |
| `git diff --check` | sạch (exit **0**) | `st337d-diffcheck-20261128T162138Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **448** (= 444 + 4 `ST-337`, khớp kỳ vọng QUEUE hàng `ST-337d` sau
fast-forward nền `bdcb97df`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh
docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/448**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Hàng `ST-337d` trong QUEUE cũng ghi `HEAD hiện hành e5411058` (số tại
thời điểm mở task) — không thuộc phạm vi 3 tệp, giữ nguyên. Không tự đóng nợ (đặc biệt
`#9`/`#57`), không merge/push, không tag phát hành.
