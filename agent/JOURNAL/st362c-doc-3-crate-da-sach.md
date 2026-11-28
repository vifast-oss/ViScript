<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-362c — rustdoc 3 crate (`vis-host-native`/`vis-runtime`/`vis-interp`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st362c`, worktree `/home/ps/viswt/st362c`. Đề bài ghi nền `main ac0918ac`;
  HEAD checkout ban đầu là `9ddced92` (`[ST-00] VD-384: chot Song 50 ... + VD-385 mo Song 51`)
  — **1 commit trước** nền đề bài. `ac0918ac` (`[ST-00] QUEUE: them 4 hang ST-362a..d (VD-385)`)
  là con trực tiếp của `9ddced92` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm, trong đó có hàng
  ST-362c). Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài
  (`git merge --ff-only ac0918ac`; nhánh không có commit riêng ⇒ ff thuần, **không** tạo merge
  commit; **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi lượt
  dưới đây chạy lại từ đầu tại HEAD `ac0918ac`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st362c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-host-native`, `vis-runtime`, `vis-interp` — đúng tên đề bài, cả 3 đều tồn tại
  trong `crates/` và được `Documenting` thật ở **cả hai** lượt doc (target riêng, sạch) ⇒ không phải
  cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`, toolchain ghim
  **1.100.0** (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`), `TMPDIR=/home/ps/vislogs/st362c-tmp`
  (thư mục riêng cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs `/tmp`), `CARGO_BUILD_JOBS=2`.
  `CARGO_TARGET_DIR` riêng (`target-before` / `target-doc-final` / `gate-target`) cho 3 lượt để log
  thể hiện đủ 3 crate và loại cache. Đĩa đầu **13 G** → thấp nhất **7,8 G** (> ngưỡng dừng 5 G);
  đã xoá 3 target tạm sau khi xong, về lại **9,7 G** (log ngoài repo vẫn giữ nguyên).

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st362c-doc-before.log`, **rc 0**, HEAD
`ac0918ac`, `CARGO_TARGET_DIR=/home/ps/vislogs/st362c-tmp/target-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-host-native -p vis-runtime -p vis-interp --no-deps
```

Cả 3 crate đều `Documenting`, `Finished ... in 2.30s`, sinh `index.html` cho cả 3, **0 error /
0 warning** (quét log bằng `grep -icE 'warning|error'` ⇒ **0**; `grep -iE 'broken|unresolved|failed'`
không có dòng nào). `-D rustdoc::broken-intra-doc-links` được implied bởi `-D warnings` ⇒ không có
link nội bộ hỏng thật để repro cũng như để sửa. Kết luận: **đã sạch**, bỏ qua bước sửa doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `ac0918ac`, target sạch `target-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st362c-doc-before.log` | `7789f4e8b87629a691895d733388fed8b860b2a25baa40fa57e11505157d5cbe` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error**, 0 broken/unresolved | `st362c-doc.log` | `229f621a52cb72270b4882f81cfc1a4180130e84a787ff9ef1d3c173ac2c80d9` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 dòng diff) | `st362c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `ac0918ac`, `CARGO_TARGET_DIR=/home/ps/vislogs/st362c-tmp/gate-target`) | **rc 0 — PASS**: `vis-dev` chọn cargo `/home/ps/.cargo/bin/cargo` 1.100.0, luật R1..R10 OK, DAG 5 tầng OK, toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 548 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20** xanh, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st362c-gate.log` | `9c6b1e616df800b23e3be1ece3df9702bff616f68e1c47245303763f58d44029` |

Log đặt tại `/home/ps/vislogs/st362c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `ac0918ac`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
