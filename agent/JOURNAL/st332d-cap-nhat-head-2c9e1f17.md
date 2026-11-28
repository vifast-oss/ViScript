<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-332d — vệ sinh HEAD hiện hành stale: `fe35b4dd` → `2c9e1f17` (docs-only)

- **Nhánh** `plan/st332d`, worktree `/home/ps/viswt/st332d`, HEAD `9a0903cc`
  (`[ST-00] VD-324: chot Song 20 (dong #10/#70/#76, so 57/139) + VD-325 mo Song 21`).
  Nền `main` `2c9e1f17` = HEAD + `[ST-00] QUEUE: them 4 hang ST-332a..d (VD-325)`
  (`merge-base(HEAD, main) = HEAD` ⇒ HEAD là ancestor của `main`).
  **Không** đụng repo chính, **không** merge/push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ,
  **không** mở task/code lát mới.
- **Môi trường**: log `/home/ps/vislogs/st332d-rules.log`,
  `/home/ps/vislogs/st332d-report-check.log`, `/home/ps/vislogs/st332d-diff-check.log`.
  Đĩa đầu/cuối **23 G → 22 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `2c9e1f17` (`[ST-00] QUEUE: them 4 hang ST-332a..d (VD-325)`),
là con của `9a0903cc` (`[ST-00] VD-324 …`, nền worktree) ← `fe35b4dd`
(`[REVIEW] merge ST-331a journal: #10 da suy kieu`, HEAD lúc A0 chốt VD-324).
`9a0903cc` **không** xuất hiện trong 3 tệp; chỉ `fe35b4dd` còn stale tại 3 dòng
"HEAD hiện hành".

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`fe35b4dd\` / docs \`fe35b4dd\`` | `code \`2c9e1f17\` / docs \`2c9e1f17\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem | idem |

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3955/3955`, `3942/3942`,
`57/139`, `60/136`, `82/114`, `37 báo cáo / 396 hàng QUEUE` (máy hiện báo **424**),
`400×2`, `390/390`, `28/28`, `573/573`, `215 = 57 mở / 139 đóng`, `215 = 82 mở / 114 đóng`
— không phải "HEAD hiện hành" ⇒ không đụng.
**Không** tự đóng nợ mới, **không** đụng `crates/` hoặc sổ nợ.
Chỉ thay 6 token `fe35b4dd` trong 3 dòng HEAD hiện hành; mọi chú thích lịch sử
trong cùng dòng giữ nguyên.

## 3. Cổng (docs-only)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `./vis-dev rules` | `--- rules: OK` (exit **0**) | `st332d-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | `PASS (37 báo cáo, 424 hàng QUEUE phủ đủ)` (exit **0**) | `st332d-report-check.log` | `12b30bb58998f9101483dff40b3ed1bb61adef5dce1045a2b6c4cf4560c5e28e` |
| `git diff --check` | sạch (exit **0**) | `st332d-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (rỗng) |

Diff đúng **3 tệp / 3 dòng**, chỉ token HEAD hiện hành.
**Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` là số lịch sử (tại gate Sóng 12/VD-324);
`check_report.py --all` hiện báo **424**. Chỉ đổi nếu A0 chốt; Builder giữ nguyên theo VD-142.
Không tự đóng nợ, không merge/push, không tag phát hành.
