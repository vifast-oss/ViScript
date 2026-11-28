<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-365c — `docs/design-66-cache.md`: cập nhật status ĐÃ FIX + số đo thực (docs-only)

- **Nhánh** `plan/st365c`, worktree `/home/ps/viswt/st365c`. Nền `main 873a78e7`
  (`git log`: trên cùng là `[ST-00] VD-390` `572bacd2`, merge fix `6450bb33`).
  Cây sạch lúc nhận việc; **không** merge/push/tag, **không** đụng repo chính.
- **Lane**: `docs/design-66-cache.md` + journal này. **0** dòng mã sản phẩm, **0** test, **0** dep,
  **0** tệp `.rs` cấp 1 mới, **không** đụng `crates/` (docs-only, disjoint với lane a/b), **không**
  `#![allow(...)]`, **không** cargo/gate-full/vis-diff, **không** đổi `QUEUE`/`DECISIONS`/`SO-NO`/
  `SPEC`/`ACTIVE`/`STATE`/`ROADMAP`.
- Đĩa: đầu **7,4 G** → cuối **11 G** (`df -h /home/ps`), luôn **> ngưỡng dừng 5 G**.

## 1. Nội dung cập nhật

`docs/design-66-cache.md` (157 → 195 dòng), bản gốc do `ST-364c` viết ở Sóng 53 (đã merge):

1. **Status** dòng 4–9: `ĐỀ XUẤT (docs-only)` → **ĐÃ FIX (ST-364a / VD-390)**; nguồn sự thật bổ sung
   VD-390 (chốt Sóng 53, HEAD `6450bb33`, gate 3969/3969, đóng `#66` bằng FIX THẬT); ghi rõ bản
   cập nhật này vẫn docs-only, không merge/push/tag.
2. **§1.1 cuối**: nợ `#66` được ghi là đã đóng bởi VD-390 (trước đó GIỮ MỞ qua VD-386).
3. **§1.2 mới — số đo thực sau fix** (đối chiếu trực tiếp 3 log, không suy diễn):

   | Ca | Baseline `f48930ce` | Branch sau fix | Cây gộp `6450bb33` |
   |---|---|---|---|
   | `DOT` median | 15,480 ms | **0,384 ms** | **0,470 ms** |
   | `PLAIN` median | 0,278 ms | **0,239 ms** | 0,366 ms |
   | ratio | **55,73×** | 1,61× | **1,28×** |

   Số chốt theo đề bài/VD-390: DOT **15,48 → 0,384 ms (branch) / 0,470 ms (cây gộp)**; PLAIN
   **0,239 ms**; ratio **55,73 → 1,28**. Kết quả `['hien','ten','x']` / `['panic','print','pub']`
   và `all_equal_result=True` không đổi ⇒ fix hiệu năng, không đổi ngữ nghĩa.

   Nguồn (sha256 tính tại thời điểm ghi):
   - `/home/ps/vislogs/st364a-baseline-66.log` — `f34fce38c2e792b460c33000cdbdb9ec4aab4d25c530d28d5fe21e17db14f3f3`
   - `/home/ps/vislogs/st364a-after-66.log` — `dd7498052ceae62f471ad3767a0a30a4353b0dca19e78bda411a96532ebbc7dc`
   - `/home/ps/vislogs/final-main-st364a-after-66.log` — `daa57d22bdd1a548de462657c7577e88a14a4aed84b5dcb655903993b49d5f33`

   Ghi rõ: merge `6450bb33`; gate cuối `/home/ps/vislogs/final-main-st364a-fix-gate.log` **3969
   passed / 4 skipped** (baseline mới, cũ 3965); **vis-diff 100k miễn** (chỉ đụng `crates/vis-lsp/**`,
   không compiler/runtime/VM — VD-289), ca `vis-vm::diff_100k` trong gate vẫn PASS; R8 39/40,
   **0** `#![allow]`, **0** API công khai đổi.
4. **§3**: đổi tiêu đề thành "Thiết kế (đã hiện thực bởi ST-364a)" + note ngắn map tên hiện thực
   theo VD-390 §1 (`CacheThanhVien`, `tu_van_ban_sua_voi_cache`, 2 field `pub(crate)` trong `KetQua`).
   Nội dung thiết kế §3.1–§3.3 giữ nguyên làm bằng chứng.
5. **§5**: tiêu đề "Kiểm chứng (ST-364a đã chạy; VD-390 chốt)"; số gate 3965 → 3969, vis-diff ghi là
   đã miễn, mục đo lường ghi đã hoàn tất (§1.2).
6. **§6**: đánh dấu DONE cho a/b/c, thêm dòng trách nhiệm `ST-365c`; nợ `#66` do A0 đóng ở VD-390.
7. **§4 Caveat / rủi ro (8 hàng) GIỮ NGUYÊN**, đúng yêu cầu đề bài.

## 2. Cổng

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (`--- rules: OK`, rc 0) | `st365c-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS** (rc 0) — in `report-check: PASS (37 báo cáo, 556 hàng QUEUE phủ đủ)` | `st365c-report-check.log` | `bd3a443a6a7a2806ad62d23d10cc8a74442a396deba0c759ab3c7ea621856e45` |
| `git diff --check` | **sạch** (rc 0, 0 byte) | `st365c-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Cả ba log tại `/home/ps/vislogs/st365c-*.log`. Ghi chú: đề bài nêu mốc `37/560`, công cụ thực tế
in **556 hàng QUEUE** (khớp journal `st364c`); pass rc 0 ở cả hai lần nên không chặn. Không chạy
`gate`/`cargo`/`vis-diff` vì lane docs-only (VD-289). `rules` đã quét R1..R9 qua cả hai tệp mới.

## 3. Blocker / việc còn lại

Không blocker. Chỉ đụng `docs/design-66-cache.md` + journal, không xung đột lane a/b. Chờ Agent 0
review/merge `plan/st365c`; worktree & nhánh dọn theo VD-288 **sau khi** merge (không tự dọn ở đây).
