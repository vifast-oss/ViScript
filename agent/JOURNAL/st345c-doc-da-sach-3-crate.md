<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-345c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st345c`, worktree `/home/ps/viswt/st345c`. HEAD checkout ban đầu `15aad3a8`
  (`[ST-00] VD-350: chot Song 33 ... + VD-351 mo Song 34`).
  Đề bài ghi nền `main 83ee57a8`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`83ee57a8 [ST-00] QUEUE: them 4 hang ST-345a..d (VD-351)`, `15aad3a8` là ancestor,
  `merge-base = 15aad3a8`, chỉ đổi `agent/QUEUE.md`, **không** đụng 3 crate mục tiêu).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `83ee57a8`
  (`git merge --ff-only main`, không tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push/tag). Mọi cổng dưới đây chạy lại tại HEAD cuối `83ee57a8`.
- **Lane**: journal này + 4 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không** chạy
  `vis-diff` (doc-only). (`grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc|allow\(missing_docs'`
  trên cả 3 crate mục tiêu không trả kết quả — không có cơ chế nào che warning rustdoc.)
- **Tên crate**: `vis-http`, `vis-lsp`, `vis-plugin-host` — đúng tên đề bài (hàng QUEUE ST-345c),
  đều tồn tại trong `crates/`; cả 3 được `Documenting` thật ở cả lượt target sạch lẫn lượt cuối
  (không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st345c-tmp` (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải
  tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **17 G** → cuối **13 G**
  (> ngưỡng dừng 5 G). UTC `2026-11-28 18:19` (T7 `03:19` JST 2026-11-29 — cuối tuần,
  khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st345c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-http -p vis-lsp -p vis-plugin-host --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` (**3,60 s** với
  `CARGO_TARGET_DIR` riêng `/home/ps/vislogs/st345c-tmp/target-fresh-doc`) —
  **0 warning / 0 error** thật, sinh doc index + 2 tệp. `grep -inE '^error|^warning|: error|:
  warning|error\[|warning:|unresolved|broken'` không trả kết quả. **Không có `file:dòng`
  nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng (xem trên) ⇒ vẫn **rc 0 /
  0 warning / 0 error**, cả 3 crate được `Documenting` lại; thư mục target tạm (59 M) đã xoá
  sau khi kiểm để tiết kiệm đĩa. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public
sai path). `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước, target sạch) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st345c-doc-before.log` | `2a261afb8f9c0efe74c12bad0b55a0a9ad6d804c50889d05a1e85673fac6bf67` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `83ee57a8`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st345c-doc-final.log` | `4aaf282b1424cc5829774bb322c10ba080155f3121da491f0794e01d4a8988b0` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st345c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 480 hàng QUEUE** (nền mới `83ee57a8` thêm 4 hàng ST-345a..d), L0 nextest **3956 passed / 4 skipped** (67,228 s), doc-test OK | `st345c-gate.log` | `ef6303751e009c11787ce479c7a0c15e3d8467c3a8b163945778aa4b12a2832a` |

Log đặt tại `/home/ps/vislogs/st345c-{doc-before,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main 83ee57a8` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
