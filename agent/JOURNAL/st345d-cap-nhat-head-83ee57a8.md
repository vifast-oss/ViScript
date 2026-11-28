<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-345d — vệ sinh HEAD hiện hành stale: `39392ccb` → `83ee57a8` (docs-only)

- **Nhánh** `plan/st345d`, worktree `/home/ps/viswt/st345d`. Checkout ban đầu tại
  `15aad3a8` (`[ST-00] VD-350: chot Song 33 (giu #25/#65 gap that, so 36/159) +
  VD-351 mo Song 34`), là **cha trực tiếp** của nền `main` hiện hành `83ee57a8` =
  `[ST-00] QUEUE: them 4 hang ST-345a..d (VD-351)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git merge --ff-only main`
  (fast-forward thuần túy; `83ee57a8` chỉ thêm 4 hàng QUEUE, **không** đổi 3 tệp
  mục tiêu nên diff vẫn áp sạch). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#25`/`#57`/`#65` giữ nguyên trạng thái),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st345d-rules-20261128T181613Z.log`,
  `/home/ps/vislogs/st345d-report-20261128T181613Z.log`,
  `/home/ps/vislogs/st345d-diffcheck-20261128T181613Z.log`.
  Đĩa đầu **17 G** → cuối **16 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `83ee57a8`. Cả `15aad3a8` lẫn `83ee57a8` đều **không** xuất
hiện trong 3 tệp trước sửa; chỉ `39392ccb` (`[REVIEW] merge ST-344b`, HEAD lúc các
tệp docs ghi nhận) còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code +
docs). Không có token nào khác cần sửa trong 3 tệp.

Gate thực tế **3956/3956** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**
(các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `36/159`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`39392ccb\` / docs \`39392ccb\`` | `code \`83ee57a8\` / docs \`83ee57a8\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3955`, `3955/3952`, `3942/3942`,
`36/159`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`,
`28/28`, `573/573`, `215 = 36 mở / 159 đóng`, `R39`/`304cb610` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ (giữ `#9`/`#23`/`#25`/`#57`/`#65`
theo trạng thái hiện hành; VD-350 đã chốt giữ `#25`/`#65` gap that), **không** đụng
`crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st345d-rules-20261128T181613Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 480 hàng QUEUE phủ đủ)` (exit **0**) | `st345d-report-20261128T181613Z.log` | `4140c06b375ba8c3c3d889ab692f317fba75b50f85664f41ffd491ce652971e4` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st345d-diffcheck-20261128T181613Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **480** hàng QUEUE = 476 tại nền `fbc775d4` + 4 hàng `ST-344a..d`
+ 4 hàng `ST-345a..d` của `83ee57a8` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `QUEUE.md` trên `main` (`83ee57a8`) ghi hàng `ST-345d` với "HEAD hiện hành stale";
  Builder **không** đụng sổ nợ theo lệnh — chỉ A0 chốt nếu cần.
- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/480**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ, không merge/push, không tag phát hành.
