<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-336d — vệ sinh HEAD hiện hành stale: `f9596953` → `ae6433c8` (docs-only)

- **Nhánh** `plan/st336d`, worktree `/home/ps/viswt/st336d`. Checkout ban đầu tại
  `b519f6d3` (`[ST-00] VD-332: chot Song 24 (FIX #9 sort_by, giu #9/#57) + VD-333 mo Song 25`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `ae6433c8` =
  `[ST-00] QUEUE: them 4 hang ST-336a..d (VD-333)` (`merge-base = b519f6d3`; `ae6433c8`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). **Không** đụng
  repo chính, **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở theo `VD-332`), **không** mở task/code lát mới, **không**
  cập nhật QUEUE.
- **Môi trường**: log `/home/ps/vislogs/st336d-rules-20261128T160423Z.log`,
  `/home/ps/vislogs/st336d-report-20261128T160423Z.log`,
  `/home/ps/vislogs/st336d-diffcheck-20261128T160423Z.log`.
  Đĩa đầu/cuối **20 G → 17 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `ae6433c8`, là con của `b519f6d3` (`[ST-00] VD-332 …`, nền worktree
ban đầu) ← `f9596953` (`[REVIEW] merge ST-335a: dong #9 parity sort_by arity`, HEAD lúc các
tệp docs ghi nhận). Cả `b519f6d3` lẫn `ae6433c8` đều **không** xuất hiện trong 3 tệp trước
sửa; chỉ `f9596953` còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs).
Không có token `b519f6d3` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** (theo lệnh giao) — đã đúng ở mốc hiện hành ⇒ **giữ nguyên,
không sửa** (các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, … trong 3 tệp cũng giữ
nguyên).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f9596953\` / docs \`f9596953\`` | `code \`ae6433c8\` / docs \`ae6433c8\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `50/145`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 50 mở / 145 đóng`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không
phải "HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ
nợ (giữ `#9`/`#57` mở), **không** cập nhật QUEUE (4 hàng `ST-336a..d` đã có sẵn tại nền
`ae6433c8`, không phải công việc của lát này).

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st336d-rules-20261128T160423Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 444 hàng QUEUE phủ đủ)` (exit **0**) | `st336d-report-20261128T160423Z.log` | `47f8bf20ebc27a39665eb241358be41ea66ec01da563280f8481a3ff50f94567` |
| `git diff --check` | sạch (exit **0**) | `st336d-diffcheck-20261128T160423Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **444** (= 440 + 4 `ST-336`, khớp kỳ vọng QUEUE sau fast-forward nền
`ae6433c8`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/444**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Không tự đóng nợ (đặc biệt `#9`/`#57`), không merge/push, không tag phát hành.
