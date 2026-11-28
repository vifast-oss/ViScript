<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-333d — vệ sinh HEAD hiện hành stale: `0fb8151a` → `e1b05e03` (docs-only)

- **Nhánh** `plan/st333d`, worktree `/home/ps/viswt/st333d`, HEAD `c5d9fa84`
  (`[ST-00] VD-326: chot Song 21 (dong #4/#5/#48, so 54/142) + VD-327 mo Song 22`).
  Nền `main` `e1b05e03` = HEAD + `[ST-00] QUEUE: them 4 hang ST-333a..d (VD-327)`
  (`merge-base(HEAD, main) = HEAD` ⇒ HEAD là ancestor của `main`).
  **Không** đụng repo chính, **không** merge/push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ,
  **không** mở task/code lát mới.
- **Môi trường**: log `/home/ps/vislogs/st333d-rules.log`,
  `/home/ps/vislogs/st333d-report-check.log`, `/home/ps/vislogs/st333d-diff-check.log`.
  Đĩa đầu/cuối **23 G → 21 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `e1b05e03` (`[ST-00] QUEUE: them 4 hang ST-333a..d (VD-327)`),
là con của `c5d9fa84` (`[ST-00] VD-326 …`, nền worktree) ← `0fb8151a`
(`[REVIEW] merge ST-332a journal: #4 da tyck`, HEAD lúc các tệp docs ghi nhận).
`c5d9fa84` **không** xuất hiện trong 3 tệp; chỉ `0fb8151a` còn stale tại 3 dòng
"HEAD hiện hành" (mỗi dòng 2 token: code + docs).

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`0fb8151a\` / docs \`0fb8151a\`` | `code \`e1b05e03\` / docs \`e1b05e03\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem (`HEAD hiện hành code …`, không có `:` sau `hiện hành`) | idem |

Diff đúng **3 tệp / 3 dòng / 6 token**; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`,
`54/142`, `57/139`, `82/114`, `37 báo cáo / 396 hàng QUEUE` (máy hiện báo **428**),
`400×2`, `390/390`, `28/28`, `573/573`, `215 = 54 mở / 142 đóng`, `215 = 82 mở / 114 đóng`
— không phải "HEAD hiện hành" ⇒ không đụng.
**Không** tự đóng nợ mới, **không** đụng `crates/` hoặc sổ nợ, **không** cập nhật QUEUE.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st333d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 428 hàng QUEUE phủ đủ)` (exit **0**) | `st333d-report-check.log` | `828b105c4ac2b96e4fe1f3534da4bd9b492dde31a2b5d7afa2bb31cfde34e065` |
| `git diff --check` | sạch (exit **0**) | `st333d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` là số lịch sử (tại gate Sóng 12/VD-324);
`check_report.py --all` hiện báo **428** (= 424 + 4 `ST-333`). Chỉ đổi nếu A0 chốt;
Builder giữ nguyên theo VD-142.
Không tự đóng nợ, không merge/push, không tag phát hành.
