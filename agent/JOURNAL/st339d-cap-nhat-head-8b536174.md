<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-339d — vệ sinh HEAD hiện hành stale: `ce632ad2` → `8b536174` (docs-only)

- **Nhánh** `plan/st339d`, worktree `/home/ps/viswt/st339d`. Checkout ban đầu tại
  `243f52a6` (`[ST-00] VD-338: chot Song 27 (dong #22/#47, so 45/150) + VD-339 mo Song 28`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `8b536174` =
  `[ST-00] QUEUE: them 4 hang ST-339a..d (VD-339)` (`merge-base = 243f52a6`; `8b536174`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). **Không** đụng
  repo chính, **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (hàng `ST-339d` tại nền `8b536174` vẫn ghi `HEAD hiện hành 243f52a6` —
  số tại thời điểm mở task, giữ nguyên theo phạm vi docs-only 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st339d-rules.log`,
  `/home/ps/vislogs/st339d-report-check.log` (cùng `git diff --check` chạy trực tiếp,
  không tạo tệp log riêng). Đĩa đầu/cuối **15 G → 13 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `8b536174`, là con của `243f52a6` (`[ST-00] VD-338 …`). `243f52a6`
**không** xuất hiện trong 3 tệp; chỉ `ce632ad2` còn stale tại 3 dòng "HEAD hiện hành"
(mỗi dòng 2 token: code + docs). Không có token `243f52a6` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** — đã đúng ở mốc hiện hành (ghi tại `DECISIONS`/`SO-NO`/journal,
không nằm trong 3 tệp mục tiêu) ⇒ **giữ nguyên, không sửa** (các số lịch sử
`3955/3955`, `3955/3952`, `3942/3942`, `45/150`, `82/114`, `37/400`, … trong 3 tệp cũng
giữ nguyên theo VD-142; không đổi `45/150/3` theo lệnh).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`ce632ad2\` / docs \`ce632ad2\`` | `code \`8b536174\` / docs \`8b536174\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `45/150`,
`82/114`, `37 báo cáo / 388 hàng QUEUE`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `390/390`, `28/28`, `573/573`, `215 = 45 mở / 150 đóng`,
`215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành" ⇒ không đụng.
**Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ nợ (giữ `#9`/`#57` mở),
**không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st339d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 456 hàng QUEUE phủ đủ)` (exit **0**) | `st339d-report-check.log` | `57747272428eafce3f6395097a52840217111e4dcf04caa00e6aed33fe94673b` |
| `git diff --check` | sạch (exit **0**) | chạy trực tiếp, output rỗng | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **456** (= 452 + 4 `ST-339`, khớp kỳ vọng hàng `ST-339d` tại nền
`8b536174` sau fast-forward). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh
docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/456**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Hàng `ST-339d` trong QUEUE cũng ghi `HEAD hiện hành 243f52a6` (số tại
thời điểm mở task) — không thuộc phạm vi 3 tệp, giữ nguyên. Không tự đóng nợ (đặc biệt
`#9`/`#57`), không merge/push, không tag phát hành.
