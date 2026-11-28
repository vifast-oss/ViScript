<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-363c — rustdoc `-D warnings`: `vis-cli` / `vis-fmt` / `vis-loader` **đã sạch** (docs-only)

- **Nhánh** `plan/st363c`, worktree `/home/ps/viswt/st363c`, nền đề bài `main 177da0de`;
  HEAD làm việc `3d3ee426` (cây sạch trước khi ghi journal). **Không** đụng repo chính,
  **không** merge, **không** push/tag.
- **Lane**: journal này + 3 log `/home/ps/vislogs/st363c-{doc-before,fmt,gate}.log`.
  **0** dòng mã sản phẩm, **0** test, **0** dep, **0** tệp `.rs` cấp 1 mới, **không** đụng
  `crates/`, **không** `#![allow(...)]`, **không** đổi code/API, **không** chạy `vis-diff`
  (đề bài doc-only, VD-289), **không** chạy soak/fuzz/3× full gate.
- Môi trường: toolchain `1.100.0` (`PATH=/home/ps/.cargo/bin`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/st363c-tmp` (đĩa riêng).

## 1. Lấy lỗi thật TRƯỚC khi sửa

Chạy đúng lệnh đề bài:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps
```

- Lần 1 (target mặc định của worktree): **rc 0**, không dòng `error`/`warning`.
- Lần 2 (để loại trừ cache/replay warning) với
  `CARGO_TARGET_DIR=/home/ps/vislogs/st363c-target-fresh` — **build fresh**, ghi đè
  cùng log trước: **rc 0**. `grep -nE '^(error|warning)(\[|:)|broken.intra.doc|unresolved link|private intra'`
  → **0 dòng**. Log chỉ có `Checking`/`Documenting` + `Finished`/`Generated`.
- **3/3** crate được rustdoc thật (`Documenting vis-loader`, `vis-cli`, `vis-fmt`).

**Kết luận: 0 link hỏng, 0 warning, doc exit 0/0.** Theo đề bài ("nếu sạch thì journal
'đã sạch', KHÔNG sửa") ⇒ **không sửa doc-comment nào**, không thêm `crate::...`, không đổi
code span. Thư mục target fresh đã xóa sau khi verify để tiết kiệm đĩa.

## 2. Cổng sau khi xác nhận sạch

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-cli -p vis-fmt -p vis-loader --no-deps` (fresh) | **exit 0 / 0 warning / 0 link hỏng** | `st363c-doc-before.log` (92 dòng) | `51d002ac1bb0805e61e2d06e4bc5d127b8d80cd89d7fb55feb81aacd361d16c7` |
| `cargo fmt --all -- --check` | **OK** (rc 0, log rỗng 0 byte) | `st363c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **PASS** (rc 0; `--- L0 test: OK`, `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) | `st363c-gate.log` (4356 dòng) | `fe57e945264417c1c4c91141489743b5fb661188f1145a7597ed0e863c7292f6` |

Đĩa đầu **11 G** → cuối **7.5 G** (`df -h /home/ps`), luôn **> ngưỡng dừng 5 G**, không
phải dừng giữa chừng.

## 3. Blocker / việc còn lại

Không blocker. Không có link rustdoc cần sửa; commit này chỉ journal (docs-only), nằm
thẳng trên nền đề bài nên merge/cherry-pick vào `main` không xung đột. Chờ A0 review/merge;
worktree & nhánh dọn theo VD-288 **sau khi** merge (không tự dọn ở đây).
