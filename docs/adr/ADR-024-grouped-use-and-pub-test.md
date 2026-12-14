<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-024 — Hệ thống Module v2: Cô lập `mod_id`, Namespace-by-Default, `as`, `from ... use`, `../` & `pub(test)`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — khởi tạo `VD-892`, chỉnh `,`/`:` `VD-893`, **thiết kế lại sạch không giữ tương thích ngược ở `VD-894`** (Agent 0, 2026-12-15); thi công **`ST-868` → `ST-868b` → `ST-869`** |
| **Căn cứ** | Lệch mô hình `use std.*` vs `use ./*` và lỗi rò rỉ/đụng tên ở `crates/vis-types/src/lower/co_so.rs:78-87, 740-813`, `kieu.rs:295-324`, `expr/ong.rs:79-124`, `crates/vis-loader/src/modules/{nap.rs,duong_dan.rs}`, `crates/vis-bytecode/src/codegen.rs:291-334`, `crates/vis-cli/src/vistest/ca.rs:52-90` |
| **Phạm vi** | **0** API-STD mới (`420/27`); **0** mã lỗi mới (`API-CODES = 57`); **0** dep Cargo mới; **0** `unsafe`; **giữ `VBC1 VERSION = 2`**, `Value = 32B` |

---

## 1. Năm khuyết tật gốc của mô hình cũ & Quyết định Cắt sạch (`VD-894`)

Do ViScript chưa phát hành chính thức cho cộng đồng rộng và được chủ dự án phê duyệt **không giữ di sản cũ**, `VD-894` chốt thay toàn diện 5 điểm yếu gốc thay vì vá chắp:

1. **Bất nhất mô hình gọi**: `use std.math` bắt buộc `math.sin(x)` (không gọi trần `sin`), trong khi `use ./math` lại đổ hết ký hiệu `pub` vào tầm nhìn tệp để gọi trần `abc()` (không nhất quán và không gọi được `math.abc()` ở cấp giá trị/kiểu một cách chuẩn).
2. **Mất cô lập phạm vi giữa các module (`co_so.rs:78-87, 740-751`)**: mọi tệp đều hạ vào **cùng `frame = 0`** của một bảng `Symbols` dùng chung, và `declare()` kiểm tra `in_frame(frame, name)` mà **không lọc `mod_of`**. Hậu quả là hai module khác nhau (`a.vis` và `b.vis`) thậm chí **không thể cùng có hàm riêng tư `fn helper()`** hoặc cùng có `pub fn parse()` / `type Config` / `enum Status` vì bị `VS0302` (`"khai báo trùng"`). Ở tầng thực thi, `codegen.rs:298-327` còn lập chỉ mục `g.fmap_ten` và `g.fparams` theo tên trần `fname` và sinh khoá `dyn` `{Type}::{method}` không phân biệt module.
3. **Thiếu bí danh `as`, nhập có chọn lọc `from ... use ...` và gom `,`/`:` không `{}`**: dễ đụng tên khi dùng hai thư viện cùng hàm `parse()` hay hai module cùng tên cuối `./v1/math` và `./v2/math`; phải lặp nhiều dòng `use` (`web/server/*.vis`).
4. **Không `use ../` cho thư mục `tests/` ngoài**: lexer đã quét `..` thành một token `Punct("..")` (`SPEC-lex.md` §5), nhưng `dotted_path` (`khai_bao.rs:153-165`) chỉ nhận `.` đơn và `duong_dan.rs:104-118` chỉ rút `rel` theo `file_name()` khi ra khỏi `main_dir`.
5. **`vis test` mất thư mục gốc & thiếu `pub(test)`**: `vistest/ca.rs:52-90` ghi bản sửa ra `/tmp/vis-test-<rand>/t.vis` làm gãy `use ./sibling` và `vis.lock`, đụng `fn main()`, và thiếu tầm nhìn trung gian để test hàm nội bộ mà không phải phơi `pub` ra tài liệu/LSP ngoài.

---

## 2. Thiết kế `ST-868` — Hệ thống Module v2 (Cô lập + Namespace + `as` + `from ... use` + `../`)

### 2.1 Nguyên lý thống nhất: Namespace mặc định cho MỌI nguồn

Mọi câu lệnh `use` — bất kể `std.*`, `./*`, `../*`, hay `pkg.*` — **đều ràng buộc đúng MỘT tên namespace cục bộ** (tên mặc định là đoạn cuối của đường dẫn đã bỏ `.vis`/`.vish`, hoặc tên sau **`as`**):

```python
use std.math                        # ràng buộc `math` -> math.sin(x), math.PI
use ./math                          # ràng buộc `math` -> math.abc(), math.Vector, math.MAX
use ./lib/db                        # ràng buộc `db`   -> db.connect(), db.Conn
use ../lib/auth as a                # ràng buộc `a`    -> a.verify(), a.Token
use pkg.web.router                  # ràng buộc `router` -> router.Router
```

- **Không đổ ngầm ký hiệu ra phạm vi toàn tệp**: `use ./math` **không** cho gọi trần `abc()`, buộc gọi tường minh **`math.abc()`**.
- **Đầy đủ thực thể qua `ns.Item`**:
  - Giá trị / hàm / `cmd` / hằng: `math.abc(1)`, `math.PI`
  - Kiểu record / newtype / alias (ở chú thích kiểu, generic, khởi tạo, pattern):
    - `let p: shapes.Point = shapes.Point(x: 1, y: 2)`
    - `match p: shapes.Point(x, y): ...`
  - Enum & biến thể:
    - Kiểu: `let s: shapes.Shape = shapes.Shape.Circle(r: 2.0)`
    - Khởi tạo & pattern: `match s: shapes.Shape.Circle(r): ...`
  - Trait (ở `impl`, ràng buộc generic và `dyn`):
    - `impl shapes.Area for MyRect:`
    - `fn f[T: shapes.Area](x: T) -> dyn shapes.Area:`
- **Bí danh `as` (theo ngữ cảnh — `as` đã không thuộc `KEYWORDS`, giữ 40 từ khoá)**:
  - Khi viết `use ./math as m`, **chỉ** ràng buộc `m` (`math` không bị chiếm tên, có thể `let math = 1` không cảnh báo `VS0211`).
  - Trùng tên namespace đích trong cùng tệp (`use ./v1/math, ./v2/math` hoặc `use std.http, ./http`) ⇒ **`VS0703`** tại mục sau kèm gợi ý: `"trùng namespace \`http\` — dùng \`as\`: \`use ./http as app_http\`"`.
  - Hai câu lệnh trỏ tới **cùng** tệp/module bằng `use` (vd `use ./math` và `use ./math as m`) ⇒ **`VS0703`**. Ngược lại, **kết hợp `use ./math` với `from ./math use PI` trong cùng tệp là HỢP LỆ** (nạp đồ thị một lần, vừa dùng được `math.*` vừa dùng trần `PI`).

### 2.2 Nhập nhiều, nhóm tiền tố `:` (không `{}`) và không wildcard `*`

```ebnf
use_decl      := 'use' (use_prefix ':' use_group | use_path_list)
use_path_list := use_target (',' use_target)*
use_target    := mod_path ['as' IDENT]
use_prefix    := '..' ('/' '..')* ['/' (IDENT ('/' IDENT)*)?]
               | '.' '/' (IDENT ('/' IDENT)*)?
               | '.'
               | IDENT ('.' IDENT)*
use_group     := use_entry (',' use_entry)*                       (* inline 1 dòng trước NEWLINE *)
               | NEWLINE INDENT use_line+ DEDENT                  (* khối thụt lề chuẩn ViScript *)
use_line      := use_entry (',' use_entry)* [','] NEWLINE
use_entry     := IDENT (('/' | '.') IDENT)* ['as' IDENT]
```

Ba dạng hợp lệ (cả ở `.vis` lẫn ở vùng khai báo đầu tệp `.vish`):

```python
# 1) Danh sách phẳng trộn gốc (0 ngoặc Shift):
use std.fs, std.str as s, ./math, ../lib/auth as a

# 2) Nhóm tiền tố 1 dòng với `:` (kể cả `as`):
use std: bytes, crypto as c, env, fs, http, io
use ./lib: db as database, i18n, headers, util
use ../lib: auth, cfg

# 3) Khối thụt lề INDENT/DEDENT chuẩn ViScript (cho phép dấu `,` cuối dòng & chú thích):
use std:
    bytes, crypto as c, env
    fs, http, io
use ./lib:
    db as database, i18n
    headers, util
```

Quy tắc chặt (`VS0201` kèm gợi ý rõ):
- Cấm trộn `:` sau `,` (`use ./a, std: fs` ⇒ `VS0201`); cấm mục con bắt đầu bằng `.`/`/` (`use std: ./util` hoặc `use ./a: ../b` ⇒ `VS0201`); cấm hậu tố `.vis`/`.vish` ở `prefix`; cấm rỗng sau `:` (`use std:` ⇒ `VS0201`/`VS0109`); cấm dấu `,` thừa cuối dòng ở dạng 1 dòng.
- **Cấm `{}` ở `use` & `from`**: `use std.{a, b}` hoặc `from m use {a, b}` ⇒ `VS0201` gợi ý bỏ `{}` dùng `:` / `,`.
- **Cấm wildcard `*`** (`use std.*`, `use ./lib/*`, `from ./m use *`) ⇒ `VS0201`: tránh 27 tên `std_mods` chiếm biến cục bộ phổ biến (`url`, `path`, `log`, `hash`, `env`, `map`, `list`, `args`, `str`, `io`, `json`...) kèm `VS0211`, tránh kéo ngầm `SqlValue`/`RowSet` từ `std.sqlite`, giữ minh bạch phụ thuộc và chất lượng LSP autocomplete. (Chế độ lệnh `.vish` giữ nguyên quy ước tự bật `std.*`.)
- **Cấm `pub use` / `pub from`** trong Pha 4A: nếu viết `pub` trước `use` hoặc `from ... use` ⇒ `VS0201` nêu rõ `"chưa hỗ trợ re-export \`pub use\`"` để không lộ đồ thị gián tiếp.

### 2.3 Nhập chọn lọc gọi trần: `from <module> use <items>`

Khi cần gọi trực tiếp (`sin(x)`, `abc()`, `Circle(...)`, `Area`) mà vẫn kiểm soát tĩnh 100%:

```ebnf
from_use_decl := 'from' mod_path 'use' from_group
from_group    := from_item (',' from_item)*
               | NEWLINE INDENT from_line+ DEDENT
from_line     := from_item (',' from_item)* [','] NEWLINE
from_item     := IDENT ['as' IDENT]
```

Ví dụ:
```python
from std.math use sin, cos, sqrt, PI
from ./math use abc, Vector, PI as MATH_PI
from ../lib/shapes use:
    Point, Shape
    Area, area
```

Ngữ nghĩa:
- **`from` là định danh theo ngữ cảnh** (không vào `KEYWORDS`): tại đầu câu lệnh/item cấp tệp, parser lookahead qua `mod_path` — chỉ khi token kế là từ khoá `use` mới hạ `NodeKind::FromUseDecl` (nhờ vậy `let from = 1`, `fn from():`, `from(x)` vẫn hợp lệ bình thường; còn `from x import y` phát gợi ý dùng `from x use y`).
- **Mọi thực thể visible** (`pub` hoặc `pub(test)` khi được phép): `fn`, `async fn`, `cmd`, `const`, `type` (gồm tên kiểu + constructor `Point(...)` + pattern `Point(x)`), `enum` (đưa tên `Shape` vào tầm nhìn để viết `Shape.Circle(...)` và match), `trait` (cho `impl Area for ...`, `[T: Area]`, `dyn Area`). Không truyền bắc cầu sang tệp khác.
- **Chống đụng tên**:
  - Đưa tên đã tồn tại ở cấp tệp hiện tại hoặc trùng từ 2 `from` khác nhau (`from ./a use parse` + `from ./b use parse`) ⇒ **`VS0302`** chỉ rõ cả 2 vị trí, gợi ý dùng `as` hoặc gọi qua namespace (`a.parse()` / `b.parse()`).
  - Trùng trong cùng câu `from` (`from ./a use f, f`) ⇒ **`VS0703`**.
  - Mục không tồn tại hoặc không visible trong module đích (`private`, hoặc `pub(test)` ở ngoài test) ⇒ **`VS0301`** gạch đúng span mục đó.
- **`std.*` qua `from`**: `from std.math use sin as s` hạ thẳng tới builtin module `std.math::sin` (qua `ong.rs`/`co_so.rs`); `from std.sqlite use SqlValue, RowSet, open` bật quyền thấy kiểu `SqlValue`/`RowSet` tương ứng trong tệp đó.

### 2.4 Đường dẫn cha `use ../` an toàn

- Mở rộng `dotted_path()` (`khai_bao.rs:153`) nhận chuỗi tiền tố `..` (`Kind::Punct("..")`, đã có từ `SPEC-lex.md` §5) kèm `/`: `../util`, `../../shared/cfg`, `../lib/auth.vis`.
- Trong `duong_dan.rs`:
  - Xác định biên gốc dự án `goc_du_an` (thư mục chứa `vis.lock` hoặc `.git`, fallback `main_dir` nếu chạy tệp rời hoặc cho phép trong cây chung khi hợp lệ — luôn kiểm `canonicalize()` nằm trong `goc_du_an` khi có `.git`/`vis.lock`, **chặn thoát khỏi `$HOME`/gốc hoặc symlink thoát biên** bằng **`VS0701`**).
  - Sửa `ung_vien()` chỉ bỏ qua thêm đuôi khi cuối cùng là `.vis` hoặc `.vish` (tránh tên thư mục có dấu chấm như `./v1.2/util` bị hiểu nhầm là đã có extension).
  - Sửa `rel_cua()` khi tệp nằm ngoài/trên `main_dir` (vd `main_dir = project/tests`, nhập `../a/auth.vis` và `../b/auth.vis`): tính đường dẫn tương đối theo `goc_du_an` (hoặc `diff` với `..`) để **không bao giờ trùng `rel` `"auth.vis"`**.

### 2.5 Cô lập `mod_id` toàn pipeline (`Lowerer` + `vis-bytecode` + `vis-interp`)

1. **Tầng Lowering (`vis-types`)**:
   - `Lowerer::declare` (`co_so.rs:740-751`): kiểm tra trùng **`VS0302` CHỈ trong cùng `self.opts.mod_id`** (và prelude/builtin khi cần, hoặc đụng tên `from ... use` của chính tệp đó). Nhờ vậy `a.vis` và `b.vis` hoàn toàn tự do đặt tên hàm/kiểu/hằng nội bộ trùng nhau (vd hai hàm `fn helper()`, hai `pub fn parse()`, hai `type Config`, hai `enum Status`).
   - Bảo vệ shadowing namespace (`VS0211`): mở rộng cảnh báo che tên đang chỉ áp cho `std_mods` sang **mọi bí danh namespace đã `use` trong tệp** (`use ./math` ⇒ `let math = 1` cảnh báo `VS0211`). Gọi trực tiếp `math()` hoặc dùng `math` làm giá trị rời (không phải `math.item`) ⇒ **`VS0301`** nêu rõ `"\`math\` là namespace module — dùng \`math.<tên>\`"`.
   - `LowerOptions` nâng cấp thành bảng ánh xạ có namespace tường minh (gồm danh sách `ns_imports: Vec<(String, ModImport)>` ánh xạ `alias -> { mod_id | std_mod, is_pkg }` và `from_imports: Vec<FromBinding>` ánh xạ `local_name -> { target_mod | std_mod, orig_name, item_kind }`).
   - `kieu.rs`, `expr.rs`, `pat.rs`, `trait_impl/`: phân giải `ns.Type`, `ns.Type[T]`, `dyn ns.Trait`, `ns.Enum.Variant`, và `ns.Record(...)` nhất quán qua `ns_imports`.
   - Bảo toàn `Span` từng mục con của `use` / `from` trong CST & `HItem::Use` để `VS0701`/`VS0702`/`VS0703`/`VS0705`/`VS0301` gạch **đúng từng phần tử lỗi**; hỗ trợ đầy đủ vùng khai báo đầu tệp `.vish` (`cmd/file.rs`, `co_so::ha_tien_to_khai`).
2. **Tầng Thực thi (`vis-bytecode` + `vis-interp`) — cô lập thật không ghi đè theo tên**:
   - **`vis-bytecode/src/codegen.rs`**: không dựa vào `g.fmap_ten` / `g.fparams` (theo tên hàm trần) cho gọi hàm hay tham số mặc định/đặt tên nữa — dùng **`f.sym`** (`g.fmap`) và **`idx`** (`g.fparams_by_fi`); tách hàm `main` khởi chạy **chỉ** lấy `fn main` của module gốc (`mod_id == 0`), không bị `fn main` ở tệp phụ (nếu có) ghi đè; phân biệt khoá `impl`/`dyn_methods` cho các kiểu trùng tên ở module khác nhau bằng tiền tố nội bộ theo `RecId`/`EnumId` (vẫn giữ tên hiển thị sạch khi in `Show`).
   - **`vis-interp`**: rà tương ứng bảng hàm/global/closure/`impl`/`dyn` để gọi hàm & `impl` phân biệt theo `sym`/`RecId`/`EnumId` thay vì tên chuỗi trần, bảo đảm **`vis run` ≡ `vis run --vm` 100%** khi nhiều module cùng định nghĩa `fn helper()`, `type Config`, `impl Show for Config`.

---

## 3. Thiết kế `ST-868b` — Công cụ & Di chuyển sạch toàn repo (0 legacy)

Sau khi lõi `ST-868` xanh, tách riêng 1 lát dọn toàn bộ công cụ và mã nguồn `.vis`/test/doc hiện hữu sang Module System v2 (**không** để chế độ tương thích kép):

1. **Công cụ đọc từ CST thay vì quét chuỗi văn bản `"use "`**:
   - `crates/vis-fmt`: format idempotent 3 dạng `use` (`,`, `:`, khối `INDENT` + chú thích + `as`) và `from ... use` (1 dòng & khối `INDENT` + `as`).
   - `crates/vis-cli/src/cli/doc.rs` (`trich_uses`): đọc trực tiếp từ CST `UseDecl`/`FromUseDecl` (thay thế kiểu tách string `"./"` theo dòng), giữ `vis doc --format json` đủ và chuẩn.
   - `crates/vis-lsp/src/analysis/module.rs` & `code_action.rs`: hiểu đủ `use` nhóm, `as`, `from ... use`, `../`; gợi ý thành viên sau `alias.` và kiểm `std_mods` thật trong `quickfix_use_std`.
   - `crates/vis-cli/src/cli/new.rs`: cập nhật mẫu dự án mới sinh bằng `use ./lib` + `lib.hello()` (hoặc `from ./lib use ...`).
2. **Di chuyển sạch mã nguồn, test & tài liệu**:
   - Chuyển toàn bộ mã `.vis`/`.vish` hiện có dùng `use ./` theo gọi trần cũ (`web/server/**/*.vis` — đồng thời gom gọn các khối `use`, `test/modules/**`, `test/sem/**`, `test/conformance/**`, `crates/vis-cli/tests/cli_it/modules.rs`, test nội bộ `bundle.rs`, `examples/`).
   - Cập nhật [`docs/SPEC.md`](../SPEC.md) §3.1/§8.1, hướng dẫn 5 ngôn ngữ liên quan (để `./vis-dev check` gồm `doc-examples` & `examples-smoke` chạy xanh 100%), và kiểm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`).

---

## 4. Thiết kế `ST-869` — Vá `vis test` giữ ngữ cảnh gốc & Tầm nhìn `pub(test)`

### 4.1 Vá `vis test` giữ ngữ cảnh tệp gốc (`vistest`)

- Thay vì sửa chuỗi ghi ra `/tmp/vis-test-<rand>/t.vis` (`crates/vis-cli/src/vistest/ca.rs:52-90`) làm gãy `use ./sibling`, `use ../` và `vis.lock`:
  - Chạy `test fn` trên **chính đường dẫn tệp nguồn `p` thật** (ví dụ qua đường dẫn/cờ nội bộ `--test-entry <tên>` hoặc API nạp giữ gốc `p` thay vì chép ra `/tmp`), bỏ qua `fn main()` sẵn có nếu tệp định nghĩa đồng thời `fn main()` và `test fn` (không phát trùng `VS0302`).
- Bắt buộc: `test fn` trong module con như `web/server/lib/content.vis` (có `use ./i18n`, `use ../...`, `pkg.*`) chạy xanh trên cả `--vm` lẫn `--interp`.

### 4.2 Tầm nhìn `pub(test)` bảo vệ đóng gói

1. **Cú pháp**: thêm modifier **`pub(test)`** trước `fn`, `cmd`, `type`, `enum`, `trait`, `const`:
   ```python
   pub(test) fn chuan_hoa_noi_bo(s: str) -> str:
       ...
   pub(test) const MAX_RETRY: int = 3
   ```
   - Trong vòng modifier của `item()` (`khai_bao.rs:76`): sau `pub`, nếu kế là `(` ⇒ đọc ident `test` + `)` (`test` giữ làm định danh theo ngữ cảnh). Nội dung khác trong `pub(...)` ⇒ `VS0201` (`"chỉ hỗ trợ \`pub\` hoặc \`pub(test)\`"`).
2. **Biểu diễn**: nâng `Symbols.pub_of` lên `Visibility { Private, Public, TestOnly }` (cung cấp helper `is_pub()` / `visibility_of()`), bổ sung vào `LowerOptions`: `cho_pub_test: bool` (mặc định `false`; bật khi chạy dưới `vis test`) và đánh dấu `from_pkg: bool` cho từng module nhập.
3. **Quy tắc truy cập tĩnh (áp dụng đồng nhất cho cả `ns.item` lẫn `from m use item`)**:
   - **Cùng module (`m == mod_id`)**: luôn thấy `Private`, `Public`, `TestOnly`.
   - **Từ gói ngoài (`use pkg.*` / `from pkg.* use`)**: **CHỈ thấy `Public`**; `pub(test)` bị ẩn vĩnh viễn ngay cả khi chạy `vis test`.
   - **Từ module cục bộ (`use ./`, `use ../`, `from ./... use`)**:
     - `Public`: luôn thấy.
     - `TestOnly`: **CHỈ thấy khi đang hạ thân `FnKind::Test` (`test fn`)** *hoặc* `cho_pub_test == true`. Mọi ngữ cảnh sản phẩm (`fn`, `cmd`, `main`, `impl`, top-level `vis run`/`vis check`) gọi `ns.item` hoặc viết `from ... use item` tới mục `pub(test)` ⇒ **`VS0301`** nêu rõ `pub(test)` chỉ dành cho test cục bộ.
4. **Công cụ**: `vis doc --public-only` ẩn `pub(test)`; `vis lsp` chỉ gợi ý `pub(test)` từ module khác khi con trỏ ở trong `test fn` (hoặc tệp test cục bộ), ẩn khỏi autocomplete sản phẩm.

---

## 5. Bộ test đỏ-trước & Nghiệm thu bắt buộc

1. **`ST-868` (Core Module v2)**:
   - Namespace mặc định thống nhất: `use ./math` ⇒ `math.abc()`, `math.Vector(...)`, `math.Enum.Var`, `dyn math.Area`; gọi trần `abc()` khi chưa `from ./math use abc` ⇒ **`VS0301`**.
   - Cô lập thật: 2 module cùng định nghĩa `fn helper()`, `pub fn parse()`, `type Config` (+ `impl Show for Config`), `enum Status`, `const LIMIT` chạy **parity interp ≡ VM** không `VS0302` và `Show` phân biệt đúng.
   - `as` & `from ... use`: `use ./v1/math as m1, ./v2/math as m2`; `use std: fs as f, math`; khối thụt lề `use ./lib:\n    db as d, util`; `from ./math use abc as my_abc, Vector`; kết hợp `use ./math` + `from ./math use PI`; cả ở `.vis` lẫn `.vish`.
   - `../`: `use ../lib/auth`, `from ../lib/auth use verify`; âm tính `../../../../etc/passwd` hoặc symlink thoát gốc dự án ⇒ **`VS0701`**.
   - Âm tính cú pháp/tên: `use std.*`, `use ./m/*`, `from ./m use *`, `use std.{a, b}`, `from ./m use {a, b}`, `use std:`, `use std: ./u`, `use ./a, std: f`, `pub use ./a` ⇒ **`VS0201`**; trùng namespace `use ./v1/m, ./v2/m` / trùng `use ./m` + `use ./m as x` ⇒ **`VS0703`**; trùng `from ./a use x` + `from ./b use x` ⇒ **`VS0302`**; `from ./a use rieng_tu` ⇒ **`VS0301`**; shadowing `let m = 1` sau `use ./m` ⇒ **`VS0211`**.
2. **`ST-868b` (Tooling + Clean Break toàn repo)**:
   - `vis fmt` idempotent đủ 3 dạng `use` + `from ... use` + `as` + chú thích; `vis doc --format json` trích đủ `uses`; LSP hoàn thành `alias.` & quickfix `std`; `vis new` sinh dự án chạy xanh `vis check`/`vis run`/`vis test`; toàn bộ `web/server/**`, `test/**`, `doc-examples`, `examples-smoke`, `gate --fast`, `vis-diff 100k lech=0` XANH 100%.
3. **`ST-869` (`vis test` + `pub(test)`)**:
   - Inline `test fn` trong module có `use ./sibling`, `use ../...`, `vis.lock` và trong tệp đã có `fn main()`: `vis test --vm` và `vis test --interp` PASS.
   - `pub(test)` qua `use ../lib/x` (`x.noi_bo()`) và `from ../lib/x use noi_bo` xanh trong `test fn` (`vis check` & `vis test`), bị **`VS0301`** trong mã sản phẩm & xuyên `use pkg.*`, ẩn khỏi `vis doc --public-only`.

---

## 6. Bổ sung `VD-896` (`ST-872b`, Module v2.1) — Đường dẫn `/` thống nhất & `pub use` / `pub from ... use`

Sau khi `ST-868..872` (`R175`/`VD-895`) hoàn tất, chủ dự án phê duyệt chốt nốt 2 mảnh ghép công thái học cuối cùng (0-legacy, ưu tiên chạy ngay trước Pha 4B `ST-873` để toàn bộ API mới viết thẳng cú pháp chuẩn):

### 6.1 Thống nhất dấu `/` cho MỌI đường dẫn module (`std/`, `pkg/`, `./`, `../`)

Một quy tắc duy nhất toàn ngôn ngữ: **`/` = đi vào cây đường dẫn module**, **`.` = truy cập thành viên trong code** (`fs.read()`, `router.Router`, `db.connect()`, `Shape.Circle`). Khả năng phân biệt nguồn nằm ở **tiền tố gốc** chứ không nằm ở dấu `.`:

```python
use std/fs, std/str as s, pkg/web, pkg/web/router, ./lib/db, ../lib/auth
use std: bytes, crypto as c, fs, http, io
use pkg/web: router, auth
use ./lib: db as database, i18n, util
from std/math use sin, cos
from pkg/web/router use Router
```

- Cú pháp cũ dùng `.` (`use std.fs`, `use pkg.web.router`, `from std.math use sin`) bị từ chối bằng **`VS0201`** kèm gợi ý rõ: `"dùng dấu \`/\`: \`use std/fs\`"`.
- Thư mục nội bộ trùng tên `pkg` hoặc `std` vẫn phân biệt tuyệt đối bằng `use ./pkg/helper` / `use ./std/x`.
- Đồng bộ sạch 0 legacy toàn repo (`vis fmt`, `vis doc`, `vis lsp` quickfix sinh `use std/<mod>`, `vis new`, `web/server/**`, `test/**`, `docs/SPEC.md`, `doc-examples`, `examples/`, `bin/vis-wasm-suite`).

### 6.2 Đóng gói mặt tiền thư viện (Facade Re-export): `pub use` & `pub from ... use`

Cho phép tác giả thư viện/gói gom toàn bộ API công khai tại điểm vào (`src/lib.vis`) và che giấu hoàn toàn cấu trúc tệp nội bộ:

```python
# Trong gói `web` (src/lib.vis):
pub use ./router                       # lộ sub-namespace `web.router` (chỉ gồm mục `pub` của router)
pub use ./middleware as mw             # lộ sub-namespace `web.mw`
pub from ./router use Router, get, post
pub from ./http use Request, Response, Status as HttpStatus
```

Người dùng gói chỉ cần viết 1 dòng `use pkg/web` rồi gọi `web.Router()`, `web.get(...)`, `web.mw.cors(...)`, `web.HttpStatus.Ok` (hỗ trợ chuỗi namespace lồng cấp `a.b.c.Item`, `a.b.Type`, `a.b.Enum.Var`, `dyn a.b.Trait`).

Quy tắc an toàn chặt:
1. **`use` / `from` thường (không `pub`) KHÔNG bao giờ truyền bắc cầu**.
2. **`pub use` / `pub from ... use` CHỈ re-export mục `pub`**: thử `pub from ./noi_bo use ham_rieng` (`private`) hoặc mục `pub(test)` ⇒ **`VS0301`**; `pub use ./sub` chỉ lộ các mục `pub` (và re-export `pub`) của `./sub`, tuyệt đối không lộ `private` hay `pub(test)`.
3. **Cấm `pub(test) use` / `pub(test) from`** (`VS0201`).
4. **Chống trùng mặt tiền**: khai `pub fn f()` cùng `pub from ./a use f` (hoặc hai `pub from` trùng tên đích) ⇒ **`VS0302`**.
5. **Tài liệu & LSP**: `vis doc --public-only` hiển thị đủ mục `pub from` và sub-namespace `pub use`; LSP hoàn thành được `web.` và `web.router.`.

### 6.3 Test đỏ-trước bắt buộc cho `ST-872b`

- `use std/math`, `use pkg/foo`, `use ./lib/a`, `use ../lib/b`, `from std/math use sin`, `use pkg/web: router, auth` chạy parity interp ≡ VM (cả `.vis` và `.vish`); `use std.math` / `use pkg.foo` ⇒ **`VS0201`** gợi ý `/`.
- Facade 1 & 2 tầng (`pub use ./sub as s`, `pub from ./sub use Foo, bar`, chuỗi `a.b.c.fn()` + `a.b.Type` + `dyn a.b.Trait`); không truyền bắc cầu khi bỏ `pub`; `pub from` mục `private` hoặc `pub(test)` ⇒ **`VS0301`**; `pub(test) use` ⇒ **`VS0201`**; trùng tên facade ⇒ **`VS0302`**.
- `vis fmt` idempotent cho `pub use` / `pub from` & đường dẫn `/`; `vis doc --public-only --format json` có re-export; LSP completion `alias.sub.`; toàn bộ `gate --fast`, `doc-examples`, `examples-smoke`, `vis-targets --wasm`, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) XANH 100%.
