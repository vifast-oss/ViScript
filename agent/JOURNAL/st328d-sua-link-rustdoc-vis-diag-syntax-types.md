<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-328d — sửa link rustdoc hỏng trong `vis-diag` / `vis-syntax` / `vis-types`

- **Nhánh**: `plan/st328d`, nền `main` = `9ee4e781`; worktree `/home/ps/viswt/st328d` (HEAD
  `e834dd88`, cha trực tiếp của `9ee4e781` — `9ee4e781` chỉ thêm 4 dòng QUEUE `ST-328a..d`).
  **Không** đụng repo chính, **không** merge/push (VD-279).
- **Lane**: doc-comment **only** trong 3 crate `vis-diag`, `vis-syntax`, `vis-types`.
  **Không** đổi code/API, **không** dùng `#![allow(...)]`, **không** thêm dependency (giữ DAG
  23 crate / 5 tầng), **không** chạy `vis-diff` (doc-only).
- **Môi trường**: PATH `/home/ps/.cargo/bin` → cargo/rustc/rustdoc **1.100.0** (`/usr/bin/cargo`
  1.93.1 quá cũ, không dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/tmp-st328d` (đĩa).
  Đĩa đầu **25 G**, cuối **18 G** (> ngưỡng dừng 5 G).

## 1. Đỏ-trước (reproduce trong worktree)

`RUSTDOCFLAGS="-D warnings" cargo doc -p vis-diag -p vis-syntax -p vis-types --no-deps`
cho **rc 101**: rustdoc dừng ở `vis-syntax` (lỗi đầu tiên) nên chạy thêm **3 lượt đơn crate** để
thấy hết. Log: `st328d-doc-before.log` (tổng hợp), `st328d-doc-before-vis-diag.log`,
`-vis-syntax.log`, `-vis-types.log` (đều trong `/home/ps/vislogs/`).

| Crate | rc trước | Số link hỏng | Xử lý |
|---|---:|---:|---|
| `vis-diag` | **0** | **0** | **Đã sạch ngay — KHÔNG đụng** (đúng lệnh "các crate đã sạch không đụng") |
| `vis-syntax` | 101 | 1 | sửa |
| `vis-types` | 101 | 7 | sửa |

Tổng **8 link hỏng**, liệt kê đúng theo log đỏ:

| # | Vị trí | Item / lý do | Cách sửa |
|---|---|---|---|
| 1 | `vis-syntax/src/lib.rs:4` | `docs/SPEC-lex.md` — đường dẫn tệp, không phải item Rust | code span `docs/SPEC-lex.md` |
| 2 | `vis-types/src/tyck/mod.rs:7` | `crate::TypeTable` — `TypeTable` đã tách sang `vis-hir` (ST-312c/VD-289), không còn trong `vis_types` | `[`vis_hir::TypeTable`]` (re-export tại crate root `vis-hir`) |
| 3 | `vis-types/src/tyck/mod.rs:16` | `mod` — từ khoá, không có item `mod` trong scope | code span `mod` |
| 4 | `vis-types/src/tyck/mod.rs:16` | `num` — module **private** (`mod num;`) | code span `num` |
| 5 | `vis-types/src/tyck/mod.rs:16` | `expr` — module **private** | code span `expr` |
| 6 | `vis-types/src/tyck/mod.rs:16` | `pat` — module **private** | code span `pat` |
| 7 | `vis-types/src/tyck/mod.rs:16` | `hop` — module **private** | code span `hop` |
| 8 | `vis-types/src/lib.rs:7` | `lower` — nhập nhằng **fn/module** (rustdoc gợi ý `lower()` hoặc `mod@lower`); mô tả "hạ CST → HIR…" là của hàm, theo tiền lệ ST-326c (`encode()`/`decode()`) | `[`lower()`]` |

### Link resolve thật ⇒ KHÔNG sửa

Các link cùng đoạn **resolve được nên giữ nguyên** (không có trong log lỗi):
`vis_hir::hir::Hir` và `crate::lower::Symbols` (`tyck/mod.rs:7`), `vis_hir` và `tyck`
(`vis-types/src/lib.rs:5,8`), `LexOutput::text` (`vis-syntax/src/lib.rs:11`). Toàn bộ doc của
`vis-diag` sạch ngay từ lượt đầu ⇒ giữ nguyên 0 dòng.

## 2. Patch (doc-only, 4 dòng / 3 tệp; 0 dòng trong `vis-diag`)

| Tệp | Số link | Dạng sửa |
|---|---:|---|
| `crates/vis-syntax/src/lib.rs` | 1 | code span (1) |
| `crates/vis-types/src/lib.rs` | 1 | `()` (1) |
| `crates/vis-types/src/tyck/mod.rs` | 6 | path đầy đủ (1) + code span (5) |

`git diff --stat`: 3 files, **4 insertions / 4 deletions**. `cargo fmt --all -- --check` không
reformat thêm gì (log rỗng). Văn bản mô tả, hành vi, chữ ký, `pub use`/API giữ nguyên; không
thêm `allow`, không đổi dependency.

## 3. Cổng (log `/home/ps/vislogs/st328d-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| `cargo doc` đồ thị (trước) | **rc 101**, 8 link hỏng (4 log: 1 tổng hợp + 3 đơn crate) | `011eecd6ca8794d82bd47843d13f90452efdbabc1935e537e90a3e0ec8d7f275` |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p vis-diag -p vis-syntax -p vis-types --no-deps` (sau) | **rc 0**, **0 error / 0 warning**, sinh đủ 3 `target/doc/vis_{diag,syntax,types}/index.html` | `9ba164492153422b12ef095d779678928d447da6e82b0b32a8374675dfd0a6a6` |
| `cargo fmt --all -- --check` | **rc 0**, log rỗng | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `./vis-dev gate --fast` | **PASS** (fmt + clippy + R1..R4 + self-test + build + doc-examples + L0; doc-tests vis-syntax 1/1, vis-types 2/2) | `6e1c439fdbf20d05c11d94f7574343ac5f686752b2e8c3169993b5886c08906f` |

Không chạy `vis-diff` (doc-only — không chạm compiler/runtime/VM).

## 4. Kết luận

8 link hỏng → **0**; `vis-diag` vẫn sạch, không sửa. `cargo doc` rc **101 → 0**, fmt/gate đều PASS.
Commit: `[ST-328d] doc: sua link rustdoc vis-diag/syntax/types` (docs-only: journal + 3 tệp doc-comment).
