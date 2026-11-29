<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-367c — docs-only: `docs/audit-conclusion-2026-11-29.md` tổng kết 2 FIX THẬT (#66/#9) + các góc đã xử lý

- **Nhánh** `plan/st367c`, worktree `/home/ps/viswt/st367c`, nền `main`
  `fa6a694d4ec27861e678d500661d57c9b7488e2d` (`[ST-00] VD-396: refine Song 56`). Ban đầu worktree
  đứng ở `12a6904d` (ancestor trực tiếp của `fa6a694d`, **0 commit riêng**, `git status` sạch) ⇒
  đã đưa nhánh lên đúng nền theo giao việc bằng `git reset --hard fa6a694d` (docs-only, 3 tệp:
  `DECISIONS.md`/`DECISIONS-INDEX.md`/`QUEUE.md`, 4 hàng `ST-367a..d` ⇒ QUEUE **568** hàng).
  **Không** đụng repo chính `/home/ps/ViScript`, **không** merge/push/tag/rebase vào `main`.
- **Lane**: docs-only, disjoint với `ST-367a` (code FIX THẬT `#99`) và `ST-367b` (gói bằng chứng
  `#57`). **0 dòng mã sản phẩm**, **0 test**, **0 crate mới**, **0 dep**, **0 `#![allow]`**,
  **không đụng `crates/`**. Chỉ thêm 1 tệp `docs/audit-conclusion-2026-11-29.md` + journal này.
  Không sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*`/`docs/design-66-cache.md`.
- **Nhiệm vụ** (VD-396 §3 / QUEUE `ST-367c`): gom kết quả audit Design-66/§4 thành tổng kết có
  bằng chứng (log + sha256 + HEAD merge): 2 FIX THẬT (`#66` VD-390, `#9` VD-392), các góc đã xử
  lý kèm caveat (`#99` góc module phụ/`(0,0)`/module trùng byte-span; `#57` cache-hit không bỏ
  frontend; `#23` HOLD VD-394), sổ **215 = 6/189/16/3/1**, baseline **3971/3971**. Ghi rõ đây là
  tài liệu tổng kết, **không tự đóng nợ**, quyết định cuối thuộc A0.
- **Đĩa**: đầu **11 G**, cuối **11 G** (> ngưỡng dừng 5 G ⇒ không HOLD vì disk). `ST-309` vẫn
  `BLOCKED`, không tag.

## 1. Nội dung tài liệu

`docs/audit-conclusion-2026-11-29.md` gồm 8 mục:

1. **Phạm vi & nguồn sự thật** — docs-only, thứ tự code+test → SPEC → DECISIONS VD-389…396 →
   QUEUE/SO-NO → JOURNAL → log/sha; VD-396 refine VD-395 trước Sóng 56.
2. **Bức tranh quyết định** — bảng Sóng 53/54/55/56 với HEAD merge (`6450bb33`, `555ec528`,
   `f32daa0e`, `fa6a694d`), baseline (3965→3969→3971), sổ (7/188 → 6/189 → giữ nguyên).
3. **FIX THẬT `#66`** — cache `ThanhVien` trong `AnalysisHost` (4 tệp `vis-lsp`, interior
   mutability, 0 API công khai đổi), số đo `55,73× → 1,28×` (DOT 15,480 → 0,470 ms; PLAIN
   0,366 ms), `REPRO_OK=True`, gate 3969/3969, vis-diff miễn (VD-289) nhưng ca `vis-vm::diff_100k`
   trong gate vẫn PASS.
4. **FIX THẬT `#9`** — `get_or`/`remove` `Ty::Str → Var(1)` (7 tệp), `VS0412_TOTAL_HITS=0`,
   `lech=0` N=100000, gate 3971/3971; flake BrokenPipe PTY lần đầu đã chạy riêng 8/8 PASS, không
   sửa mã che flake.
5. **Các góc đã xử lý kèm caveat** — `#99` (VD-396 tài trợ fix `ST-367a`, VBC1 bump thuộc A0),
   `#57` (VD-396 gói bằng chứng `ST-367b`; cache chỉ bỏ codegen), `#23` (HOLD VD-394, blast radius
   ≥ 6 crate + SPEC + 3 OS; A0 chưa chọn hướng). Tất cả **GIỮ MỞ**.
6. **Chỉ số sổ & bất biến** — 215 = 6/189/16/3/1, baseline 3971/3971, R8 39/40 (8/15),
   report-check 37/568, `ST-309` BLOCKED, không tag, VD-289 tiếp diễn.
7. **Bảng bằng chứng** — 13 artefact kèm sha256 tính bằng `sha256sum` (xem §2 dưới), ghi chú dòng
   tự ghi sha nội bộ lệch của `final-main-st364a-after-66.log`.
8. **Trách nhiệm & ranh giới** — tổng kết, không tự đóng nợ, A0 quyết cuối.

## 2. Bằng chứng đối chiếu trong tài liệu

| Log | sha256 | Kết luận |
|---|---|---|
| `final-main-st364a-after-66.log` | `daa57d22bdd1a548de462657c7577e88a14a4aed84b5dcb655903993b49d5f33` | `RATIO_DOT_OVER_PLAIN=1.28`, `REPRO_OK=True` |
| `st364a-baseline-66.log` | `f34fce38c2e792b460c33000cdbdb9ec4aab4d25c530d28d5fe21e17db14f3f3` | ratio 55,73× trước fix |
| `final-main-st364a-fix-gate.log` | `2a2dfa63e1b3b645befc82d2dfe1b0c2edd7d2a23fb5f145135503a582eca89e` | 3969/3969, 4 skip |
| `final-main-st365a-fix9-repro.log` | `1e63577cdbbc094d63e2e58f69d6a0aa0911943417946437d31cb42068ea0fb6` | `VS0412_TOTAL_HITS=0` |
| `final-main-st365a-fix9-diff.log` | `41f61653a034f8f7ec9c97a871812c82460d8e2dddfc1aabbc2f87a914ce709b` | `lech=0` (N=100000) |
| `final-main-st365a-fix9-gate.log` | `c930e4c099e2185ef7321353be5ba5a3ba162f84e78e1b88678a906f65f48f86` | 3971/3971, 4 skip |
| `st366b-repro-99.log` | `bc29990c07fee9ba2b4aa77e78edb8e9028ce6652da657f89768872dca6b3bcb` | góc module phụ, 4 ca/11 lệnh |
| `final-main-st366a-hold-gate.log` | `fcc024c629320befd57e65bdf1d5f4efc1828c83ef7de6919c0bda7b0651e5a2` | 3971/3971, 0 mã đổi |

## 3. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` | **OK** (cargo 1.100.0 được chọn; PATH 1.93.1 quá cũ) | `/home/ps/vislogs/st367c-rules.log` |
| `python3 test/report/check_report.py --all` | **PASS (37 báo cáo, 568 hàng QUEUE phủ đủ)** | `/home/ps/vislogs/st367c-report-check.log` |
| `git diff --check` | sạch (0 whitespace error) | `/home/ps/vislogs/st367c-diff-check.log` |

Baseline chưa thêm tệp đã được kiểm tại `/home/ps/vislogs/st367c-rules-baseline.log` và
`/home/ps/vislogs/st367c-report-baseline.log` (cùng kết quả OK / 37/568) ⇒ thay đổi docs-only không
làm lệch báo cáo. Không chạy `vis-diff` vì **0 dòng mã đổi**, không đụng compiler/runtime/VM
(VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 4. Bàn giao

- Commit: `[ST-367c] docs: audit-conclusion-2026-11-29`.
- **Không** merge/push/tag; repo chính nguyên vẹn. A0 chốt Sóng 56 riêng bằng `[ST-00]`;
  worktree/nhánh dọn theo VD-288 sau khi chốt.
- Tài liệu **không tự đóng nợ**: `#23`/`#57`/`#99` vẫn mở, sổ 215 = 6/189/16/3/1, baseline 3971.
