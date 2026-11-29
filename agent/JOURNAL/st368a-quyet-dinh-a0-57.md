<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-368a — gói QUYẾT ĐỊNH A0 cho `#57` (journal-only): 2 lựa chọn, khuyến nghị (a) chốt kèm caveat đo được

- **Nhánh** `plan/st368a`, worktree `/home/ps/viswt/st368a`. Nền đề bài `main` **`0d2cf7cc`**
  (`[ST-00] QUEUE: them 4 hang ST-368a..d (VD-398)`). HEAD checkout ban đầu là `60d5d028`
  (`VD-397: chot Song 56 … + VD-398 mo Song 57`) — **1 commit trước** nền đề bài; `0d2cf7cc`
  là con trực tiếp, chỉ đổi đúng 4 hàng `ST-368a..d` trong `agent/QUEUE.md` (docs-only).
  Đã đưa con trỏ nhánh lên đúng nền `0d2cf7cc` bằng `git merge --ff-only` (fast-forward thuần,
  **không** tạo merge commit, **không** đụng repo chính, **không** merge vào `main`, **không**
  push/tag). Mọi cổng chạy tại HEAD `0d2cf7cc`.
- **Lane**: journal-only, **disjoint** với `b` (`#23` repro góc connect), `c` (docs audit #99),
  `d` (HEAD hygiene). **Không sửa mã**, **không đổi VM**, **không** sửa `agent/SO-NO.md` /
  `QUEUE.md` / `DECISIONS.md` / `SPEC*` (VD-279); `#57` giữ nguyên `mở` cho A0 chốt tại **VD-399**.
  **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 38 `crates/*/tests/*.rs` + 1
  `vis-host-linux/tests/*.rs`; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** chạy `vis-diff`
  (0 dòng mã sản phẩm đổi) ⇒ `lech` = **N/A** (VD-289 Phát triển Kiến trúc).
- **Môi trường**: **không build lại nặng cho repro** — dùng 3 log có sẵn (xem §1). Gate tự build
  riêng `TMPDIR=/home/ps/vistmp/st368a-tmp` (đĩa, không tmpfs),
  `CARGO_TARGET_DIR=/home/ps/vistmp/final-st367b-target` (**tái dùng** target cùng mã nguồn để
  tiết kiệm đĩa), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `RUSTUP_TOOLCHAIN=1.100.0` (`vis-dev` tự chọn `/home/ps/.cargo/bin/cargo` 1.100.0).
  Đĩa đầu **7,5 G** → cuối **6,5 G** (> ngưỡng dừng 5 G ⇒ không HOLD vì disk).

## 1. Kiểm chứng 3 log có sẵn — tồn tại + sha khớp

Artifact nằm ngoài repo (R7). Giá trị kỳ vọng lấy nguyên văn từ `st367b-evidence-cho-a0-57.md`
(dòng 33–35, 46–47). Log tổng hợp đối chiếu:
`/home/ps/vislogs/st368a-evidence-a0-57.log` (sha
`7bf4714024a52c288944b18c31713f1df2db31e9c2bbbf45bf9f49e3654f0a35`).

| Artifact | Kích thước | sha256 đo lại | Khớp journal gốc? |
|---|---:|---|---|
| `/home/ps/vislogs/st367b-evidence-scaling.log` | 2695 B | `4960442cc1d5ba06e165ee93d96ff0a0dd5327fc1f1c8e28bfa62a5239ee9f5c` | **YES** (ST-367b) |
| `/home/ps/vislogs/st356b-repro-57.log` | 2451 B | `a11bebfbf6bfd05789a5f57aa3d5db34d164a2b41af930be5b523e0e93dad489` | **YES** (ST-356b) |
| `/home/ps/vislogs/st356b-repro-57-strace.log` | 811 B | `46e22dd459b37da4caad029d1b5ceb0921d420717e7d0a3cfe315d60ec0aad5c` | **YES** (ST-356b) |

**3/3 khớp, không log nào bị thay đổi** ⇒ dùng lại được, không cần build/repro lại.

## 2. Tóm tắt bằng chứng (không tự sinh thêm số)

| Nguồn | Đọc được gì |
|---|---|
| ST-356b `repro-57.log` + `-strace.log` | 3 lần chạy `wall_ms=7 exit=0`, `VS0208 1/1/1`, stdout `{[a]: 1}`, `.vbc` mtime không đổi; strace cache ấm `2× openat` nguồn rồi mới `1× openat` `.vbc` ⇒ **cache codegen hit thật nhưng frontend chạy lại**. |
| ST-367b `evidence-scaling.log` | `let` phẳng N dòng: 200 / 2 000 / 5 000 dòng → wall **12 / 64 / 232 ms** (lần 1), `VS0208 1/1/1` ở mọi N, `steps 412 / 4012 / 10012`, `.vbc` mtime không đổi; strace N=5000 cùng thứ tự `2× nguồn → 1× .vbc`. Chi phí lặp tăng theo nguồn ⇒ **parse/lower/tyck**, không phải overhead cố định của CLI. |
| ST-354a / VD-370 (fix VD-390) | `vis-lsp/analysis/host.rs` có `kq_cache: HashMap<uri,(text,Rc<KetQua>)>` — **LSP đã cache `KetQua`**, gap 68× của đường phân tích editor đã fix ở VD-390; completion sentinel `#66` là góc khác. |
| `run_cmd.rs` / `cache.rs` / `modules/state.rs` (đọc lại, không sửa) | Nguồn `read_to_string` vô điều kiện; fast-path cache v1 đã bị BỎ (ST-87b/VD-109, nhánh chết do lệch khoá); `khoa_multi` xây khoá từ **output frontend** ⇒ muốn tra cache phải chạy frontend trước; `cache_phu` là `thread_local!` theo tiến trình ⇒ **không có cache frontend liên tiến trình**. |

⇒ `--vm` CLI là **một lần parse cho mỗi lời gọi tiến trình** (inherent). LSP (tiến trình dài hạn)
đã cache. **Không có lỗi correctness**: stdout / exit / steps như nhau ở mọi lần, mọi kích thước.

## 3. Bàn giao A0 — **2 lựa chọn; khuyến nghị (a)**

Builder **không tự đóng nợ** (VD-279). Đây là tiền đề để A0 chốt `#57` tại **VD-399**.

### (a) — **KHUYẾN NGHỊ**: CHỐT "đúng thiết kế / hết hạn, kèm caveat đo được" bằng VD mới

- Căn cứ: kiến trúc hiện hành cố ý **luôn chạy frontend, chỉ cache codegen** (ST-87b xoá fast-path
  v1 vì nhánh chết); `--vm` CLI là một lần parse mỗi tiến trình, không có đường bỏ frontend;
  LSP đã cache `KetQua` (VD-370/VD-390) nên editor không chịu chi phí lặp; **không hồi quy
  correctness**.
- **Caveat đo được bắt buộc ghi trong VD** (không được tuyên bố "đã cache frontend"):
  tệp nhỏ ~**7 ms**/lần (ST-356b/365b); tệp lớn **~12 → ~68 → ~250 ms** theo 200 → 2 000 →
  5 000 dòng (ST-367b scaling); warm run vẫn `VS0208 1/1/1` + `2×` mở nguồn. Đây là "chi phí
  frontend lặp **được chấp nhận**", không phải "frontend đã được cache liên tiến trình".
- Cách chốt: VD mới ghi nhận caveat + giữ `#57` ở trạng thái đóng theo hướng "đúng thiết kế",
  không đổi VM, không đổi `SO-NO.md` số liệu lịch sử.

### (b) — Tài trợ task riêng "cache frontend liên tiến trình"

- Khi nào chọn: A0 đánh giá chi phí lặp trên tệp lớn là đáng fix thật. Cần A0 chốt:
  (1) khoá `(rel, text/mtime, mode, deps, bảng thẻ, PHIEN_BAN)` + invalidate khi đổi compiler;
  (2) chỉ định path được bỏ frontend (tối thiểu `--vm` cache ấm, không đổi warning/diag), đồng bộ
  `cache::khoa_multi`;
  (3) xử lý các nhánh vẫn cần frontend mỗi lần (chẩn đoán / `Severity::Warning` `VS0208`,
  `--tap`, `--dump-deps`, `--sandbox-check` / `--dry`, `use pkg.*` / strict-caps, `--stdin`
  (VD-270 vốn tắt cache), LSP cache phiên `#81`);
  (4) ca đỏ-trước + gate 3 OS + `vis-diff` `lech=0` + bump `PHIEN_BAN`; đóng `#57` khi repro
  chuyển sang "lần 2 không còn `VS0208` / loader không mở lại nguồn".
- **Blast radius** toàn bộ compiler/runtime/VM + 3 OS ⇒ **VD-289 chế độ Phát triển Kiến trúc:
  Builder KHÔNG tự refactor lớn**; chỉ A0 cấp task riêng (không tự làm trong Sóng 57).

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` ⇒ **PASS, `GATE_EXIT=0`**, log `/home/ps/vislogs/st368a-gate-fast.log`
(4297 dòng, sha `8b737ca84e2924aa7669f42dad5a4bbed74e1b0ad70c5114afedef28672acf8c`, kèm
`.exit` + `.sha256`):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: 20/20` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **572** hàng QUEUE phủ đủ) |
| L0 test | `Summary [104.722s] 3973 tests run: 3973 passed, 4 skipped`; `--- L0 test: OK` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

Đúng baseline **3973/3973, 4 skip** của VD-397 ⇒ không hồi quy. **Không chạy
`VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM
(VD-289) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain` và `git diff --stat`
rỗng trước gate; sau gate vẫn rỗng (trước khi ghi journal này); `git diff --stat 0d2cf7cc...HEAD`
rỗng. Đĩa đầu **7,5 G** → cuối **6,5 G** (> 5 G). R8 **39/40**, 0 tệp `.rs` cấp 1 mới.

## 5. Phạm vi lát & sổ nợ

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**, R8 **39/40**. Repo chính nguyên
vẹn, **không** merge/push/tag. Sổ `agent/SO-NO.md` giữ nguyên `#57 = mở` cho A0 quyết; với các nợ
khác (`#23`, `#99`) **không tự đóng**; không tuyên bố phát hành; VD-289 (Phát triển Kiến trúc)
tiếp diễn. Chỉ gói bằng chứng + 2 lựa chọn để **A0 chốt tại VD-399**.

- Commit: `[ST-368a] journal: #57 quyet-dinh-A0` (chỉ tệp journal này).
- Evidence: `/home/ps/vislogs/st368a-evidence-a0-57.log` (sha `7bf47140…`), kế thừa 3 log đã
  kiểm chứng ở §1.
- Gate: `st368a-gate-fast.log` — PASS **3973/3973**, 4 skip, exit 0, sha `8b737ca8…`.
