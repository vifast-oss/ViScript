<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-340c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st340c`, worktree `/home/ps/viswt/st340c`. HEAD checkout ban đầu `f2a5d5f1`
  (`[ST-00] VD-340: chot Song 28 (dong #59/#61, so 43/152) + VD-341 mo Song 29`).
  Đề bài ghi nền `main ef157fd9`; thực tế `main` hơn nhánh **1** commit docs-only
  (`ef157fd9 [ST-00] QUEUE: them 4 hang ST-340a..d (VD-341)`, `HEAD` là ancestor của `main`).
  **Không** đổi con trỏ nhánh, **không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên),
  **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng SPEC/sổ nợ/QUEUE,
  **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/tmp-st340c` (đĩa, không phải tmpfs), `CARGO_BUILD_JOBS=2`.
  Đĩa đầu **18 G** → cuối **12 G** (> ngưỡng dừng 5 G). UTC `2026-11-28 17:04` (khung thấp điểm).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st340c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-lsp -p vis-plugin-host -p vis-pkg --no-deps
```

- Cả **3 crate** đều được `Documenting` (`vis-lsp`, `vis-pkg`, `vis-plugin-host`) rồi
  `Finished` — **0 warning / 0 error**, sinh doc index. Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
- Kiểm tra chéo: `grep` chỉ thấy `#[allow(dead_code)]` (`vis-lsp/src/protocol/vi_tri.rs:28`) và
  `#[allow(clippy::permissions_set_readonly_false)]` (`vis-plugin-host/src/wasi/sandbox.rs:301`)
  — **không** có `#![allow(rustdoc::...)]` hay `allow(broken_intra_doc_links)` che warning.
- Để loại trừ cache, chạy lại với `CARGO_TARGET_DIR` riêng
  `/home/ps/vislogs/tmp-st340c/target-fresh-doc` (log `st340c-doc-before-fresh.log`): vẫn
  **rc 0 / 0 warning / 0 error**, cả 3 crate được `Documenting` lại. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate đã kiểm ở ST-336c/ST-338c — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span hay `crate::...`. `git status` sạch sau các cổng.
Số link rustdoc đã sửa: **0** (không có link cần sửa).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st340c-doc-before.log` | `a09e14c25fe0ecce671f4a64035b9ad218155fa18a7b578a8c62d4ac23b796e4` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (target riêng, đối chiếu) | **rc 0**, 0 warning / 0 error | `st340c-doc-before-fresh.log` | `f1d0f5111bbb6fee9d0589d1a15d65f0517463314b8b8be212ca04942f42b2cd` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st340c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/R1..R10/DAG/self-test/toolchain/release/doc-examples 31 khối: 26 xanh + 5 đỏ đúng), report-check **37 báo cáo / 456 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped** | `st340c-gate.log` | `0dcb8f630c5fa940f069dbc7d8901f5feea91d998473043e7feb5a0e5cb16296` |

Log đặt tại `/home/ps/vislogs/st340c-{doc-before,doc-before-fresh,fmt,gate}.log`.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nền nhánh là
`f2a5d5f1`, kém `main` đúng 1 commit QUEUE (`ef157fd9`) — commit này chỉ docs-only, không ảnh
hưởng cổng; A0 có thể cherry-pick vào `main` không xung đột nếu cần.
