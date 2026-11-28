<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-351c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st351c`, worktree `/home/ps/viswt/st351c`. Đề bài ghi nền `main 2309f031`;
  HEAD checkout ban đầu là `53811fd2` (`[ST-00] VD-362: chot Song 39 ... + VD-363 mo Song 40`)
  — **1 commit trước** nền đề bài. Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề
  bài (`git rebase 2309f031`; nhánh không có commit riêng ⇒ ff, không tạo merge commit, **không**
  đụng repo chính, **không** merge vào `main`, **không** push/tag). Trạng thái sạch cả trước lẫn
  sau ff. Mọi cổng dưới chạy tại HEAD `2309f031`.
- **Lane**: journal này + 5 log (`/home/ps/vislogs/st351c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`).
  **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ nguyên), **0** tệp `.rs` cấp 1 mới
  (R8), **không** `#![allow(...)]` mới, **không** đổi code/API, **không** đụng SPEC/sổ nợ/QUEUE,
  **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-cli`, `vis-fmt`, `vis-loader` — đúng tên đề bài, đều tồn tại trong
  `crates/`; cả 3 được `Documenting` thật ở lượt baseline lẫn lượt fresh-target (target sạch ⇒
  không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain ghim **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `rust-toolchain.toml`), `TMPDIR=/home/ps/tmp/st351c`
  (đĩa `/dev/nvme0n1p2`, thư mục riêng, **không** phải tmpfs), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **16 G** → cuối **11 G** (> ngưỡng dừng 5 G; target tạm
  fresh-doc đã xoá sau kiểm). UTC `2026-11-28 19:56` (T7 `04:56` JST 2026-11-29 — cuối tuần,
  khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st351c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning / 0 error** thật.
  `grep -niE ': error|: warning|error\[|warning:|unresolved|broken|link'` chỉ khớp 1 dòng
  `Checking hashlink v0.10.0` (khớp nhầm chuỗi `link` trong tên crate) ⇒ **không có dòng lỗi nào**.
  **Không có `file:dòng` nào để sửa.**
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu.
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR=/home/ps/tmp/st351c/target-fresh-doc` riêng ⇒
  vẫn **rc 0 / 0 warning / 0 error**, cả 3 crate `Documenting` lại; thư mục target tạm đã xoá sau
  khi kiểm. Kết luận: **đã sạch thật**. Lượt `doc-final` chạy lại tại target thường (rc 0, cache
  còn nóng ⇒ không in lại dòng `Documenting`, nhưng fresh-target ở trên đã chứng minh biên dịch lại
  toàn phần).

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"):
không đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public sai
path). `git status --short` sạch sau các cổng. **Số link rustdoc đã sửa: 0** (không có link cần sửa).
Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (baseline, HEAD `2309f031`) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st351c-doc-before.log` | `fe6f81d97121bde0564e1d1f1084f7cd76d5360e2bac301fba4ca93333d8bcc2` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (fresh target) | **rc 0**, 3 crate `Documenting` lại, 0 warning / 0 error | `st351c-doc-fresh.log` | `7e9b35d382cac3d767d0b771af5667aaebbf4d6be8dc04ca6453fdfb12592ba4` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `2309f031`) | **rc 0**, 0 warning / 0 error | `st351c-doc-final.log` | `65f769277b238fe635a9bc38844b75b841cc20ad059bf1df81345c6028d8143e` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng, 0 byte) | `st351c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối `2309f031`) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/doc-examples 31 khối/readme-examples 20/20), report-check **37 báo cáo / 504 hàng QUEUE**, L0 nextest **3965 passed / 4 skipped**, doc-test OK | `st351c-gate.log` | `bc27c370d4052e403ece8933ad72b3ac5dbb3f401ca200da0c2a1818daefaa22` |

Log đặt tại `/home/ps/vislogs/st351c-{doc-before,doc-fresh,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, không `vis-diff`. Chờ A0
review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0:
nhánh đã được fast-forward lên đúng nền đề bài `2309f031`, commit này chỉ docs-only (journal),
không ảnh hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
