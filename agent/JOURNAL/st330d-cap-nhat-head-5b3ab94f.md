<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-330d — vệ sinh HEAD hiện hành stale: `3eaa595b` → `5b3ab94f` (docs-only)

- **Nhánh** `plan/st330d`, worktree `/home/ps/viswt/st330d`, HEAD `2738ac7b`
  (`[ST-00] VD-320: chot Song 18 (dong 5 no, so 63/133) + VD-321 mo Song 19`).
  Nền `main` `5b3ab94f` = HEAD + `[ST-00] QUEUE: them 4 hang ST-330a..d (VD-321)`.
  **Không** đụng repo chính, **không** merge/push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** mở task/code lát mới.
- **Môi trường**: log `/home/ps/vislogs/st330d-rules.log` + `/home/ps/vislogs/st330d-report-check.log`.
  Đĩa đầu **24 G** (> ngưỡng dừng 5 G; cuối **23 G**).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `5b3ab94f` (`[ST-00] QUEUE: them 4 hang ST-330a..d (VD-321)`),
là con của `2738ac7b` (`[ST-00] VD-320 …`, nền worktree) ← `3eaa595b`
(`[REVIEW] merge ST-329a`, HEAD lúc A0 chốt VD-320). `2738ac7b` **không** xuất hiện
trong `agent/`; chỉ `3eaa595b` còn stale tại 3 dòng "HEAD hiện hành".

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`3eaa595b\` / docs \`3eaa595b\`` | `code \`5b3ab94f\` / docs \`5b3ab94f\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem | idem |

`3eaa595b` còn lại tại `SO-NO.md` 21, `DECISIONS.md` 4437/4439/4445/4450,
`DECISIONS-INDEX.md` 325 và `JOURNAL/quyet-dinh-a0-2026-11-28-vd320.md` 4 là
**HEAD lịch sử của VD-320** (chốt Sóng 18) ⇒ giữ nguyên (VD-142), nằm ngoài phạm vi 3 tệp.

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `68/128`, `63/133`, `3948`, `3949`, `3942`,
`3955/3952`, `82/114`, `388/400`, `396 hàng QUEUE` (máy hiện báo **416**) — không phải
"HEAD hiện hành" ⇒ không đụng. **Không** tự đóng nợ mới, **không** đụng `crates/` hoặc sổ nợ.
Chỉ thay 6 token `3eaa595b` trong 3 dòng HEAD hiện hành; mọi chú thích lịch sử trong cùng dòng giữ nguyên.

## 3. Cổng (docs-only)

- `./vis-dev rules` → `--- rules: OK` (exit **0**), log `st330d-rules.log`.
- `python3 test/report/check_report.py --all` → `PASS (37 báo cáo, 416 hàng QUEUE phủ đủ)`
  (exit **0**), log `st330d-report-check.log`.
- `git diff --check` → sạch (exit **0**); diff đúng **3 tệp / 3 dòng**, chỉ token HEAD.
- **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` là số lịch sử (tại gate Sóng 12/VD-320);
`check_report.py --all` hiện báo **416**. Chỉ đổi nếu A0 chốt; Builder giữ nguyên theo VD-142.
