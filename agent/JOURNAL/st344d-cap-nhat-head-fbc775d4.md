<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-344d — vệ sinh HEAD hiện hành stale: `7336ecdc` → `fbc775d4` (docs-only)

- **Nhánh** `plan/st344d`, worktree `/home/ps/viswt/st344d`. Checkout ban đầu tại
  `7e1434f8` (`[ST-00] VD-348: chot Song 32 ... + VD-349 mo Song 33`), là **cha trực
  tiếp** của nền `main` hiện hành `fbc775d4` = `[ST-00] QUEUE: them 4 hang
  ST-344a..d (VD-349)`. Cây sạch, **0** commit riêng. Nhánh đã được đưa lên nền
  `fbc775d4` bằng `git rebase main` (fast-forward thuần túy; `fbc775d4` chỉ thêm
  4 hàng QUEUE, **không** đổi 3 tệp mục tiêu nên diff vẫn áp sạch). **Không** merge
  vào `main`, **không** push, **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` vẫn mở), **không** cập nhật QUEUE.
- **Môi trường**: log `/home/ps/vislogs/st344d-rules-20261128T180226Z.log`,
  `/home/ps/vislogs/st344d-report-20261128T180226Z.log`,
  `/home/ps/vislogs/st344d-diffcheck-20261128T180226Z.log`.
  Đĩa đầu/cuối **17 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `fbc775d4` (`[ST-00] QUEUE: them 4 hang ST-344a..d`, `VD-349`),
là con của `7e1434f8` (`[ST-00] VD-348`, nền worktree ban đầu) ← `7336ecdc`
(`[REVIEW] merge ST-343b`, HEAD lúc các tệp docs ghi nhận). Cả `7e1434f8` lẫn
`fbc775d4` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `7336ecdc` còn stale
tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`7e1434f8` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**
(các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `36/159`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`7336ecdc\` / docs \`7336ecdc\`` | `code \`fbc775d4\` / docs \`fbc775d4\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3955`, `3955/3952`, `3942/3942`,
`36/159`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`,
`28/28`, `573/573`, `215 = 36 mở / 159 đóng`, `R39`/`304cb610` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ (giữ `#9`/`#23`/`#57` mở;
`#52`/`#64` đã đóng ở `VD-348`, không sửa lại), **không** đụng `crates/` hoặc sổ
nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st344d-rules-20261128T180226Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 476 hàng QUEUE phủ đủ)` (exit **0**) | `st344d-report-20261128T180226Z.log` | `852b999c66c72aa3fff237f77bda9162d00e843b4d91b34b739c57af3de4cac1` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st344d-diffcheck-20261128T180226Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **476** hàng QUEUE = 472 tại nền `7e1434f8` + 4 hàng `ST-344a..d`
của `fbc775d4` (khớp nền hiện hành). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff`
(theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `QUEUE.md` trên `main` (`fbc775d4`) ghi hàng `ST-344d` với "HEAD hiện hành
  `7e1434f8`" — stale theo chỉ thị mới (`fbc775d4`). Builder **không** đụng sổ nợ
  theo lệnh; chỉ A0 chốt nếu cần.
- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/476**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (đặc biệt `#9`/`#23`/`#57`),
  không merge/push, không tag phát hành.
