<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-342c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st342c`, worktree `/home/ps/viswt/st342c`. HEAD checkout ban đầu `a9770812`.
  Đề bài ghi nền `main ea84523a`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`ea84523a [ST-00] QUEUE: them 4 hang ST-342a..d (VD-345)`, `HEAD` là ancestor của `main`).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `ea84523a`
  (`git merge --ff-only`, không tạo merge commit, **không** đụng repo chính, **không** merge/push/tag).
- **Lane**: journal này + 4 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
  (`grep` thấy `#![allow(dead_code)]` trong `crates/vis-host-native/src/db/disabled.rs` — mã cũ,
  không phải `allow(rustdoc...)`/`broken_intra_doc_links`, **không** đụng.)
- **Tên crate**: `vis-cli`, `vis-conformance`, `vis-host-native` — đúng tên đề bài, đều tồn tại
  trong `crates/`.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/tmp-st342c` (đĩa `/dev/nvme0n1p2`, không phải tmpfs),
  `CARGO_BUILD_JOBS=2`. Đĩa đầu **17 G** → cuối **11 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 17:39` (T7 `02:39` JST — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st342c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-conformance -p vis-host-native --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` (15,56 s) — **0 warning /
  0 error** thật, sinh doc index + 4 tệp (`grep -ci warning` = 0;
  `grep -inE '^error|^warning|: error|: warning|error\[|warning:'` không trả kết quả).
  `grep -ci error` = 2 chỉ là tên crate `thiserror`/`thiserror-impl` lúc compile, **không** phải lỗi.
  Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm ở `ST-335c`/`ST-337c`; baseline xác nhận sạch ngay từ đầu
  (các bản sửa link trước đó nằm trong lịch sử nhánh).
- Kiểm tra chéo: `grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc'` trên
  `crates/{vis-cli,vis-conformance,vis-host-native}/src` không thấy cơ chế nào che warning rustdoc.
- Để loại trừ cache, chạy lại với `CARGO_TARGET_DIR` riêng
  `/home/ps/vislogs/tmp-st342c/target-fresh-doc` (log `st342c-doc-before-fresh.log`, 17,08 s):
  vẫn **rc 0 / 0 warning / 0 error** thật, cả 3 crate được `Documenting` lại. Kết luận:
  **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm ở ST-335c/ST-337c — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không
đổi doc-comment nào, kể cả dạng code span hay `crate::...`. `git status` sạch sau các cổng. Số link
rustdoc đã sửa: **0** (không có link cần sửa). Không vi phạm lệnh cấm: không `#![allow(...)]`,
không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st342c-doc-before.log` | `ae46488862cf1bbde25b309c485f9ef214c7dd5dfc8f3d6c11e755e16326d1c2` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (target riêng, đối chiếu) | **rc 0**, 0 warning / 0 error | `st342c-doc-before-fresh.log` | `25897769f157ba10e6834b90fc3fae69b4559d512db648abffd6fd969bb70269` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st342c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật/DAG/self-test/toolchain/release/doc-examples), report-check **37 báo cáo / 468 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped** (133,5 s), doc-test OK | `st342c-gate.log` | `8210f263b2907fd35f75a4008a21815ab84f6c04d9f4b963d59d21d8a2acd3e9` |

Log đặt tại `/home/ps/vislogs/st342c-{doc-before,doc-before-fresh,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main ea84523a` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
