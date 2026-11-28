<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-338d — vệ sinh HEAD hiện hành stale: `daea2e75` → `11daa587` (docs-only)

- **Nhánh** `plan/st338d`, worktree `/home/ps/viswt/st338d`. Checkout ban đầu tại
  `421a4d3a` (`[ST-00] VD-336: chot Song 26 (dong #38/#41, so 47/148) + VD-337 mo Song 26`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `11daa587` =
  `[ST-00] QUEUE: them 4 hang ST-338a..d (VD-337)` (`merge-base = 421a4d3a`; `11daa587`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). **Không** đụng
  repo chính, **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (hàng `ST-338d` tại nền `11daa587` vẫn ghi `HEAD hiện hành 421a4d3a` —
  số tại thời điểm mở task, giữ nguyên theo phạm vi docs-only 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st338d-rules-20261128T163532Z.log`,
  `/home/ps/vislogs/st338d-report-20261128T163532Z.log`,
  `/home/ps/vislogs/st338d-diffcheck-20261128T163532Z.log`.
  Đĩa đầu/cuối **19 G → 19 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `11daa587`, là con của `421a4d3a` (`[ST-00] VD-336 …`), cháu của
`daea2e75` (`[REVIEW] merge ST-337b`, HEAD lúc các tệp docs ghi nhận). `421a4d3a` **không**
xuất hiện trong 3 tệp; chỉ `daea2e75` còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2
token: code + docs). Không có token `421a4d3a` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa** (các số lịch sử
`3955/3955`, `3955/3952`, `3942/3942`, `47/148`, `82/114`, `37/400`, … trong 3 tệp cũng giữ
nguyên theo VD-142; không đổi `47/148/3` theo lệnh).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`daea2e75\` / docs \`daea2e75\`` | `code \`11daa587\` / docs \`11daa587\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `47/148`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 47 mở / 148 đóng`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không
phải "HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ
nợ (giữ `#9`/`#57` mở), **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st338d-rules-20261128T163532Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 452 hàng QUEUE phủ đủ)` (exit **0**) | `st338d-report-20261128T163532Z.log` | `1e2f59f37d31fb4958940b66554b79cc3c41e6d4bdce9e607f9afe31fa078e52` |
| `git diff --check` | sạch (exit **0**) | `st338d-diffcheck-20261128T163532Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **452** (= 448 + 4 `ST-338`, khớp kỳ vọng hàng `ST-338d` tại nền
`11daa587` sau fast-forward). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh
docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/452**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Hàng `ST-338d` trong QUEUE cũng ghi `HEAD hiện hành 421a4d3a` (số tại
thời điểm mở task) — không thuộc phạm vi 3 tệp, giữ nguyên. Không tự đóng nợ (đặc biệt
`#9`/`#57`), không merge/push, không tag phát hành.
