<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-343c — kiểm chứng rustdoc 3 crate: **đã sạch** (docs-only, không sửa)

- **Nhánh** `plan/st343c`, worktree `/home/ps/viswt/st343c`. HEAD checkout ban đầu `3cc25560`
  (`[ST-00] VD-346: chot Song 31 (dong #42/#54, so 38/157) + VD-347 mo Song 32`).
  Đề bài ghi nền `main acab2437`; thực tế `main` hơn nhánh đúng **1** commit docs-only
  (`acab2437 [ST-00] QUEUE: them 4 hang ST-343a..d (VD-347)`, `3cc25560` là ancestor,
  `merge-base = 3cc25560`, chỉ đổi `agent/QUEUE.md`, **không** đụng 3 crate mục tiêu).
  Đã **fast-forward con trỏ nhánh** trong worktree lên đúng nền đề bài `acab2437`
  (`git merge --ff-only main`, không tạo merge commit, **không** đụng repo chính,
  **không** merge vào `main`, **không** push/tag). Mọi cổng dưới đây chạy lại tại HEAD cuối.
- **Lane**: journal này + 5 log. **0** dòng mã sản phẩm, **0** doc-comment, **0** dep (DAG giữ
  nguyên), **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng
  SPEC/sổ nợ/QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
  (`grep` thấy `#![allow(dead_code)]` trong `crates/vis-loader/src/semver.rs` — mã cũ từ
  ST-127, không phải `allow(rustdoc...)`/`broken_intra_doc_links`, **không** đụng.)
- **Tên crate**: `vis-fmt`, `vis-loader`, `vis-plugin-host` — đúng tên đề bài, đều tồn tại
  trong `crates/`; cả 3 được `Documenting` thật (không phải cache).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0**
  (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c)`),
  `TMPDIR=/home/ps/vislogs/st343c-tmp` (đĩa `/dev/nvme0n1p2`, không phải tmpfs; thư mục
  `tmp-st343c` ban đầu bị dọn bởi tiến trình ngoài ⇒ tạo lại tên mới rồi chạy lại cổng),
  `CARGO_BUILD_JOBS=2`. Đĩa đầu **17 G** → cuối **11 G** (> ngưỡng dừng 5 G).
  UTC `2026-11-28 17:54` (T7 `02:54` JST — cuối tuần, khung thấp điểm VD-287).

## 1. Repro-first — chạy lệnh trước, không có lỗi thật để sửa

Lệnh baseline chạy **trước** (log `/home/ps/vislogs/st343c-doc-before.log`, **rc 0**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-fmt -p vis-loader -p vis-plugin-host --no-deps
```

- Cả **3 crate** đều được `Checking` + `Documenting` rồi `Finished` — **0 warning /
  0 error** thật, sinh doc index + 2 tệp (`grep -inE '^error|^warning|: error|: warning|
  error\[|warning:'` không trả kết quả). Không có `file:dòng` nào để sửa.
- `-D warnings` implied `rustdoc::broken_intra_doc_links`, nhưng không có link hỏng/mơ hồ.
  Đề bài ghi các crate này đã kiểm nhiều lần; baseline xác nhận sạch ngay từ đầu
  (các bản sửa link trước đó nằm trong lịch sử nhánh).
- Kiểm tra chéo: `grep -rnE '#!\[allow|broken_intra_doc_links|allow\(rustdoc'` trên
  `crates/{vis-fmt,vis-loader,vis-plugin-host}/src` không thấy cơ chế nào che warning rustdoc.
- Để loại trừ cache, chạy lại với `CARGO_TARGET_DIR` riêng
  `/home/ps/vislogs/tmp-st343c/target-fresh-doc` (log `st343c-doc-before-fresh.log`, 15,17 s):
  vẫn **rc 0 / 0 warning / 0 error** thật, cả 3 crate được `Documenting` lại. Kết luận:
  **đã sạch thật**.

## 2. Không sửa — journal ghi nhận "đã sạch"

Theo lệnh đề bài ("Các crate này đã kiểm nhiều lần — nếu đã sạch thì journal 'đã sạch',
KHÔNG sửa"; "Link resolve thật ⇒ không sửa"; "Nếu đã sạch ⇒ KHÔNG sửa, commit docs-only"): không
đổi doc-comment nào, kể cả dạng code span (item private) hay `crate::...` (item public sai path).
`git status` sạch sau các cổng. Số link rustdoc đã sửa: **0** (không có link cần sửa). Không
vi phạm lệnh cấm: không `#![allow(...)]`, không đổi code/API, không thêm dep.

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 0**, 0 warning / 0 error | `st343c-doc-before.log` | `8fb63ed7bfe762a318b0049537450c9211ea5fb62f48481a46e353de3754e0ea` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (target riêng, đối chiếu cache) | **rc 0**, 0 warning / 0 error | `st343c-doc-before-fresh.log` | `8970c1a73b1d1bbcfc7457e70478020c4a63504badda91eb75f98530160172c2` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (HEAD cuối `acab2437`) | **rc 0**, 0 warning / 0 error | `st343c-doc-final.log` | `d46d96fc365d512ff7c0b12def1af421e2b8131512ad43e8a42627be4bafade0` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st343c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` (HEAD cuối) | **rc 0 — PASS**: `vis-dev check: PASS` (fmt/clippy/luật R1..R10/DAG/self-test/toolchain/release/doc-examples/readme-examples), report-check **37 báo cáo / 472 hàng QUEUE**, L0 nextest **3956 passed / 4 skipped** (127,151 s), doc-test OK | `st343c-gate.log` | `b03fd393eb2626156271020fd6088a0b27eb1b4fc3b21e279915cde2c688509e` |

Log đặt tại `/home/ps/vislogs/st343c-{doc-before,doc-before-fresh,doc-final,fmt,gate}.log`.
Doc exit cuối cùng: **0** (số link sửa 0, không có gì phải chạy lại sau sửa).

> **Sự cố hạ tầng (đã xử lý, không phải lỗi sản phẩm)**: lần chạy gate đầu tiên tại HEAD cuối
> fail rc 1 do thư mục `TMPDIR=/home/ps/vislogs/tmp-st343c` bị tiến trình ngoài dọn mất
> (`mktemp: failed to create file via template …/vis-dag-meta.XXXXXX`, `vis-dag-check` không đọc
> được cargo metadata). Đã tạo lại `TMPDIR=/home/ps/vislogs/st343c-tmp` và chạy lại toàn bộ cổng
> ⇒ **rc 0 / PASS**. Không sửa mã hay script vì nguyên nhân là môi trường.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây). Lưu ý cho A0: nhánh đã được
fast-forward lên `main acab2437` đúng nền đề bài, commit này chỉ docs-only (journal), không ảnh
hưởng cổng, có thể cherry-pick/merge vào `main` không xung đột nếu cần.
