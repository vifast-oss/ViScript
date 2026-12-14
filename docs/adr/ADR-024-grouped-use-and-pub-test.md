<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-024 — Nhập nhiều/nhóm `use` (`a, b` & `prefix:`), vá `vis test` & tầm nhìn `pub(test)`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-892` & sửa đổi công thái học `VD-893` (Agent 0, 2026-12-15); thi công `ST-868` & `ST-869` |
| **Căn cứ** | Kinh nghiệm thực tế `web/server/*.vis` (`use` nhiều dòng rời rạc); chuẩn cú pháp ViScript (`derives A, B`, `:` + thụt lề `INDENT`/`DEDENT`); `crates/vis-loader/src/modules/nap.rs`; `crates/vis-types/src/lower/co_so.rs`; `crates/vis-cli/src/vistest/ca.rs` |
| **Phạm vi** | **0** API-STD mới (`420/27`); **0** mã lỗi mới (`API-CODES = 57`); **0** dep; **0** `unsafe`; **giữ `VBC1 VERSION = 2`**, `Value = 32B` |

---

## 1. Vấn đề cần giải quyết

1. **Lặp dòng `use` (`ST-868`)**: Grammar `use_decl := 'use' dotted_path` (`crates/vis-syntax/src/parse/khai_bao.rs:142`) chỉ nhận một đường dẫn phẳng (`use std.fs`, `use ./util`, `use pkg.ten.mod`). Tệp thật như `web/server/main.vis` hay `web/server/lib/ssr.vis` phải lặp 5–8 dòng `use std.*` và `use ./lib/*`.
   - **Vì sao KHÔNG dùng `{}` (chốt `VD-893`)**: ngoặc nhọn `{}` tốn `Shift`, dễ lẫn với record/map literal, đi ngược phong cách `:` + thụt lề và `,` trần (`type X derives Eq, Show, Json:`, `trait T: A, B:`) của ViScript, lại không trộn được nhiều gốc trên một dòng.
   - **Vì sao KHÔNG có `use std.*`**: trong `crates/vis-types/src/lower/expr/ong.rs:88-95`, mọi tên trong `std_mods` sẽ **chiếm quyền phân giải** `m.fn(...)` trên biến cục bộ trùng tên (27 tên rất hay dùng như `url`, `path`, `log`, `hash`, `env`, `map`, `list`, `str`, `args`, `time`, `bytes`, `json`, `proc`, `net`, `io`) và kích cảnh báo `VS0211`, đồng thời mở ngầm `SqlValue`/`RowSet` từ `std.sqlite` (`co_so.rs:818`), làm mờ ranh giới phụ thuộc và đổ toàn bộ 420 hàm vào LSP autocomplete. (Chế độ `.vish` đã tự mở sẵn `std.*` mà không cần `use`.)
2. **Test hàm nội bộ không cần mở `pub` (`ST-869`)**:
   - Cơ chế `duoc_thay()` (`crates/vis-types/src/lower/co_so.rs:803-813`) và `pub_types`/`pub_traits` (`nap.rs:409-453`) chỉ kiểm tra nhị phân `Symbols.pub_of: Vec<bool>`. Muốn test hàm nội bộ từ thư mục `tests/` ngoài, lập trình viên buộc phải mở `pub`, làm lộ API nội bộ ra `vis doc --public-only`, gợi ý LSP và người dùng ngoài.
   - Cơ chế `test fn` cùng tệp hiện có bị lỗi kỹ thuật trong `crates/vis-cli/src/vistest/ca.rs:52-90`: `vis test` thay chữ thành `fn main` rồi ghi ra tệp tạm **`/tmp/vis-test-<rand>/t.vis`**, làm mất thư mục gốc khiến mọi `use ./sibling` hoặc `vis.lock` đều gãy **`VS0701`**; ngoài ra nếu tệp đã có `fn main()` sẵn thì biến `test fn` thành `fn main` gây trùng **`VS0302`**.

---

## 2. Thiết kế `ST-868` — Nhập nhiều & nhóm `use` không dùng `{}`

### 2.1 Cú pháp (3 dạng tự nhiên, 100% tương thích ngược `use` đơn cũ)

```ebnf
use_decl      := 'use' (use_prefix ':' use_group | use_path_list)
use_path_list := dotted_path (',' dotted_path)*
use_prefix    := ['.'] ['/'] IDENT (('.' | '/') IDENT)*
               | '.' ['/']
use_group     := use_entry (',' use_entry)*                       (* inline 1 dòng trước NEWLINE *)
               | NEWLINE INDENT use_line+ DEDENT                  (* khối thụt lề chuẩn ViScript *)
use_line      := use_entry (',' use_entry)* [','] NEWLINE
use_entry     := IDENT (('/' | '.') IDENT)*
```

Ba dạng viết hợp lệ (đều cho phép cả ở `.vis` lẫn `.vish`):

1. **Ít module hoặc trộn nhiều gốc trên 1 dòng** (0 `Shift` ngoặc):
   ```python
   use std.fs, std.str, ./util
   ```
2. **Nhiều module chung tiền tố trên 1 dòng** (dùng `:` tách tiền tố + `,`):
   ```python
   use std: bytes, crypto, env, fs, http, io
   use ./lib: db, i18n, headers, util
   use ./: i18n, content
   use pkg.web: router, auth
   ```
3. **Rất nhiều module — xuống dòng bằng `INDENT`/`DEDENT` chuẩn ViScript**:
   ```python
   use std:
       bytes, crypto, env
       fs, http, io
   use ./lib:
       db, i18n
       headers, util
   ```
   *(Trong khối `INDENT`, mỗi dòng nhận 1 hoặc nhiều `use_entry` ngăn bằng `,`, cho phép dấu `,` tuỳ chọn ở cuối dòng và bỏ qua dòng trống/chú thích; ở dạng 1 dòng thì **không** cho dấu `,` thừa cuối dòng ⇒ `VS0201`.)*

### 2.2 Quy tắc phân giải, chống nhập nhằng & báo lỗi rõ

- **Không trộn `,` với `:` hoặc tiền tố ngầm**:
  - Không có `:` (`use a, b`) ⇒ mọi phần tử đều là **đường dẫn đầy đủ**, không bao giờ đoán kế thừa tiền tố.
  - Có `:` ⇒ vế trái `:` là **duy nhất 1 tiền tố**; nếu viết `use ./a, std: fs` ⇒ `VS0201` (*"không trộn `:` sau `,`; tách thành 2 câu lệnh `use`"*).
  - Bên trong `use prefix:`, **cấm** `use_entry` bắt đầu bằng `.` hay `/` (vd `use std: ./util` ⇒ `VS0201` nhắc tách thành `use ./util` riêng).
  - Cấm rỗng sau `:` (`use std:` rồi DEDENT/EOF ngay ⇒ `VS0201`/`VS0109`), cấm lặp `:`, cấm `{}` ở `use` (`use std.{a, b}` ⇒ `VS0201` kèm gợi ý *"dùng `use std: a, b`"*).
- **Quy tắc nối `prefix` + `entry`**:
  - Nếu `prefix` là `std` hoặc `pkg.*`: ghép thành segment chấm (`["std", "fs"]`, `["pkg", "web", "router"]`).
  - Nếu `prefix` bắt đầu bằng `.` (tương đối: `./lib`, `./`, `.`, `./a/b`): **cấm** hậu tố `.vis`/`.vish` trên `prefix` (`use ./lib.vis: a` ⇒ lỗi rõ); ghép `prefix` + `entry` bằng `/` (lưu ý nếu `entry` kết thúc bằng `.vis`/`.vish` như `util.vis` thì giữ nguyên phần đuôi tệp `./lib/util.vis`, không tách thành `./lib/util/vis`).

### 2.3 Lowering, Loader & Công cụ

1. **CST & Span**: lưu từng phần tử (`dotted_path` trong `use_path_list` hoặc từng `use_entry` trong `use_group`) thành node con riêng giữ đúng `Span` nguồn ⇒ khi một phần tử thiếu tệp (`VS0701`), trùng (`VS0703`), vòng (`VS0702`), hoặc `std` không hỗ trợ (`VS0705`), chẩn đoán gạch chân **đúng tên mục bị lỗi** trong danh sách/khối.
2. **HIR & Loader**: tách phẳng mỗi phần tử thành một `HItem::Use` / `(Vec<String>, Span)` theo đúng thứ tự xuất hiện (`nap.rs`, `vis-types/src/lower/khai_bao.rs`). Trùng lặp trong cùng 1 câu lệnh (vd `use std: fs, fs` hoặc `use ./a, ./a.vis`) hay xuyên câu lệnh ⇒ **`VS0703`** như cũ.
3. **CLI & Tooling**:
   - `crates/vis-cli/src/cli/doc.rs` (`trich_uses`): đọc danh sách đường dẫn đã giải từ CST thay vì tìm `"./"` theo dòng văn bản thô, để khối `use ./lib:\n    db, util` sinh đủ `uses: ["./lib/db", "./lib/util"]`.
   - `crates/vis-lsp/src/analysis/module.rs` & `code_action.rs`: trích đủ module từ `HItem::Use` / `UseDecl` mới; `quickfix_use_std` kiểm tập `std_mods` thật thay vì tìm substring `"use std.<mod>"`.
   - `crates/vis-fmt`: giữ chuẩn indent 4 dấu cách cho khối `use prefix:\n    ...` và khoảng trắng chuẩn sau `:` và `,` (kiểm chứng roundtrip 3 dạng + chú thích trong khối).
   - `docs/SPEC.md` §3.1/§8.1 cập nhật cú pháp; có thể dọn gọn `use` trong `web/server/*.vis` làm ví dụ thật.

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

1. **ST-868 (`use` nhiều & nhóm `prefix:`)**:
   - `use std.fs, std.str, ./util`; `use std: fs, str`; `use ./lib: db, util`; `use ./: i18n, content`; và dạng khối thụt lề `use std:\n    bytes, crypto,\n    fs, io` (cả `.vis` và `.vish`): parity interp ≡ VM; `vis fmt` idempotent; `vis doc --format json` trích đủ đường dẫn con.
   - Âm tính: `use std:` rỗng; `use std: ./util`; `use ./a, std: fs`; `use std.{fs, str}` (nhắc dùng `:`); `use std: fs, str,` (1 dòng dư phẩy) ⇒ `VS0201`; `use std: fs, khong_co` ⇒ `VS0705` đúng span `khong_co`; `use ./lib: a, a` ⇒ `VS0703`.
2. **ST-869 (`vis test` + `pub(test)`)**:
   - Inline `test fn` trong module có `use ./helper` và trong tệp đã có `fn main()`: `vis test --vm` và `vis test --interp` PASS.
   - `pub(test)` qua `use ./lib`: gọi trong `tests/x_test.vis` (`test fn`) xanh ở cả `vis check` lẫn `vis test` (`--vm`/`--interp`), gồm `pub(test) fn`, `type`, `enum`, `const`, `trait`; gọi trong `main.vis` sản phẩm bị từ chối tĩnh `VS0301`; `use pkg.*` chứa `pub(test)` bị `VS0301` ngay cả trong `vis test`; `vis doc --public-only` ẩn mục `pub(test)`.
