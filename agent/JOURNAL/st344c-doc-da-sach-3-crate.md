<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-344c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st344c`, worktree `/home/ps/viswt/st344c`. HEAD checkout ban đầu `7e1434f8`
  (`[ST-00] VD-348: chot Song 32 (dong #52/#64, so 36/159) + VD-349 mo Song 33`).
  Đề bài ghi nền `main fbc775d4`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`fbc775d4 [ST-00] QUEUE: them 4 hang ST-344a..d (VD-349)`, `7e1434f8` là ancestor,
  `merge-base = 7e1434f8`, chỉ đổi `agent/QUEUE.md`, **không** đụng 3 crate mục tiêu).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `fbc775d4`
  (`git merge --ff-only main`, không tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push/tag). Mọi cổng dưới đây chạy lại tại HEAD cuối.
- **Lane**: journal này + 4 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
  (`grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc'` trên cả 3 crate mục tiêu
  không trả kết quả — không có cơ chế nào che warning rustdoc.)
- **Tên crate**: `vis-syntax`, `vis-diag`, `vis-core` — đúng tên đề bài, đều tồn tại
  trong `crates/`; cả 3 được `Documenting` thật ở lượt target sạch (không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st344c-tmp` (đĩa `/dev/nvme0n1p2`, thư mục riêng, không phải
  tmpfs), `CARGO_BUILD_JOBS=2`. Đĩa đầu **17 G** → cuối **13 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 18:05` (T7 `03:05` JST 2026-11-29 — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st344c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-syntax -p vis-diag -p vis-core --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` (**1,56 s** với
  `CARGO_TARGET_DIR` riêng `/home/ps/vislogs/st344c-tmp/target-fresh-doc`) —
  **0 warning / 0 error** thật, sinh doc index + 4 tệp. `grep -inE '^error|^warning|: error|:
  warning|error\[|warning:'` không trả kết quả. Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu
  (các bản sửa link trước đó nằm trong lịch sử nhánh).
- Để loại trừ cache: chạy với `CARGO_TARGET_DIR` riêng (xem trên) ⇒ vẫn **rc 0 /
  0 warning / 0 error**, cả 3 crate được `Documenting` lại; thư mục target tạm đã xoá sau khi
  kiểm để tiết kiệm đĩa. Kết luận: **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không
đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public sai path).
`git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa). Không
vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước, target sạch) | **rc 0**, 3 crate `Documenting`, 0 warning / 0 error | `st344c-doc-before.log` | `bd715e362be502f45e8a67330b0d197e96193486a35650ea2451a4786228d304` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `fbc775d4`) | **rc 0**, 0 warning / 0 error | `st344c-doc-final.log` | `80acd85b4c7e6229a9f87f4a6290e4ae87ad6df21661c6565da214d7a5af8ba1` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st344c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 476 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped** (84,390 s), doc-test OK | `st344c-gate.log` | `1e2898a91771edf1bd4af05381c603af747530a0349d51ec3ca8edec9bc5143b` |

Log đặt tại `/home/ps/vislogs/st344c-{doc-before,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main fbc775d4` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
