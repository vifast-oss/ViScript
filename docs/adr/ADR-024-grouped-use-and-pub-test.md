<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-024 — Hệ thống Module v2: cô lập `mod_id`, không gian tên mặc định, bí danh `as`, nhập chọn lọc `from ... use`, đường dẫn `../` và tầm nhìn `pub(test)`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — khởi tạo tại `VD-892`, hiệu chỉnh cú pháp `,`/`:` tại `VD-893`, và được thiết kế lại theo hướng cắt sạch, không duy trì tương thích ngược tại `VD-894` (Agent 0, 2026-12-15); thi công theo các mốc **`ST-868` → `ST-868b` → `ST-869`** |
| **Căn cứ kỹ thuật** | Các lệch mô hình và lỗi rò rỉ/đụng tên được ghi nhận tại `crates/vis-types/src/lower/co_so.rs:78-87, 740-813`, `kieu.rs:295-324`, `expr/ong.rs:79-124`, `crates/vis-loader/src/modules/{nap.rs,duong_dan.rs}`, `crates/vis-bytecode/src/codegen.rs:291-334`, `crates/vis-cli/src/vistest/ca.rs:52-90` |
| **Phạm vi tác động** | **0** API-STD mới (`420/27`); **0** mã lỗi mới (`API-CODES = 57`); **0** phụ thuộc Cargo mới; **0** `unsafe`; giữ nguyên `VBC1 VERSION = 2`, `Value = 32B` |

---

## 1. Tóm tắt

Quyết định này chuẩn hóa Hệ thống Module v2 cho ViScript theo hướng cô lập mô-đun thực chất và ngữ nghĩa nhập khẩu tường minh. Mọi câu lệnh `use` đều ràng buộc đúng một không gian tên cục bộ (namespace) cho mọi nguồn (`std.*`, `./*`, `../*`, `pkg.*`), thay vì đổ ngầm ký hiệu vào phạm vi tệp. Quyết định đồng thời bổ sung bí danh `as`, nhập chọn lọc có kiểm soát bằng `from ... use ...`, nhóm đường dẫn bằng dấu `:`/khối thụt lề (không dùng `{}` và không dùng wildcard `*`), hỗ trợ đường dẫn cha `../` với kiểm soát biên an toàn, cô lập danh tính mô-đun (`mod_id`) xuyên toàn bộ pipeline (`vis-types`, `vis-bytecode`, `vis-interp`), sửa cơ chế `vis test` để giữ ngữ cảnh tệp gốc, và giới thiệu tầm nhìn `pub(test)`.

Bổ sung tại `VD-896` (`ST-872b`, Module v2.1) thống nhất dấu phân tách đường dẫn mô-đun là `/` cho mọi nguồn và cho phép tái xuất (facade re-export) có kiểm soát bằng `pub use` / `pub from ... use`. Toàn bộ thay đổi được thực hiện theo chiến lược cắt sạch, không duy trì lớp tương thích ngược với mô hình cũ.

## 2. Bối cảnh

Trước khi có quyết định này, mô hình mô-đun của ViScript bộc lộ năm khuyết tật có hệ quả trực tiếp đến tính nhất quán ngữ nghĩa, khả năng cô lập, khả năng mở rộng và độ an toàn của công cụ.

### 2.1. Bất nhất mô hình gọi

`use std.math` yêu cầu gọi qua namespace như `math.sin(x)` (không cho gọi trần `sin`), trong khi `use ./math` lại đổ các ký hiệu `pub` vào phạm vi tệp để gọi trần `abc()` và không cung cấp cách gọi chuẩn `math.abc()` ở cấp giá trị/kiểu. Sự bất nhất này làm suy yếu khả năng suy luận tĩnh và gây nhiễu cho người học ngôn ngữ.

### 2.2. Mất cô lập phạm vi giữa các mô-đun

Tại tầng hạ thấp (`crates/vis-types/src/lower/co_so.rs:78-87, 740-751`), mọi tệp được hạ vào cùng `frame = 0` của một bảng `Symbols` dùng chung, còn `declare()` kiểm tra `in_frame(frame, name)` mà không lọc theo `mod_of`. Hệ quả là hai mô-đun khác nhau (ví dụ `a.vis` và `b.vis`) không thể cùng định nghĩa hàm riêng tư `fn helper()` hoặc cùng có `pub fn parse()` / `type Config` / `enum Status` mà không phát sinh lỗi `VS0302` (`"khai báo trùng"`).

Tại tầng thực thi, `codegen.rs:298-327` lập chỉ mục `g.fmap_ten` và `g.fparams` theo tên trần `fname` và sinh khóa `dyn` dạng `{Type}::{method}` không phân biệt mô-đun, làm phát sinh nguy cơ ghi đè/nhầm liên kết khi trùng tên.

### 2.3. Thiếu cơ chế kiểm soát tên và nhập có chọn lọc

Mô hình cũ thiếu bí danh `as`, thiếu nhập chọn lọc `from ... use ...`, và thiếu cú pháp nhóm đường dẫn gọn nhưng tường minh. Điều này gây đụng tên khi dùng hai thư viện cùng hàm `parse()` hoặc hai mô-đun cùng tên cuối (`./v1/math` và `./v2/math`), đồng thời buộc lặp nhiều dòng `use` (ví dụ `web/server/*.vis`).

### 2.4. Không hỗ trợ `use ../` cho kịch bản thư mục kiểm thử ngoài

Lexer đã nhận diện `..` thành một token `Punct("..")` (`SPEC-lex.md` §5), nhưng `dotted_path` (`khai_bao.rs:153-165`) chỉ nhận `.` đơn và `duong_dan.rs:104-118` chỉ rút `rel` theo `file_name()` khi ra khỏi `main_dir`. Vì vậy, mô hình cũ không hỗ trợ an toàn và nhất quán cho đường dẫn cha.

### 2.5. `vis test` làm mất ngữ cảnh gốc và thiếu tầm nhìn trung gian

`vistest/ca.rs:52-90` ghi bản sửa ra `/tmp/vis-test-<rand>/t.vis`, làm gãy `use ./sibling` và `vis.lock`, đồng thời gây xung đột với `fn main()`. Ngoài ra, hệ thống thiếu tầm nhìn trung gian để kiểm thử hàm nội bộ mà không phải phơi bày `pub` ra tài liệu/LSP hoặc người dùng bên ngoài.

### 2.6. Cơ sở ra quyết định cắt sạch

Do ViScript chưa phát hành chính thức cho cộng đồng rộng và chủ dự án phê duyệt hướng đi không giữ di sản cũ, `VD-894` chốt phương án cắt sạch thay vì vá chắp tương thích, nhằm loại bỏ đồng thời các nguyên nhân gốc của năm khuyết tật nêu trên.

## 3. Quyết định

### 3.1. Nguyên tắc thống nhất: namespace mặc định cho mọi nguồn nhập

Mọi câu lệnh `use` — bất kể nguồn là `std.*`, `./*`, `../*` hay `pkg.*` — đều ràng buộc đúng một tên namespace cục bộ. Tên mặc định là đoạn cuối của đường dẫn sau khi bỏ hậu tố `.vis`/`.vish`; nếu có `as`, tên namespace là định danh sau `as`.

```python
use std.math                        # ràng buộc `math` -> math.sin(x), math.PI
use ./math                          # ràng buộc `math` -> math.abc(), math.Vector, math.MAX
use ./lib/db                        # ràng buộc `db`   -> db.connect(), db.Conn
use ../lib/auth as a                # ràng buộc `a`    -> a.verify(), a.Token
use pkg.web.router                  # ràng buộc `router` -> router.Router
```

Các quy tắc ngữ nghĩa bắt buộc:

- Không đổ ngầm ký hiệu vào phạm vi toàn tệp. `use ./math` không cho phép gọi trần `abc()`; lời gọi phải viết tường minh dưới dạng `math.abc()`.
- Mọi thực thể có thể truy cập thông qua `ns.Item`, bao gồm:
  - giá trị/hàm/`cmd`/hằng: `math.abc(1)`, `math.PI`;
  - kiểu record/newtype/alias (trong chú thích kiểu, generic, khởi tạo, pattern): `let p: shapes.Point = shapes.Point(x: 1, y: 2)`, `match p: shapes.Point(x, y): ...`;
  - enum và biến thể: `let s: shapes.Shape = shapes.Shape.Circle(r: 2.0)`, `match s: shapes.Shape.Circle(r): ...`;
  - trait (trong `impl`, ràng buộc generic và `dyn`): `impl shapes.Area for MyRect:`, `fn f[T: shapes.Area](x: T) -> dyn shapes.Area:`.
- `as` là định danh theo ngữ cảnh (không thuộc danh sách từ khóa cố định). Khi viết `use ./math as m`, chỉ ràng buộc `m`; `math` không bị chiếm tên và có thể được dùng làm định danh cục bộ khác (không phát cảnh báo `VS0211` do bí danh đó).
- Trùng tên namespace đích trong cùng tệp (ví dụ `use ./v1/math, ./v2/math` hoặc `use std.http, ./http`) phát `VS0703` tại mục sau, kèm gợi ý dùng `as`.
- Hai câu lệnh `use` trỏ tới cùng một tệp/mô-đun bằng `use` (ví dụ `use ./math` và `use ./math as m`) phát `VS0703`. Ngược lại, kết hợp `use ./math` với `from ./math use PI` trong cùng tệp là hợp lệ (nạp đồ thị một lần, vừa dùng được `math.*` vừa dùng trần `PI`).

### 3.2. Cú pháp nhóm nhập `use` và các ràng buộc cú pháp

Quyết định chuẩn hóa cú pháp nhập nhiều mục bằng danh sách phẳng hoặc nhóm theo tiền tố `:` (không dùng `{}`), đồng thời cấm wildcard `*`.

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

Ba dạng hợp lệ (áp dụng cho cả `.vis` và vùng khai báo đầu tệp `.vish`):

```python
# 1) Danh sách phẳng trộn gốc:
use std.fs, std.str as s, ./math, ../lib/auth as a

# 2) Nhóm tiền tố 1 dòng với `:` (kể cả `as`):
use std: bytes, crypto as c, env, fs, http, io
use ./lib: db as database, i18n, headers, util
use ../lib: auth, cfg

# 3) Khối thụt lề INDENT/DEDENT (cho phép dấu `,` cuối dòng & chú thích):
use std:
    bytes, crypto as c, env
    fs, http, io
use ./lib:
    db as database, i18n
    headers, util
```

Ràng buộc bắt buộc (`VS0201` kèm gợi ý khi phù hợp):

- Cấm trộn `:` sau `,` (ví dụ `use ./a, std: fs`).
- Cấm mục con bắt đầu bằng `.`/`/` trong nhóm (ví dụ `use std: ./util` hoặc `use ./a: ../b`).
- Cấm hậu tố `.vis`/`.vish` ở `prefix`.
- Cấm rỗng sau `:` (`use std:`).
- Cấm dấu `,` thừa cuối dòng ở dạng 1 dòng.
- Cấm `{}` ở `use` và `from` (ví dụ `use std.{a, b}` hoặc `from m use {a, b}`); thông điệp phải gợi ý bỏ `{}` và dùng `:` / `,`.
- Cấm wildcard `*` (`use std.*`, `use ./lib/*`, `from ./m use *`) để tránh chiếm tên cục bộ phổ biến trong 27 `std_mods` (`url`, `path`, `log`, `hash`, `env`, `map`, `list`, `args`, `str`, `io`, `json`...), tránh cảnh báo `VS0211` không cần thiết, tránh kéo ngầm `SqlValue`/`RowSet` từ `std.sqlite`, và bảo toàn tính minh bạch phụ thuộc cũng như chất lượng gợi ý của LSP. (Chế độ lệnh `.vish` giữ quy ước tự bật `std.*`.)
- Cấm `pub use` / `pub from` trong Pha 4A: nếu viết `pub` trước `use` hoặc `from ... use` thì báo `VS0201` với thông điệp `"chưa hỗ trợ re-export \`pub use\`"` để không làm lộ đồ thị phụ thuộc gián tiếp. (Quy tắc này được mở rộng có kiểm soát ở mục 3.8/VD-896.)

### 3.3. Nhập chọn lọc gọi trần bằng `from ... use ...`

Khi cần gọi trực tiếp (`sin(x)`, `abc()`, `Circle(...)`, `Area`) nhưng vẫn bảo đảm kiểm soát tĩnh, ngôn ngữ hỗ trợ cú pháp `from ... use ...`.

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

Ngữ nghĩa và ràng buộc:

- `from` là định danh theo ngữ cảnh (không đưa vào `KEYWORDS`): tại đầu câu lệnh/item cấp tệp, parser lookahead qua `mod_path`; chỉ khi token kế là từ khóa `use` mới hạ thành `NodeKind::FromUseDecl`. Do đó `let from = 1`, `fn from():`, `from(x)` vẫn hợp lệ; còn `from x import y` phát gợi ý dùng `from x use y`.
- Phạm vi thực thể áp dụng cho mọi thực thể visible (`pub` hoặc `pub(test)` khi được phép): `fn`, `async fn`, `cmd`, `const`, `type` (bao gồm tên kiểu, constructor `Point(...)`, pattern `Point(x)`), `enum` (đưa tên `Shape` vào tầm nhìn để viết `Shape.Circle(...)` và match), `trait` (cho `impl Area for ...`, `[T: Area]`, `dyn Area`). Không truyền bắc cầu sang tệp khác.
- Chống đụng tên:
  - đưa tên đã tồn tại ở cấp tệp hiện tại hoặc trùng từ hai `from` khác nhau (`from ./a use parse` + `from ./b use parse`) => `VS0302`, có chỉ rõ cả hai vị trí và gợi ý dùng `as` hoặc gọi qua namespace (`a.parse()` / `b.parse()`);
  - trùng trong cùng câu `from` (`from ./a use f, f`) => `VS0703`;
  - mục không tồn tại hoặc không visible trong mô-đun đích (`private`, hoặc `pub(test)` ở ngoài ngữ cảnh test) => `VS0301` gắn đúng span mục lỗi.
- `from` với `std.*`: `from std.math use sin as s` hạ thẳng tới builtin module `std.math::sin` (qua `ong.rs`/`co_so.rs`); `from std.sqlite use SqlValue, RowSet, open` bật quyền thấy kiểu `SqlValue`/`RowSet` tương ứng trong tệp đó.

### 3.4. Đường dẫn cha `../` và kiểm soát biên an toàn

Quyết định mở rộng phân giải đường dẫn mô-đun để hỗ trợ `../` một cách an toàn:

- Mở rộng `dotted_path()` (`khai_bao.rs:153`) để nhận chuỗi tiền tố `..` (`Kind::Punct("..")`, đã có từ `SPEC-lex.md` §5) kèm `/`: `../util`, `../../shared/cfg`, `../lib/auth.vis`.
- Trong `duong_dan.rs`:
  - xác định biên gốc dự án `goc_du_an` (thư mục chứa `vis.lock` hoặc `.git`; fallback `main_dir` nếu chạy tệp rời hoặc khi hợp lệ trong cây chung); khi có `.git`/`vis.lock` luôn kiểm `canonicalize()` nằm trong `goc_du_an`;
  - chặn thoát khỏi `$HOME`/gốc hoặc thoát biên qua symlink bằng `VS0701`;
  - sửa `ung_vien()` để chỉ bỏ qua hậu tố khi cuối cùng là `.vis` hoặc `.vish` (tránh tên thư mục có dấu chấm như `./v1.2/util` bị hiểu nhầm đã có extension);
  - sửa `rel_cua()` khi tệp nằm ngoài/trên `main_dir` (ví dụ `main_dir = project/tests`, nhập `../a/auth.vis` và `../b/auth.vis`) bằng cách tính đường dẫn tương đối theo `goc_du_an` (hoặc `diff` với `..`) để không bao giờ trùng `rel` `"auth.vis"`.

### 3.5. Cô lập `mod_id` xuyên toàn pipeline

#### 3.5.1. Tầng hạ thấp (`vis-types`)

- `Lowerer::declare` (`co_so.rs:740-751`) kiểm tra trùng `VS0302` chỉ trong cùng `self.opts.mod_id` (và prelude/builtin khi cần, hoặc đụng tên `from ... use` của chính tệp đó). Nhờ đó `a.vis` và `b.vis` có thể tự do dùng cùng tên hàm/kiểu/hằng nội bộ (ví dụ hai hàm `fn helper()`, hai `pub fn parse()`, hai `type Config`, hai `enum Status`).
- Mở rộng bảo vệ shadowing namespace (`VS0211`) từ chỉ `std_mods` sang mọi bí danh namespace đã `use` trong tệp (`use ./math` => `let math = 1` cảnh báo `VS0211`).
- Gọi trực tiếp `math()` hoặc dùng `math` như giá trị rời (không phải `math.item`) phát `VS0301` với thông điệp nêu rõ `"\`math\` là namespace module — dùng \`math.<tên>\`"`.
- `LowerOptions` được nâng cấp thành bảng ánh xạ namespace tường minh: `ns_imports: Vec<(String, ModImport)>` ánh xạ `alias -> { mod_id | std_mod, is_pkg }` và `from_imports: Vec<FromBinding>` ánh xạ `local_name -> { target_mod | std_mod, orig_name, item_kind }`.
- `kieu.rs`, `expr.rs`, `pat.rs`, `trait_impl/` phân giải `ns.Type`, `ns.Type[T]`, `dyn ns.Trait`, `ns.Enum.Variant`, và `ns.Record(...)` nhất quán qua `ns_imports`.
- Bảo toàn `Span` từng mục con của `use` / `from` trong CST và `HItem::Use` để `VS0701`/`VS0702`/`VS0703`/`VS0705`/`VS0301` gắn đúng phần tử lỗi; hỗ trợ đầy đủ vùng khai báo đầu tệp `.vish` (`cmd/file.rs`, `co_so::ha_tien_to_khai`).

#### 3.5.2. Tầng thực thi (`vis-bytecode` + `vis-interp`)

- `vis-bytecode/src/codegen.rs`: không dựa vào `g.fmap_ten` / `g.fparams` (theo tên hàm trần) cho gọi hàm hay tham số mặc định/đặt tên; thay vào đó dùng `f.sym` (`g.fmap`) và `idx` (`g.fparams_by_fi`).
- Tách hàm `main` khởi chạy chỉ lấy `fn main` của module gốc (`mod_id == 0`), không bị `fn main` ở tệp phụ ghi đè.
- Phân biệt khóa `impl`/`dyn_methods` cho các kiểu trùng tên ở module khác nhau bằng tiền tố nội bộ theo `RecId`/`EnumId` (vẫn giữ tên hiển thị sạch khi in `Show`).
- `vis-interp`: rà soát bảng hàm/global/closure/`impl`/`dyn` để gọi hàm và `impl` phân biệt theo `sym`/`RecId`/`EnumId` thay vì tên chuỗi trần, bảo đảm tương đương hành vi `vis run` ≡ `vis run --vm` 100% khi nhiều module cùng định nghĩa `fn helper()`, `type Config`, `impl Show for Config`.

### 3.6. Đồng bộ công cụ và di chuyển mã nguồn (`ST-868b`, cắt sạch)

Sau khi lõi `ST-868` đạt trạng thái xanh, công cụ và mã nguồn hiện hữu được chuyển sạch sang Module System v2, không duy trì chế độ tương thích kép.

1. **Công cụ đọc từ CST thay vì quét chuỗi văn bản**:
   - `crates/vis-fmt`: định dạng idempotent cho 3 dạng `use` (`,`, `:`, khối `INDENT` + chú thích + `as`) và `from ... use` (1 dòng và khối `INDENT` + `as`).
   - `crates/vis-cli/src/cli/doc.rs` (`trich_uses`): đọc trực tiếp từ CST `UseDecl`/`FromUseDecl` (thay thế tách chuỗi `"./"` theo dòng), giữ `vis doc --format json` đủ và chuẩn.
   - `crates/vis-lsp/src/analysis/module.rs` & `code_action.rs`: hiểu đủ `use` nhóm, `as`, `from ... use`, `../`; gợi ý thành viên sau `alias.` và kiểm `std_mods` thật trong `quickfix_use_std`.
   - `crates/vis-cli/src/cli/new.rs`: cập nhật mẫu dự án mới sinh bằng `use ./lib` + `lib.hello()` (hoặc `from ./lib use ...`).

2. **Di chuyển sạch mã nguồn, kiểm thử và tài liệu**:
   - Chuyển toàn bộ mã `.vis`/`.vish` hiện có dùng `use ./` theo gọi trần cũ (`web/server/**/*.vis` — đồng thời gom gọn các khối `use`, `test/modules/**`, `test/sem/**`, `test/conformance/**`, `crates/vis-cli/tests/cli_it/modules.rs`, test nội bộ `bundle.rs`, `examples/`).
   - Cập nhật [`docs/SPEC.md`](../SPEC.md) §3.1/§8.1 và các hướng dẫn liên quan để `./vis-dev check` (gồm `doc-examples` & `examples-smoke`) chạy xanh 100%.
   - Kiểm chứng bằng `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`).

### 3.7. Sửa `vis test` và bổ sung tầm nhìn `pub(test)` (`ST-869`)

#### 3.7.1. Giữ ngữ cảnh tệp gốc khi chạy `vis test`

Thay vì sửa chuỗi và ghi ra `/tmp/vis-test-<rand>/t.vis` (làm gãy `use ./sibling`, `use ../` và `vis.lock`), cơ chế `vis test` phải chạy `test fn` trên chính đường dẫn tệp nguồn `p` thật (ví dụ qua đường dẫn/cờ nội bộ `--test-entry <tên>` hoặc API nạp giữ gốc `p` thay vì chép ra `/tmp`).

Khi tệp vừa có `fn main()` vừa có `test fn`, cơ chế chạy test phải bỏ qua `fn main()` sẵn có mà không phát trùng `VS0302`. Yêu cầu bắt buộc: `test fn` trong module con như `web/server/lib/content.vis` (có `use ./i18n`, `use ../...`, `pkg.*`) chạy xanh trên cả `--vm` lẫn `--interp`.

#### 3.7.2. Tầm nhìn `pub(test)`

1. **Cú pháp**: cho phép modifier `pub(test)` trước `fn`, `cmd`, `type`, `enum`, `trait`, `const`.
   ```python
   pub(test) fn chuan_hoa_noi_bo(s: str) -> str:
       ...
   pub(test) const MAX_RETRY: int = 3
   ```
   Trong vòng modifier của `item()` (`khai_bao.rs:76`): sau `pub`, nếu token kế là `(` thì đọc ident `test` + `)` (`test` là định danh theo ngữ cảnh). Nội dung khác trong `pub(...)` => `VS0201` (`"chỉ hỗ trợ \`pub\` hoặc \`pub(test)\`"`).

2. **Biểu diễn**: nâng `Symbols.pub_of` lên `Visibility { Private, Public, TestOnly }` (cung cấp helper `is_pub()` / `visibility_of()`), bổ sung vào `LowerOptions`: `cho_pub_test: bool` (mặc định `false`; bật khi chạy dưới `vis test`) và đánh dấu `from_pkg: bool` cho từng module nhập.

3. **Quy tắc truy cập tĩnh** (áp dụng đồng nhất cho cả `ns.item` và `from m use item`):
   - **Cùng module (`m == mod_id`)**: luôn thấy `Private`, `Public`, `TestOnly`.
   - **Từ gói ngoài (`use pkg.*` / `from pkg.* use`)**: chỉ thấy `Public`; `pub(test)` bị ẩn vĩnh viễn ngay cả khi chạy `vis test`.
   - **Từ module cục bộ (`use ./`, `use ../`, `from ./... use`)**:
     - `Public`: luôn thấy.
     - `TestOnly`: chỉ thấy khi đang hạ thân `FnKind::Test` (`test fn`) hoặc `cho_pub_test == true`. Mọi ngữ cảnh sản phẩm (`fn`, `cmd`, `main`, `impl`, top-level `vis run`/`vis check`) gọi `ns.item` hoặc viết `from ... use item` tới mục `pub(test)` => `VS0301` nêu rõ `pub(test)` chỉ dành cho test cục bộ.

4. **Công cụ**: `vis doc --public-only` ẩn `pub(test)`; `vis lsp` chỉ gợi ý `pub(test)` từ module khác khi con trỏ ở trong `test fn` (hoặc tệp test cục bộ), và ẩn khỏi autocomplete sản phẩm.

### 3.8. Bổ sung `VD-896` (`ST-872b`, Module v2.1): thống nhất `/` và tái xuất có kiểm soát

Sau khi `ST-868..872` (`R175`/`VD-895`) hoàn tất, quyết định bổ sung hai mảnh ghép công thái học cuối cùng theo hướng 0-legacy.

#### 3.8.1. Thống nhất dấu `/` cho mọi đường dẫn module

Một quy tắc duy nhất được áp dụng toàn ngôn ngữ: **`/` = đi vào cây đường dẫn module**, **`.` = truy cập thành viên trong code** (`fs.read()`, `router.Router`, `db.connect()`, `Shape.Circle`). Nguồn phân giải nằm ở tiền tố gốc, không nằm ở dấu `.`.

```python
use std/fs, std/str as s, pkg/web, pkg/web/router, ./lib/db, ../lib/auth
use std: bytes, crypto as c, fs, http, io
use pkg/web: router, auth
use ./lib: db as database, i18n, util
from std/math use sin, cos
from pkg/web/router use Router
```

Quy tắc và hệ quả:

- Cú pháp cũ dùng `.` (`use std.fs`, `use pkg.web.router`, `from std.math use sin`) bị từ chối bằng `VS0201` kèm gợi ý rõ: `"dùng dấu \`/\`: \`use std/fs\`"`.
- Thư mục nội bộ trùng tên `pkg` hoặc `std` vẫn phân biệt tuyệt đối bằng `use ./pkg/helper` / `use ./std/x`.
- Đồng bộ sạch 0-legacy toàn bộ repo (`vis fmt`, `vis doc`, `vis lsp` quickfix sinh `use std/<mod>`, `vis new`, `web/server/**`, `test/**`, `docs/SPEC.md`, `doc-examples`, `examples/`, `bin/vis-wasm-suite`).

#### 3.8.2. Tái xuất mặt tiền thư viện (facade re-export): `pub use` và `pub from ... use`

Cho phép tác giả thư viện/gói gom API công khai tại điểm vào (`src/lib.vis`) và che giấu cấu trúc tệp nội bộ.

```python
# Trong gói `web` (src/lib.vis):
pub use ./router                       # lộ sub-namespace `web.router` (chỉ gồm mục `pub` của router)
pub use ./middleware as mw             # lộ sub-namespace `web.mw`
pub from ./router use Router, get, post
pub from ./http use Request, Response, Status as HttpStatus
```

Người dùng gói có thể viết `use pkg/web` rồi gọi `web.Router()`, `web.get(...)`, `web.mw.cors(...)`, `web.HttpStatus.Ok` (hỗ trợ chuỗi namespace lồng cấp `a.b.c.Item`, `a.b.Type`, `a.b.Enum.Var`, `dyn a.b.Trait`).

Ràng buộc an toàn:

1. `use` / `from` thường (không `pub`) không bao giờ truyền bắc cầu.
2. `pub use` / `pub from ... use` chỉ re-export mục `pub`: thử `pub from ./noi_bo use ham_rieng` (`private`) hoặc mục `pub(test)` => `VS0301`; `pub use ./sub` chỉ lộ các mục `pub` (và re-export `pub`) của `./sub`, tuyệt đối không lộ `private` hay `pub(test)`.
3. Cấm `pub(test) use` / `pub(test) from` (`VS0201`).
4. Chống trùng mặt tiền: khai `pub fn f()` cùng `pub from ./a use f` (hoặc hai `pub from` trùng tên đích) => `VS0302`.
5. Tài liệu và LSP: `vis doc --public-only` hiển thị đủ mục `pub from` và sub-namespace `pub use`; LSP hoàn thành được `web.` và `web.router.`.

## 4. Lý do và phương án thay thế

### 4.1. Lựa chọn namespace mặc định thay vì nhập ngầm vào phạm vi tệp

**Phương án được chọn**: mọi `use` tạo một namespace cục bộ tường minh.

**Lý do**: phương án này loại bỏ bất nhất giữa `std.*` và `./*`, bảo đảm người đọc nhận biết nguồn gốc ký hiệu tại điểm gọi, giảm đụng tên ngầm, và tạo cơ sở thống nhất cho hàm, hằng, kiểu, enum, trait, pattern.

**Phương án thay thế bị loại bỏ**: tiếp tục cho `use ./...` đổ ký hiệu `pub` vào phạm vi tệp. Phương án này ngắn hơn tại điểm gọi nhưng làm mờ ranh giới mô-đun, cản trở phân tích tĩnh, và là nguyên nhân trực tiếp của khuyết tật 2.1.

### 4.2. Cắt sạch thay vì tương thích ngược

**Phương án được chọn**: cắt sạch theo `VD-894`.

**Lý do**: ngôn ngữ chưa phát hành chính thức cho cộng đồng rộng và chủ dự án đã phê duyệt không giữ di sản cũ. Cắt sạch cho phép loại bỏ đồng thời nhiều khuyết tật gốc ở parser, lowerer, codegen/interp, loader và tooling mà không phải duy trì hai ngữ nghĩa song song.

**Phương án thay thế bị loại bỏ**: vá tương thích kép (vừa hỗ trợ gọi trần cũ vừa hỗ trợ namespace mới). Phương án này làm tăng độ phức tạp kiểm thử, làm mơ hồ thông điệp lỗi và giữ lại rủi ro đụng tên.

### 4.3. `from ... use ...` thay vì wildcard

**Phương án được chọn**: nhập chọn lọc tường minh bằng `from ... use ...`, có hỗ trợ `as` từng mục.

**Lý do**: cho phép gọi trần khi thật sự cần nhưng vẫn giữ kiểm soát tĩnh 100% đối với danh sách ký hiệu được đưa vào tầm nhìn; đồng thời cung cấp cơ chế xử lý đụng tên (`VS0302`/`VS0703`) và gợi ý sửa.

**Phương án thay thế bị loại bỏ**: wildcard `*` (ví dụ `use std.*`, `from ./m use *`). Phương án này bị loại vì có thể chiếm tên cục bộ phổ biến của 27 `std_mods` (`url`, `path`, `log`, `hash`, `env`, `map`, `list`, `args`, `str`, `io`, `json`...), gây cảnh báo `VS0211`, kéo ngầm kiểu như `SqlValue`/`RowSet` từ `std.sqlite`, làm giảm tính minh bạch phụ thuộc và giảm chất lượng LSP autocomplete.

### 4.4. Cú pháp nhóm bằng `:`/thụt lề thay vì `{}`

**Phương án được chọn**: dùng `:` và khối thụt lề theo phong cách ViScript, cùng danh sách phẳng bằng `,`.

**Lý do**: phù hợp với cú pháp dựa trên thụt lề của ViScript, giảm ký tự ngoặc, vẫn hỗ trợ gom nhóm rõ ràng và cho phép chú thích trong khối.

**Phương án thay thế bị loại bỏ**: cú pháp `{}` kiểu ngôn ngữ dấu ngoặc. Phương án này bị từ chối để giữ nhất quán cú pháp và tránh hai cơ chế nhóm song song.

### 4.5. Cô lập theo `mod_id` thay vì bảng ký hiệu dùng chung theo tên

**Phương án được chọn**: cô lập khai báo theo `mod_id` trong lowerer và phân giải thực thi theo `sym`/`RecId`/`EnumId`.

**Lý do**: đây là điều kiện cần để hai mô-đun cùng tên nội bộ không xung đột, và để `vis run` tương đương `vis run --vm` khi có trùng tên giữa các mô-đun.

**Phương án thay thế bị loại bỏ**: tiếp tục dùng bảng dùng chung và vá bằng quy ước đổi tên. Phương án này dễ rò rỉ, khó bao phủ hết các đường gọi (`impl`, `dyn`, closure, global, constructor/pattern) và không giải quyết nguyên nhân gốc.

### 4.6. `pub(test)` thay vì phơi bày `pub` hoặc chỉ dùng cơ chế tệp tạm

**Phương án được chọn**: thêm tầm nhìn `pub(test)` với quy tắc truy cập tĩnh rõ ràng.

**Lý do**: cho phép kiểm thử hàm/kiểu/hằng nội bộ ở mức mô-đun cục bộ mà không làm lộ API ra tài liệu, LSP sản phẩm, hoặc gói bên ngoài.

**Phương án thay thế bị loại bỏ**: (i) nâng mọi thứ cần test lên `pub`, làm bẩn mặt API; (ii) tiếp tục chép mã sang `/tmp` như cũ, làm gãy ngữ cảnh nhập khẩu và cấu hình dự án.

### 4.7. Tái xuất có kiểm soát (`VD-896`) thay vì truyền bắc cầu ngầm

**Phương án được chọn**: cho phép `pub use` / `pub from ... use` nhưng chỉ re-export mục `pub`, không truyền bắc cầu đối với `use`/`from` thường.

**Lý do**: cung cấp facade rõ ràng cho tác giả thư viện trong khi vẫn giữ tính minh bạch phụ thuộc và ngăn rò rỉ `private`/`pub(test)`.

**Phương án thay thế bị loại bỏ**: tự động truyền bắc cầu mọi import hoặc cho phép re-export cả mục không công khai; cả hai đều làm suy yếu biên đóng gói.

## 5. Hệ quả

### 5.1. Hệ quả tích cực

- Thống nhất ngữ nghĩa nhập khẩu và truy cập thành viên cho mọi nguồn mô-đun.
- Loại bỏ xung đột tên giả giữa các mô-đun do dùng chung bảng ký hiệu/tên trần.
- Tăng tính minh bạch phụ thuộc, cải thiện khả năng phân tích tĩnh, chất lượng LSP và độ ổn định của thông điệp lỗi (`VS0201`, `VS0301`, `VS0302`, `VS0701`, `VS0703`, `VS0211` theo ngữ cảnh được mô tả).
- Cho phép kiểm thử cục bộ có kiểm soát thông qua `pub(test)` mà không làm rò rỉ API công khai.
- Cho phép thiết kế mặt tiền gói sạch (`facade`) ở Module v2.1 mà vẫn giữ ranh giới truy cập.

### 5.2. Hệ quả kỹ thuật và chi phí di chuyển

- Đây là thay đổi cắt sạch: mã `.vis`/`.vish`, kiểm thử, ví dụ, tài liệu và công cụ liên quan đến `use`/`from` phải được di chuyển sang cú pháp và ngữ nghĩa mới.
- Parser, CST, lowerer, codegen, interp, loader, formatter, doc, LSP, CLI `new`, và cơ chế `vis test` đều phải được cập nhật đồng bộ.
- Cần mở rộng biểu diễn visibility và các đường phân giải kiểu/giá trị/pattern/trait để hỗ trợ `pub(test)` và (ở v2.1) chuỗi namespace lồng cấp khi re-export.

### 5.3. Rủi ro và biện pháp kiểm soát

- **Rủi ro hồi quy ngữ nghĩa liên mô-đun**: được kiểm soát bằng yêu cầu parity `vis run` ≡ `vis run --vm` và các ca kiểm thử trùng tên.
- **Rủi ro rò rỉ biên truy cập**: được kiểm soát bằng quy tắc tĩnh cho `pub(test)`, cấm truyền bắc cầu ngầm, và ràng buộc `pub use`/`pub from` chỉ với mục `pub`.
- **Rủi ro thoát biên đường dẫn**: được kiểm soát bằng chuẩn hóa `goc_du_an`, `canonicalize()`, và chặn symlink/đường dẫn thoát biên bằng `VS0701`.
- **Rủi ro lệch công cụ so với cú pháp mới**: được kiểm soát bằng việc buộc công cụ đọc từ CST và bằng bộ kiểm nghiệm/idempotency cho `fmt`, `doc`, `LSP`, `new`.

### 5.4. Điều kiện nghiệm thu (theo quyết định gốc)

1. **`ST-868` (Core Module v2)**:
   - Namespace mặc định thống nhất: `use ./math` => `math.abc()`, `math.Vector(...)`, `math.Enum.Var`, `dyn math.Area`; gọi trần `abc()` khi chưa `from ./math use abc` => `VS0301`.
   - Cô lập thực sự: hai module cùng định nghĩa `fn helper()`, `pub fn parse()`, `type Config` (+ `impl Show for Config`), `enum Status`, `const LIMIT` chạy parity interp ≡ VM, không phát `VS0302`, và `Show` phân biệt đúng.
   - `as` và `from ... use`: hỗ trợ các dạng `use ./v1/math as m1, ./v2/math as m2`; `use std: fs as f, math`; khối thụt lề `use ./lib:\n    db as d, util`; `from ./math use abc as my_abc, Vector`; kết hợp `use ./math` + `from ./math use PI`; cả ở `.vis` lẫn `.vish`.
   - `../`: hỗ trợ `use ../lib/auth`, `from ../lib/auth use verify`; trường hợp âm tính `../../../../etc/passwd` hoặc symlink thoát gốc dự án => `VS0701`.
   - Âm tính cú pháp/tên: `use std.*`, `use ./m/*`, `from ./m use *`, `use std.{a, b}`, `from ./m use {a, b}`, `use std:`, `use std: ./u`, `use ./a, std: f`, `pub use ./a` => `VS0201`; trùng namespace `use ./v1/m, ./v2/m` / trùng `use ./m` + `use ./m as x` => `VS0703`; trùng `from ./a use x` + `from ./b use x` => `VS0302`; `from ./a use rieng_tu` => `VS0301`; shadowing `let m = 1` sau `use ./m` => `VS0211`.

2. **`ST-868b` (Tooling + di chuyển sạch toàn repo)**:
   - `vis fmt` idempotent cho đủ 3 dạng `use` + `from ... use` + `as` + chú thích; `vis doc --format json` trích đủ `uses`; LSP hoàn thành `alias.` và quickfix `std`; `vis new` sinh dự án chạy xanh `vis check`/`vis run`/`vis test`.
   - Toàn bộ `web/server/**`, `test/**`, `doc-examples`, `examples-smoke`, `gate --fast`, `vis-diff 100k lech=0` xanh 100%.

3. **`ST-869` (`vis test` + `pub(test)`)**:
   - Inline `test fn` trong module có `use ./sibling`, `use ../...`, `vis.lock` và trong tệp đã có `fn main()`: `vis test --vm` và `vis test --interp` PASS.
   - `pub(test)` qua `use ../lib/x` (`x.noi_bo()`) và `from ../lib/x use noi_bo` xanh trong `test fn` (`vis check` và `vis test`), bị `VS0301` trong mã sản phẩm và xuyên `use pkg.*`, và bị ẩn khỏi `vis doc --public-only`.

4. **`ST-872b` / `VD-896` (Module v2.1)**:
   - Đường dẫn `/` thống nhất cho `std/`, `pkg/`, `./`, `../` chạy parity interp ≡ VM (cả `.vis` và `.vish`); cú pháp dấu `.` cũ cho module path bị `VS0201` có gợi ý `/`.
   - Facade 1 và 2 tầng (`pub use ./sub as s`, `pub from ./sub use Foo, bar`, chuỗi `a.b.c.fn()` + `a.b.Type` + `dyn a.b.Trait`) hoạt động đúng; không truyền bắc cầu khi bỏ `pub`; `pub from` mục `private` hoặc `pub(test)` => `VS0301`; `pub(test) use` => `VS0201`; trùng tên facade => `VS0302`.
   - `vis fmt` idempotent cho `pub use` / `pub from` và đường dẫn `/`; `vis doc --public-only --format json` có re-export; LSP completion `alias.sub.`; toàn bộ `gate --fast`, `doc-examples`, `examples-smoke`, `vis-targets --wasm`, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) xanh 100%.

## 6. Trạng thái

Quyết định được **chấp nhận** (`ACCEPTED`).

- `VD-892`: khởi tạo quyết định.
- `VD-893`: hiệu chỉnh cú pháp nhóm `,`/`:`.
- `VD-894`: chốt thiết kế lại theo hướng cắt sạch, không giữ tương thích ngược (Agent 0, 2026-12-15).
- Thi công theo mốc: `ST-868` (lõi Module v2) → `ST-868b` (tooling và di chuyển sạch) → `ST-869` (`vis test` giữ ngữ cảnh gốc + `pub(test)`).
- Bổ sung Module v2.1 tại `VD-896` (`ST-872b`, sau `ST-868..872`, `R175`/`VD-895`): thống nhất đường dẫn `/` và cho phép `pub use` / `pub from ... use` theo ràng buộc an toàn đã nêu.

## 7. Tham chiếu

- Tài liệu quyết định gốc: `docs/adr/ADR-024-grouped-use-and-pub-test.md`.
- Đặc tả liên quan: [`docs/SPEC-lex.md`](../SPEC-lex.md) §5; [`docs/SPEC.md`](../SPEC.md) §3.1/§8.1.
- Mã nguồn và điểm căn cứ kỹ thuật:
  - `crates/vis-types/src/lower/co_so.rs:78-87, 740-813`
  - `crates/vis-types/src/lower/kieu.rs:295-324`
  - `crates/vis-types/src/lower/expr/ong.rs:79-124`
  - `crates/vis-loader/src/modules/{nap.rs,duong_dan.rs}`
  - `crates/vis-bytecode/src/codegen.rs:291-334`
  - `crates/vis-cli/src/vistest/ca.rs:52-90`
- Công cụ/chức năng bị ảnh hưởng bởi quyết định: `vis fmt`, `vis doc` (`--format json`, `--public-only`), `vis lsp`, `vis new`, `vis test` (`--vm`, `--interp`), `vis check`, `vis run`, `./vis-dev check`, `gate --fast`, `VIS_DIFF_N=100000 ./bin/vis-diff`, `bin/vis-wasm-suite`.
- Định danh lịch sử được giữ nguyên trong văn bản: `VD-892`, `VD-893`, `VD-894`, `VD-895`, `VD-896`, `ST-868`, `ST-868b`, `ST-869`, `ST-872`, `ST-872b`, `ST-873`, `R175`.
