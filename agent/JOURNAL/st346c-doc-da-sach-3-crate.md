<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-346c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st346c`, worktree `/home/ps/viswt/st346c`. HEAD checkout ban đầu `91aa7023`
  (`[ST-00] VD-352: chot Song 34 ... + VD-353 mo Song 35`).
  Đề bài ghi nền `main 9b090999`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`9b090999 [ST-00] QUEUE: them 4 hang ST-346a..d (VD-353)`, `91aa7023` là ancestor,
  `merge-base = 91aa7023`, chỉ đổi `agent/QUEUE.md`, **không** đụng 3 crate mục tiêu).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `9b090999`
  (`git rebase 9b090999`, nhánh không có commit riêng ⇒ ff, không tạo merge commit,
  **không** đụng repo chính, **không** merge vào `main`, **không** push/tag). Mọi cổng dưới
  đây chạy lại tại HEAD cuối `9b090999`.
- **Lane**: journal này + 5 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]` mới, **không** đổi code/API,
  **không** đụng SPEC/sổ nợ/QUEUE (ngoài lần ff-only nền đề bài), **không** tự đóng nợ, **không**
  chạy `vis-diff` (doc-only).
  `grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc|allow\(missing_docs'` trên cả 3
  crate mục tiêu chỉ trả **1** kết quả: `crates/vis-loader/src/semver.rs:18` `#![allow(dead_code)]`
  — là `dead_code` có từ trước, **không** che warning rustdoc, không sửa. Không có cơ chế nào
  che warning link rustdoc.
- **Tên crate**: `vis-http`, `vis-fmt`, `vis-loader` — đúng tên đề bài (hàng QUEUE ST-346c),
  đều tồn tại trong `crates/`; cả 3 được `Documenting` thật ở cả lượt target sạch lẫn lượt cuối
  (không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st346c-tmp` (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải
  tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **17 G** → cuối **11 G**
  (> ngưỡng dừng 5 G). UTC `2026-11-28 18:39` (T7 `03:39` JST 2026-11-29 — cuối tuần,
  khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st346c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-http -p vis-fmt -p vis-loader --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` (**2,52 s** với
  `CARGO_TARGET_DIR` riêng `/home/ps/vislogs/st346c-tmp/target-fresh-doc`) —
  **0 warning / 0 error** thật, sinh doc index + 2 tệp. `grep -inE '^error|^warning|: error|:
  warning|error\[|warning:|unresolved|broken'` không trả kết quả. **Không có `file:dòng`
  nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng (xem trên) ⇒ vẫn **rc 0 /
  0 warning / 0 error**, cả 3 crate được `Documenting` lại; thư mục target tạm đã xoá sau khi
  kiểm để tiết kiệm đĩa. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public
sai path). `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước, target sạch) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st346c-doc-before.log` | `a687eb128a5f8a6877e519e36740d5c7eaa54f2f1c6766fb5f0bb18b91cc2a5b` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `9b090999`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st346c-doc-final.log` | `4075f27f2ab50341ef8579361d47c9a592cfb5f38082935369ac6dae15516d37` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st346c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (lượt 1 — **flaky**, không phải do doc-only) | **rc 1**: `vis-dev check: PASS`, `report-check: PASS (37/484)`; L0 fail 2 network test (`http::http_tu_choi` "interp ≠ `--vm --no-cache`", `net::tcp_explain_perms` "Connection refused (os error 111)") rồi huỷ 11 test đang chạy. Lượt 2 chạy lại ⇒ rc 0 ⇒ flaky/môi trường | `st346c-gate-flaky-first.log` | `08dafe29d7d12cd599b5b19c7c86ba967d0445f3f27495f16666278cd5761600` |
| `./vis-dev gate --fast` (lượt 2, HEAD cuối — canonical) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 484 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped** (133,392 s), doc-test OK | `st346c-gate.log` | `519620f0c9a75b669603d8b0a93f114bec8636153a742c28b188109ff90d0e7c` |

Log đặt tại `/home/ps/vislogs/st346c-{doc-before,doc-final,fmt,gate,gate-flaky-first}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker thật. Lượt gate 1 fail do 2 network test flaky (không liên quan đến lane doc-only,
không đụng code/API); lượt 2 chạy lại sạch rc 0 — đã lưu cả hai log để A0 đối chiếu. Không chạy
soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0 review/merge; worktree &
nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main 9b090999` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
