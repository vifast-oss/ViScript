<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-337c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st337c`, worktree `/home/ps/viswt/st337c`. HEAD checkout ban đầu `e5411058`
  (`[ST-00] VD-334: chot Song 25 (dong #32, so 49/146) + VD-335 mo Song 26`).
  Đề bài ghi nền `main bdcb97df`; thực tế `main` hơn nhánh **1** commit docs-only
  (`bdcb97df [ST-00] QUEUE: them 4 hang ST-337a..d (VD-335)`, `HEAD` là ancestor của `main`).
  **Không** đổi con trỏ nhánh, **không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG 23 crate/5 tầng
  giữ nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng SPEC/sổ
  nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st337c-tmp` (đĩa, không phải tmpfs), `CARGO_BUILD_JOBS=2`.
  Đĩa đầu **19 G** → cuối **15 G** (> ngưỡng dừng 5 G). UTC `2026-11-28 16:24` (khung thấp điểm).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st337c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-conformance -p vis-host-native --no-deps
```

- Cả **3 crate** đều được `Documenting` (`vis-conformance`, `vis-host-native`, `vis-cli`) rồi
  `Finished` — **0 warning / 0 error**, sinh 5 tệp doc. Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Các bản sửa link từ các task trước (`ST-335c`, `ST-336c`, commit `90444d7c`) đã nằm trong lịch sử
  nhánh nên cả 3 crate sạch ngay từ baseline.
- Kiểm tra chéo: `grep` không thấy `#![allow(rustdoc...)]` hay
  `allow(broken_intra_doc_links)` trong cả 3 crate — không có cơ chế nào che warning.
- Để loại trừ cache, chạy `cargo clean -p vis-cli -p vis-conformance -p vis-host-native`
  (37 tệp, 9,1 MiB) rồi doc lại: vẫn **rc 0 / 0 warning / 0 error**, cả 3 crate được
  `Documenting` lại. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate đã sạch KHÔNG đụng"; "Nếu cả 3 sạch ⇒ KHÔNG sửa, journal 'đã
sạch', commit docs-only"): không đổi doc-comment nào, kể cả dạng code span hay `crate::...`.
`git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st337c-doc-before.log` | `beb9329b8e1dece0e18807927b420c91bf187ad05fd6cd6cd69c9f46e412d812` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (sau clean, đối chiếu) | **rc 0**, 0 warning / 0 error | `st337c-doc-after.log` | `568060cd29517eddb4f0751addc2ad913702ff3258e714b371af85fdfa05c4a2` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st337c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/R1..R10/DAG 5 tầng/self-test/toolchain/release/doc-examples 31 khối: 26 xanh + 5 đỏ đúng), report-check **37 báo cáo / 444 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped** | `st337c-gate.log` | `dce28e73f720c0e170219c0aca2f335be9b99a09b682de904cdc8a3fec2e3cf2` |

Log đặt tại `/home/ps/vislogs/st337c-{doc-before,doc-after,fmt,gate}.log`.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nền nhánh là
`e5411058`, kém `main` đúng 1 commit QUEUE (`bdcb97df`) — commit này chỉ docs-only, không ảnh
hưởng cổng; A0 có thể cherry-pick vào `main` không xung đột nếu cần.
