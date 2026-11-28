<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-335c — sửa link rustdoc mơ hồ trong `vis-fmt` (docs-only, 3 crate scope)

- **Nhánh** `plan/st335c`, worktree `/home/ps/viswt/st335c`. Checkout ban đầu tại `b43a02e5`
  (`[ST-00] VD-330: chot Song 23 … + VD-331 mo Song 24`); `main` tại `0bfce0c3`
  (`[ST-00] QUEUE: them 4 hang ST-335a..d`, hơn nhánh **1** commit docs-only).
  **Không** đụng repo chính, **không** merge vào `main`, **không** push/tag.
- **Lane**: `crates/vis-fmt/src/lib.rs` (2 dòng doc-comment) + journal này. **0** dòng mã sản phẩm,
  **0** dep, **0** tệp `.rs` cấp 1 mới (R8), **không** `#![allow(...)]`, **không** đụng SPEC/sổ nợ/
  QUEUE, **không** tự đóng nợ, **không** chạy `vis-diff` (doc-only).
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH`, toolchain **1.100.0** (`rustc 1.100.0
  (0ef1bc386 2026-11-09)`), `TMPDIR=/home/ps/vislogs/tmp-st335c`, `CARGO_BUILD_JOBS=2`,
  `cargo doc --jobs 2`. Đĩa đầu/cuối **20 G → 15 G** (> ngưỡng dừng 5 G).

## 1. Repro-first — lỗi thật (trước sửa)

Lệnh chạy trước (baseline, log đỏ `/home/ps/vislogs/st335c-doc-before.log`, **rc 101**):

```bash
RUSTDOCFLAGS="-D warnings" cargo doc -p vis-plugin-host -p vis-fmt -p vis-cli \
  --no-deps --jobs 2
```

- **Tên crate**: đề bài ghi `vis-repl`, nhưng `cargo metadata --no-deps` liệt kê 23 crate
  **không có** `vis-repl`; REPL là module `crates/vis-cli/src/repl.rs` trong crate **`vis-cli`**
  (`vis repl`, ST-303/ST-310b). Vì vậy thay `-p vis-repl` bằng `-p vis-cli` sau khi xác minh
  bằng `cargo metadata` + `ls crates/` — giữ nguyên phạm vi 3 crate.
- **2 lỗi rustdoc**, cả trong `crates/vis-fmt/src/lib.rs`, `-D rustdoc::broken-intra-doc-links`
  implied bởi `-D warnings`:
  - dòng **15**: `//! pháp** ⇒ [`format`] trả [`FmtError`] …` — `` `format` is both a function
    and a macro `` (ambiguous link);
  - dòng **45**: `/// **ST-77 (VD-108)**: như [`format`] nhưng nhận **chế độ** …` — lỗi tương tự.
- `vis-plugin-host` và `vis-cli` **đã sạch** ở baseline (chỉ `vis-fmt` fail; rustdoc dừng sau
  `could not document 'vis-fmt'`) ⇒ **không đụng** 2 crate này, kể cả doc-comment.

## 2. Sửa tối thiểu (2 dòng, 1 tệp)

| Tệp | Dòng | Trước | Sau |
|---|---|---|---|
| `crates/vis-fmt/src/lib.rs` | 15 | `[`format`]` | `[`format()`]` |
| `crates/vis-fmt/src/lib.rs` | 45 | `[`format`]` | `[`format()`]` |

`format` là hàm public `crate::format` (`pub fn format(text: &str) -> Result<String, FmtError>`
tại dòng 41); link không sai path mà **mơ hồ** với macro `format!` của std. Thêm `()` là
disambiguator rustdoc, trực tiếp theo help của rustdoc, trỏ đúng hàm cùng crate — link **resolve
thật**, không phải sửa giả để tắt warning. `FmtError`, `Mode::Command`, `vis_syntax::LexOutput::text`
giữ nguyên (đều đã resolve).

Diff đúng **1 tệp / 2 dòng / 4 token** (`git diff --stat`: `2 insertions(+), 2 deletions(-)`).

## 3. Cổng (docs-only — không `vis-diff`)

| Kiểm | Kết quả | log | sha256 log |
|---|---|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (trước) | **rc 101**, 2 lỗi ambiguous link | `st335c-doc-before.log` | `80932c2d630913f923d5daae42e6ff55fc27ccc3d1df74d68575ea7c30782945` |
| `RUSTDOCFLAGS="-D warnings" cargo doc … --no-deps` (sau) | **rc 0**, **0 warning / 0 error**, 5 file doc sinh ra | `st335c-doc-after.log` | `0948cff894c8f1cda2ade8c35f41fd6053739e8f43a2cd82b2ac77872a298e1e` |
| `cargo fmt --all -- --check` | **rc 0**, sạch (log rỗng) | `st335c-fmt.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **rc 0 — PASS**, `vis-dev check: PASS`, DAG 23 crate/5 tầng, report-check 37 báo cáo/436 hàng, L0 **3955 passed / 4 skipped** | `st335c-gate.log` | `5e461c7bbe148515b65528ea97a302d93e49cce27c9a2401b3ce388c1a1d47fd` |

Log đặt tại `/home/ps/vislogs/st335c-{doc-before,doc-after,fmt,gate}.log`.
`cargo doc --no-deps` đã kiểm cả 3 crate: `vis-plugin-host`, `vis-fmt`, `vis-cli`.

## 4. Blocker / việc còn lại

Không blocker. Không chạy soak/fuzz/3× full gate (VD-289), không tag, `ST-309` giữ BLOCKED.
Chờ A0 review/merge; worktree & nhánh dọn theo VD-288 sau khi merge (không tự dọn ở đây).
