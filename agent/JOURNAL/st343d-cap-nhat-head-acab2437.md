<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-343d — vệ sinh HEAD hiện hành stale: `7186d178` → `acab2437` (docs-only)

- **Nhánh** `plan/st343d`, worktree `/home/ps/viswt/st343d`. Checkout ban đầu tại
  `3cc25560` (`[ST-00] VD-346: chot Song 31 (dong #42/#54, so 38/157) + VD-347 mo
  Song 31`), là **cha trực tiếp** của nền `main` hiện hành `acab2437` =
  `[ST-00] QUEUE: them 4 hang ST-343a..d (VD-347)`. Cây sạch, **0** commit riêng.
  **Không** fast-forward/merge (`git merge --ff-only main` cũng không chạy) theo lệnh
  "KHÔNG merge/push": `acab2437` chỉ thêm 4 hàng QUEUE, **không** đổi 3 tệp mục tiêu
  nên diff vẫn áp sạch khi A0 gộp sau. **Không** đụng repo chính, **không** merge vào
  `main`, **không** push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng
  nợ (đặc biệt `#9`/`#23`/`#57` vẫn mở), **không** mở task/code lát mới, **không**
  cập nhật QUEUE (4 hàng `ST-343a..d` chỉ có trên `main`, không thuộc phạm vi 3 tệp).
- **Môi trường**: log `/home/ps/vislogs/st343d-rules-20261128T174715Z.log`,
  `/home/ps/vislogs/st343d-report-20261128T174715Z.log`,
  `/home/ps/vislogs/st343d-diffcheck-20261128T174715Z.log`.
  Đĩa đầu/cuối **17 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `acab2437` (`[ST-00] QUEUE: them 4 hang ST-343a..d`, `VD-347`),
là con của `3cc25560` (`[ST-00] VD-346`, nền worktree ban đầu) ← `7186d178`
(`[REVIEW] merge ST-342b`, HEAD lúc các tệp docs ghi nhận). Cả `3cc25560` lẫn
`acab2437` đều **không** xuất hiện trong 3 tệp trước sửa; chỉ `7186d178` còn stale
tại 3 dòng "HEAD hiện hành" (mỗi dòng 2 token: code + docs). Không có token
`3cc25560` nào cần sửa trong 3 tệp.

Gate thực tế **3956/3956** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**
(các số lịch sử `3955/3955`, `3955/3952`, `3942/3942`, `38/157`, `82/114`,
`37 báo cáo / 396 hàng QUEUE`, `37/400`, … trong 3 tệp cũng giữ nguyên theo VD-142).

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`7186d178\` / docs \`7186d178\`` | `code \`acab2437\` / docs \`acab2437\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3955`, `3955/3952`, `3942/3942`,
`38/157`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`, `390/390`,
`28/28`, `573/573`, `215 = 38 mở / 157 đóng`, `R39`/`304cb610` — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ (giữ `#9`/`#23`/`#57` mở;
`#42`/`#54` đã đóng ở `VD-346`, không sửa lại), **không** đụng `crates/` hoặc sổ
nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st343d-rules-20261128T174715Z.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 468 hàng QUEUE phủ đủ)` (exit **0**) | `st343d-report-20261128T174715Z.log` | `b867a26df618f0accbddf7136ab3b202cc94301fdcfd2b2a238d710c52d6baea` |
| `git diff --check` | sạch (exit **0**) | `st343d-diffcheck-20261128T174715Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

`report-check` báo **468** (= hàng QUEUE tại nền `3cc25560`; `acab2437` trên `main`
thêm 4 hàng `ST-343a..d` → 472 khi A0 gộp, không thuộc phạm vi docs-only này).
**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
Sóng 12/VD-324); `check_report.py --all` hiện báo **37/468** (hoặc **37/472** sau khi
gộp nền `acab2437`). Chỉ đổi nếu A0 chốt; Builder giữ nguyên theo VD-142. Không tự
đóng nợ (đặc biệt `#9`/`#23`/`#57`), không merge/push, không tag phát hành.
