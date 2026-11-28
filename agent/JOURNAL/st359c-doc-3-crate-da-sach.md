<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-359c — rustdoc 3 crate (`vis-hir`/`vis-types`/`vis-bytecode`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st359c`, worktree `/home/ps/viswt/st359c`. Đề bài ghi nền `main aeaedfa3`;
  HEAD checkout ban đầu là `57a1e312` (`[ST-00] VD-378: chot Song 47 ... + VD-379 mo Song 48`)
  — **1 commit trước** nền đề bài. `aeaedfa3` (`[ST-00] QUEUE: them 4 hang ST-359a..d (VD-379)`)
  là con trực tiếp của `57a1e312` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward
  con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only aeaedfa3`; nhánh không
  có commit riêng ⇒ ff thuần, **không** tạo merge commit; **không** đụng repo chính — `main` lúc
  kết thúc đã tiến lên `c378afad` và không bị động vào — **không** merge vào `main`, **không**
  push/tag). Mọi cổng chạy lại từ đầu tại HEAD `aeaedfa3`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st359c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-hir`, `vis-types`, `vis-bytecode` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở **cả hai** lượt (target riêng, sạch) ⇒ không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vistmp/st359c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. `CARGO_TARGET_DIR` riêng
  (`target-doc-before` / `target-doc-final`) cho 2 lượt doc để log thể hiện đủ 3 crate và loại
  cache; đã xoá 2 target tạm + thư mục TMPDIR sau khi xong. Đĩa đầu **14 G** → cuối **7,8 G**
  (> ngưỡng dừng 5 G).

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st359c-doc-before.log`, **rc 0**, HEAD
`aeaedfa3`, `CARGO_TARGET_DIR=/home/ps/vistmp/st359c-tmp/target-doc-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-hir -p vis-types -p vis-bytecode --no-deps
```

Cả 3 crate đều `Documenting`, `Finished ... in 2.19s`, sinh `index.html` cho cả 3, **0 error /
0 warning** (đã quét log bằng `grep -iE 'warning|error|broken|unresolved'` ⇒ không có dòng nào).
`-D rustdoc::broken-intra-doc-links` implied bởi `-D warnings` ⇒ không có link nội bộ hỏng thật
để repro cũng như để sửa. Kết luận: **đã sạch**, bỏ qua bước sửa doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `aeaedfa3`, target sạch `target-doc-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st359c-doc-before.log` | `cc94b481f10c4c1b4de9f53642f949a8afb9fe390632ee6b55e1c61e8524da4b` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st359c-doc.log` | `90a77cc58f83a3d8edaa33608b3971e5db5edf7048149c1d9d2635462f623af8` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 dòng diff) | `st359c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `aeaedfa3`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 536 hàng QUEUE**, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples OK, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st359c-gate.log` | `3a6f0170d74c5be9e4b864b6dfdecef79c1b8ba2d7541a51f3c494bc4d75ac24` |

Log đặt tại `/home/ps/vislogs/st359c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `aeaedfa3`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
