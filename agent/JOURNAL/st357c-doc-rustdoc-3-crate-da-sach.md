<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-357c — rustdoc 3 crate (`vis-runtime`/`vis-loader`/`vis-plugin-host`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st357c`, worktree `/home/ps/viswt/st357c`. Đề bài ghi nền `main c612a06f`;
  HEAD checkout ban đầu là `a8cbfd9c` (`[ST-00] VD-374: chot Song 45 ... + VD-375 mo Song 46`)
  — **1 commit trước** nền đề bài. `c612a06f` (`[ST-00] QUEUE: them 4 hang ST-357a..d (VD-375)`)
  là con trực tiếp của `a8cbfd9c` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only main`; nhánh không có
  commit riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không** merge
  vào `main`, **không** push/tag). Mọi cổng chạy tại HEAD `c612a06f`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st357c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-runtime`, `vis-loader`, `vis-plugin-host` — đúng tên đề bài, đều tồn tại
  trong `crates/`; cả 3 được `Documenting` thật ở **cả hai** lượt (target riêng, sạch) ⇒ không phải
  cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st357c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. `CARGO_TARGET_DIR` riêng
  (`target-doc-before` / `target-doc-final`) cho 2 lượt doc để log thể hiện đủ 3 crate và loại
  cache; sẽ xoá 2 target tạm sau khi xong. Đĩa đầu **15 G** → cuối **8,3 G** (> ngưỡng dừng 5 G).

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st357c-doc-before.log`, **rc 0**, HEAD
`c612a06f`, `CARGO_TARGET_DIR=/home/ps/vistmp/st357c-tmp/target-doc-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-runtime -p vis-loader -p vis-plugin-host --no-deps
```

Cả 3 crate đều `Documenting`, `Finished ... in 3.25s`, sinh `index.html` cho cả 3, **0 error /
0 warning** (đã quét log bằng `grep -iE 'warning|error|broken'` ⇒ không có dòng nào).
`-D rustdoc::broken-intra-doc-links` implied bởi `-D warnings` ⇒ không có link nội bộ hỏng thật
để repro cũng như để sửa. Kết luận: **đã sạch**, bỏ qua bước sửa doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff --stat` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `c612a06f`, target sạch `target-doc-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st357c-doc-before.log` | `e0c641b1def99883bc661140371c3b9075935964aedaddbbe0b467ad412412f7` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st357c-doc.log` | `a9107f4b4cb29c0b666d1a6be81e4f04fa65e1575d038a23b42a25266c779347` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (không có dòng diff) | `st357c-fmt.log` | `7e1cd69fab85528649b3c67810caed1f9db026f90623c7d226ea1477c93b6a46` |
| `./vis-dev gate --fast` (HEAD `c612a06f`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 528 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped / 2 slow**, doc-test OK + `gate --fast: PASS` | `st357c-gate.log` | `2698fd751cc53b88a2168d58caa1fa8606c64de47a86ccc7ea5316e304fa0e18` |

Log đặt tại `/home/ps/vislogs/st357c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `c612a06f`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
