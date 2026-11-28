<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-361c — rustdoc 3 crate (`vis-bytecode`/`vis-conformance`/`vis-plugin-abi`): **đã sạch, 0 link sửa** (docs-only)

- **Nhánh** `plan/st361c`, worktree `/home/ps/viswt/st361c`. Đề bài ghi nền `main a5556a1a`;
  HEAD checkout ban đầu là `8de6ea91` (`[ST-00] VD-382: chot Song 49 ... + VD-383 mo Song 50`)
  — **1 commit trước** nền đề bài. `a5556a1a` (`[ST-00] QUEUE: them 4 hang ST-361a..d (VD-383)`)
  là commit ngay sau đó, chỉ đổi `agent/QUEUE.md` (4 dòng thêm, trong đó có hàng ST-361c). Đã
  **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài (`git merge --ff-only a5556a1a`;
  nhánh không có commit riêng ⇒ ff thuần, **không** tạo merge commit; **không** đụng repo chính —
  `main` vẫn ở `03d44a3b` và không bị động vào — **không** merge vào `main`, **không** push/tag).
  Mọi lượt dưới đây chạy lại từ đầu tại HEAD `a5556a1a`.
- **Lane**: journal này + 4 log (`/home/ps/vislogs/st361c-{doc-before,doc,fmt,gate}.log`).
  **0** dòng doc-comment đổi, **0** dòng mã sản phẩm, **0** đổi code/API, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đụng SPEC/sổ nợ/QUEUE
  (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy `vis-diff` (đề bài cấm vì
  doc-only). Không sửa gì vì baseline đã sạch — đúng chỉ thị "nếu sạch thì journal 'đã sạch',
  KHÔNG sửa".
- **Tên crate**: `vis-bytecode`, `vis-conformance`, `vis-plugin-abi` — đúng tên đề bài, cả 3 đều
  tồn tại trong `crates/` và được `Documenting` thật ở **cả hai** lượt doc (target riêng, sạch)
  ⇒ không phải cache.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`), `TMPDIR=/home/ps/vislogs/st361c-tmp`
  (thư mục riêng cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs `/tmp`), `CARGO_BUILD_JOBS=2`.
  `CARGO_TARGET_DIR` riêng (`target-before` / `target-doc-final` / `gate-target`) cho 3 lượt để
  log thể hiện đủ 3 crate và loại cache. Đĩa đầu **14 G** → thấp nhất **7,0 G** (> ngưỡng dừng 5 G);
  đã xoá 3 target tạm sau khi xong, về lại **9,1 G**.

## 1. Repro-first — chạy lệnh trước (không sửa gì trước khi có lỗi thật)

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st361c-doc-before.log`, **rc 0**, HEAD
`a5556a1a`, `CARGO_TARGET_DIR=/home/ps/vislogs/st361c-tmp/target-before` riêng):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-bytecode -p vis-conformance -p vis-plugin-abi --no-deps
```

Cả 3 crate đều `Documenting`, `Finished ... in 3.35s`, sinh `index.html` cho cả 3, **0 error /
0 warning** (quét log bằng `grep -icE 'warning|error'` ⇒ **0**; `grep -iE 'broken|unresolved'`
không có dòng nào). `-D rustdoc::broken-intra-doc-links` được implied bởi `-D warnings` ⇒ không
có link nội bộ hỏng thật để repro cũng như để sửa. Kết luận: **đã sạch**, bỏ qua bước sửa
doc-comment.

## 2. Sửa doc-comment tối thiểu — **không cần sửa**

Không có `file:dòng` nào để sửa. **Số link rustdoc đã sửa: 0** (0 public sai path → `crate::...`,
0 private → code span). `git diff` với nội dung sản phẩm: rỗng. Lệnh cấm đều không vi phạm:
không `#![allow(...)]`, không đổi code/API, không thêm dep, không thêm tệp `.rs` cấp 1 (R8).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `a5556a1a`, target sạch `target-before`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st361c-doc-before.log` | `8d8d5d0f5f21fd9860e802d9e61d67f237804b9be21c219a3a34f60306a8edef` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (kiểm chứng, target sạch `target-doc-final`) | **rc 0**, cả 3 crate `Documenting`, **0 warning / 0 error** | `st361c-doc.log` | `ca93ef0980c7728104de9404fb902ec1da23a229c8f71505100146d0cd65e236` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 dòng diff) | `st361c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD `a5556a1a`, `CARGO_TARGET_DIR=/home/ps/vislogs/st361c-tmp/gate-target`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), self-test case âm OK, report-check **37 báo cáo / 544 hàng QUEUE** (4 hàng thêm ở nền `a5556a1a`), doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20** xanh, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK + `gate --fast: PASS` | `st361c-gate.log` | `eb6452232ef97368bc661b8305a27b3266557ce0860b7ccba5e2615ea28a06e3` |

Log đặt tại `/home/ps/vislogs/st361c-{doc-before,doc,fmt,gate}.log`.
**Doc exit cuối cùng: 0** (số link sửa 0; baseline đã sạch nên không còn gì phải chạy lại).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff` (đề bài
cấm vì doc-only). Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự
dọn ở đây). Lưu ý cho A0: nhánh đã được fast-forward lên đúng nền đề bài `a5556a1a`; commit này
chỉ thêm journal, **không đổi mã/doc-comment nào**, không ảnh hưởng code/API/cổng, có thể
cherry-pick/merge vào `main` không xung đột nếu cần.
