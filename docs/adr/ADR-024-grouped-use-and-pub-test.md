<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-024 — Nhập nhóm `use`, vá ngữ cảnh `vis test` & tầm nhìn `pub(test)`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-892` (Agent 0, 2026-12-15); thi công `ST-868` & `ST-869` |
| **Căn cứ** | Kinh nghiệm thực tế `web/server/*.vis` (`use` nhiều dòng rời rạc); `crates/vis-loader/src/modules/nap.rs`; `crates/vis-types/src/lower/co_so.rs`; `crates/vis-cli/src/vistest/ca.rs` |
| **Phạm vi** | **0** API-STD mới (`420/27`); **0** mã lỗi mới (`API-CODES = 57`); **0** dep; **0** `unsafe`; **giữ `VBC1 VERSION = 2`**, `Value = 32B` |

---

## 1. Vấn đề cần giải quyết

1. **Lặp dòng `use` (`ST-868`)**: Grammar `use_decl := 'use' dotted_path` (`crates/vis-syntax/src/parse/khai_bao.rs:142`) chỉ nhận một đường dẫn phẳng (`use std.fs`, `use ./util`, `use pkg.ten.mod`). Tệp thật như `web/server/main.vis` hay `web/server/lib/content.vis` phải lặp 5–8 dòng `use std.*` và `use ./lib/*`.
2. **Test hàm nội bộ không cần mở `pub` (`ST-869`)**:
   - Cơ chế `duoc_thay()` (`crates/vis-types/src/lower/co_so.rs:803-813`) và `pub_types`/`pub_traits` (`nap.rs:409-453`) chỉ kiểm tra nhị phân `Symbols.pub_of: Vec<bool>`. Muốn test hàm nội bộ từ thư mục `tests/` ngoài, lập trình viên buộc phải mở `pub`, làm lộ API nội bộ ra `vis doc --public-only`, gợi ý LSP và người dùng ngoài.
   - Cơ chế `test fn` cùng tệp hiện có bị lỗi kỹ thuật trong `crates/vis-cli/src/vistest/ca.rs:52-90`: `vis test` thay chữ thành `fn main` rồi ghi ra tệp tạm **`/tmp/vis-test-<rand>/t.vis`**, làm mất thư mục gốc khiến mọi `use ./sibling` hoặc `vis.lock` đều gãy **`VS0701`**; ngoài ra nếu tệp đã có `fn main()` sẵn thì biến `test fn` thành `fn main` gây trùng **`VS0302`**.

---

## 2. Thiết kế `ST-868` — Nhập nhóm `use` (`Grouped use`)

### 2.1 Cú pháp

Mở rộng `use_decl` (giữ **100% tương thích ngược** mọi `use` đơn hiện có):

```ebnf
use_decl    := 'use' use_target
use_target  := dotted_path
             | use_prefix ('.' | '/') '{' use_entry (',' use_entry)* [','] '}'
use_prefix  := ['.'] ['/'] IDENT (('.' | '/') IDENT)*
             | '.' ['/']
use_entry   := IDENT (('/' | '.') IDENT)*
```

Ví dụ hợp lệ:

- `use std.{bytes, crypto, env, fs, http, io}`
- `use ./lib/{db, i18n, util, markdown}`
- `use .{a, b}` hoặc `use ./{a, b}` (cùng thư mục hiện tại)
- `use pkg.ten.{router, auth}`
- Nhiều dòng bên trong `{ ... }` kèm dấu phẩy cuối (lexer `vis-syntax` đã tắt `NEWLINE`/`INDENT`/`DEDENT` trong ngoặc `{}`).

**Giới hạn có chủ đích**:

- **Một nghĩa thống nhất**: `{a, b}` luôn là **phân phối đường dẫn module** (`prefix.a`, `prefix.b` hoặc `prefix/a`, `prefix/b`), **chưa** nhận chọn từng symbol trong module (`use ./util.{ham_a}`) hay `as` alias ở lát này để tránh nhầm lẫn với mô hình `use std.x` (giữ namespace `x.`) vs `use ./x` (mở phẳng item `pub`).
- Cấm `{}` rỗng và cấm lồng `{ { } }` ⇒ lỗi cú pháp `VS0201` rõ ràng.

### 2.2 Lowering, Loader & Công cụ

1. **CST & Span**: lưu từng `use_entry` thành node con (hoặc `DottedPath` con trong `UseDecl`) để **bảo toàn `Span` chính xác** cho từng mục. Khi một mục thiếu tệp (`VS0701`), trùng (`VS0703`), vòng (`VS0702`), hoặc `std` không hỗ trợ (`VS0705`), chẩn đoán gạch chân **đúng phần tử lỗi** bên trong `{...}`.
2. **HIR & Loader**: tách phẳng nhóm thành nhiều mục đường dẫn tương ứng (`HItem::Use` cho mỗi phần tử) trong `crates/vis-types/src/lower/khai_bao.rs` và `crates/vis-loader/src/modules/nap.rs`. Phát hiện trùng nội nhóm (`use std.{fs, fs}` hoặc kết hợp `use std.fs` + `use std.{fs, io}`) ⇒ **`VS0703` / `VS0705`** như cũ.
3. **CLI & Tooling**:
   - `crates/vis-cli/src/cli/doc.rs` (`trich_uses`): đọc chuẩn danh sách đường dẫn từ nhóm `{...}` thay vì tìm `./` theo dòng văn bản thô.
   - `crates/vis-lsp/src/analysis/module.rs` & `code_action.rs`: trích đủ module từ `HItem::Use` đã mở rộng; `quickfix_use_std` kiểm tập `std_mods` của HIR/mục con chứ không chỉ so chuỗi `"use std.<mod>"`.
   - `crates/vis-fmt`: giữ nguyên định dạng hợp lệ của `use prefix.{a, b}` (cả 1 dòng lẫn nhiều dòng) và vượt qua kiểm chứng idempotent roundtrip.
   - `docs/SPEC.md` §3.1/§8.1 cập nhật cú pháp; có thể rút gọn `use` trong `web/server/*.vis` để kiểm chứng dogfood thực tế.

---

## 3. Thiết kế `ST-869` — Vá `vis test` & Tầm nhìn `pub(test)`

### 3.1 Vá `vis test` giữ ngữ cảnh tệp gốc (`vistest`)

- Thay vì ghi bản sửa vào `/tmp/vis-test-<rand>/t.vis` làm mất `tu_dir` và `goc_khoa`:
  - Chạy `test fn` trên ngữ cảnh **đường dẫn tệp nguồn `p` thật** (vd. dùng nguồn ảo trong bộ nhớ qua cờ nội bộ / API `load_full_voi(..., Some(&src), ..., main_ao = true)` với `p` là đường dẫn gốc, **hoặc** chạy theo cờ nội bộ `--test-entry <tên>` truyền tên `test fn` cần chạy cho compiler/runner thay vì string-replace `test fn` → `fn main`).
  - Nếu tệp vừa có `fn main()` vừa có `test fn foo()`, khi chạy `foo` phải loại bỏ/bỏ qua entry `main` cũ trong bản test để không sinh lỗi trùng `VS0302`.
- Kết quả bắt buộc: `test fn` viết bên trong tệp module có `use ./sibling` (như `web/server/lib/content.vis`) hoặc dùng `pkg.*` với `vis.lock` phải chạy xanh trên cả `--vm` lẫn `--interp`.

### 3.2 Tầm nhìn `pub(test)` bảo vệ đóng gói

1. **Cú pháp**: cho phép modifier **`pub(test)`** trước `fn`, `cmd`, `type`, `enum`, `trait`, `const` (tương tự `pub`):
   ```python
   pub(test) fn chuan_hoa_noi_bo(s: str) -> str:
       ...
   pub(test) const MAX_RETRY: int = 3
   ```
   - Parser (`crates/vis-syntax/src/parse/khai_bao.rs:76`): trong vòng lặp modifier, sau token `pub`, nếu token kế là `(` ⇒ đọc ident `test` + `)` (`test` vẫn giữ là định danh theo ngữ cảnh — không chiếm làm từ khoá cứng!). Mọi nội dung khác trong `pub(...)` ⇒ `VS0201` ("chỉ hỗ trợ `pub` hoặc `pub(test)`").
2. **Biểu diễn trong `vis-hir::Symbols` & `LowerOptions`**:
   - Bổ sung mức tầm nhìn `Visibility { Private, Public, TestOnly }` (thay thế hoặc song hành cùng `pub_of` với helper `is_pub()`/`visibility_of()` để không phá crate khác).
   - `LowerOptions` thêm `cho_pub_test: bool` (mặc định `false`; chỉ bật khi chạy dưới `vis test` — hoặc cờ check test tường minh) **và** cờ `from_pkg: bool` theo từng module nhập trong `nap.rs`.
3. **Quy tắc truy cập (kiểm tĩnh tại `Lowerer::duoc_thay` & `nap.rs`)**:
   - **Cùng tệp (`m == mod_id`)**: luôn thấy mọi item (`Private`, `Public`, `TestOnly`).
   - **Nhập qua gói ngoài (`use pkg.*`)**: **tuyệt đối CHỈ thấy `Public`**. Mục `pub(test)` của gói ngoài bị ẩn vĩnh viễn ngay cả khi người dùng đang chạy `vis test`.
   - **Nhập nội bộ qua đường dẫn tương đối (`use ./` / `use ../`)**:
     - `Public` (`pub`): luôn thấy ở mọi nơi.
     - `TestOnly` (`pub(test)`): **CHỈ** thấy khi **đang hạ thân `FnKind::Test` (`test fn`)** (nhờ đó `vis check tests/foo_test.vis` và LSP trong `test fn` hoạt động tự nhiên không cần cờ phụ) **HOẶC** khi toàn lượt biên dịch đang chạy dưới `vis test` (`cho_pub_test == true`, phục vụ tệp test dạng fixture `main`/cấp tệp nằm trong dự án).
     - Khi mã sản phẩm (`vis run`, `vis check` hàm thường/`cmd`/`main`/top-level, `impl`) gọi hoặc dùng kiểu/trait `pub(test)` từ module khác ⇒ **`VS0301`** (kèm giải thích rõ: *"`<tên>` có tầm nhìn `pub(test)` — chỉ dùng trong `test fn` hoặc `vis test` cục bộ"*).
4. **Công cụ**:
   - `vis doc --public-only`: **ẩn** item `pub(test)` (chỉ giữ `pub`).
   - `vis lsp`: chỉ gợi ý/definition item `pub(test)` từ module khác khi vị trí soạn thảo nằm trong `test fn` (hoặc tệp test cục bộ), ẩn khỏi autocomplete sản phẩm.

---

## 4. Test đỏ-trước bắt buộc

1. **ST-868 (`use` nhóm)**:
   - `use std.{fs, str}` và `use ./lib/{a, b}` nhiều dòng có dấu phẩy cuối: parity interp ≡ VM; `vis fmt` idempotent; `vis doc --format json` trích đủ `./lib/a`, `./lib/b`.
   - Âm tính: `use std.{}` / `use ./a/{{b}}` ⇒ `VS0201`; `use std.{fs, khong_co}` ⇒ `VS0705` đúng span phần tử thứ 2; `use ./a` + `use ./{a, b}` ⇒ `VS0703`.
2. **ST-869 (`vis test` + `pub(test)`)**:
   - Inline `test fn` trong module có `use ./helper` và trong tệp đã có `fn main()`: `vis test --vm` và `vis test --interp` PASS.
   - `pub(test)` qua `use ./lib`: gọi trong `tests/x_test.vis` (`test fn`) xanh ở cả `vis check` lẫn `vis test` (`--vm`/`--interp`), gồm `pub(test) fn`, `type`, `enum`, `const`, `trait`; gọi trong `main.vis` sản phẩm bị từ chối tĩnh `VS0301`; `use pkg.*` chứa `pub(test)` bị `VS0301` ngay cả trong `vis test`; `vis doc --public-only` ẩn mục `pub(test)`.
