<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Cheat sheet — ViScript ↔ Python ↔ Rust ↔ TS/JS

> **Tài liệu học nhanh cho ViScript `v0.12.0`** (bản công khai hiện hành `v0.12.0`, 2026-12-19; không thay thế đặc tả chuẩn tắc).
> Nguồn sự thật của ngôn ngữ: mã nguồn + `test/sem/**`, [`docs/SPEC-lex.md`](docs/SPEC-lex.md), [`docs/SPEC.md`](docs/SPEC.md) và [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md).
>
> **Doc-test tự động**: ✔ = đã kiểm chạy thật bởi [`crates/vis-cli/tests/cli_it/cheatsheet.rs`](crates/vis-cli/tests/cli_it/cheatsheet.rs) (module trong aggregator `cli_it`, **11 ca** tại `test/cheatsheet/*.vis`).

**Quy ước**

- ✔ = **đã chạy thật** đúng như ô ViScript trong lần kiểm chứng.
- ✖ = thiết kế có nhưng **chưa có tại `<commit>`**; cột ghi chú nêu cách thay thế.
- **[ĐÃ CÓ]** = chạy được ở HEAD hiện tại; **[ĐANG LÀM]** = đang hoàn thiện; **[DỰ KIẾN]** = thiết kế đã chốt, **chưa** có trong mã.
- Cột Python/Rust/TS chỉ để **so cho quen mắt**, không phải cú pháp ViScript.
- Bảng "Mức hiện thực VS2" ở cuối tài liệu thiết kế là nơi ghi chênh lệch thiết kế ↔ code.

> Bản thực hành 5 phút (4 chương trình chạy được): [`docs/xu-ly-cheat-sheet.md`](docs/vi/xu-ly-cheat-sheet.md).
>
> Hướng dẫn chuyển ngôn ngữ: [Python](docs/vi/xu-ly-tu-python.md) · [JavaScript/TypeScript](docs/vi/xu-ly-tu-javascript.md) · [Rust](docs/vi/xu-ly-tu-rust.md) · [Java](docs/vi/xu-ly-tu-java.md) · [Go](docs/vi/xu-ly-tu-go.md) · [C/C++](docs/vi/xu-ly-tu-c.md) · [Kotlin](docs/vi/xu-ly-tu-kotlin.md) · [C#](docs/vi/xu-ly-tu-csharp.md) · [Swift](docs/vi/xu-ly-tu-swift.md).

**Chạy thử**

```bash
vis run x.vis                    # chạy (không cần build; mặc định VM + cache)
vis run --interp x.vis           # engine thông dịch HIR (tham chiếu/debug)
vis run -e 'print("hi")'         # chạy mã inline, không cache
vis x.vis -- Minh                # tự định tuyến như `vis run x.vis -- Minh`
vis run x.vis -- Minh            # `--` là dấu phân cách: sau nó là args của chương trình
vis run --stdin --time < x.vis   # script từ stdin + thời gian chạy (stderr)
vis check x.vis                  # kiểm kiểu + cú pháp, in mã lỗi VSxxxx
vis check --stdin --json < x.vis
vis check --format sarif x.vis    # SARIF 2.1.0 một dòng JSON cho CI/IDE
vis lint x.vis                   # lint tĩnh L001..L005 (--json/--format sarif, --allow/--deny, --fix)
vis fmt x.vis                    # in bản đã định dạng, luôn 4 dấu cách
vis fmt --normalize-space x.vis  # opt-in: chuẩn hoá khoảng trắng biểu thức (lossless, idempotent)
vis fmt --check --stat x.vis     # CI: <N> tệp, <M> cần sửa, <K> lỗi
vis fmt --stdin --mode command < x.vish
vis doc <path> --public-only     # Markdown/JSON/HTML API từ chú thích ## (hỗ trợ thư mục, --format md|json|html, --out)
vis doc --std --module http      # tra cứu 469 hàm std/<module> (--module lọc một module, --format md|json|html, --out, --lang 5 ngữ)
vis test --filter cong --fail-fast x.vis
vis test --repeat 3 --shuffle --seed 7 x.vis
vis test --list x.vis            # chỉ in tên ca, không chạy (`--list` là MỘT cờ của vis test)
vis test --reporter junit x.vis  # JUnit XML (một testsuite; --junit-out kq.xml ghi ra tệp)
vis test --shard 1/4 x.vis      # CI: chạy phần 1 của 4 (rời nhau, hợp = đủ)
vis explain VS0412               # giải thích mã lỗi
VIS_LANG=en vis explain VS0412   # mặc định ngôn ngữ cho explain (vi|en|ja|zh|ko)
vis explain --list --json        # toàn bộ sổ mã, máy đọc
vis add mypkg@0.1.0                # thêm gói (vis.toml + vis.lock v4), tải vào Global Store
vis sync                           # đồng bộ vis.toml <-> vis.lock <-> Global Store (--locked|--frozen|--offline)
vis update mypkg                   # cập nhật có chọn lọc (giữ ghim các gói khác)
vis pkg tree --json                # in cây phụ thuộc từ vis.lock (ngoại tuyến)
vis pkg verify                     # kiểm toàn vẹn lock ↔ Global Store ($VIS_HOME/store/pkg)
vis pkg vendor                     # đóng gói vendor/<tên>@<phiên-bản> trong dự án
vis pkg gc --dry-run               # dọn blob/bản cũ không còn trong vis.lock (không đụng bản đang dùng)
vis pkg pack -o mypkg.tar.gz       # đóng gói gói để phân phối
visup update stable                # cài/quản lý đa phiên bản ViScript (xem docs/VISUP.md)
```

> **`--list` khác `-- args`**: `--list` là **một** tên cờ boolean (chỉ `vis test`). `--` đứng
> riêng là **dấu phân cách**: mọi thứ sau nó được truyền nguyên văn cho chương trình, không phải
> cờ của `vis`. Vì vậy `vis run a.vis --list` là lỗi (vis run không có cờ `--list`), còn
> `vis run a.vis -- --list` truyền chuỗi `--list` cho `main(args)`. Cần dấu cách sau `--` vì
> `--` và đối số đầu tiên là hai token; `--list` là một token duy nhất.

**Mã thoát** (áp cho **mọi** chương trình):

| Mã | Nghĩa | Trạng thái |
|---|---|---|
| `0` | thành công | **[ĐÃ CÓ]** |
| `1` | `main` trả `Err` (lỗi dự kiến) hoặc `vis check`/`vis fmt --check`/`vis test` thất bại | **[ĐÃ CÓ]** — hai engine interp ≡ VM đồng nhất |
| `2` | lỗi cú pháp/kiểu trước khi chạy, dùng sai CLI, hoặc vi phạm quyền `[quyền]` (`VS0604`) | **[ĐÃ CÓ]** |
| `3` | không cưỡng chế được sandbox kernel (khác `VS0604` = 2) | **[ĐÃ CÓ]** |
| `4` | `--sandbox-check` không đọc được trạng thái LSM | **[ĐÃ CÓ]** |
| `130` | Ctrl-C trong REPL | **[ĐÃ CÓ]** |
| `101` | panic / trap runtime (chia 0, index OOB, tràn `i64`, `assert`, `panic(...)`, kênh chết, vượt ngân sách) | **[ĐÃ CÓ]** — `VS05xx` trả mã `101` |

> **`main -> int` không phải mã thoát**: `fn main() -> int` trả `3` vẫn exit **0** (VD-242 §7);
> chỉ `Result::Err` từ `main` ⇒ **1**, `Ok`/giá trị thường ⇒ **0**.

**Từ khoá** (lexer có 40 mục, xếp ABC; `alias`/`newtype` bị **từ chối** theo R12a và **một từ khoá cũ** bị từ chối theo R2 — xem `vis explain VS0203`):
`alias and async await break cmd const continue derives dyn elif else enum extern false fn for
has if impl in let loop match newtype not or pub ref return scope self trait true type use
var while with`

> **R12a**: `alias`/`newtype` vẫn là từ khoá nhưng bị từ chối khi dùng — báo **VS0203** + gợi ý
> `type X = T`, `type Email(str)`. R2: từ khoá cũ bị từ chối — dùng `None` (viết hoa). `test` và
> `assert` là **soft keyword** theo ngữ cảnh, không nằm trong bảng từ khoá của lexer.

---

## 1. Khai báo & giá trị

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `print("hi")` ✔ | `print("hi")` | `println!("hi")` | `console.log("hi")` | **R6**: `print(a, b, …)` nhiều đối số, cách nhau **1 dấu cách**; `print()` ⇒ dòng trống |
| `let x = 1` ✔ | `x = 1` | `let x = 1;` | `const x = 1` | **bất biến** — gán lại ⇒ `VS0413` |
| `var x = 1`<br>`x += 1` ✔ | `x = 1` | `let mut x = 1;` | `let x = 1` | biến đổi được |
| `const N: int = 10` ✔ | — | `const N: i64 = 10;` | `const N = 10` | **bắt buộc ghi kiểu** (`const N = 10` ⇒ `VS0204`) |
| `let x: int = 1` ✔ | `x: int = 1` | `let x: i64 = 1;` | `const x: number = 1` | kiểu đặt sau `:` |
| `int(3.9)` → `3`<br>`float(3)` → `3`<br>`int(true)` → `1` **[ĐÃ CÓ]** | `int(3.9)` / `float(3)` | `3.9 as i64` / `3.0f64` | `Math.trunc(3.9)` / `Number(3)` | **Sóng 69 / ST-380a**: builtin lõi, **đúng 1 đối số**, nhận `int`/`float`/`bool`; `str` ⇒ `VS0412` (dùng `str.parse_int`/`str.parse_float`); float → int cắt về 0, vượt miền/`NaN` ⇒ `VS0507` |
| `7 / 2` → `3.5`<br>`7 // 2` → `3`<br>`x //= 2` ✔ | `7 / 2` → `3.5`<br>`7 // 2` → `3`<br>`x //= 2` | `7 / 2` → `3` (int)<br>`7.0 / 2.0` → `3.5` | `7 / 2` → `3.5` | **R7**: `/` **luôn** `float`; `//` chia lấy phần nguyên (làm tròn **xuống**); `%` khớp `//` (`-7 % 2` = `1`); `//=` gán ghép |
| `let x = 1` → `let x = 2` (cùng phạm vi) ✔ | OK | OK | OK | **R16**: `let` **được che tên** trong cùng phạm vi; `var x = 1` → `var x = 2` ⇒ `VS0302` |
| `# chú thích` | `#` | `//` | `//` | `##` là doc-comment |
| `assert 1 + 1 == 2` ✔<br>`assert cond, "thông điệp"` ✔ | `assert ...` | `assert!(...)` | `console.assert(...)` | **R20a**: `assert cond, "msg"` (1–2 đối số); `assert false` ⇒ panic/thoát **101**; ngoài ra có builtin `assert_eq`/`assert_ne`/`assert_err` (diff cấu trúc) và `bench fn`/`vis bench` |

## 2. Hàm & closure

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `fn add(a: int, b: int) -> int:`<br>`    a + b` ✔ | `def add(a, b):`<br>`    return a + b` | `fn add(a: i64, b: i64) -> i64 { a + b }` | `function add(a: number, b: number) { return a + b }` | **biểu thức cuối khối = giá trị trả về** |
| `fn f(a: int, b: int = 2) -> int:` ✔ | `def f(a, b=2)` | — | `function f(a, b = 2)` | tham số mặc định |
| `fn f(a: int, b: int) -> int:`<br>`f(1, b: 5)` ✔ | `def f(a, b=2)`<br>`f(1, b=5)` | — | — | **R5a**: đối số **có tên** `b: 5` khớp tham số theo **tên**; `--b` chỉ ở chế độ lệnh/`cmd` |
| `x => x * 2` ✔ | `lambda x: x * 2` | `\|x\| x * 2` | `x => x * 2` | |
| `fn(x: int) -> int:`<br>`    x + 1` ✔ | `lambda x: x + 1` | `\|x: i64\| x + 1` | `(x: number) => x + 1` | closure nhiều dòng |
| `fn id[T](x: T) -> T:` ✔ | `def id[T](x: T) -> T:` (3.12) | `fn id<T>(x: T) -> T` | `function id<T>(x: T): T` | generic dùng **`[]`**, không `<>` |
| `fn fact(n: int) -> int:`<br>`    if n <= 1: 1 else: n * fact(n - 1)` ✔ | đệ quy | đệ quy | đệ quy | `if` là **biểu thức** |
| `test fn cong():` ✔ | `def test_cong():` | `#[test] fn cong()` | `test("cong", ...)` | chạy bằng `vis test` → `ok 1 - cong` |
| `pub(pkg) fn noi_bo()` ✔ | `def _noi_bo()` | `pub(crate)` (tương đương) | nội bộ package | chỉ thấy trong cùng gói (`ChuSoHuu`); ẩn tuyệt đối xuyên `pkg.*`/gói khác, ẩn khỏi `vis doc --public-only` |

## 3. Điều khiển

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `if x > 0: ...`<br>`elif x < 0: ...`<br>`else: ...` ✔ | y hệt | `if x > 0 { } else if ...` | `if (x > 0) { } else if ...` | `elif` (không phải `else if`) |
| `let s = if ok: "y" else: "n"` ✔ | `"y" if ok else "n"` | `let s = if ok { "y" } else { "n" };` | `ok ? "y" : "n"` | `if` là biểu thức khi có `else`; **`ok` là tên ctor `Result`** — không dùng làm tên biến (ca test dùng `b`) |
| `for i in 0..3:` ✔ | `for i in range(3):` | `for i in 0..3 {` | `for (let i = 0; i < 3; i++)` | `..` **không** gồm cận trên |
| `for i in 0..=2:` ✔ | `for i in range(3):` | `for i in 0..=2 {` | như trên | `..=` gồm cận trên |
| `for x in [1, 2, 3]:` ✔ | `for x in [1,2,3]:` | `for x in xs {` | `for (const x of xs)` | |
| `for (k, v) in m:` ✔ | `for k, v in m.items():` | `for (k, v) in &m {` | `for (const [k,v] of Object.entries(m))` | |
| `while i < 3:`<br>`    i += 1` ✔ | y hệt | `while i < 3 { }` | `while (i < 3)` | |
| `loop:`<br>`    if done(): break` ✔ | `while True:` | `loop { if done() { break } }` | `while (true)` | `continue` cũng có ✔ |

## 4. `match` & pattern

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `match s:`<br>`    Circle(r): "tròn {r}"`<br>`    Empty: "rỗng"` ✔ | `match s:`<br>`    case Circle(r): ...` | `match s {`<br>`    Shape::Circle(r) => ...,`<br>`    Shape::Empty => ... }` | `switch (s.kind)` | **phải xét hết**; thiếu nhánh ⇒ `VS0402` ("`match` thiếu nhánh: B") |
| `Circle(r) if r > 100.0: "lớn"` ✔ | `case Circle(r) if r > 100:` | `Shape::Circle(r) if r > 100.0 => ...` | — | guard **không** tính vào coverage |
| `A(x) \| B(x): x` ✔ | `case A(x) \| B(x):` | `A(x) \| B(x) => x` | — | or-pattern; `\|` **không** phải bit-or |
| `match s:`<br>`    Shape.Circle(r): ...` **[ĐÃ CÓ]** | `case Circle(r):` | `Shape::Circle(r) => ...` | `switch (s.kind)` | **Sóng 69 / ST-380b**: pattern enum viết được với **đường dẫn tiền tố** `Shape.Circle(r)` (5 ca parity interp↔VM); vẫn nhận `Circle(r)` không tiền tố |
| `[first, ..rest]` ✔<br>`[first, ..]` ✔<br>`[..]` / `[..rest]` ✔ | `case [first, *rest]:` | `[first, ..]` | — | **VD-260**: rest-pattern list; `[first, ..]`/`[first, ..rest]` cần **≥ 1** phần tử, `[..]`/`[..rest]` khớp **mọi** list kể cả rỗng; `..` phải ở cuối (hậu tố `[.., z]` ⇒ `VS0201`); `rest` là bản sao; không phải list/thiếu phần tử ⇒ không khớp, không trap |
| `_` | `case _:` | `_ =>` | `default:` | bắt buộc với kiểu vô hạn (`int`, `str`…) |
| `if let Some(v) = x:`<br>`    print(v)` ✔ | `if (v := x) is not None:` | `if let Some(v) = x {` | `if (x != null)` | có `else:` ✔; **R3a**: với `Option`/`Result`, `if let`/`while let` phải dùng **pattern** (`Some(v)`/`Ok(v)`/`Err(e)`) — bind trần `if let v = x` bị chối + gợi ý; với kiểu thường, bind trần `if let v = x` được chấp nhận (tương đương `let`), xem [`docs/han-che-ngon-ngu.md`](docs/vi/han-che-ngon-ngu.md) §7 |
| `while let Some(v) = x:`<br>`    print(v)` ✔ | `while (v := next_it()) is not None:` | `while let Some(v) = iter.next() {` | `while (v = iter.next()) != null` | **R18b**: cấu trúc `while let` nhận **pattern** (`Some(v)`/`Ok(v)`/…); pattern không khớp ⇒ **thoát vòng**, không panic; codegen dùng `HCond::Let` chung với `if let` |


## 5. Dữ liệu

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `[1, 2, 3]` / `list[int]` ✔ | `[1,2,3]` / `list[int]` | `vec![1,2,3]` / `Vec<i64>` | `[1,2,3]` / `number[]` | |
| `xs[i]` (panic nếu ngoài) ✔<br>`xs[i]?` → `T?` ✔<br>`xs.get(i)` → `T?` ✔ | `xs[i]` (IndexError)<br>`xs[i] if i < len(xs) else None` | `xs[i]` (panic)<br>`xs.get(i)` → `Option<&T>` | `xs[i]` (undefined) | **R8**: `xs[i]?` chỉ số **có kiểm tra** (không panic); `xs[i]` ngoài phạm vi ⇒ `VS0503`; `xs[-1]` panic có thông điệp |
| `xs.enumerate()` ✔<br>`xs.any(f)` / `xs.all(f)` ✔<br>`xs.find(f)` → `T?` ✔ | `enumerate(xs)`<br>`any(f, xs)` / `all(f, xs)`<br>`next((x for x in xs if f(x)), None)` | `xs.iter().enumerate()`<br>`xs.iter().any(f)` / `.all(f)`<br>`xs.iter().find(\|x\| f(x))` | `xs.entries()`<br>`xs.some(f)` / `xs.every(f)`<br>`xs.find(f)` | **R20b**: `any`/`all`/`find` nhận hàm **1 tham số** trả `bool`; `enumerate` trả `list[tuple[int, T]]` |
| `{"a": 1, "b": 2}` / `map[str, int]` ✔ | `{"a": 1}` | `HashMap::from([("a",1)])` | `new Map([["a",1]])` | **VD-215** quy tắc `{…}` (xem bảng dưới) |
| `set{1, 2}` ✔ | `{1, 2}` | `HashSet::from([1,2])` | `new Set([1,2])` | `set{` **dính liền** |
| `(1, "a")` ✔ | `(1, "a")` | `(1, "a")` | `[1, "a"] as const` | `let (n, s) = t` ✔ |
| `type U:`<br>`    name: str`<br>`    age: int` ✔ | `@dataclass`<br>`class U:` | `struct U { name: String, age: i64 }` | `type U = { name: string; age: number }` | tên `type`, không `struct` |
| `let u: U = {name: "An", age: 20}` ✔ | `U(name="An", age=20)` | `U { name: "An".into(), age: 20 }` | `const u: U = {name: "An", age: 20}` | record literal + **phải ghi kiểu** |
| `User(name: "An")` ✔ | `User(name="An")` | `U { name: "An".into(), .. }` | `new User({name: "An"})` | dựng bản ghi theo **tên kiểu** + trường có tên (R5a/R11); **không** nhận đối số vị trí |
| `u with age: 21` ✔ | `dataclasses.replace(u, age=21)` | `U { age: 21, ..u }` | `{...u, age: 21}` | trả bản ghi **mới** |
| `a with b.c.d: 9` ✔ | — | — | — | `with` đường dẫn chấm (ST-818): bản sao sâu, gốc nguyên; trường lạ ⇒ `VS0405` |
| `x \|> f(a, _)` ✔ | — | — | — | pipe đa đối số + đúng một `_` (ST-817); pipe trần vào hàm 0 đối số ⇒ `VS0401` tĩnh |
| `1 in xs` / `s[0..2]` ✔ | `in` / slice | — | — | `in`/`not in` cho list/set/map/str/range; lát `[a..b]`/`[..=b]` (`b < -len` ⇒ rỗng) |
| `var a: U = …`<br>`a.age = 21` ✔<br>`a.bs[0].name = "B"` ✔ | `a.age = 21` | `a.age = 21` | `a.age = 21` | **VD-268**: gán lồng `a.b.f`/`xs[i].f`/`m["k"].f` trên gốc `var`; gốc `let`/tham số ⇒ `VS0412` |
| `enum Shape:`<br>`    Circle(float), Empty` ✔ | `Enum` không mang dữ liệu | `enum Shape { Circle(f64), Empty }` | `type Shape = {kind:'circle', r:number} \| {kind:'empty'}` | **R11**: biến thể mang dữ liệu **vị trí** `Circle(float)` (hoặc có tên `Circle(r: float)`); nhiều biến thể **cùng dòng** ngăn `,` |
| `Circle(2.0)` ✔ | `Circle(2.0)` | `Shape::Circle(2.0)` | `{kind:'circle', r:2.0}` | dựng variant bằng `Tên(...)`; **R11**: `U(n: 1)` dựng bản ghi theo **tên kiểu** |
| `a == b` trên bản ghi ✔ | `a == b` | `a == b` | `a === b` | so theo giá trị |
| `type Email(str)` ✔ | `NewType('Email', str)` | `struct Email(String);` | branded type | **R12a**: newtype **trong suốt** — `Email("a@b")` dựng, `let Email(s) = e` mở; `newtype` ⇒ **VS0203** |
| `type Id = int` ✔ | `Id = int` | `type Id = i64;` | `type Id = number;` | **R12a**: `type X = T` thay `alias`; `alias` ⇒ **VS0203** + gợi ý |

**Quy tắc `{…}` (VD-215)** — chế độ literal quyết theo **toàn bộ** khoá, không chỉ khoá đầu:

| Viết | Nghĩa |
|---|---|
| `{ten: 1, tuoi: 2}` | **bản ghi** (mọi khoá phải là định danh trần) |
| `{"ten": 1}` | **map** |
| `{(k): 1}`, `{(k + "_id"): 1}` — `(expr)` là **cú pháp khoá tính toán chính thức** | **map** |
| trộn chuỗi và `(expr)` | **map** hợp lệ |
| trộn định danh trần với chuỗi hoặc `(expr)`, **bất kể thứ tự** ⇒ **VS0207** | bản ghi không tồn tại kiểu này |
| `{[k]: 1}` (bẫy JavaScript — khoá là danh sách) | **map** + **cảnh báo `VS0208`**; tắt bằng `{([k]): 1}` |
| `{}` | như hiện trạng hiện tại (map rỗng) |

## 6. Chuỗi & literal

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `"Xin chào {name}"` ✔ | `f"Xin chào {name}"` | `format!("Xin chào {name}")` | `` `Xin chào ${name}` `` | nội suy **ngay trong `"..."`**, không cần tiền tố |
| `"{{ok}}"` ✔ | `"{{}}"` | `"{{}}"` | — | `{{` `}}` cho ra ngoặc thật; in `{ok}` |
| `r"C:\x"` ✔ | `r"C:\x"` | `r"C:\x"` | `String.raw` | thô, **không** escape, không nội suy |
| `"""a`<br>`b"""` ✔ | `"""a`<br>`b"""` | `"a\nb"` | template literal | nhiều dòng |
| `b"\x41"` ✔ | `b"\x41"` | `b"\x41"` | `Uint8Array` | chỉ ASCII + `\xNN` |
| `p"./x"` ✔ | `Path("./x")` | `Path::new("./x")` | — | literal đường dẫn, kiểu `path` |
| `"a,b".split(",")` ✔ | `"a,b".split(",")` | `"a,b".split(',')` | `"a,b".split(",")` | |
| `"ab".upper()` / `.lower()` / `.chars()` / `.contains("b")` / `.len()` ✔ | `.upper()` / `list(s)` / `"b" in s` / `len(s)` | `.to_uppercase()` / `.chars()` / `.contains('b')` / `.len()` | `.toUpperCase()` / `[...s]` / `.includes("b")` | **R5c**: `s.f(args)` ≡ `str.f(s, args)` cho mọi hàm `std/str` nhận `str` đầu; xem bảng phương thức §9 |
| `"a" + "b"` ✔ | `"a" + "b"` | `format!` / `String + &str` | `"a" + "b"` | **R6**: `str+str` **nối** ⇒ `ab` |
| `"{n:.2}"` ✔ | `f"{n:.2f}"` | `format!("{n:.2}")` | `n.toFixed(2)` | **R6**: `{expr:spec}` chạy ở runtime (`.N` = N chữ số thập phân) |
| `"{x:>8}"` `"{n:06}"` `"{n:,}"` `"{n:x}"` ✔ | `f"{x:>8}"` | `format!("{:>8}")` | — | spec đủ căn/fill/`0`/`,`/cơ số (ST-819); `,`/cơ số chỉ `int`; spec rỗng/sai ⇒ `VS0412` tĩnh |

**Literal đặc biệt** (không ngôn ngữ nào trong 3 cái kia có):

| Viết | Kiểu | Ghi chú |
|---|---|---|
| `1_000`, `0xff`, `0b1010` ✔ | `int` (i64) | tràn i64 là **lỗi biên dịch** |
| `-9223372036854775808` / `-0x8000000000000000` ✔ | `int` (i64) | **VD-266**: `i64::MIN` viết trực tiếp hợp lệ (gộp dấu `-`); dương `9223372036854775808` ⇒ **VS0104**; `i64::MIN // -1` / `% -1` ⇒ trap **VS0507** (exit 101) |
| `3.14`, `1e-9` ✔ | `float` (f64) | `1.` **sai** (bắt buộc có số sau dấu chấm) |
| `5mb`, `5kib` ✔ | `size` | `kb`=1000, `kib`=1024 (chỉ thang **literal**); **R10**: in thập phân `b kb mb gb tb`, đơn vị lớn nhất có phần nguyên ≥ 1, tối đa **2** chữ số lẻ (**làm tròn nửa lên**, bỏ 0 thừa) — `1024` ⇒ `1.02kb`, `1500` ⇒ `1.5kb`; âm giữ dấu, `0` ⇒ `0b` |
| `250ms`, `2h30m` ✔ | `duration` | **R10**: in **ghép** `w d h m s ms us ns` từ lớn đến nhỏ, bỏ thành phần 0, không cách — `150m` ⇒ `2h30m`, `90s` ⇒ `1m30s`, `150ms` ⇒ `150ms`; `0` ⇒ `0ns`; cộng **cùng loại** hợp lệ (`1h+30m`), **khác loại** lỗi |
| `50pct` ✔ | `percent` | `%` **chỉ** là modulo; cộng **cùng loại** hợp lệ (`50pct + 10pct` ⇒ `60pct`), `pct + size` ⇒ **VS0414**; in `150pct` |

## 7. Optional & xử lý lỗi

| ViScript | Python | Rust | TS/JS | Ghi chú |
|---|---|---|---|---|
| `int?` / `None` ✔ | `int \| None` / `None` | `Option<i64>` / `None` | `number \| undefined` | không có `null` toàn nơi; **R2**: từ khoá cũ đã bỏ ⇒ **VS0203** — dùng `None` |
| `x ?? 7` ✔ | `x if x is not None else 7` | `x.unwrap_or(7)` | `x ?? 7` | |
| `u?.age` ✔<br>`o?.m()` ✔ | — | `u.map(\|u\| u.age)` | `u?.age` | **VD-269**: `recv?.m(args)` gọi method qua **một** lớp `Option`; `None` ⇒ `None` (không đánh giá đối số), kết quả lift **một** lớp |
| `Some(5)` (dựng) ✔<br>`Some(v)` (pattern) ✔ | — | `Some(5)` / `Some(v) =>` | — | **R2/VD-212**: dựng **và** pattern đều viết hoa (`Some(v)`, `None`); dạng viết thường trong pattern ⇒ **lỗi VS0203** + gợi ý dạng đúng; `vis fmt` tự sửa trước khi biên dịch |
| `Result[int, str]`, `Ok(7)`, `Err("hỏng")` ✔ | exception | `Result<i64, String>` | `throw` / union | |
| `let v = f()?` ✔ | `v = f()` (try/except) | `let v = f()?;` | `try { f() }` | |
| `let v = f() else:`<br>`    print(e)`<br>`    return 0` ✔ | `try/except` | `match f() { ... }` | `catch` | **R3b/VD-263**: `Ok`/`Some` bóc giá trị; `Err`/`None` chạy khối `else` (nhận lỗi nếu có `else e:`); khối `else` phải **thoát mọi nhánh** (`return`/`break`/`continue` hoặc `if`/`match` mọi nhánh thoát) — rơi xuống cuối ⇒ `VS0206` |
| `assert cond` ✔ | `assert` | `assert!(...)` | `console.assert` | |
| `panic("hỏng")` ✔ | `raise` | `panic!` | `throw` | **VD-267**: builtin trả `never`; dừng chương trình bằng trap `VS0501` (exit **101**) ở **cả hai** engine; dùng được ở mọi vị trí biểu thức (nhánh `else`, `return panic(...)`); `panic(Error)` lấy `message` |
| `AnyError` ✔ | — | `Box<dyn Error>` | `unknown` | alias `Error` (VD-231) — dùng được; sai kiểu báo `VS0412` |

## 8. Trait, `impl`, `derives`

| ViScript | Python | Rust | TS/JS |
|---|---|---|---|
| `trait Hien:`<br>`    fn hien(self) -> str` ✔ | `class P(Hien):` / `Protocol` | `trait Hien { fn hien(&self) -> String; }` | `interface Hien { hien(): string }` |
| `impl Hien for P:`<br>`    fn hien(self) -> str: ...` ✔ | kế thừa | `impl Hien for P { ... }` | `class P implements Hien` |
| `impl P:`<br>`    fn tuoi(self) -> int: ...` ✔ | method thường | `impl P { fn tuoi(&self) -> i64 }` | `class P { tuoi() }` |
| `type P derives Show:` ✔ | — | `#[derive(Debug)]` | — |
| `dyn Hien` ✔ | — | `dyn Trait` | — |

`derives` sinh sẵn: `Eq`, `Show`, `Json` — không cần viết tay (Ord/Hash/Default chưa có).

## 9. Thư viện chuẩn — 469 hàm / 31 module trên `main` (bản phát hành `v0.12.0`: `461/29`, thêm `std/text` 4 hàm + `std/compress` 4 hàm; delta so với `v0.7.0` gồm `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`/`base64.decode_bytes`; bỏ `path.is_abs`, dùng `path.is_absolute`; bản `v0.7.0`: 457; bản `v0.4.0`: 318)

Gọi dạng **module.chấm_hàm**, sau khi `use std/<module>`:

| Module | Hàm chính | Ví dụ đã chạy ✔ |
|---|---|---|
| `std/fs` | `exists` `size` `read_json` `write_json` `is_file` `is_dir` `is_symlink` `read_link` `canonicalize` `current_dir` `list` `read` `read_lines` `read_lines_stream` `write_lines` `temp_dir` `temp_file` `read_bytes` `read_raw` `walk` `glob` `write` `write_bytes` `write_raw` `append` `mkdir` `mkdir_all` `remove` `remove_dir` `remove_all` `modified` `copy` `copy_all` `rename` `replace` | `fs.read_lines("a.txt")` → `Ok(["a", "b"])`; `fs.modified("a.txt")` → `Ok(ms)` mốc sửa epoch ms (symlink/FIFO ⇒ `Err`, không đi theo; trước 1970 trả số âm làm tròn xuống); `fs.remove_dir("tmp/rong")` → `Ok(())` chỉ khi thư mục **rỗng**; `fs.remove_all("tmp/cay")` → xoá **đệ quy** (gốc phải thư mục thật, symlink bên trong bị xoá chính nó); `fs.walk(".")` → tương đối, thư mục kèm `/`, DFS, **bỏ symlink bên trong** nhưng **chính root thì theo** (`walk("link")` với `link -> dir` vẫn liệt kê đích), **không** gồm `.`/`..` (`fs.list` cũng vậy); `fs.glob(".", "**/*.txt")` → lọc `walk`, sắp theo **byte**, mẫu không `/` khớp **basename** (`*` `?` `**`); `**/` gồm 0 thư mục, `"sub/"` chỉ chọn thư mục, `"sub/**"` gồm cả `sub/`, `"a**b"` ⇒ `Err`; `mkdir` **một cấp**, `mkdir_all` **đệ quy** (đã có thư mục ⇒ `Ok`, tệp/symlink trên đường ⇒ `Err`, **không** đi theo symlink), `remove` **chỉ tệp**; `remove_dir` xoá thư mục **rỗng** (tệp/symlink/còn nội dung ⇒ `Err`), `remove_all` xoá **đệ quy** (gốc phải thư mục thật; symlink bên trong bị xoá **chính nó**, không đi theo; không xoá chính gốc cap); `copy`/`rename` **chỉ tệp** (từ chối thư mục + symlink) và **từ chối đích đã tồn tại** (không ghi đè), `copy` chép **từng byte**, `rename` cùng hệ tệp; `size` = số **byte** tệp thường, `is_file`/`is_dir`/`is_symlink` dùng `symlink_metadata` (**không** đi theo symlink: symlink ⇒ `is_file=false`, `is_dir=false`, `is_symlink=true` kể cả **dangling** — khác `exists`; `size` ⇒ `Err`), thiếu path ⇒ predicate `Ok(false)`; `read_link` = **đích** symlink **nguyên văn** (`std::fs::read_link`), **không** đi theo link nên dangling vẫn `Ok(target)`, còn tệp/thư mục thường/thiếu/lỗi ⇒ `Err`; `canonicalize` = đường dẫn **tuyệt đối đã phân giải** symlink/`..` (`std::fs::canonicalize`) — **chạm đĩa** + đọc `cwd` (khác `path.normalize` thuần từ vựng), `p` phải **tồn tại** nên rỗng/thiếu/**dangling**/lỗi quyền ⇒ `Err`; `current_dir()` = **không tham số**, trả `cwd` **tuyệt đối** UTF-8 (`std::env::current_dir`), **không** có path người dùng nên **không** cap/không side effect; cwd bị xoá/không truy cập/không UTF-8 ⇒ `Err`; `read_bytes`/`write_bytes` = byte thô `list[int]` (`0..=255`, gồm `0x00`/`0xFF`), `write_bytes` tạo/cắt tệp, kiểm **hết** phần tử trước khi ghi (sai ⇒ `Err`, không tạo/cắt); `read_raw`/`write_raw` (`ST-873`) cùng đọc/ghi tệp nhưng dùng kiểu `bytes` thật; `fs.write_json(p, v)` ghi JSON **compact** (không newline, từ chối NaN/inf ⇒ `Err`); `fs.read_json(p)` đọc **strict** (cùng cửa `json.decode`, khoá trùng last-wins) — lỗi cú pháp/IO ⇒ `Err` dữ liệu, thiếu host ⇒ `VS0604` |
| `std/list` | `sort` `sort_by` `sort_desc` `sort_by_desc` `min_by` `max_by` `remove_at` `insert` `sum_by` `reduce` `take` `take_last` `drop` `drop_last` `repeat` `split_at` `first` `last` `find` `position` `stdev` `count` `take_while` `drop_while` `any` `all` `slice` `chunk` `chunks_exact` `windows` `concat` `flatten` `reverse` `unique` `zip` `min` `max` `sum` `product` `mean` `median` `sum_float` `min_float` `max_float` `is_empty` `index_of` `last_index_of` `contains` `binary_search` `dedup` `frequency` `group_by` `min_max` `partition` `get_or` | `xs.get(9)` → `None` (method lõi, âm/ngoài biên không trap); `list.get_or([1,2], 9, 0)` → `0`; `list.stdev([2.0,4.0,4.0,4.0,5.0,5.0,7.0,9.0])` → `Some(2)`; `list.min_by(xs, f)`/`list.max_by(xs, f)` → `T?` (hoà giữ đầu); `list.min/max(xs)` → `T?` (rỗng ⇒ `None`, NaN/không so được trap); `list.remove_at(xs, i)` (âm/ngoài biên trap); `list.count(xs, p)`; `list.take_while/drop_while(xs, p)`; `list.find([3,1,4], x => x > 2)` → `Some(3)`, `list.position(xs, p)` → `int?`, `list.any/all(xs, p)`; `list.first([])` → `None` và `list.last([])` → `None` (**rỗng không trap**); `list.slice([1,2,3,4], 1, 3)` → `[2, 3]`; `list.sort([3,1,2])` → `[1,2,3]`; `list.sum([1,2,3])` → `6`, `list.product([1,2,3])` → `6` (gộp **trái → phải** bằng `+`/`*` **checked** `i64`; rỗng ⇒ `0`/`1`; tràn ở **bất kỳ bước nào** ⇒ trap `VS0507`, không wrap; **chỉ** `list[int]`); `list.mean([1.0, 2.5])` → `Some(1.75)`, `list.mean([])` → `None` (rỗng ⇒ `None`, không chia 0; **chỉ** `list[float]`; cộng **trái → phải** `f64` rồi chia `len`, **IEEE**: `NaN`/`±inf` lan truyền, `+inf + -inf` ⇒ `NaN`, không trap); `list.median([3.0, 1.0, 2.0])` → `Some(2)`, `list.median([1.0, 2.0, 3.0, 4.0])` → `Some(2.5)` (rỗng ⇒ `None`; **chỉ** `list[float]`; sao chép rồi sắp tăng, danh sách gốc **không đổi**; **có `NaN` ở bất kỳ vị trí ⇒ `None`** tất định; `±inf` sắp bình thường; lẻ ⇒ giữa, chẵn ⇒ `(a + b) / 2.0`, không trap); `list.sum_float([1.5, 2.5])` → `4`, `list.sum_float([])` → `0` (tổng **chỉ** `list[float]`, trả `float` trần; hạt giống `+0.0` nên rỗng ⇒ `0`; cộng **trái → phải** `f64`, **IEEE**: `NaN`/`±inf` lan truyền, `+inf + -inf` ⇒ `NaN`, tràn ⇒ `±inf`, không trap; mọi tổng bằng 0 đều `+0` — kể cả `[-0.0]` — khác `mean`/`median` lấy phần tử đầu làm hạt giống); `list.min_float([3.0, 1.0, 2.0])` → `Some(1)`, `list.max_float([3.0, 1.0, 2.0])` → `Some(3)`, `list.min_float([])` → `None` (cực trị **chỉ** `list[float]`, trả `float?`; rỗng ⇒ `None`; **có `NaN` ở bất kỳ vị trí ⇒ `None`** tất định — cùng chính sách `median`; `±inf` so bình thường — `-inf` nhỏ nhất, `+inf` lớn nhất; trả **đúng phần tử** nên `-0.0`/`+0.0` giữ dấu khi là cực trị **duy nhất**, còn có **cả hai** zero ⇒ phần tử **đầu tiên** theo danh sách; không sắp, không đổi danh sách gốc, không trap); `list.binary_search([10,20,20,30], 20)` → `Some(1)` (xs **đã sắp tăng** theo thứ tự `sort`/`min`; trả **biên dưới** — vị trí **đầu** của cụm bằng; không có/rỗng ⇒ `None`; chưa sắp ⇒ không xác định nhưng **không trap**); `list.windows([1,2,3], 2)` → `[[1,2],[2,3]]` (cửa sổ **trượt**, `chunk` là nhóm rời; `n <= 0` ⇒ trap `VS0501`, `n > len` ⇒ `[]`); `list.chunks_exact([1,2,3,4,5], 2)` → `[[1,2],[3,4]]` (nhóm **đúng `n`**, **bỏ phần dư** cuối — khác `chunk` giữ nhóm cuối ngắn; nhóm là list mới, phần tử giữ nguyên; `n <= 0` ⇒ trap `VS0501`, `n > len`/rỗng ⇒ `[]`); `list.is_empty([])` → `true`; `list.index_of([10,20,30,20], 20)` → `Some(1)`, `last_index_of` → `Some(3)` (0-based, so cấu trúc như `==`; không có/rỗng ⇒ `None`); `list.contains([10,20,30], 20)` → `true` (cùng phép so cấu trúc như `index_of`; không có/rỗng ⇒ `false`, không trap); `list.flatten([[1,2],[],[3]])` → `[1,2,3]` (nối **một cấp**; list con rỗng không đóng góp; phần tử vốn là list **giữ nguyên**: `[[[1],[2]]]` → `[[1],[2]]`); `list.zip([1,2],[3])` → `[[1,3]]`; `list.frequency([1,2,1])` → `{1: 2, 2: 1}` (đếm theo `==` cấu trúc, giữ thứ tự xuất hiện đầu); `list.group_by(["a","b","a"], s => s)` → `{"a": ["a","a"], "b": ["b"]}` (khoá **phải `str`** — khoá khác bị chối tại `check` `VS0412`; gọi `f` một lần/phần tử, trả `map[str, list[T]]` giữ thứ tự khoá xuất hiện đầu); `list.partition([1,2,3,4], n => n % 2 == 0)` → `[[2,4],[1,3]]` (hàm lọc trả `bool`; `[đúng, sai]`, giữ thứ tự; khoá/lọc sai kiểu ⇒ trap `VS0501`); `list.sort_desc([3,1,2])` → `[3,2,1]` (giảm dần **ổn định**: phần tử bằng nhau giữ thứ tự gốc); `list.sort_by_desc([{k:1,i:0},{k:2,i:1},{k:2,i:2}], r => r.k)` → `[i=1, i=2, i=0]` (cùng khoá `int|str`, cùng trap phần tử không so được); `list.reduce([1,2,3], 0, (acc, x) => acc + x)` → `6` (fold **trái** `f(acc, x)`, rỗng ⇒ `init`; `f` phải trả **cùng kiểu** với `init` — lambda chú thích lệch kiểu ⇒ `VS0412`, chưa chú thích ⇒ trap `VS0501`) |
| `std/map` | `keys` `keys_sorted` `values` `values_sorted` `merge` `remove` `insert` `get` `get_or` `is_empty` `contains_key` `invert` `filter` `from_entries` | `map.keys_sorted({"b": 2, "a": 1})` → `["a", "b"]`; `map.get({"a": 1}, "z")` → `None` (**vắng khoá không trap**); `map.keys(m)`; `map.is_empty({})` → `true`; `map.insert({"a": 1, "b": 2}, "a", 9)` → `{"a": 9, "b": 2}` (upsert: khoá cũ giữ vị trí, khoá mới nối cuối, map gốc không đổi; gán lại đúng ô (`m = m.insert(k, v)` / `m = map.insert(m, k, v)`) upsert tại chỗ O(1), alias khác giữ bản cũ); `map.contains_key({"a": 1}, "a")` → `true` (khoá so **cấu trúc** như `map.has`/`map.get`, gồm list/map/record/enum lồng nhau; rỗng/không có ⇒ `false`, không trap; sugar `m.contains_key(k)`); `map.invert({"a": 1, "b": 2, "c": 1})` → `{1: c, 2: b}` (giá trị trùng ⇒ khoá **cuối** thắng, giữ vị trí xuất hiện đầu); `map.filter({"a": 1, "b": 2, "c": 3}, (k, v) => v > 1)` → `{"b": 2, "c": 3}`; `map.from_entries([("a", 1), ("a", 2)])` → `{"a": 2}` (nghịch đảo `m.entries()`, last-wins, O(n)) (lambda 2 tham số trả `bool`, giữ thứ tự; sai arity ⇒ `VS0401`, tham số chú thích sai kiểu ⇒ `VS0412`, trả kiểu khác ⇒ trap `VS0501`) |
| `std/str` | `split` `rsplit` `splitn` `split_once` `rsplit_once` `split_inclusive` `split_terminator` `join` `upper` `lower` `title` `trim` `trim_start` `trim_end` `trim_matches` `trim_start_matches` `parse_int_or` `trim_end_matches` `replace` `remove_prefix` `remove_suffix` `reverse` `replace_first` `replace_last` `replace_n` `parse_int` `parse_float` `parse_bool` `to_fixed` `chars` `from_chars` `repeat` `starts_with` `ends_with` `contains` `strip_prefix` `strip_suffix` `find` `rfind` `count` `matches` `lines` `split_whitespace` `pad_left` `pad_right` `center` `byte_len` `char_at` `char_count` `slice` `is_empty` `is_ascii` `is_ascii_digit` `is_ascii_alphabetic` `is_ascii_alphanumeric` `is_ascii_whitespace` `is_alphabetic` `is_blank` `escape_html` `parse_bool_or` `parse_float_or` | `str.slice("ViScript", 2, 7)` → `Scrip`; `str.join(["a","b"], "-")` → `a-b`; `str.splitn("a,b,c", ",", 2)` → `[a, b,c]` (tối đa `n` phần, **phần cuối** giữ nguyên phần còn lại kể cả dấu phân cách; `n=0` ⇒ `[]`, `n=1` ⇒ `[s]`, `n>số phần` ⇒ như `split`; dấu cuối sinh phần rỗng: `"a,b,"` chia 3 ⇒ `[a, b, ]`; `n<0` ⇒ trap `VS0501`; `sep` rỗng theo **đúng nghĩa Rust** `str::splitn("")`: `"abc"` chia 2 ⇒ `[, abc]`, chia 1 ⇒ `[abc]`, `""` chia 2 ⇒ `[, ]`, `"a"` chia 3 ⇒ `[, a, ]`); `str.rsplit("a,b,c", ",")` → `[c, b, a]` (tách **phải → trái**, trả các phần theo **thứ tự ngược** — phần **cuối** trước; không khớp/`sep` dài hơn `s` ⇒ `[s]`; `s` rỗng + `sep` khác rỗng ⇒ `[""]` (`len` = 1); dấu phân cách ở **cuối** sinh phần rỗng **đầu**: `"a,b,"` ⇒ `[, b, a]`, ở **đầu** sinh phần rỗng **cuối**: `",a"` ⇒ `[a, ]`, dấu **liên tiếp** là phần rỗng riêng: `"a,,b"` ⇒ `[b, , a]`; chồng lấn không khớp lại: `"aaa"` cắt `"aa"` ⇒ `[, a]`, `"aaaa"` cắt `"aa"` ⇒ `[, , ]`, `"banana"` cắt `"ana"` ⇒ `[, ban]`; `sep` rỗng theo **đúng nghĩa Rust** `str::rsplit("")`: `"abc"` ⇒ `[, c, b, a, ]`, `""` ⇒ `[, ]`, `"a"` ⇒ `[, a, ]`; khớp **chuỗi con UTF-8** trên biên scalar — `"đ😀x😀"` cắt `"😀"` ⇒ `[, x, đ]`, ZWJ không phải biên đặc biệt; không trap; sugar `s.rsplit(sep)`); `str.split_inclusive("a,b,c", ",")` → `[a,, b,, c]` (tách tại mỗi lần khớp **không chồng**, **giữ** dấu phân cách ở cuối mỗi phần; không khớp/`sep` dài hơn `s` ⇒ `[s]`; dấu **cuối** không sinh phần rỗng thêm: `"a,b,"` ⇒ `[a,, b,]`, `","` ⇒ `[,]`; dấu **liên tiếp** là phần tử riêng: `"a,b,,c"` ⇒ `[a,, b,, ,, c]`; chồng lấn không khớp lại: `"aaa"` cắt `"aa"` ⇒ `[aa, a]`, `"abab"` cắt `"aba"` ⇒ `[aba, b]`; `sep` rỗng theo **đúng nghĩa Rust**: `"abc"` ⇒ `[, a, b, c]` (không phần rỗng cuối), `""` ⇒ `[]` nhưng `len` = 1 (`[""]`), `"a"` ⇒ `[, a]`; `s` rỗng + `sep` khác rỗng ⇒ `[]`; khớp **chuỗi con UTF-8** trên biên scalar — `"đ😀x😀"` cắt `"😀"` ⇒ `[đ😀, x😀]`, ZWJ không phải biên đặc biệt; không trap; sugar `s.split_inclusive(sep)`); `str.split_once("a,b,c", ",")` → `Some([a, b,c])` (tách tại **lần xuất hiện đầu** của `sep`, **không** tách các lần sau; `Some` luôn **đúng 2** phần; không khớp/`sep` dài hơn `s`/`s` rỗng + `sep` khác rỗng ⇒ `None`; `sep` rỗng ⇒ `Some([, s])`, `""` + `""` ⇒ `Some([, ])`; đầu/cuối sinh phần rỗng: `"abc"` cắt `"a"` ⇒ `Some([, bc])`, cắt `"c"` ⇒ `Some([ab, ])`; khớp **chuỗi con UTF-8** trên biên scalar — `"đ😀x"` cắt `"😀"` ⇒ `Some([đ, x])`, ZWJ không phải biên đặc biệt; không trap; sugar `s.split_once(sep)`); `str.rsplit_once("a,b,c", ",")` → `Some([a,b, c])` (tách tại **lần xuất hiện cuối** của `sep`, **không** tách các lần trước; `Some` luôn **đúng 2** phần; không khớp/`sep` dài hơn `s`/`s` rỗng + `sep` khác rỗng ⇒ `None`; `sep` rỗng ⇒ `Some([s, ])` — **biên cuối**, khác `split_once`, `""` + `""` ⇒ `Some([, ])`; đầu/cuối sinh phần rỗng: `"abc"` cắt `"a"` ⇒ `Some([, bc])`, cắt `"c"` ⇒ `Some([ab, ])`; khớp **chuỗi con UTF-8** trên biên scalar — `"đ😀x"` cắt `"😀"` ⇒ `Some([đ, x])`, ZWJ không phải biên đặc biệt; không trap; sugar `s.rsplit_once(sep)`); `str.title("hELLo wORLD")` → `Hello World`, `str.title("hello-world")` → `Hello-world`, `str.title("ßig")` → `SSig` (hoa **scalar đầu** mỗi từ, thường phần còn lại; từ tách theo **khoảng trắng Unicode** và khoảng trắng giữ nguyên từng scalar; dấu câu **không** mở từ mới; `ß` nở `SS`); `str.center("ab", 5, "-")` → `-ab--`; `str.pad_left("đ", 3, "-")` → `--đ` (đệm theo **ký tự Unicode**, `fill` rỗng ⇒ trap `VS0501`, `center` dư bên phải); `str.trim_matches("--x--", "-")` → `x`, `str.trim_start_matches("--x--", "-")` → `x--`, `str.trim_end_matches("--x--", "-")` → `--x` (cắt **tập scalar** `chars`, lặp tới scalar không thuộc tập; `chars` rỗng ⇒ nguyên vẹn, hết ⇒ `""`); `str.strip_prefix("banana", "ban")` → `Some(ana)`, `str.strip_suffix("banana", "ana")` → `Some(ban)` (bỏ **một lần** đúng đầu/cuối; không khớp ⇒ `None`; affix rỗng ⇒ `Some(s)`; `"aaa"` bỏ `"a"` ⇒ `Some(aa)`); `str.find("đ😀x", "x")` → `Some(2)`; `str.replace_first("banana", "na", "X")` → `baXna`, `str.replace_first("aaa", "aa", "b")` → `ba`, `str.replace_first("abc", "", "-")` → `-abc` (chỉ thay **lần khớp đầu**, cùng đơn vị **scalar Unicode** với `replace`/`find`; không khớp ⇒ nguyên `s`; `from` rỗng ⇒ chèn `to` một lần ở đầu); `str.replace_last("banana", "na", "X")` → `banaX`, `str.replace_last("aaa", "aa", "b")` → `ab`, `str.replace_last("abc", "", "-")` → `abc-` (chỉ thay **lần khớp cuối**, cùng đơn vị **scalar Unicode** với `replace`/`replace_first`/`rfind`; không khớp ⇒ nguyên `s`; `from` rỗng ⇒ nối `to` một lần ở cuối); `str.replace_n("banana", "na", "X", 1)` → `baXna`, `str.replace_n("aaaa", "aa", "b", 2)` → `bb`, `str.replace_n("abc", "", "-", 2)` → `-a-bc`, `str.replace_n("abc", "a", "b", -1)` → trap `VS0501` (thay tối đa `n` lần khớp **không chồng** đầu tiên, **trái → phải**, đúng Rust `replacen`; `n = 0` ⇒ nguyên `s`, `n` quá số lần ⇒ thay tất cả; `from` rỗng ⇒ chèn tại mọi **biên scalar** theo `n`; `n < 0` ⇒ trap); `str.rfind("banana", "na")` → `Some(4)`; `str.count("aaaa", "aa")` → `2` (offset **scalar Unicode**, `count` **không chồng**; needle rỗng: `Some(0)`/`Some(len)`/`len+1`); `str.matches("banana", "ana")` → `[ana]`, `str.matches("aaaa", "aa")` → `[aa, aa]`, `str.matches("abc", "")` → `[, , , ]` (`len` = 4) (trả **các chuỗi con** khớp `pat`, **đúng** Rust `str::matches`: khớp **không chồng**, trái → phải — `"aaa"` cắt `"aa"` ⇒ `[aa]`; không khớp/`pat` dài hơn `s`/`s` rỗng + `pat` khác rỗng ⇒ `[]`; `pat` rỗng khớp tại **mọi biên scalar** kể cả đầu/cuối — `"abc"` ⇒ 4 phần tử rỗng, `""` + `""` ⇒ **một** phần tử rỗng; khớp **chuỗi con UTF-8** trên biên scalar — `"đ😀x😀"` cắt `"😀"` ⇒ `[😀, 😀]`, ZWJ không phải biên đặc biệt; không trap; sugar `s.matches(pat)`); `str.parse_int("42")` → `Some(42)`, `str.parse_int("0x10")` → `None` (parse thập phân **chặt**, sai/tràn ⇒ `None`); `str.parse_float(".5")` → `Some(0.5)`, `str.parse_float("1e3")` → `Some(1000)`, `str.parse_float("-1e-400")` → `Some(-0)`, `str.parse_float("inf")`/`str.parse_float("1e400")` → `None` (cú pháp thập phân Rust: dấu, `.5`/`5.`, mũ `e`/`E`; **từ chối mọi non-finite** `inf`/`-inf`/`NaN`/tràn ⇒ `None`; underflow thành `±0.0` vẫn `Some`; sai cú pháp/rỗng ⇒ `None`); `str.byte_len("đ😀x")` → `7`, `str.char_count("đ😀x")` → `3`, `str.char_at("đ😀x", 1)` → `Some(😀)`, `str.char_at("đ😀x", -1)`/`str.char_at("abc", 3)`/`str.char_at("", 0)` → `None` (`byte_len` = **byte UTF-8**, `char_count` = **scalar Unicode**, **không** phải grapheme; `char_at` = scalar thứ `i` **zero-based**, âm/quá dài/rỗng ⇒ `None`, **không trap**, **không** cắt byte; `is_empty` cho `str`/`list`/`map`; `str.is_ascii("abc\n\0")` → `true`, `str.is_ascii("abcđ")` → `false` — đúng ⇔ **mọi byte** thuộc `0x00..=0x7F`, rỗng ⇒ `true`, sugar `s.is_ascii()`); `str.is_ascii_digit("123")` → `true`, `str.is_ascii_digit("١٢٣")` → `false`, `str.is_ascii_digit("")` → `false` — bốn vị từ ASCII: đúng ⇔ **không rỗng** và **mọi scalar** là ASCII thuộc nhóm (`digit` chỉ `0-9`; `alphabetic` chỉ `A-Z`/`a-z`; `alphanumeric` hợp hai tập; `whitespace` đúng ASCII whitespace của Rust: space, `\t`, `\n`, `\r`, FF `\x0C` — **VT `\x0B` ⇒ `false`**, NBSP/emoji/chữ số Unicode/NUL ⇒ `false` cả bốn; rỗng ⇒ `false`, **khác** `is_ascii("")` ⇒ `true`; sugar `s.is_ascii_digit()`/…); `str.is_alphabetic("Nguyễn")` → `true`, `str.is_alphabetic("abc123")` → `false`; `str.is_blank("")` → `true`, `str.is_blank(" \t\r\n")` → `true`, `str.is_blank(" a ")` → `false` (rỗng hoặc **mọi scalar** `char::is_whitespace` ⇒ `true`; ZWSP/BOM/MVS/dấu kết hợp **không** phải khoảng trắng; sugar `s.is_blank()`); `str.split_terminator("a,b,", ",")` → `[a, b]`; `str.parse_bool("true")` → `Some(true)`, `str.parse_bool("True")` → `None` (chỉ **đúng** `true`/`false`, phân biệt hoa thường); `str.to_fixed(3.14159, 2)` → `Ok(3.14)`, `str.to_fixed(2.0, 0)` → `Ok(2)`, `str.to_fixed(-0.0, 2)` → `Ok(-0.00)`, `str.to_fixed(1.0, 18)` → `Err(...)` (`n` trong `0..=17`, ngoài miền ⇒ **Err dữ liệu** không trap; làm tròn theo biểu diễn nhị phân, `NaN` ⇒ `NaN`, `±inf` ⇒ `inf`/`-inf`); `str.chars("đ😀x")` → `[đ, 😀, x]` (scalar Unicode, không grapheme); `str.from_chars(["a","b"])` → `Ok(ab)`, `str.from_chars(["ab"])` → `Err(...)` (mỗi phần tử đúng 1 scalar, sai ⇒ Err nêu chỉ số) |
| `std/path` | `join` `join_all` `ancestors` `components` `basename` `dirname` `ext` `stem` `is_absolute` `is_relative` `normalize` `relative` `strip_prefix` `with_extension` `with_file_name` `with_stem` | `path.join("a","b")` → `a/b`; `path.is_absolute("/a")` → `true`, `path.is_absolute("")` → `false` (**đúng** quy tắc **từ vựng** của `path.is_absolute`: cùng helper/cờ nền tảng, rỗng ⇒ **không** tuyệt đối, `//` ⇒ tuyệt đối, `\`/NUL là ký tự **thường**, không đĩa/`cwd`/symlink; **không sugar** — luôn gọi `path.is_absolute(p)`); `path.is_relative("a/b")` → `true`, `path.is_relative("")` → `true`, `path.is_relative("/a")`/`path.is_relative("//")` → `false` (**đúng** phần bù **từ vựng** của `path.is_absolute`: cùng quy tắc POSIX, không đĩa/`cwd`; rỗng ⇒ tương đối; `\`/NUL là ký tự **thường**; **không sugar** — luôn gọi `path.is_relative(p)`); `path.join_all(["a","b","c"])` → `a/b/c`, `path.join_all([])` → `""` (nối **list[str]** trái→phải bằng **đúng** quy tắc `path.join`: gấp trái, `[]` ⇒ rỗng, một phần tử ⇒ chính nó, thành phần tuyệt đối ở giữa/cuối **thay** phần đã ghép, thành phần rỗng theo `path.join` (`["a",""]` ⇒ `a/`), `/` cuối của acc bị bỏ khi ghép tiếp; **không sugar** — luôn gọi `path.join_all(parts)`); `path.ancestors("/a/b")` → `[/a/b, /a, /]`, `path.ancestors("a//b")` → `[a//b, a, ]` (chuỗi **tổ tiên từ vựng** POSIX **gồm chính `p`**: bỏ **mọi** `/` cuối trừ gốc (`"/"`/`"//"`/`"///"` ⇒ `[/]`), phần tử đầu = `p` đã bỏ `/` cuối; mỗi bước bỏ thành phần cuối **kể cả** `/` phân cách rồi bỏ `/` cuối của prefix (trừ gốc), dừng ở gốc `/` — **không** thêm `""` — hoặc thêm `""` khi hết `/`; `""` ⇒ `[""]` (đúng **một** phần tử rỗng), `"a"` ⇒ `[a, ]`, `"a/b/c"` ⇒ `[a/b/c, a/b, a, ]`, `"a/b/"` ⇒ `[a/b, a, ]`, `"/a/b"` ⇒ `[/a/b, /a, /]`, `"//srv/share"` ⇒ `[//srv/share, //srv, /]` (`//` đầu **không** gộp); giữ **nguyên văn** `.`/`..` (`"."` ⇒ `[., ]`, `"../a/b"` ⇒ `[../a/b, ../a, .., ]`), **không** chuẩn hoá; không chạm đĩa/`cwd`/symlink, `\`/NUL là ký tự **thường**, Unicode giữ từng scalar; **không sugar** — luôn gọi `path.ancestors(p)`); `path.components("/a//b/./c/..")` → `[/, a, b, ., ..]`, `path.components("")` → `[]` (tách **từ vựng** POSIX thành **thành phần**: rỗng ⇒ `[]`; tuyệt đối ⇒ phần tử đầu **`"/"`**, `"/"`/`"//"`/`"///"` ⇒ `[/]`, `"//srv/share"` ⇒ `[/, srv, share]` (gộp `/` đầu); chia theo `/`, **bỏ** thành phần rỗng giữa/cuối (`"a//b/"` ⇒ `[a, b]`, `"a/"` ⇒ `[a]`); giữ **nguyên văn** `.`/`..`, **không** chuẩn hoá (`"./a"` ⇒ `[., a]`, `"a/../b"` ⇒ `[a, .., b]`, `"a/.."` ⇒ `[a, ..]`, `"a/../.."` ⇒ `[a, .., ..]`); không chạm đĩa/`cwd`/symlink, `\`/NUL là ký tự **thường**, Unicode giữ từng scalar; **không sugar** — luôn gọi `path.components(p)`); `path.normalize("/a//b/./c/../d/")` → `/a/b/d` (chuẩn hoá **từ vựng** POSIX, thuần chuỗi: gộp `/`, bỏ `.`, `..` phân giải với thành phần thường trước; `../a` giữ `..`, `/..` → `/`; rỗng ⇒ `.`, chỉ toàn `/` ⇒ `/`; bỏ `/` cuối trừ gốc; `\` và NUL là ký tự **thường**; sugar `p.normalize()`); `path.relative("a/b", "a/c")` → `../c`, `path.relative("/a/b", "/a/c/d")` → `../c/d` (tương đối **từ vựng** POSIX: chuẩn hoá hai đầu bằng **cùng** logic `normalize`, bỏ tiền tố chung, phát `..` cho mỗi thành phần `from` còn lại rồi nối phần `to`; cùng loại ⇒ kết quả **tương đối**, kể cả hai tuyệt đối; trộn tuyệt đối/tương đối ⇒ trả `to` đã chuẩn hoá, **không** dùng `cwd`; `..` là thành phần **thường** khi so tiền tố; rỗng ⇒ `.`; **không sugar** — luôn gọi `path.relative(from, to)`); `path.with_extension("a/b.txt", "md")` → `a/b.md`, `path.with_extension("a/b", "txt")` → `a/b.txt`, `path.with_extension("a/b.txt", "")` → `a/b` (thay/đặt/bỏ phần mở rộng **cuối** của **thành phần cuối**, thuần chuỗi: có ext ⇒ thay; chưa có ext ⇒ nối `.` + ext; ext rỗng ⇒ xoá **kể cả** dấu chấm, không ext + rỗng ⇒ nguyên văn; tên bắt đầu `.` **không** có ext theo `path.ext` (`".gitignore"` + `txt` ⇒ `.gitignore.txt`, `.a.b` + `txt` ⇒ `.a.b.txt`); dấu chấm trong **thư mục** không phải ext; `/` cuối bị bỏ khi có tên tệp (`"a/b/"` + `md` ⇒ `a/b.md`, + `""` ⇒ `a/b`); **không có tên tệp** (`""`, `/`, `.`, `..`, `a/..`) ⇒ nguyên văn; `ext` dùng **nguyên văn** (`"a"` + `".md"` ⇒ `a..md`; `"foo."` + `txt` ⇒ `foo..txt` vì `path.ext("foo.")` = `""`); **không sugar** — luôn gọi `path.with_extension(p, ext)`); `path.with_file_name("a/b.txt", "c")` → `a/c`, `path.with_file_name("a/b.txt", "")` → `a/` (thay **toàn bộ** thành phần cuối — tên tệp **kể cả** ext — bằng `name` **nguyên văn**, **thuần chuỗi**: giữ tiền tố **nguyên văn**, `a//b` + `c` ⇒ `a//c`, `a/./b` + `c` ⇒ `a/./c`; tên rỗng ⇒ **bỏ** thành phần cuối và giữ `/` của tiền tố; `name` không bị kiểm/chuẩn hoá — chứa `/`, `.`/`..`, `\`, NUL, dấu cách, Unicode đều nối nguyên văn, tên tuyệt đối **nối** chứ không thay cả đường dẫn (`a/b.txt` + `/x` ⇒ `a//x`, khác Rust `/x`); `/` cuối của `p` bị bỏ khi có tên tệp (`"a/b/"` + `c` ⇒ `a/c`, `"a/"` + `c` ⇒ `c`); **không có tên tệp** (`""`, `/`, `///`, `.`, `..`, `a/..`, `a/.`, `a/b/.`, `a/b/..`, gốc ổ Windows) ⇒ `p` **nguyên văn**, bỏ qua `name` — khác Rust; phần bị thay là **đúng** `path.basename(p)`, tiền tố là các byte còn lại trước nó (không dùng `path.dirname` vì hàm đó bỏ `/` cuối/đổi `.`); **không sugar** — luôn gọi `path.with_file_name(p, name)`); `path.with_stem("a/b.txt", "c")` → `a/c.txt`, `path.with_stem("a/b", "c")` → `a/c`, `path.with_stem("a/b.txt", "")` → `a/.txt` (thay **stem** của **thành phần cuối**, thuần chuỗi, **giữ nguyên** phần mở rộng hiện có: stem lấy **đúng** `path.stem`, ext lấy **đúng** `path.ext`; chưa có ext ⇒ thay **toàn bộ** tên; stem rỗng vẫn giữ `.` + ext, không ext + stem rỗng ⇒ tên rỗng (`"a/b"` ⇒ `a/`); tên bắt đầu `.` **không** có ext (`.gitignore` + `c` ⇒ `c`, `.a.b` + `c` ⇒ `c`, khác Rust `c.b`); `foo.` + `c` ⇒ `c` (khác Rust `c.`); `/` cuối bị bỏ khi có tên tệp; **không có tên tệp** (`""`, `/`, `.`, `..`, `a/..`, `a/.`) ⇒ nguyên văn — khác Rust; tiền tố giữ **nguyên văn** (`a//b` + `c` ⇒ `a//c`, `a/./b` + `c` ⇒ `a/./c`); stem không bị kiểm (`x/y`, `c.d`, `\`, NUL dùng nguyên văn); **không sugar** — luôn gọi `path.with_stem(p, stem)`); `path.strip_prefix("a/b/c", "a")` → `Some(b/c)` (`("a/b","a/b")` → `Some()`, `("abc","ab")` → `None`, `("a/bc","a/b")` → `None`, `("a//b","a")` → `Some(/b)`, `("a/./b","a")` → `Some(./b)`; cắt theo **thành phần**, không chuẩn hoá; **không sugar**) |
| `std/time` | `now_ms` `monotonic_ms` `monotonic_ns` `format` `format_utc` `parse_utc` `parse_with` `from_utc` `weekday` `add_days` `parts` `sleep_ms` `parse_duration` `format_duration` | `time.format_utc(0)` → `"1970-01-01T00:00:00.000Z"`; `time.parse_utc("2026-12-08T00:00:00Z")` → `Ok(ms)`; `time.sleep_ms(20)` → `Ok(())` (sync-only; âm/vượt 24 h ⇒ `Err`; frame async ⇒ `Err`); `time.parse_duration("1h30m")` → `Ok(5400000)`; `time.format_duration(1500)` → `Ok("1s500ms")` |
| `std/crypto` | `sha256` `sha256_bytes` `sha512` `sha512_bytes` `hmac_sha256` `hmac_sha512` `ct_eq` `hex_encode` `hex_decode` `random_bytes` `random_token` `uuid_v4` | `crypto.sha256("abc")`, `crypto.sha512("abc")`, `crypto.hmac_sha512(key, msg)`, `crypto.ct_eq(a, b)` (so sánh thời gian hằng) |
| `std/hash` | `crc32` | `hash.crc32(bytes.from_str("123456789"))` → `3421780262` (CRC-32 IEEE, không dùng cho bảo mật) |
| `std/math` | `abs` `abs_int` `min_int` `max_int` `clamp_int` `signum_int` `min` `max` `clamp` `floor` `ceil` `round` `trunc` `sqrt` `pow` `exp` `ln` `log10` `log2` `sin` `cos` `tan` `tanh` `sinh` `cosh` `asinh` `acosh` `atanh` `exp2` `asin` `acos` `atan` `atan2` `cbrt` `hypot` `is_nan` `is_inf` `signum` `is_finite` `gcd` `lcm` `is_prime` `pi` `e` | `math.sqrt(9.0)` → `3.0`, `math.clamp(5.0, 1.0, 3.0)` → `3.0`, `math.abs_int(-7)` → `7` (`abs_int(i64::MIN)` trap `VS0507`; `min`/`max` theo minNum — một đối số `NaN` ⇒ đối số còn lại, `clamp`/`abs` lan truyền `NaN`); `math.gcd(12,18)` → `6` (nhận `i64::MIN` qua `unsigned_abs`; `gcd(i64::MIN,0)` trap `VS0507`); `math.lcm(4,6)` → `12`, `math.lcm(0,5)` → `0`, `math.lcm(9223372036854775807,2)` → trap `VS0507` (tràn, không wrap); `math.is_prime(97)` → `true`, `math.is_prime(1)` → `false` (Miller–Rabin tất định 12 cơ số, đúng mọi `u64`); `math.signum(-0.0)` → `-0` (giữ dấu; `NaN`→`NaN`, `±inf`→`±1`), `math.is_finite(-0.0)` → `true`, `math.is_finite(1.0/0.0)`/`math.is_finite(0.0/0.0)` → `false`; `math.sinh(-0.0)` → `-0` (`asinh` cũng giữ dấu), `math.acosh(0.5)` → `NaN`, `math.atanh(1.0)` → `inf`, `math.exp2(10.0)` → `1024.0` |
| `std/base64` | `encode` `encode_bytes` `encode_url` `decode` `decode_bytes` `decode_url` `encode_str` `decode_str` | `base64.encode_str("foo")` → `Zm9v`; `base64.encode_bytes(b"foo")` → `"Zm9v"`; `base64.decode_bytes("Zm9v")` → `Ok(b"foo")`; `base64.encode_url([251, 255])` → `Ok("-_8")`; encode/encode_url/decode trả `Result`, dữ liệu sai (byte ngoài 0..=255, decode hỏng) ⇒ `Err`, không trap |
| `std/proc` | `run` `run_with` `run_out` `run_with_out` `spawn` `spawn_with` `pid` `exit` | `proc.run("/bin/echo", ["hi"], "")` → `Ok(map)` với `stdout="hi\n"`, `code="0"`, `ok="true"`; `proc.run_with(cmd, args, stdin, cwd, env)` đặt thêm thư mục + biến môi trường (`cwd=""` giữ nguyên); `proc.run_out`/`proc.run_with_out` trả `Result[ProcOut, Error]` với `ProcOut{code: int, stdout: str, stderr: str}` (`code == 0` tương đương `ok`); exit ≠ 0 vẫn `Ok`; timeout/allowlist do host; thiếu host/`cap[Proc]` ⇒ `VS0604` |
| `std/regex` | `is_valid` `is_match` `find` `find_all` `group` `replace_first` `replace_all` `split` `captures` `captures_all` `escape` | `regex.is_valid("\\d+")` → `true`; `regex.find("\\d+", "a12")` → `Ok(Some("12"))`; `regex.escape("a.b*")` → `a\.b\*`; `regex.captures("(\\w+)-(\\d+)", "a-12")` → `Ok(Some("a-12"), Some("a"), Some("12"))`; `regex.replace_all("\\s+", "a  b", "-")` → `Ok("a-b")`; mẫu hỏng ⇒ `Err` (trừ `is_valid`) |
| `std/csv` | `parse` `encode` `parse_with` `encode_with` `column` `column_index` `records` `encode_records` `stream` | `csv.parse("a,\"b,c\"\r\n")` → `Ok([["a", "b,c"]])`; `csv.encode([["x\"y", "a,b"]])` → `"\"x\"\"y\",\"a,b\""` (CRLF giữa hàng, quote kép); `csv.parse_with(s, "\t")`/`csv.encode_with(rows, "\t")` cho TSV/`;` (delimiter một ký tự, sai ⇒ `Err`); `csv.records(rows)` → `list[map[str,str]]` (header nguyên văn, trùng tên last-wins, hàng ngắn pad `""`); `csv.encode_records(recs, cols)` → CSV có header theo `cols` (thiếu khoá `""`, thừa bỏ, `cols` rỗng ⇒ `Err`) |
| `std/url` | `encode` `decode` `parse` `parse_query` `build_query` `join` | `url.encode("a b")` → `"a%20b"`; `url.decode("a%20b")` → `Ok("a b")` (`%` hỏng ⇒ `Err`); `url.build_query(url.parse_query("b=x+y&a=1"))` → `"a=1&b=x%20y"` (sắp khoá); `url.parse("https://x:80/a")["host"]` → `"x"`; `url.join("http://a/b/c", "../g")` → `Ok("http://a/g")` |
| `std/rand` | `seeded` `int` `float` `bool` `bytes` `uuid` `choice` `shuffle` | `rand.seeded(42)` → `Ok(())`; `rand.int(1, 6)` → `[1,6]`; `rand.float()` → `[0,1)`; `rand.bytes(4)` → `list[int]` 0..255; `rand.uuid()` → UUID v4 hình thức; `rand.choice(["a","b"])` → `T?`; `rand.shuffle([1,2,3])` (PRNG tất định, **không phải CSPRNG**; `choice([])` ⇒ `None`) |
| `std/env` | `get` `has` `vars` `os` `arch` `home_dir` `temp_dir` `get_or` `require` `parse` | `env.get("HOME")` → `Some(/home/user)`; `env.has("HOME")` → `true`; `env.os()` → `linux`; `env.vars()` → `map[str, str]` sắp theo tên; `env.temp_dir()` → `Ok(/tmp)`; `env.get_or("X","m")` → `str`; `env.require("X")` → `Err` nếu thiếu; `env.parse("A=1\nB=\"x\"")` → `Ok(map)` (.env; `#` comment, `export`, quote đơn/kép, last-wins) (`get`/`home_dir` trả `str?`; thiếu host/WASI ⇒ `VS0604`) |
| `std/io` | `eprint` `eprintln` `is_tty` `read_line` `read_stdin` | `io.eprint("x")`/`io.eprintln("y")` ghi **stderr** (không vào stdout); `io.is_tty()` → `false` khi stdout bị pipe; `io.read_line()` đọc một dòng (bỏ xuống dòng cuối; EOF ⇒ `Ok("")`; trên web đọc từ ô dữ liệu đầu vào); `io.read_stdin()` → `Ok(str)` tới EOF (cap 8 MiB, UTF-8 lossy, frame async ⇒ `Err`); lỗi ghi ⇒ `Err`, không trap; thiếu host ⇒ `VS0604` |
| `std/bytes` | `len` `slice` `concat` `get` `from_str` `from_list` `from_hex` `to_str` `hex` `list` `starts_with` `ends_with` `index_of` `read_u16/32/64_le/be` `write_u16/32/64_le/be` | `bytes.get(b"abc", 1)` → `Some(98)`, `bytes.get(b"abc", 9)` → `None`; `bytes.hex(bytes.from_str("abc"))` → `"616263"` (sugar `b.hex()` ≡ `bytes.hex(b)`, R5c); `bytes.to_str(b"\xff")` → `Err`; `bytes.slice(b"abcd", -2, 99)` → `b"cd"`; `bytes.list(b"\x00\xff")` → `[0, 255]`; `bytes.from_hex("00ff")` → `Ok(b"\x00\xff")` |
| `std/bit` | `band` `bor` `bxor` `bnot` `shl` `shr` `ushr` | `bit.band(6, 3)` → `2`; `shr` số học / `ushr` logic; đếm dịch chuyển ngoài `0..63` ⇒ `Err` dữ liệu (`Result[int, Error]`) |
| `std/term` | `supports_color` `paint` `table` `width` | `term.paint("ok", "green")` (tôn trọng `NO_COLOR`/`CLICOLOR=0`/`TERM=dumb`); `term.table(...)`; `term.width(s)` |
| `std/text` | `normalize` `casefold` `graphemes` `word_count` | `text.normalize("ệ", "NFD")` → `Ok(...)` (NFC/NFD/NFKC/NFKD; form lạ ⇒ `Err`); `text.casefold(s)` **xấp xỉ** full casefold (lowercase Unicode + `ß`/`ẞ`→`ss`, `ς`→`σ`; chưa gộp `ﬁ`/`ﬀ`); `text.graphemes(s)` **xấp xỉ** UAX #29 (combining/variation selector/emoji modifier/tag/ZWJ/cờ CRLF; giới hạn Hangul jamo/Indic/keycap/GB9c); `text.word_count(s)` đếm từ theo khoảng trắng Unicode |
| `std/compress` | `gzip_encode` `gzip_decode` `zlib_encode` `zlib_decode` | trên `bytes`; gzip RFC 1952 dùng `MultiGzDecoder` (nhiều member nối tiếp), zlib RFC 1950; đầu ra giải nén trần **64 MiB** chống zip-bomb, dữ liệu hỏng/vượt trần ⇒ `Err(Error)` |
| `std/log` | `debug` `info` `warn` `error` `with_fields` | `log.info("xin chào")` → `[info] xin chào` (stderr); `log.with_fields("warn", "x", {"a": "1"})` → `[warn] x a=1`; `VIS_LOG_LEVEL=debug`, `VIS_LOG_FORMAT=json` |
| `std/ini` | `parse` `encode` | `ini.parse("[a]\nx=1")` → `Ok({"a.x":"1"})`; `ini.encode({"a.x":"1"})` → `"[a]\nx=1\n"` (comment `;`/`#`, quote đơn/kép; section chứa `.`, khoá không) |
| `std/semver` | `is_valid` `compare` | `semver.is_valid("1.2.3")` → `true`, `semver.is_valid("01.2.3")` → `false`; `semver.compare("1.0.0-alpha", "1.0.0")` → `Ok(-1)`, `semver.compare("1.0.0", "1.0.0+build")` → `Ok(0)` (SemVer 2.0.0; build không tham gia thứ tự; chuỗi sai ⇒ `Err` dữ liệu) |
| `std/args` | `parse` `help` | `args.parse(["-v","in.txt","--port=8080"], ["verbose|v:flag","port|p:int=80"])` → `Ok({positionals:["in.txt"], flags:{verbose:true}, values:{port:8080}})`; `args.help("vis", spec)` → chuỗi tất định |
| `std/toml` | `decode` `encode` | `toml.decode("a = 1\n[b]\nc = true")` → `Ok(Obj)`; `toml.encode(j)` → `Ok(str)` (root phải `Obj`, `Null` ⇒ `Err`; date/time chưa hỗ trợ) |
| `std/json` | `encode` `encode_lines` `decode` `decode_lines` `decode_lines_stream` `encode_pretty` `get_path` `get_path_str` `get_path_int` `get_path_bool` `get_path_float` `get_path_list` `get_path_map` `set_path` `remove_path` `set_pointer` `remove_pointer` `as_str` `as_int` `as_float` `as_bool` `as_list` `as_map` `is_null` `pointer` `pointer_str` `pointer_int` `pointer_bool` `pointer_float` `merge_patch` | `json.decode_lines("1\n{\"a\":2}\n")` → `Ok([Num(1), Obj({\"a\": Num(2)})])`; `json.encode_lines([...])` nối compact bằng `\n`, không newline cuối; `json.decode("[1,2]")` → `Ok(Arr([Num(1), Num(2)]))`; `json.get_path(j, "a.b.0")` → `Json?` (dot-path; gốc `""`; sai/thiếu ⇒ `None`); `json.as_int(Num(1))` → `Some(1)`, `json.as_float(Num(1))` → `Some(1.0)`; `as_list/as_map` trả `Option`; `is_null(Null)` → `true`; `json.pointer(j, "/a~1b/0")` → `Json?` (RFC 6901); `json.merge_patch(j, patch)` → `Json` (RFC 7386, `Null` xoá khoá) |
| `std/net` | `listen` `local_addr` `connect` `connect_timeout` `accept` `accept_timeout` `read` `write` `close` `close_listen` | TCP **chỉ loopback** (`localhost`/`127.0.0.0/8`/`::1`) qua `cap[Net]`, thiếu host/cap ⇒ `VS0604`; tay cầm mờ `C<n>`/`L<n>`; `connect` mặc định 1000 ms, `accept` mặc định chặn vô hạn, `read(h, max, ms)` ≤ 8 MiB/lần và EOF ⇒ `Ok("")`; hết giờ/lỗi mạng ⇒ `Err` dữ liệu (không trap) |
| `std/http` | `get` `get_json` `head` + `get_timeout` `head_timeout`; **v2** `get_resp` `get_resp_timeout` `request` `request_timeout` `post` `post_json` `put` `patch` `delete` `get_json_timeout` `json` `resp` `resp_bytes` `serve` `serve_once` | mặc định 5000 ms (`*_timeout` đổi hạn); HTTP/1.1 keep-alive & HTTP/2, `gzip` chống zip-bomb (trần giải nén 8 MiB), chunked; `http://` đồng bộ chỉ loopback, `https://` TLS qua `cap[Net]`; `get` chỉ 2xx + theo redirect GET ≤5, `head` không redirect; `get_resp`/`request`/`post`/`post_json`/`put`/`patch`/`delete` trả `Ok` mọi mã, **không tự theo redirect**, `HttpResp = {status, headers (khoá thường), body}`; trần phản hồi 8 MiB, header 64 KiB, thân request 8 MiB ⇒ vượt `Err`; header CR/LF bị từ chối; method mới trên async trả `Err` rõ |
| `std/sqlite` | `open` `open_with` `close` `execute` `execute_batch` `query` `query_one` `as_int` `as_str` `as_float` `as_bool` `row_maps` `row_map` `transaction` `explain` `tables` `table_exists` `index_exists` `columns` `indexes` `index_columns` `primary_keys` `schema_sql` `data_version` `schema_version` `user_version` `application_id` `journal_mode` `database_list` `last_insert_rowid` `changes` `begin` `commit` `rollback` `in_transaction` | `sqlite.query_one(h, "SELECT a FROM t WHERE a = ?", [SqlValue.Integer(1)])` → `Ok(RowSet)` tối đa 1 hàng; `sqlite.execute_batch(h, "CREATE TABLE t (a); INSERT INTO t VALUES ('x;y');")` → `Ok(2)` (tách `;` ngoài chuỗi/comment); `sqlite.explain(h, "SELECT a FROM t WHERE a = ?", [SqlValue.Integer(1)])` → `Ok(RowSet)` 4 cột `id,parent,notused,detail`; `sqlite.tables(h)` → `Ok([Alpha, v_alpha])` (tên bảng/view schema chính, sắp **byte**, bỏ `sqlite_%`, giữ hoa/thường); `sqlite.table_exists(h, "t")` → `Ok(true)` (bảng **hoặc view** schema chính tên đúng qua `sqlite_master` `type IN ('table','view')`; tên **bind tham số**, so khớp **BINARY** — phân biệt hoa/thường; thiếu/index/trigger/TEMP ⇒ `Ok(false)`; `sqlite_%` theo truy vấn — `sqlite_sequence` ⇒ `true`, `sqlite_master`/autoindex ⇒ `false`); `sqlite.index_exists(h, "i_t")` → `Ok(true)` (index **schema chính** tên đúng qua `sqlite_master` `type = 'index'`; tên **bind tham số**, so khớp **BINARY** — phân biệt hoa/thường; thiếu/rỗng/bảng/view/trigger/TEMP ⇒ `Ok(false)`; autoindex `sqlite_autoindex_%` theo truy vấn — đúng tên ⇒ `true`); `sqlite.columns(h, "t")` → `Ok([zeta, alpha])` (tên cột schema chính theo **thứ tự khai báo**, tên đối tượng **bind tham số**, thiếu ⇒ `Ok([])`); `sqlite.indexes(h, "t")` → `Ok([Alpha_idx, zeta_idx])` (tên index **người dùng tạo** của bảng schema chính, sắp **byte**, bỏ autoindex `sqlite_autoindex_%`, tên bảng **bind tham số**, thiếu/view ⇒ `Ok([])`); `sqlite.index_columns(h, "i_ba")` → `Ok([b, a])` (cột của index schema chính theo **thứ tự index** `(b, a)`, **không** sắp alphabet; tên index **schema-global** — index bảng khác vẫn thấy theo tên; mục **biểu thức** bị **bỏ qua**, index thiếu/autoindex/TEMP ⇒ `Ok([])`; tên index **bind tham số**); `sqlite.primary_keys(h, "t")` → `Ok([id])` (tên cột **khoá chính** của bảng schema chính theo **thứ tự khoá** `pk` 1..N — `PRIMARY KEY (b, a)` ⇒ `[b, a]`, **không** sắp alphabet; tên bảng **bind tham số**; không PK/view/thiếu ⇒ `Ok([])`); `sqlite.schema_sql(h, "t")` → `Ok(Some(CREATE TABLE t (a TEXT)))` (văn bản SQL khai báo của table/view/index/trigger **schema chính** theo **tên** bind, **phân biệt hoa/thường**; thiếu/`sql` NULL như autoindex ⇒ `Ok(None)`); `sqlite.data_version(h)` → `Ok(1)` (bộ đếm **theo connection** đọc qua `PRAGMA data_version`, **chỉ đọc**; tăng khi **connection khác** commit thay đổi vào **cùng** database — ghi dữ liệu hoặc DDL; **không** đổi vì ghi/DDL/commit transaction của **chính** connection; thay đổi **chưa commit**/`ROLLBACK` của connection khác **không** đổi; `:memory:` mỗi connection một database **riêng** nên không quan sát được thay đổi của nhau — phải mở **cùng tệp**; connection mới ⇒ `1` (probe; hợp đồng chỉ hứa `0..=i32::MAX` — giá trị âm/ngoài phạm vi từ host/dữ liệu lạ ⇒ `Err(Error)`); TVF `pragma_data_version` bị bảng người dùng trùng tên che nhưng pragma **không**; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`); `sqlite.schema_version(h)` → `Ok(1)` (schema cookie `schema_version` của **schema chính** (`main`) đọc qua `PRAGMA schema_version`, **chỉ đọc**; mỗi lời gọi đọc lại nên DDL trên **cùng connection** làm giá trị **tăng** — `CREATE TABLE` ⇒ tăng, truy vấn chỉ đọc/ghi dữ liệu ⇒ **không** đổi; DDL bảng **TEMP** chỉ đổi `temp.schema_version` nên cookie `main` **không** đổi; `:memory:` mới ⇒ `0`, DB tệp có thể bắt đầu ở số **không âm** bất kỳ; lỗi handle/host ⇒ `Err(Error)`); `sqlite.user_version(h)` → `Ok(0)` (số **ứng dụng tự định nghĩa** trong header tệp DB đọc qua `PRAGMA user_version`, **chỉ đọc** — không ghi/DDL; `:memory:` mới ⇒ `0`; DDL `CREATE TABLE`/index/view/drop và ghi dữ liệu ⇒ **không** đổi; giá trị **lưu theo tệp** — đóng/mở lại vẫn nguyên; hợp đồng `0..=i32::MAX` — giá trị âm/ngoài phạm vi ở tệp do công cụ ngoài tạo ⇒ `Err(Error)`; authorizer **chặn** ghi `PRAGMA user_version = …`; bảng người dùng trùng tên TVF `pragma_user_version` **không** che pragma; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`); `sqlite.application_id(h)` → `Ok(0)` (định danh **ứng dụng** 32-bit trong header tệp DB đọc qua `PRAGMA application_id`, **chỉ đọc**; `:memory:` mới ⇒ `0`; DDL/ghi dữ liệu ⇒ **không** đổi; giá trị **lưu theo tệp** — đóng/mở lại vẫn nguyên; hợp đồng `0..=i32::MAX` — giá trị âm/ngoài phạm vi ở tệp do công cụ ngoài tạo ⇒ `Err(Error)`; authorizer chỉ cho **đọc**, ghi `PRAGMA application_id = …` bị chặn; bảng người dùng trùng tên TVF `pragma_application_id` **không** che pragma; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`); `sqlite.journal_mode(h)` → `Ok(memory)` (chế độ journal **hiện tại** của connection đọc qua `PRAGMA journal_mode` **không tham số**, **chỉ đọc**; `:memory:` mới ⇒ `memory`, tệp mới ⇒ `delete`, đọc lặp **không** đổi mode; hợp đồng **không** hứa danh sách đóng — chuỗi SQLite trả (`delete`/`truncate`/`persist`/`memory`/`wal`/`off`) trả **nguyên văn**; ghi `PRAGMA journal_mode = …` bị authorizer chặn; TVF `pragma_journal_mode` có thể bị bảng trùng tên che nhưng pragma **không**; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`); `sqlite.database_list(h)` → `Ok([RowSet, …])` (danh sách database gắn với connection, **chỉ đọc** qua `PRAGMA database_list` không bind; **mỗi hàng** thành **một** `RowSet` `columns = [seq, name, file]` + `rows` đúng **một** hàng, ô giữ nguyên `SqlValue`, sắp theo `seq` tăng dần; bundled SQLite 3.50.2 trả `main` (`seq 0`, `file` = đường dẫn tệp hoặc `""` với `:memory:`) + `temp` (`seq 1`, `file` rỗng), **không** lọc `temp`; `ATTACH`/`DETACH` vẫn bị authorizer chặn nên danh sách không tăng qua `sqlite.execute` — ghi `PRAGMA database_list = …` cũng bị chặn; lỗi handle/host/kết quả sai hình dạng ⇒ `Err(Error)`)  ; `sqlite.open(":memory:")` → `Ok(h)` (handle `str`; mặc định tạo tệp + chờ khoá 5 giây, `open_with(path, create, busy_ms)` chỉnh cả hai); `sqlite.close(h)` → `Ok(())` (dùng lại handle đã đóng ⇒ `Err(Error)` "handle đã đóng"); `sqlite.execute(h, "INSERT … (?, ?)", [SqlValue.Integer(1), SqlValue.Text("a")])` → `Ok(n)` số hàng thay đổi (`CREATE` ⇒ `Ok(0)`, `DELETE` không khớp ⇒ `Ok(0)`), tham số `?` phải đủ/đúng số (`thiếu/thừa ⇒ Err` "SQL cần N tham số"); `sqlite.query(h, sql, params)` → `Ok(RowSet)` với `columns`/`rows` (mỗi ô `SqlValue`: `Integer`/`Real`/`Text`/`Blob`/`Null`); `sqlite.last_insert_rowid(h)` → `Ok(rowid)` của lần INSERT gần nhất; `sqlite.changes(h)` → `Ok(n)` số hàng lần DML gần nhất thay đổi; `sqlite.begin(h)`/`commit(h)`/`rollback(h)` → `Ok(())` đúng nghĩa BEGIN/COMMIT/ROLLBACK; `sqlite.in_transaction(h)` → `Ok(false|true)`. **Bẫy NULL:** dựng `SqlValue.Null()` có ngoặc, pattern khớp viết `Null:` trần; lỗi SQL/handle/host đều là `Err(Error)` — in bằng `e.message`. |

Method trên giá trị (không cần `use`):

| Kiểu | Method ✔ |
|---|---|
| `list` | `len` `get` `first` `last` `push` `map` `filter` `each` `sum` `join` `enumerate` `any` `all` `find` `is_empty` + sugar `sort` `sort_by` `take` `drop` `chunk` `chunks_exact` `windows` `concat` `reverse` `unique` `zip` `min` `max` `index_of` `last_index_of` `contains` `binary_search` `product` `mean` `median` `sum_float` `min_float` `max_float` — `map`/`filter` **trả list ngay** (eager); `sum` là method **lõi** (vẫn nhận `list[float]`; trên `list[int]` cộng checked như `list.sum`), `product` là sugar R5c của `list.product` (chỉ `list[int]`), `mean` là sugar R5c của `list.mean` (chỉ `list[float]`, trả `float?`; rỗng ⇒ `None`), `median` là sugar R5c của `list.median` (chỉ `list[float]`, trả `float?`; rỗng/`NaN` ⇒ `None`), `sum_float` là sugar R5c của `list.sum_float` (chỉ `list[float]`, trả `float`; rỗng ⇒ `0`; hạt giống `+0.0` nên mọi tổng 0 đều `+0`), `min`/`max` là sugar R5c của `list.min`/`list.max` (trả `T?`; rỗng ⇒ `None`; NaN/không so được trap), `min_float`/`max_float` là sugar R5c của `list.min_float`/`list.max_float` (chỉ `list[float]`, trả `float?`; rỗng/`NaN` ⇒ `None`; `±0` giữ dấu khi là cực trị duy nhất, có cả hai ⇒ phần tử đầu) **[ĐÃ CÓ]** |
| `stream[T]` | `xs.stream()` trả stream kéo lười; **8 method lõi**: `map` `filter_map` `filter` `take` `skip` `collect` `count` `first` **[ĐÃ CÓ]** (`for` trên range cũng lười, không cấp phát N phần tử). `next`/`fold`/`for_each` **chưa có** (không thuộc 8 method lõi); `.lazy()` / `Iterator[T]` tổng quát vẫn **[DỰ KIẾN]** |
| `set[T]` | literal `set{1, 2}`; **13 method**: `len` `is_empty` `has` `add` `remove` `union` `intersect` `diff` `symmetric_diff` `is_subset` `is_superset` `to_list` `stream` **[ĐÃ CÓ]** |
| `map` | `len` `get` `has` `keys` `values` `is_empty` + sugar `get_or` `merge` `remove` |
| `str` | `len` `chars` `upper` `lower` `split` `rsplit` `splitn` `split_once` `rsplit_once` `split_inclusive` `split_terminator` `contains` `is_empty` + sugar `trim` `trim_start` `trim_end` `trim_matches` `trim_start_matches` `trim_end_matches` `replace` `replace_first` `replace_last` `replace_n` `parse_int` `parse_float` `repeat` `starts_with` `ends_with` `find` `rfind` `count` `matches` `lines` `split_whitespace` `pad_left` `pad_right` `center` `byte_len` `char_at` `char_count` `is_ascii` `is_ascii_digit` `is_ascii_alphabetic` `is_ascii_alphanumeric` `is_ascii_whitespace` `is_blank` |

## 10. Chế độ shell (chỉ ViScript có)

| Viết | Ghi chú |
|---|---|
| `ls ./photos \| where size > 5mb \| sort_by size --desc \| take 10` | pipeline trong `.vish` / ViShell |
| `pub cmd ls(path: path = p".") -> stream[FileEntry]:` | `cmd` = hàm + cờ `--x`; tự sinh `--help`/`-h` **[ĐÃ CÓ]** (opt-out tĩnh khi `cmd` tự khai `--help`/`-h`, parity interp ≡ VM) |
| `cmd { ls (dir) \| where size > 5mb }` | dùng pipeline ngay trong `.vis` |
| `extern cmd git(sub: GitSub, --oneline: bool, ...rest: str)` | khai chữ ký cho chương trình ngoài |
| `^ten` | ép gọi chương trình **ngoài** |
| `\| complete` | chặn lỗi pipeline, trả `{stdout, stderr, code, how}` |

## 10b. LSP (`vis lsp --stdio`)

| Nhóm | Method / việc |
|---|---|
| Soạn thảo | `completion` (kể cả module `std/<module>` với auto-import `use std/<module>` và **sau dấu `.`**: gợi ý method cho `str`/`list`/`map`/`set`/`stream`/`dyn`), `hover` (biến, trường, biến thể enum, phương thức người dùng, phương thức lõi + builtin), `signatureHelp`, `documentHighlight`, `selectionRange`, `inlayHint` |
| Tô màu ngữ nghĩa | `semanticTokens/full` — legend 9 loại `keyword,type,function,variable,string,number,comment,operator,parameter`; mã hoá 5 số/token, **UTF-16**, không chồng lấn; chỉ full (chưa delta/range) |
| Điều hướng | `definition` (trong tệp + qua `rootUri`), `typeDefinition`, `implementation`, `references`, `documentSymbol`, `workspace/symbol`, `foldingRange` |
| Sửa | `rename` + `prepareRename`, `codeAction` (`quickfix` chèn `use std/<module>`), `formatting` (dùng `vis fmt`) |
| Chẩn đoán | publish diagnostics khi mở/đổi/lưu; module-aware; UTF-16 |

## 11. Những thứ **không có** (và thay bằng gì)

| Không có | Thay bằng | Python | Rust | TS/JS |
|---|---|---|---|---|
| `class`, kế thừa | `type` + `impl` | `class` | `struct` + `impl` | `class` |
| `try/catch`, exception | `Result` + `?` + `else err:` | `try/except` | `Result` | `try/catch` |
| `null` / `undefined` | `None` + `T?` | `None` | `Option` | `null/undefined` |
| `switch` | `match` | `match` | `match` | `switch` |
| `any` | `Json` + chuyển đổi tường minh | — | — | `any` |
| `1 < x < 10` | `1 < x and x < 10` | **hợp lệ** | lỗi | lỗi |
| `s[i]` (đơn) | `.chars()`, `.char_at(i)`, `.byte_len()`, `.char_count()`, `xs.get(i)`; cắt lát dùng `s[a..b]` | **hợp lệ** | không có | **hợp lệ** |
| `"a" + "b"` | **hợp lệ** | **hợp lệ** | **hợp lệ** | **hợp lệ** |
| `1.` (float) | `1.0` | **hợp lệ** | **hợp lệ** | **hợp lệ** |
| `++`, `--` | `x += 1` | — | — | **có** |
| macro (`println!`) | `print(...)` | — | **có** | — |
| `unsafe`, con trỏ, borrow | ngữ nghĩa giá trị + `Rc + CycleTracker` | — | **có** | — |

## 12. Mười một cái bẫy cho người mới

1. **`let` là bất biến** — ngược với `let` của JS. Muốn gán lại: `var`.
2. **`var` không phải `var` của JS** (không function-scope) — nó chỉ là "biến đổi được", giống `let mut`.
3. **`"a" + "b"` nối được** — nhưng chỉ `str + str`; `"a" + 1` vẫn lỗi (`VS0414`).
4. **`match` phải xét hết**; nhánh có `if` (guard) **không** được tính là đã xét.
5. **`Some`/`None`/`Ok`/`Err` viết hoa** (cả dựng và pattern) — dạng viết thường trong pattern báo **lỗi `VS0203`**; từ khoá cũ báo **`VS0203`**.
6. **Record literal `{…}` phải liệt kê đủ trường** — giá trị mặc định của `type` chỉ tự áp khi dựng bằng **tên kiểu** (`User(name: "An")`), **không** áp cho `{name: …}`.
7. **`const` phải ghi kiểu**: `const N: int = 10`.
8. **`?` chỉ dùng cho `T?`/`Result`** — ngoại lệ `xs[i]?` (chỉ số có kiểm tra, trả `T?`); `xs[i]` ngoài phạm vi vẫn panic `VS0503`; chỉ số âm dùng `.last()` / `.get(i)`.
9. **Pattern enum hỗ trợ cả dạng trần và có tiền tố**: `Circle(r)` lẫn `Shape.Circle(r)` đều hợp lệ.
10. **`print` nhận nhiều đối số**, cách nhau 1 dấu cách — giống Python; `print()` in dòng trống.
11. **Thụt lề**: đơn vị thụt lề do **cấp đầu tiên trong tệp** quyết định; trộn 2 và 4 dấu cách là lỗi; tab báo `VS0107` (vẫn lex tiếp để `vis fmt` sửa).

## 13. Phụ lục — kiểm chứng & lưu ý thực tế (`v0.12.0`)

- **Doc-test tự động**: `cargo test -p vis-cli --test cli_it cheatsheet` chạy **11 ca** `test/cheatsheet/*.vis`
  (mỗi ca = một chương trình hoàn chỉnh ghép từ ô ✔; so **stdout** nếu tệp có dòng `# kỳ vọng:`).
- **Hành vi chốt trong `v0.4.0`** (nền `v0.1.0` + CLI DX; theo thứ tự nguồn sự thật, **mã nguồn + `SPEC.md` thắng**):
  - `User(name: "An")` dựng bản ghi theo **tên kiểu** + trường có tên (không nhận đối số vị trí); `Error` là bản ghi dựng sẵn `{message: str, source: Error?, span: Span?}` (`e.span?.to_str()`); `AnyError` là alias của `Error`; `print(e)` in `message`.
  - `json.decode(s) -> Result[Json, Error]` trả enum thật (`Null`/`Bool`/`Num`/`Str`/`Arr`/`Obj`) trên cả interp và VM.
  - Tự nâng `T → T?` đúng 1 lớp ở `let`/`var`/gán lại/đối số/biên trả hàm/closure; `T??` là `Option[Option[T]]` lồng thật, không làm phẳng.
  - `Chan[T]` trả một giá trị `<kênh>` duy nhất (`c.send`/`c.recv`/`c.close`); `chan[T](0)` hỗ trợ **rendezvous** + wait-set drain mặc định; `spawn f(args)`, `spawn obj.m(args)` và `spawn <closure>` (kể cả lambda inline) chạy trên bộ lập lịch M:N `StealPool` (`--workers N` / `VIS_WORKERS`), hai engine interp ≡ VM nhất quán.
  - `dyn Trait` / `list[dyn Trait]`, `set[T]` (`set{...}`), và `stream[T]` kéo lười đều **đã có**; từ khoá cũ `newtype`/`alias` báo `VS0203` (dùng `type Email(str)` / `type UserId = int`).
  - `path(str) -> path` tường minh (`ST-1292`, `0.12-1`) tương đương literal `p"..."`; `p"..."` có nội suy vẫn là `path`; sai kiểu `VS0412`, sai arity `VS0401`.
  - `std/fs`/`std/path` nhận `PathLike = str | path` ở đối số đường dẫn (`ST-1297`/`VD-952`, `0.12-5`): `fs.read(path(...))`, `fs.write(p"...", ...)`, `path.join(path("a"), "b")`; đuôi/tên/stem, mẫu `fs.glob`, tiền tố `fs.temp_*` và nội dung ghi vẫn là `str`; `path.join_all` nhận `list[str | path]` (`ST-1304`).
  - `csv.stream` và `json.decode_lines_stream` nhận `PathLike = str | path` cho đối số đường dẫn (`ST-1302`/`VD-952`).
  - Method sugar trên `path` (`ST-1300`/`VD-952`, `0.12-5`): `p.basename()`, `p.dirname()`, `p.ext()`, `p.stem()`, `p.normalize()`, `p.is_absolute()`, `p.is_relative()`, `p.join("b")`, `p.relative(p"a/b")`, `p.strip_prefix("a")`, `p.with_extension("md")`, `p.with_file_name("x")`, `p.with_stem("y")`, `p.ancestors()`, `p.components()` ⇒ `std/path.*`; `p.show()` vẫn trả chuỗi đường dẫn.
  - Các mục chỉ mới ở mức thiết kế (`ref[T]`/`weak[T]`, `Future[T]`/`Iterator[T]`, `datetime`/`instant`) xem [`docs/SPEC.md` §12](docs/SPEC.md#12-phần-chưa-đặc-tả-đầy-đủ--chỉ-có-thiết-kế).
- **Nguồn đọc thêm**: [`docs/han-che-ngon-ngu.md`](docs/vi/han-che-ngon-ngu.md) (hạn chế + workaround), `test/sem/**`, [`docs/SPEC-lex.md`](docs/SPEC-lex.md), [`docs/SPEC.md`](docs/SPEC.md), [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md), và mục "Mức hiện thực hiện hành" cuối [`docs/ViScript-thiet-ke.md`](docs/ViScript-thiet-ke.md).

## Tính năng cốt lõi trong `v0.12.0`

- **CLI**: `vis run`/`vis test` mặc định **VM (+cache)**; `--interp` là engine tham chiếu/debug;
  `vis run -e`, tự định tuyến `vis <tệp.vis>`, shebang `#!...` dòng 1.
- `set[T]`: literal `set{1, 2}`; 13 phương thức `len/is_empty/has/add/remove/union/intersect/diff/symmetric_diff/is_subset/is_superset/to_list/stream`.
- `stream[T]` (lazy): `xs.stream().filter(...).map(...).filter_map(...).take(n).collect()`; 8 phương thức lõi `map/filter_map/filter/take/skip/collect/count/first` (không phải `std.stream.*`).
- `dyn Trait` / `list[dyn Trait]`: dispatch động 0 `unsafe` (vtable), dùng với `impl Trait for Type`.
- `Error.span` là `Span?`: truy cập an toàn `e.span?.to_str()`.
- `chan[T](0)` rendezvous + wait-set drain; runtime M:N `StealPool` (`VIS_WORKERS`) + `SendValue`/`SharedChan` + `CycleTracker` 0 `unsafe`.
- Mặc định bật `--strict-caps` (cấp quyền bằng `--cap`/`--grant`/`--sandbox`; `--no-strict-caps` để tắt tạm) và `NamePolicy::Strict`.

## `derives Json` (VD-284)

```text
type User derives Json:
    name: str
    age: int?
    tags: list[str]

let u: User = {name: "An", age: None, tags: ["a"]}
let j = u.to_json()                 // Json.Obj(...)
let r = User.from_json(j)           // Result[User, Error]
```

- Sinh `.to_json() -> Json` và `Type.from_json(j: Json) -> Result[Type, Error]` cho `type`/`enum`.
- Hỗ trợ `int/float/bool/str/path/char/size/duration/percent`, `T?`, `list[T]`, `map[str,T]`,
  `Result`, record/enum lồng nhau; enum unit ⇒ `Json.Str("Variant")`, có payload ⇒
  `Json.Obj({"Variant": ...})`.
- `cap`/`Chan`/`Task`/`fn` trong trường/biến thể ⇒ **`VS0412` tĩnh**.
