<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-340d — vệ sinh HEAD hiện hành stale: `94e3e6f4` → `ef157fd9` (docs-only)

- **Nhánh** `plan/st340d`, worktree `/home/ps/viswt/st340d`. Checkout ban đầu tại
  `f2a5d5f1` (`[ST-00] VD-340: chot Song 28 (dong #59/#61, so 43/152) + VD-341 mo Song 29`);
  cây sạch, **0** commit riêng ⇒ fast-forward lên nền `main` `ef157fd9` =
  `[ST-00] QUEUE: them 4 hang ST-340a..d (VD-341)` (`merge-base = f2a5d5f1`; `ef157fd9`
  chỉ thêm 4 hàng QUEUE vào `agent/QUEUE.md`, **không** đổi 3 tệp mục tiêu). Fast-forward
  bằng `git merge --ff-only main` — **không** tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ
  (đặc biệt `#9`/`#57` vẫn mở), **không** mở task/code lát mới, **không** cập nhật QUEUE
  (4 hàng `ST-340a..d` đã có sẵn tại nền `ef157fd9`, giữ nguyên).
- **Môi trường**: log `/home/ps/vislogs/st340d-rules-20261128T170600Z.log`,
  `/home/ps/vislogs/st340d-report-20261128T170600Z.log`,
  `/home/ps/vislogs/st340d-diffcheck-20261128T170600Z.log`.
  Đĩa đầu/cuối **18 G → 18 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `ef157fd9`, là con của `f2a5d5f1` (`[ST-00] VD-340 …`, nền worktree
ban đầu) ← `94e3e6f4` (`[REVIEW] merge ST-339b`, HEAD lúc các tệp docs ghi nhận). Cả
`f2a5d5f1` lẫn `ef157fd9` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `94e3e6f4`
còn stale tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`f2a5d5f1` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** (theo VD-340 / ST-336c) — đã đúng ở mốc hiện hành ⇒ **giữ nguyên,
không sửa** (các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `43/152`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`94e3e6f4\` / docs \`94e3e6f4\`` | `code \`ef157fd9\` / docs \`ef157fd9\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`, `43/152`,
`82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`, `28/28`,
`573/573`, `215 = 82 mở / 114 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ, **không** đụng `crates/` hoặc sổ nợ (giữ `#9`/`#57`
mở), **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st340d-rules-20261128T170600Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 460 hàng QUEUE phủ đủ)` (exit **0**) | `st340d-report-20261128T170600Z.log` | `02abebd6dc13547d365c9e8a271f8d202598940c6bd121c54a93e8c9f3909419` |
| `git diff --check` | sạch (exit **0**) | `st340d-diffcheck-20261128T170600Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **460** (= 456 + 4 `ST-340a..d`, khớp QUEUE sau fast-forward nền
`ef157fd9`). **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate Sóng
12/VD-324); `check_report.py --all` hiện báo **37/460**. Chỉ đổi nếu A0 chốt; Builder giữ
nguyên theo VD-142. Không tự đóng nợ (đặc biệt `#9`/`#57`), không merge/push, không tag
phát hành.
