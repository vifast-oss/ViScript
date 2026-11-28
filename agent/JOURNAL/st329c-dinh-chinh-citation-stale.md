<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-329c — vệ sinh citation stale: HEAD hiện hành đính chính; `#198`/`#199` **xác nhận đã đóng, không tự sửa sổ**

- **Nhánh** `plan/st329c`, worktree `/home/ps/viswt/st329c`, HEAD `7effc58a`
  (`[ST-00] VD-318: chot Song 17 (dong #3/#14/#20, so 68/128) + VD-319 mo Song 18`;
  nền `main` `5ce5738b` = HEAD + `[ST-00] QUEUE: them 4 hang ST-329a..d (VD-319)`).
  **Không** đụng repo chính, **không** merge/push.
- **Lane**: `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md` + journal này.
  **0** dòng mã sản phẩm, **0** tệp `crates/`, **không** mở task/code lát mới.
- **Môi trường**: `TMPDIR=/home/ps/vislogs/tmp-st329c` (đĩa, không tmpfs); log
  `/home/ps/vislogs/st329c-baseline.log` + `/home/ps/vislogs/st329c-final.log`.
  Đĩa đầu **23 G** (> ngưỡng dừng 5 G).

## 1. `#198`/`#199` — xác nhận đã đóng, **báo A0, không tự sửa sổ**

Bằng chứng commit/journal có sẵn trong repo (đều là ancestor của nền này):

| Nợ | Bằng chứng | Trạng thái thực tế |
|---|---|---|
| `#199` lowering `O(N²)` | `da5590e3` `[ST-316b] #199 lowering O(N) + …`; merge `940f6ac0`, audit `089b9f4c`; A0 `VD-293` (`DECISIONS.md` §VD-293, `JOURNAL/quyet-dinh-a0-2026-11-26-vd293.md` §1) | **đóng ở `ST-316b`** (25k `const` **1,604 → 0,196 s**) |
| `#198` flake cách ly `stress_dai` | `ecdb0660` `[ST-316d] … dong #198 …`; merge `2c46cd4e`; A0 `VD-293` (same), `JOURNAL/review-song5.md` §4 PASS | **đóng ở `ST-316d`** (dời sang `worker_leak_it.rs`, 0 binary R8 mới) |

Tuy nhiên `agent/SO-NO.md` §4 các hàng 288–289 vẫn ghi **mở**, và §8 đếm `68 mở / 128 đóng`
**vẫn tính cả hai vào `mở`**. Đổi 2 hàng thành `đóng` mà không đụng §8 ⇒ §4 thành `66/130`
trong khi §8 vẫn `68/128` ⇒ **R5 đỏ** (`bin/vis-dev` `rule_so_no` so sánh trực tiếp cột 4 §4 với
bảng `Chỉ số | Số` §8). Đây là thao tác **đóng nợ / sửa sổ**, thuộc quyền Agent 0 (VD-279/VD-142),
không phải "đính chính citation" cơ học. Builder **giữ nguyên** cả 2 hàng lẫn tổng §8; chuyển A0 ở §5.

Các chỗ khác (`SO-NO.md` dòng 21/429, `DECISIONS.md` 4108/4109, `DECISIONS-INDEX.md` 323,
`QUEUE.md` 2233/2234) nhắc `#198/#199` `mở` trong **ngữ cảnh lịch sử** (VD-292 đăng ký Sóng 5)
⇒ giữ nguyên theo VD-142.

## 2. HEAD hiện hành — đã đính chính (3 dòng)

HEAD thật: `main` `5ce5738b` (`[ST-00] QUEUE: … ST-329a..d`, nền `7effc58a`).
Gate thực tế **3955/3955 (4 skip)** — các tệp đã ghi `3955` ở mốc hiện hành ⇒ **đúng, không sửa**.

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `agent/ACTIVE.md` | 15 | `HEAD hiện hành: code \`c158e17a\` / docs \`c158e17a\`` | `code \`5ce5738b\` / docs \`5ce5738b\`` |
| `agent/STATE.md` | 32 | idem | idem |
| `agent/ROADMAP.md` | 12 | idem | idem |

`c158e17a` còn lại tại `DECISIONS.md` 4415/4417/4423/4428, `DECISIONS-INDEX.md` 323,
`SO-NO.md` 21 là **HEAD lịch sử của VD-318** (chốt Sóng 17) ⇒ giữ nguyên (VD-142).

## 3. Không đụng (VD-142)

Các số `77/119`, `79/117`, `82/114`, `3948`, `3942`, `3952` giữ nguyên khi đã có chú thích "lịch sử".
`396 hàng QUEUE` trong `ACTIVE/STATE/ROADMAP` là số lịch sử (máy hiện báo **412**) —
không nằm trong phạm vi "trạng thái đã đóng + HEAD hiện hành" ⇒ giữ nguyên, ghi nhận ở §5.

## 4. Cổng (docs-only)

- `./vis-dev rules` → `--- rules: OK` (exit **0**).
- `python3 test/report/check_report.py --all` → `PASS (37 báo cáo, 412 hàng QUEUE phủ đủ)` (exit **0**).
- `git diff --check` → sạch (exit **0**).
- **Không** chạy `cargo build`, `vis-dev gate`, `vis-diff` (theo lệnh docs-only).

## 5. Việc cần A0

1. **Quyết định đính chính sổ `#198`/`#199`**: đã đóng ở `ST-316d`/`ST-316b` (bằng chứng §1) nhưng
   sổ §4 vẫn ghi `mở`. Muốn đồng bộ, A0 phải duyệt đổi 2 hàng §4 **và** tổng §8 `68/128 → 66/130`
   (nếu không, R5 đỏ). Builder không tự sửa sổ.
2. (Tùy chọn) `ACTIVE/STATE/ROADMAP` ghi `396 hàng QUEUE` là số lịch sử; `check_report.py --all`
   hiện báo **412**. Chỉ đổi nếu A0 chốt.
