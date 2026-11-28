<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-349d — vệ sinh HEAD hiện hành stale: `c7e66a9f` → `33fe0306` (docs-only)

- **Nhánh** `plan/st349d`, worktree `/home/ps/viswt/st349d`. Checkout ban đầu tại
  `cabc9e4f` (`[ST-00] VD-358: chot Song 37 (dong #93/#75, so 28/167) + VD-359 mo Song 38`),
  là **cha trực tiếp** của nền `main` hiện hành `33fe0306` =
  `[ST-00] QUEUE: them 4 hang ST-349a..d (VD-359)`. Cây sạch, **0** commit riêng.
  Nhánh đã được đưa lên đúng nền đề bài bằng `git rebase main` (ff thuần túy, không có
  commit riêng ⇒ chỉ dời con trỏ; `33fe0306` **không** đổi 3 tệp mục tiêu nên diff áp sạch,
  **không** tạo merge commit). **Không** merge vào `main`, **không** push, **không** đụng
  repo chính `/home/ps/ViScript`.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ (`QUEUE.md`),
  **không** tự đóng nợ (đặc biệt `#9`/`#23`/`#57` giữ nguyên trạng thái mở),
  **không** cập nhật QUEUE, **không** chạy `cargo`/`vis-dev gate`/`vis-diff`.
- **Môi trường**: log `/home/ps/vislogs/st349d-rules-20261128T192048Z.log`,
  `/home/ps/vislogs/st349d-report-20261128T192048Z.log`,
  `/home/ps/vislogs/st349d-diffcheck-20261128T192048Z.log`. Đĩa đầu **16 G** → cuối
  **15 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `33fe0306` (sau VD-358 `cabc9e4f`). Cả `c7e66a9f` lẫn
`cabc9e4f` được kiểm: `cabc9e4f` **không** xuất hiện trong 3 tệp; chỉ `c7e66a9f`
(mốc HEAD lúc các tệp docs ghi nhận, trước VD-358) còn stale tại 3 dòng "HEAD hiện
hành" (mỗi dòng 2 token: code + docs). Sau sửa, `grep -o c7e66a9f` trên cả 3 tệp =
**0** và `grep -o 33fe0306` = **2/tệp** (tổng 6 token).

Gate thực tế **3965/3965** — **giữ nguyên, không sửa** (không xuất hiện dạng số
"HEAD hiện hành" trong 3 tệp). Các số lịch sử `3955/3955`, `3955/3952`,
`3942/3942`, `28/167`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`, `400×2`,
`390/390`, `28/28`, `573/573`, `215 = ...`, `ba2d3e4f`, `304cb610`, … trong 3 tệp
cũng giữ nguyên theo VD-142.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`c7e66a9f\` / docs \`c7e66a9f\`` | `code \`33fe0306\` / docs \`33fe0306\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3965/3965`, `3955/3955`, `3955/3952`,
`3942/3942`, `28/167`, `82/114`, `37 báo cáo / 396 hàng QUEUE`, `37/400`,
`400×2`, `215 = 28 mở / 167 đóng`, `R39`/`304cb610` — không phải "HEAD hiện hành"
⇒ không đụng. **Không** tự đóng nợ (`#9`/`#23`/`#57` giữ mở theo lệnh), **không**
đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only — không cargo/gate/diff)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**; tự chọn cargo `1.100.0`) | `st349d-rules-20261128T192048Z.log` | `812aacb207ff908a9cb21918892433eee01007dd72237017f6351a135a793414` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 496 hàng QUEUE phủ đủ)` (exit **0**) | `st349d-report-20261128T192048Z.log` | `8c2bc455181d1a5d0d2a4f1400cdc9d21bbc9caf4fcdabf583cea051f8e94380` |
| `git diff --check` | sạch (exit **0**, output rỗng) | `st349d-diffcheck-20261128T192048Z.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

`report-check` báo **496** hàng QUEUE = 492 tại nền `5aa4eff4` + 4 hàng
`ST-349a..d` của `33fe0306` (khớp nền hiện hành). **Không** chạy `cargo`,
`vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

- `ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` và `37/400` là số lịch sử (tại gate
  Sóng 12/VD-324); `check_report.py --all` hiện báo **37/496**. Chỉ đổi nếu A0 chốt;
  Builder giữ nguyên theo VD-142. Không tự đóng nợ (`#9`/`#23`/`#57`), không merge/push,
  không tag phát hành.

## 5. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Nhánh đã
được ff lên đúng nền đề bài `33fe0306`, commit này chỉ docs-only, có thể cherry-pick/merge vào
`main` không xung đột nếu cần.
