<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-350d — vệ sinh HEAD hiện hành stale: `ac253fa1` → `58977522` (docs-only)

- **Nhánh** `plan/st350d`, worktree `/home/ps/viswt/st350d`. Checkout ban đầu tại
  `62f72906` (`[ST-00] VD-360: chot Song 38 (dong #67/#82, so 26/169) + VD-361 mo Song 39`),
  là **cha trực tiếp** của nền `main` hiện hành `58977522` =
  `[ST-00] QUEUE: them 4 hang ST-350a..d (VD-361)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git reset --hard 58977522` (ff thuần túy,
  không có commit riêng ⇒ chỉ dời con trỏ; `58977522` **không** đổi 3 tệp mục tiêu nên
  diff áp sạch, **không** tạo merge commit). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st350d-rules-20261128T193714Z.log`,
  `/home/ps/vislogs/st350d-report-20261128T193714Z.log`,
  `/home/ps/vislogs/st350d-diffcheck-20261128T193714Z.log`. Đĩa đầu **15 G** → cuối
  **14 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `58977522` (sau VD-360 `62f72906`). Cả `62f72906` lẫn
`ac253fa1` được kiểm: `62f72906` **không** xuất hiện trong 3 tệp; chỉ `ac253fa1`
(mốc HEAD lúc các tệp docs ghi nhận, trước VD-360) còn stale tại 3 dòng "HEAD hiện
hành" (mỗi dòng 2 token: code + docs). Sau sửa, `grep -o ac253fa1` trên cả 3 tệp =
**0** và `grep -o 58977522` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `26/169`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`,
`390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`, `304cb610`, … trong 3 tệp
cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`ac253fa1\` / docs \`ac253fa1\`` | `code \`58977522\` / docs \`58977522\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3955/3955`, `3955/3952`,
`3942/3942`, `26/169`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 26 mở / 169 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st350d-rules-20261128T193714Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 500 hàng QUEUE phủ đủ)` (exit **0**) | `st350d-report-20261128T193714Z.log` | `c66204c124ded2286612028403111f30a4c99d90d89c6b470891bf8b290949ce` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st350d-diffcheck-20261128T193714Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **500** hàng QUEUE = 496 tại nền `33fe0306` + 4 hàng
`ST-350a..d` của `58977522` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/500**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `58977522`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
