<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-331d — vệ sinh HEAD hiện hành stale: `f061fb68` → `975ecdad` (docs-only)

- **Nhánh** `plan/st331d`, worktree `/home/ps/viswt/st331d`, HEAD `0361234f`
  (`[ST-00] VD-322: chot Song 19 (dong #7/#46/#63, so 60/136) + VD-323 mo Song 20`).
  Nền `main` `975ecdad` = HEAD + `[ST-00] QUEUE: them 4 hang ST-331a..d (VD-323)`.
  **Không** đụng repo chính, **không** merge/push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** đụng sổ nợ, **không** tự đóng nợ,
  **không** mở task/code lát mới.
- **Môi trường**: log `/home/ps/vislogs/st331d-rules.log` + `/home/ps/vislogs/st331d-report-check.log`.
  Đĩa đầu/cuối **24 G** (> ngưỡng dừng 5 G).

## 1. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật của `main`: `975ecdad` (`[ST-00] QUEUE: them 4 hang ST-331a..d (VD-323)`),
là con của `0361234f` (`[ST-00] VD-322 …`, nền worktree) ← `f061fb68`
(`[REVIEW] merge ST-330a journal: #7 het han tu ST-316b`, HEAD lúc A0 chốt VD-322).
`0361234f` **không** xuất hiện trong 3 tệp; chỉ `f061fb68` còn stale tại 3 dòng
"HEAD hiện hành".

Gate thực tế **3955/3955 (4 skip)** — đã đúng ở mốc hiện hành ⇒ **giữ nguyên, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`f061fb68\` / docs \`f061fb68\`` | `code \`975ecdad\` / docs \`975ecdad\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem | idem |

## 2. Không đụng (VD-142)

Các số lịch sử có chú thích giữ nguyên: `3955/3952`, `3942/3942`, `60/136`,
`82/114`, `37 báo cáo / 396 hàng QUEUE` (máy hiện báo **420**), `400×2`, `390/390`,
`28/28`, `573/573`, `215 = 82 mở / 114 đóng` — không phải "HEAD hiện hành" ⇒ không đụng.
**Không** tự đóng nợ mới, **không** đụng `crates/` hoặc sổ nợ.
Chỉ thay 6 token `f061fb68` trong 3 dòng HEAD hiện hành; mọi chú thích lịch sử
trong cùng dòng giữ nguyên.

## 3. Cổng (docs-only)

- `./vis-dev rules` → `--- rules: OK` (exit **0**), log `st331d-rules.log`.
- `python3 test/report/check_report.py --all` → `PASS (37 báo cáo, 420 hàng QUEUE phủ đủ)`
  (exit **0**), log `st331d-report-check.log`.
- `git diff --check` → sạch (exit **0**); diff đúng **3 tệp / 3 dòng**, chỉ token HEAD.
- **Không** chạy `cargo`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 4. Việc cần A0 (tùy chọn)

`ACTIVE`/`STATE`/`ROADMAP` ghi `396 hàng QUEUE` là số lịch sử (tại gate Sóng 12/VD-322);
`check_report.py --all` hiện báo **420**. Chỉ đổi nếu A0 chốt; Builder giữ nguyên theo VD-142.
