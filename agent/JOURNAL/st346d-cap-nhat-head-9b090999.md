<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-346d — vệ sinh HEAD hiện hành stale: `d48abafc` → `9b090999` (docs-only)

- **Nhánh** `plan/st346d`, worktree `/home/ps/viswt/st346d`. Checkout ban đầu tại
  `91aa7023` (`[ST-00] VD-352: chot Song 34 (FIX #25/#65, so 34/161) + VD-353 mo Song 35`),
  là **cha trực tiếp** của nền `main` hiện hành `9b090999` =
  `[ST-00] QUEUE: them 4 hang ST-346a..d (VD-353)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git merge --ff-only main`
  (fast-forward thuần túy; `9b090999` chỉ thêm 4 hàng QUEUE `ST-346a..d`, **không** đổi
  3 tệp mục tiêu nên diff vẫn áp sạch). **Không** merge vào `main`, **không** push,
  **không** đụng repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st346d-rules-20261128T183427Z.log`,
  `/home/ps/vislogs/st346d-report-20261128T183427Z.log`,
  `/home/ps/vislogs/st346d-diffcheck-20261128T183427Z.log`.
  Đĩa đầu **17 G** → cuối **16 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `9b090999` (sau VD-352 `91aa7023`). Cả `d48abafc` lẫn
`91aa7023` được kiểm: `91aa7023` **không** xuất hiện trong 3 tệp; chỉ `d48abafc`
(`[REVIEW] merge ST-345b`/mốc HEAD lúc các tệp docs ghi nhận) còn stale tại 3 dòng
"HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token nào khác cần sửa.

Gate thực tế **3963/3963** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3956`, `3955/3955`, `3955/3952`,
`3942/3942`, `34/161`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `390/390`, `28/28`, `573/573`, `215 = ...`, `304cb610`, … trong 3 tệp
cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`d48abafc\` / docs \`d48abafc\`` | `code \`9b090999\` / docs \`9b090999\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3963/3963`, `3956`, `3955/3955`,
`3955/3952`, `3942/3942`, `34/161`, `82/114`, `37 báo cáo / 396 hàng QUEUE`,
`37/400`, `400×2`, `215 = 34 mở / 161 đóng`, `R39`/`304cb610` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở
theo lệnh; cũng giữ `#25`/`#65` đã chốt gap-that ở VD-352), **không** đụng
`crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st346d-rules-20261128T183427Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 484 hàng QUEUE phủ đủ)` (exit **0**) | `st346d-report-20261128T183427Z.log` | `2038fe873383245940b05ae2524c266eff89a386ff388bd3b96d32545b6e6df8` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st346d-diffcheck-20261128T183427Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **484** hàng QUEUE = 480 tại nền `83ee57a8` + 4 hàng `ST-346a..d`
của `9b090999` (khớp nền hiện hành và kỳ vọng `37/484` ở hàng `ST-346d`).
**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `QUEUE.md` trên `main` (`9b090999`) ghi hàng `ST-346d` với "HEAD hiện hành `91aa7023`"
  (mốc Agent 0 viết hàng trước khi tạo commit `[ST-00]` thêm 4 hàng). Builder **không**
  đụng sổ nợ theo lệnh — chỉ A0 chốt nếu cần.
- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/484**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.
