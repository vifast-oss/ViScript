<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-347d — vệ sinh HEAD hiện hành stale: `fbe9f907` → `cf6c5902` (docs-only)

- **Nhánh** `plan/st347d`, worktree `/home/ps/viswt/st347d`. Checkout ban đầu tại
  `6cccb611` (`[ST-00] VD-354: chot Song 35 (dong #85/#87, so 32/163, gate 3965) + VD-355 mo Song 36`),
  là **cha trực tiếp** của nền `main` hiện hành `cf6c5902` =
  `[ST-00] QUEUE: them 4 hang ST-347a..d (VD-355)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git merge --ff-only main`
  (fast-forward thuần túy; `cf6c5902` chỉ thêm 4 hàng QUEUE `ST-347a..d`, **không**
  đổi 3 tệp mục tiêu nên diff vẫn áp sạch). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st347d-rules-20261128T184844Z.log`,
  `/home/ps/vislogs/st347d-report-20261128T184844Z.log`,
  `/home/ps/vislogs/st347d-diffcheck-20261128T184844Z.log`. Đĩa cuối **16 G**
  (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `cf6c5902` (sau VD-354 `6cccb611`). Cả `6cccb611` lẫn
`fbe9f907` được kiểm: `6cccb611` **không** xuất hiện trong 3 tệp; chỉ `fbe9f907`
(`[REVIEW] merge ST-346b`/mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng
"HEAD hiện hành" (mỗi dòng 2 token: code + docs). Sau sửa, `grep -c fbe9f907` trên
cả 3 tệp = **0**.

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3956`, `3963`, `3955/3955`,
`3955/3952`, `3942/3942`, `32/163`, `82/114`, `37 báo cáo / 396 hàng QUEUE`,
`37/400`, `400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`,
`304cb610`, … trong 3 tệp cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`fbe9f907\` / docs \`fbe9f907\`` | `code \`cf6c5902\` / docs \`cf6c5902\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3963`, `3956`, `3955/3955`,
`3955/3952`, `3942/3942`, `32/163`, `82/114`, `37 báo cáo / 396 hàng QUEUE`,
`37/400`, `400×2`, `215 = 32 mở / 163 đóng`, `R39`/`304cb610` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở
theo lệnh), **không** đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st347d-rules-20261128T184844Z.log` | `4cec4ac64e2a0d4e19d711353813467d4690e63c00714fe9cac113e071a1aa63` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 488 hàng QUEUE phủ đủ)` (exit **0**) | `st347d-report-20261128T184844Z.log` | `dbd2ab83bd282bfcb5e446498fe6e6a0161b413281af9327e057bf9102384aed` |
| `git diff --check` | sạch (exit **0**) | `st347d-diffcheck-20261128T184844Z.log` | `22b51db8cab3e15904b5d9feee4a47b6b54692d9c017cfd825be571a6dbd8845` |

`report-check` báo **488** hàng QUEUE = 484 tại nền `9b090999` + 4 hàng `ST-347a..d`
của `cf6c5902` (khớp nền hiện hành và kỳ vọng `37/488` ở hàng `ST-347d`).
**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `QUEUE.md` trên `main` (`cf6c5902`) ghi hàng `ST-347d` với "HEAD hiện hành
  `6cccb611`" (mốc Agent 0 viết hàng trước khi tạo commit `[ST-00]` thêm 4 hàng).
  Builder **không** đụng sổ nợ theo lệnh — chỉ A0 chốt nếu cần.
- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/488**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.
