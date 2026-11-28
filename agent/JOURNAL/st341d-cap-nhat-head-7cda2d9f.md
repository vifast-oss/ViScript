<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-341d — vệ sinh HEAD hiện hành stale: `c3b34d3e` → `7cda2d9f` (docs-only)

- **Nhánh** `plan/st341d`, worktree `/home/ps/viswt/st341d`. Checkout ban đầu tại
  `867639c1` (`[ST-00] VD-342: chot Song 29 (dong #28, giu #23, so 42/153) + VD-343 mo Song 30`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `7cda2d9f` =
  `[ST-00] QUEUE: them 4 hang ST-341a..d (VD-343)` (`merge-base = 867639c1`; `7cda2d9f`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). Fast-forward
  bằng `git merge --ff-only main` — **không** tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#23`/`#57` vẫn mở theo `VD-342`), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (hàng `ST-341d` tại nền `7cda2d9f` vẫn ghi `HEAD hiện hành 867639c1` —
  số tại thời điểm mở task, giữ nguyên theo phạm vi docs-only 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st341d-rules-20261128T171941Z.log`,
  `/home/ps/vislogs/st341d-report-20261128T171941Z.log`,
  `/home/ps/vislogs/st341d-diffcheck-20261128T171941Z.log`.
  Đĩa đầu/cuối **15 G → 15 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `7cda2d9f`, là con của `867639c1` (`[ST-00] VD-342 …`, nền worktree
ban đầu) ← `c3b34d3e` (`[REVIEW] merge ST-340b`, HEAD lúc các tệp docs ghi nhận). Cả
`867639c1` lẫn `7cda2d9f` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `c3b34d3e`
còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`867639c1` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** (theo VD-342 / ST-340b) — đã đúng ở mốc hiện hành ⇒ **giữ nguyên,
không sửa** (các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `42/153`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`c3b34d3e\` / docs \`c3b34d3e\`` | `code \`7cda2d9f\` / docs \`7cda2d9f\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `42/153`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ nợ (giữ `#9`/`#23`/`#57`
mở; `#28` đã đóng ở `VD-342`, không sửa lại), **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st341d-rules-20261128T171941Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 464 hàng QUEUE phủ đủ)` (exit **0**) | `st341d-report-20261128T171941Z.log` | `6bad150112d74e8b04f6250a0a1541171d9efe35e3d9987de770dc70e0a7c8cb` |
| `git diff --check` | sạch (exit **0**) | `st341d-diffcheck-20261128T171941Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **464** (= 460 + 4 `ST-341a..d`, khớp kỳ vọng QUEUE hàng `ST-341d`
sau fast-forward nền `7cda2d9f`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff`
(theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/464**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Hàng `ST-341d` trong QUEUE cũng ghi `HEAD hiện hành 867639c1` (số tại
thời điểm mở task) — không thuộc phạm vi 3 tệp, giữ nguyên. Không tự đóng nợ (đặc biệt
`#9`/`#23`/`#57`), không merge/push, không tag phát hành.
