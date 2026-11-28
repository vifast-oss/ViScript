<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-353c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st353c`, worktree `/home/ps/viswt/st353c`. Đề bài ghi nền `main 3eaf8343`;
  HEAD checkout ban đầu là `542323da` (`[ST-00] VD-366: chot Song 41 (dong #103/#105/#106,
  so 19/176) + VD-367 mo Song 42`) — **1 commit trước** nền đề bài. `3eaf8343`
  (`[ST-00] QUEUE: them 4 hang ST-353a..d (VD-367)`) là nền đúng, là con trực tiếp của
  `542323da` và chỉ đổi `agent/QUEUE.md` (4 dòng thêm). Đã **fast-forward con trỏ nhánh**
  trong worktree lên đúng nền đề bài (`git merge --ff-only 3eaf8343`; nhánh không có commit
  riêng ⇒ ff thuần, **không** tạo merge commit, **không** đụng repo chính, **không** merge vào
  `main`, **không** push/tag). `git diff --name-only 542323da HEAD` chỉ chạm `agent/QUEUE.md`
  ⇒ **0 dòng mã** khác nhau giữa nền và HEAD checkout. Mọi cổng cuối chạy lại tại HEAD
  `3eaf8343`.
- **Lane**: journal này + 5 log (`/home/ps/vislogs/st353c-{doc-before,doc-final,fmt,gate}.log`
  + `st353c-doc-fresh.log` tùy chọn). **0** dòng mã sản phẩm, **0** doc-comment, **0** dep
  (DAG giữ nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không**
  đổi code/API, **không** đụng SPEC/sổ nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự
  đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-syntax`, `vis-conformance`, `vis-core` — đúng tên đề bài, đều tồn tại
  trong `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt fresh-target (target
  riêng ⇒ không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `TMPDIR=/tmp/opencode/st353c-tmp` (thư mục riêng
  cùng đĩa `/dev/nvme0n1p2`, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`. Đĩa đầu **12 G** →
  cuối **16 G** (> ngưỡng dừng 5 G; target tạm fresh-doc/final-doc đã xoá sau kiểm). UTC
  `2026-11-28 20:23` (T7 `05:23` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st353c-doc-before.log`, **rc 0**, HEAD đã
ff lên `3eaf8343`):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-syntax -p vis-conformance -p vis-core --no-deps
```

- Cả **3 crate** đều `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE ': error|: warning|error\[|warning:|unresolved|broken|private intra-doc'` không
  trả kết quả. **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ,
  không có item private bị link trực tiếp, không có item public sai path. Đề bài ghi các crate
  này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR=/tmp/opencode/st353c-tmp/target-fresh-doc`
  riêng ⇒ vẫn **rc 0 / 0 warning / 0 error**, cả 3 crate `Documenting` lại; thư mục target tạm
  đã xoá sau khi kiểm. Kết luận: **đã sạch thật** (số link rustdoc cần sửa: **0**).

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Nếu đã sạch thì journal 'đã sạch', KHÔNG sửa"; "Link resolve thật ⇒ không
sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả dạng
code span (item private) hay `crate::...` (item public sai path). `git status` sạch sau các
cổng. **Số link rustdoc đã sửa: 0** (không có link cần sửa). Không vi phạm lệnh cấm: không
`#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `3eaf8343`, fresh target) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st353c-doc-before.log` | `803f21809c74a204f76d1728ce3d91ce0250ace65a1998751a08e606590affce` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `3eaf8343`, fresh target) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st353c-doc-final.log` | `a90afe2fcab4f22342a5c5c154cb2f89243756edcfbf30ef320717eeb3061a3a` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st353c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `3eaf8343`) | **rc 0 — PASS**: `vis-dag-check` OK (23 crate / 5 tầng, 0 cạnh cấm), toolchain PASS (1.100.0), report-check **37 báo cáo / 512 hàng QUEUE**, self-test case âm OK, doc-examples **31 khối** (26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), readme-examples **20/20**, `vis-dev check: PASS`, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st353c-gate.log` | `b94954b9137623d25236ffe1e4a3a81e09c5fbec401f9f1af0487831518e876c` |

Log đặt tại `/home/ps/vislogs/st353c-{doc-before,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `3eaf8343`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
