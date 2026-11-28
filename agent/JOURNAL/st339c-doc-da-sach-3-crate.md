<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-339c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st339c`, worktree `/home/ps/viswt/st339c`. HEAD checkout ban đầu `243f52a6`
  (`[ST-00] VD-338: chot Song 27 (dong #22/#47, so 45/150) + VD-339 mo Song 28`).
  Đề bài ghi nền `main 8b536174`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`8b536174 [ST-00] QUEUE: them 4 hang ST-339a..d (VD-339)`, `HEAD` là ancestor của `main`,
  `merge-base = 243f52a6`). **Không** đổi con trỏ nhánh, **không** đụng repo chính,
  **không** merge/push/tag.
- **Lane**: journal này + 5 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Tên crate**: `vis-syntax`, `vis-diag`, `vis-core` — đều tồn tại trong `crates/`, đúng tên đề
  bài.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/tmp` (đĩa `/dev/nvme0n1p2`, không phải tmpfs),
  `CARGO_BUILD_JOBS=2`. Đĩa đầu **15 G** → cuối **14 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 16:54` (khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st339c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-syntax -p vis-diag -p vis-core --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` (`vis-diag`, `vis-syntax`, `vis-core`) rồi
  `Finished` — **0 warning / 0 error** (`grep -ci warning` = 0, `grep -ci error` = 0), sinh 5 tệp
  doc. Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ. Đề bài
  ghi các crate này đã kiểm ở `ST-328d`/`ST-336c`; baseline xác nhận sạch ngay từ đầu.
- Kiểm tra chéo: `grep -rnE` trên `crates/{vis-syntax,vis-diag,vis-core}/src` không thấy
  `#![allow(...)]`, `allow(rustdoc...)`, `broken_intra_doc_links` hay `invalid_html_tags` —
  **không** có cơ chế nào che warning.
- Để loại trừ cache, chạy `cargo clean -p vis-syntax -p vis-diag -p vis-core`
  (**1553 tệp, 131,1 MiB**) rồi doc lại (log `st339c-doc-after.log`): vẫn **rc 0 / 0 warning /
  0 error**, cả 3 crate được `Documenting` lại. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm ở ST-328d/ST-336c — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không đổi doc-comment nào, kể cả
dạng code span hay `crate::...`. `git status` sạch sau các cổng. Số link rustdoc đã sửa: **0**
(không có link cần sửa). Không vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API,
không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st339c-doc-before.log` | `99bfa4e3ab3f62b8e4e555dad7caf3c99313a63a4e8c09db0aa47594813eaee6` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (sau clean, đối chiếu) | **rc 0**, 0 warning / 0 error | `st339c-doc-after.log` | `263b34db5cbd5993a62600b22aa0078799a3ace60add33ab1b17a4d2d1f1eb61` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st339c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật/DAG/self-test/toolchain/release/doc-examples 31 khối: 26 xanh + 5 ngoại lệ đỏ đúng, 12 fixture QD §7.1..7.3), report-check **37 báo cáo / 452 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped**, doc-test OK | `st339c-gate.log` | `e94feaa671ff041ff42e751f2f36c8bb895cb0d05077bde2ceeca50425795d3e` |

Log đặt tại `/home/ps/vislogs/st339c-{doc-before,doc-after,fmt,gate,verify}.log`; tệp
`st339c-verify.log` ghi `DOC_RC=0`, `FMT_RC=0` (chốt lại rc sau cùng).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nền nhánh là
`243f52a6`, kém `main` đúng 1 commit QUEUE (`8b536174`) — commit này chỉ docs-only, không ảnh
hưởng cổng; A0 có thể cherry-pick vào `main` không xung đột nếu cần.
