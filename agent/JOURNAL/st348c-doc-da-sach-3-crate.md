<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-348c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st348c`, worktree `/home/ps/viswt/st348c`. Đề bài ghi nền `main 5aa4eff4`;
  HEAD checkout ban đầu là `703e2f43` (`[ST-00] VD-356: chot Song 36 ... + VD-357 mo Song 37`)
  — **1 commit trước** nền đề bài. `5aa4eff4` (`[ST-00] QUEUE: them 4 hang ST-348a..d (VD-357)`)
  là nền đúng, `main` hiện đã hơn lên `5aa4eff4`. Đã **fast-forward con trỏ nhánh** trong worktree
  lên đúng nền đề bài (`git rebase 5aa4eff4`; nhánh không có commit riêng ⇒ ff, không tạo
  merge commit, **không** đụng repo chính, **không** merge vào `main`, **không** push/tag).
  Mọi cổng cuối chạy lại tại HEAD `5aa4eff4`.
- **Lane**: journal này + 5 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đổi code/API,
  **không** đụng SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-lsp`, `vis-diag`, `vis-pkg` — đúng tên đề bài, đều tồn tại trong `crates/`;
  cả 3 được `Documenting` thật ở lượt baseline, lượt fresh-target lẫn lượt cuối (target sạch ⇒
  không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st348c-tmp` (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải tmpfs),
  `CARGO_BUILD_JOBS=2`, `-j 2`. Đĩa đầu **17 G** → cuối **12 G**
  (> ngưỡng dừng 5 G; thư mục TMPDIR còn ~75 M, target tạm fresh-doc đã xoá sau kiểm).
  UTC `2026-11-28 19:09` (T7 `04:09` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st348c-doc-before.log`, **rc 0**, HEAD ban đầu
`703e2f43`):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-lsp -p vis-diag -p vis-pkg --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -inE '^error|^warning|: error|: warning|error\[|warning:|unresolved|broken'` không trả
  kết quả. **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng
  `/home/ps/vislogs/st348c-tmp/target-fresh-doc` ⇒ vẫn **rc 0 / 0 warning / 0 error**, cả 3 crate
  được `Documenting` lại (log `st348c-doc-fresh.log`); thư mục target tạm đã xoá sau khi kiểm.
  Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public
sai path). `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `703e2f43`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st348c-doc-before.log` | `769825b85aab0ab0a11caa7efe82bcabffe09f11f84bce9be6b3da52b69247fa` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (fresh target, HEAD `703e2f43`) | **rc 0**, 3 crate `Documenting` lại, 0 warning / 0 error | `st348c-doc-fresh.log` | `60795a853cd1d31c76c84494fec4660ab5ddde197c345de30cbb134e0f5c1a40` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `5aa4eff4`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st348c-doc-final.log` | `eec2ded6791e547f2cf07fb60fe66580ad88cf45efd7fc9b60ff9c3233d5e226` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st348c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `5aa4eff4`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 492 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped** (93,260 s), doc-test OK | `st348c-gate.log` | `7fdf5745107607b83531fd00eb907baa9bfbe29dc2313bf2d3ba06e860375d39` |

Log đặt tại `/home/ps/vislogs/st348c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `5aa4eff4`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
