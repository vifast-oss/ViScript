<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-368c — docs-only: `docs/audit-conclusion-2026-11-29.md` bổ sung FIX THẬT #99

- **Nhánh** `plan/st368c`, worktree `/home/ps/viswt/st368c`, nền `main` `0d2cf7cc`
  (`[ST-00] QUEUE: them 4 hang ST-368a..d (VD-398)`). Worktree ban đầu đứng ở `60d5d028`
  (cha trực tiếp của `0d2cf7cc`, **0 commit riêng**) ⇒ đã `git merge --ff-only main` để lên đúng
  nền giao việc (chỉ thêm 4 hàng QUEUE, **không** chạm tệp docs đang sửa). **Không** đụng repo
  chính `/home/ps/ViScript`, **không** merge/push/tag vào `main`.
- **Lane**: docs-only, disjoint với `ST-367a` (code FIX THẬT `#99`), `ST-367b` (bằng chứng `#57`)
  và `ST-368a/b/d`. **0 dòng mã sản phẩm**, **0 test**, **0 crate mới**, **0 dep**, **0 `#![allow]`**,
  **không đụng `crates/`**. Chỉ sửa `docs/audit-conclusion-2026-11-29.md` + journal này; **không**
  sửa `SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*`, **không tự đóng/mở nợ nào**.
- **Nhiệm vụ**: tệp tổng kết đã merge ở Sóng 56 (`ST-367c`, nền 2 FIX THẬT `#66`/`#9`, sổ
  `6/189`, baseline `3971`) được cập nhật với kết quả FIX THẬT `#99` đã A0 chốt ở VD-397:
  HEAD `45f91b5f`, gate **3973/3973**, vis-diff 100k **lech=0**, repro 3 ca VM=interp,
  `format::Span` thêm `file_id`, golden churn 0, 8 sản phẩm + 17 test cơ học, R8 39/40.
  Sổ hiện hành **215 = 5 mở / 190 đóng / 16 / 3 / 1**, baseline **3973**. Ghi rõ `#23`/`#57`
  vẫn mở chờ A0.
- **Đĩa**: đầu **7,5 G**, cuối **6,6 G** (> ngưỡng dừng 5 G ⇒ không HOLD). `ST-309` vẫn
  `BLOCKED`, không tag, VD-289 tiếp diễn (không soak dài / fuzz 8h / lặp 3× full gate).

## 1. Thay đổi tài liệu

`docs/audit-conclusion-2026-11-29.md` từ 8 mục thành 9 mục:

1. **Phạm vi & nguồn sự thật** — cập nhật lane (`ST-367c` gốc + `ST-368c` cập nhật), DECISIONS
   VD-389…398, mốc HEAD `45f91b5f` + `[ST-00] 60d5d028` + `[ST-00] 0d2cf7cc`.
2. **Bức tranh quyết định** — thêm Sóng 56 chốt **VD-397** (`45f91b5f`, **3973**, `5/190`, `#99`
   FIX THẬT đóng) và Sóng 57 mở (**VD-398**, `#23`/`#57` giữ mở).
3. **FIX THẬT `#66`** / 4. **FIX THẬT `#9`** — giữ nguyên.
5. **FIX THẬT `#99` (mới)** — root cause `Span` 2 trường ⇒ VM `file=0`; 8 tệp sản phẩm
   (`format.rs` + `file_id:u16`, `encode`/`decode` +2 byte/span, `codegen/f.rs`, `verify.rs`,
   `vm/exec.rs::Span::new_file`, `cli/ho_tro.rs` heuristic chỉ cho `(0,0)`, `loader/cache.rs` đổi
   nhãn `PHIEN_BAN`), 17 test cơ học (2 test mới trong aggregator có sẵn), golden churn 0,
   "VBC1 bump" = nhãn cache (MAGIC/VERSION/SO_THE giữ nguyên), 0 dep / 0 `#![allow]`, R8 39/40.
   Repro cây gộp: `covered` `util.vis:1:23`, `hai-module` `util.vis:3:5`, `mot-module`
   `util.vis:3:5` — VM=interp ở cả 3 ca, exit 101/`VS0502` không đổi. Cổng gate 3973/3973 +
   diff 100k `lech=0` (bắt buộc, đụng bytecode/VM).
6. **Các góc vẫn mở** — bỏ `#99` (đã sang §5), giữ `#57`/`#23` chờ A0; cập nhật `#57` scaling
   12→250 ms / VS0208 1/1/1 đã gói ở `ST-367b`.
7. **Chỉ số sổ** — **215 = 5/190/16/3/1**, baseline **3973** (3965→3969→3971→3973), R8 39/40
   (8/15), report-check **37/572**.
8. **Bảng bằng chứng** — thêm 5 artefact #99 kèm sha256.
9. **Trách nhiệm** — A0 đã chốt Sóng 56;Builder không tự đóng nợ; `#23`/`#57` chờ A0 ở Sóng 57.

## 2. Bằng chứng FIX #99 đối chiếu bằng `sha256sum`

| Log | sha256 | Kết luận |
|---|---|---|
| `st367a-repro-before-fix.log` | `f0cd2943cdd9e5f316a93b2a7f21c8df3b816723e82eaa44a16a28caabb9f782` | 3 ca đỏ: VM `main.vis:1:23`/`main.vis:4:5` vs interp `util.vis` |
| `final-main-st367a-fix99-repro.log` | `adaf986fe2a80412b9fff41bdadb688016737a7f4654e8ea5c5310f46a1c4632` | **3 ca VM=interp `util.vis`**, `VERDICT: PASS`, HEAD `45f91b5f` |
| `target/debug/vis` (cây gộp) | `417f002e030bc7834518f8d5b017ef9c1a4843a8b06855f59dde667c6ff4ba9c` | binary repro #99 |
| `final-main-st367a-fix99-gate.log` | `75874b1ef7e44cc47f2a97d2747412c44e1b03a11fd06a34ed9128be7f77a1a4` | **3973/3973**, 4 skip |
| `final-main-st367a-fix99-diff.log` | `bfb457fdaa4141d68edfda8b9c319cd12e67510a13cf5b7c9cc06644505a0e3c` | **`lech=0`** N=100000 (và N=2000), 7/7 test |

> Nguồn sự thật repro là log cây gộp `final-main-st367a-fix99-repro.log` — log branch
> `st367a-repro-after-fix.log` có bảng summary stale pre-fix (VD-397).

## 3. Cổng lát này

| Kiểm | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` | **OK** (cargo 1.100.0 được chọn; PATH 1.93.1 quá cũ) | `/home/ps/vislogs/st368c-rules.log` |
| `python3 test/report/check_report.py --all` | **PASS (37 báo cáo, 572 hàng QUEUE phủ đủ)** | `/home/ps/vislogs/st368c-report-check.log` |
| `git diff --check` | sạch (0 byte) | `/home/ps/vislogs/st368c-diff-check.log` |

Trước khi fast-forward lên `0d2cf7cc`, report-check chạy thật cho **37/568** (QUEUE chưa có 4 hàng
`ST-368a..d`); sau khi lên đúng nền giao việc cho **37/572** — cả 2 lần PASS, log cuối cùng là
`/home/ps/vislogs/st368c-report-check.log`. Không chạy `vis-diff` vì **0 dòng mã đổi**, không đụng
compiler/runtime/VM (VD-289) ⇒ `lech` = **N/A**, không phải `0` đo được.

## 4. Bàn giao

- Commit: `[ST-368c] docs: audit-conclusion them #99 fix`.
- **Không** merge/push/tag; repo chính nguyên vẹn. Worktree/nhánh dọn theo VD-288 sau khi A0 chốt.
- Tài liệu **không tự đóng nợ**: A0 đã đóng `#99` riêng bằng `[ST-00]` (VD-397); `#23`/`#57`
  vẫn mở chờ A0 ở Sóng 57. Sổ **215 = 5/190/16/3/1**, baseline **3973**.
