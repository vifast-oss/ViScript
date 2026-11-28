<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-334d — vệ sinh HEAD hiện hành stale: `a60a9858` → `6fb2c239` (docs-only)

- **Nhánh** `plan/st334d`, worktree `/home/ps/viswt/st334d`. Checkout ban đầu tại
  `6ae0be67` (`[ST-00] VD-328: chot Song 22 … + VD-329 mo Song 23`); cây sạch, **0**
  commit riêng ⇒ fast-forward lên nền `main` `6fb2c239` =
  `[ST-00] QUEUE: them 4 hang ST-334a..d (VD-329)` (`merge-base = 6ae0be67`).
  **Không** đụng repo chính, **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ,
  **không** mở task/code lát mới, **không** cập nhật QUEUE.
- **Môi trường**: log `/home/ps/vislogs/st334d-rules.log`,
  `/home/ps/vislogs/st334d-report-check.log`, `/home/ps/vislogs/st334d-diff-check.log`.
  Đĩa đầu/cuối **20 G → 20 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `6fb2c239`, là con của `6ae0be67` (`[ST-00] VD-328 …`, nền
worktree ban đầu) ← `a60a9858` (`[REVIEW] merge ST-333a journal: #15 da drain`, HEAD
lúc các tệp docs ghi nhận). Cả `6ae0be67` lẫn `6fb2c239` đều **không** xuất hiện trong
3 tệp; chỉ `a60a9858` còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code +
docs).

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`a60a9858\` / docs \`a60a9858\`` | `code \`6fb2c239\` / docs \`6fb2c239\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`,
`51/144`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 51 mở / 144 đóng`, `215 = 82 mở / 114 đóng` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ mới, **không** đụng `crates/`
hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st334d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 436 hàng QUEUE phủ đủ)` (exit **0**) | `st334d-report-check.log` | `ea36e166a0ef147d7c4079ec678ff70338951aa9b54654ca2d8aeb5b023d16bf` |
| `git diff --check` | sạch (exit **0**) | `st334d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` là số lịch sử (tại gate Sóng 12/VD-324);
`check_report.py --all` hiện báo **436** (= 428 + 4 `ST-334`). Chỉ đổi nếu A0 chốt;
Builder giữ nguyên theo VD-142.
Không tự đóng nợ, không merge/push, không tag phát hành.
