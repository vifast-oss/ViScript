# ViScript + ViShell: Tài liệu thiết kế

Người viết: Agent 0 (Copilot). Đối tượng: người điều phối + Agent 2.
Quan hệ với ViFastOs: ViScript là **sản phẩm độc lập**, chạy trên Linux, macOS, Windows, WebAssembly và ViFastOs. Tài liệu `ViFastOs-v2-thiet-ke.md` (mục 7.3) chỉ mô tả phần tích hợp; mọi quyết định về ngôn ngữ nằm ở đây.
Giấy phép mã nguồn: **MIT OR Apache-2.0** (giống Rust).

Nhãn: `[V1:CODE]`, `[V1:ĐO]`, `[V1:DOC]` = lấy từ dossier v1, giữ độ tin cậy gốc; **`[TK]`** = quyết định thiết kế (**mặc định** cho dòng không nhãn); `[GT]` = giả thuyết cần kiểm; `[ƯL]` = ước lượng cần đo lại.

## Thay đổi sau review (2026-11-12)

Bản này đã vá theo `docs/QUYET-DINH-sau-review.md` (repo ViFastOs, gọi tắt **QD**) — nguồn sự thật; chỗ nào QD nói khác tài liệu này thì **QD thắng**. Đặc tả từ vựng chi tiết (bảng token, escape, đơn vị, maximal munch, golden token) nằm ở `docs/SPEC-lex.md` — **đã có**; ST-02a duyệt/bổ sung. Phụ lục A dưới đây là **EBNF tự chứa** gốc; chuẩn tắc hiện hành nằm ở `docs/SPEC.md` §3.

| # | Nhóm đã vá | Mục |
|---|---|---|
| 1 | Không gian tên: task ViScript `VT01..VT10` → **`ST-01..ST-10`**; lỗi gốc `G1..G6` → `R1..R6`; tag commit `[ST-##]` | 19, 20, 21 |
| 2 | Từ vựng: NFC toàn tệp trước khi lex; thụt lề suy đơn vị; tab = `VS0107` nhưng **vẫn lex**; bảng literal mới; bỏ `50%` → `50pct`; escape/nội suy; cột theo Unicode scalar | 2.1–2.4, 3.5 |
| 3 | Parse chế độ lệnh **hai pha**: `vis-syntax` → `CmdCST` → `cmd_lower` (trong `vis-types`) → HIR; "cùng AST" đổi thành "cùng **HIR**" | 9.1, 9.3, 14.1, 18.2 |
| 4 | Ngữ nghĩa số: bảng đầy đủ `%`, `**`, bit, float/NaN, `size/duration/percent`; **bảng ưu tiên 12 mức** | 3.6, 4.5 |
| 5 | Kiểu và optional: thêm `Future[T]`, `Task[T]`, `AnyError`; bỏ `s[i]`; tự nâng `T → T?`; pattern `Some/None/Ok/Err` | 3, 4.3–4.4 |
| 6 | Lỗi: `trait Error: Show`, `AnyError`, `?` tự chuyển; **bảng mã thoát**; panic payload + arena lệnh | 6 |
| 7 | Chế độ lệnh: metachar, `$env.NAME`, `;`/`&`/`--`/`-5`, closure-arg, `shell_item`, `from json[T]`, `complete` | 9 |
| 8 | Host/ViShell: proc suspend/resume/cancel + wait; shell sở hữu tty, con nhận pipe, pty để sau | 12, 15 |
| 9 | Crate/plugin/cổng: `vis-host-vifast` ở repo ViFastOs; plugin động tắt ở chế độ hạn chế; cổng **doc-examples parse** | 14.2, 17, 18.4 |
| 10 | **Phụ lục A viết lại** thành EBNF tự chứa; Phụ lục B sửa ví dụ; thêm VD-11..VD-20 | A, B, 22 |

Ba quyết định lớn ảnh hưởng thi công: (a) QD §1 **Q-D** — parse chế độ lệnh hai pha; `VT06` cũ chỉ làm `CmdCST` + golden, `cmd_lower` là task vòng 2; (b) QD §7.4 — **ST-02a chặn ST-04..ST-09**; (c) QD §7.3 — **`|` không bao giờ là toán tử nhị phân trong biểu thức**, pattern vẫn dùng `|`.

## Cập nhật 2026-11-19 (đợt coercion Option — A0)

- **`T? = Option[T]`; `T?? = Option[Option[T]]`** — optional **lồng thật**, không làm phẳng, không “bỏ lớp trong”; `T???` cũng hợp lệ. Sugar (`int??`) ≡ spelled-out (`Option[Option[int]]`) ≡ alias (`type Y = …`), **cùng coercion, cùng runtime**.
- **Bảng giá trị** (4.4): `None ⇒ None` lớp ngoài · `Some(None)` ⇒ `Some(None)` · `Some(Some(42))` ⇒ `Some(Some(42))` · `Some(42)` ⇒ **nâng một lớp** ⇒ `Some(Some(42))` · `42` ⇒ **lỗi `VS0412`** (không nâng hai lớp).
- **Thứ tự kiểm tra chuyển đổi** (bước 1–4, mục 4.4) áp ở **mọi biên**: `let` · gán lại `var` · đối số · thân hàm · `return`. `None` trần **không** bị bọc `Some(None)` ở biên nào nữa.
- Đây là ngữ nghĩa chốt của đợt A0 2026-11-19 (sau đính chính VD-241 §7); implementation đồng bộ trong nhánh `rev/vd241-option-coercion-2026-11-19`. Các ghi chú lịch sử "T?? là lỗi kiểu" bên dưới (VD-19) đã được đánh dấu supersede.


---

## Mục lục

0. Định vị
1. Nguyên tắc
2. Từ vựng và cú pháp cơ bản
3. Hệ kiểu
4. Biểu thức, câu lệnh, pattern
5. Hàm, closure, generic, trait
6. Xử lý lỗi
7. Mô hình giá trị và bộ nhớ
8. Module và gói
9. Chế độ lệnh (shell)
10. Bất đồng bộ và song song
11. Capability và quyền
12. Trait Host (đa nền tảng)
13. Thư viện chuẩn
14. Kiến trúc cài đặt
15. Kiến trúc ViShell
16. Công cụ
17. Plugin Rust
18. Kiểm thử theo từng phần
19. Lộ trình
20. Quy trình Agent 2 và giao việc vòng 1
21. Các lựa chọn đã chốt
22. Quyết định
23. Rủi ro
Phụ lục A. EBNF tự chứa (chế độ script + chế độ lệnh)
Phụ lục B. Chương trình mẫu

---

## 0. Định vị

**Cú pháp gọn như Python, kiểu tĩnh như Rust/Swift, chạy ngay không cần build, một ngôn ngữ cho cả script lẫn shell, quyền theo capability, chạy đa nền tảng.**

### 0.1 Mục tiêu

- Viết công cụ, tự động hoá, xử lý dữ liệu, ứng dụng nhỏ, cấu hình hệ thống nhanh như Python.
- Bắt lỗi kiểu, lỗi thiếu giá trị, lỗi thiếu nhánh **trước khi chạy**.
- Shell tương tác dùng chính ngôn ngữ này; đoạn thử trong shell dán vào script gần như nguyên văn.
- Cùng một chương trình chạy giống nhau trên mọi nền tảng được hỗ trợ.
- Script không có quyền gì ngoài những quyền được trao.
- Là ngôn ngữ script và shell chính của ViFastOs.

### 0.2 Không phải mục tiêu

- Thay Rust cho phần cần hiệu năng cao (dùng plugin Rust).
- JIT, biên dịch ra mã máy.
- Tương thích cú pháp Bash/POSIX sh.
- Lập trình hệ thống mức thấp (con trỏ, bố cục bộ nhớ).
- Kế thừa class, metaprogramming động, `eval` chuỗi trong chế độ quyền hạn chế.

### 0.3 So sánh

| | Python | TypeScript | Nushell | ViScript |
|---|---|---|---|---|
| Cú pháp | Thụt lề | Ngoặc nhọn | Riêng | Thụt lề |
| Kiểu | Động | Tĩnh, có `any` | Động + chữ ký lệnh | **Tĩnh, không `any`**, tự suy cục bộ |
| Null | `None` mọi nơi | `null/undefined` | `null` | Không null, `T?` |
| Lỗi | Exception | Exception | Lỗi có cấu trúc | `Result` + `?` |
| Shell | Không | Không | Có | Có, cùng ngôn ngữ |
| Quyền | Toàn quyền | Deno có quyền | Toàn quyền | Capability |

---

## 1. Nguyên tắc

1. **Một ngôn ngữ, hai chế độ cú pháp** (script và lệnh), cùng **HIR**, cùng kiểm kiểu, cùng VM.
2. **Kiểu tĩnh, không lối thoát ngầm.** Không `any`. Dữ liệu chưa rõ cấu trúc có kiểu riêng `Json` và phải chuyển đổi tường minh.
3. **Chữ ký hàm ghi kiểu, thân hàm tự suy.** Suy kiểu cục bộ hai chiều, không suy toàn chương trình.
4. **Ngữ nghĩa giá trị.** Gán là sao chép về mặt ngữ nghĩa, cài đặt bằng chia sẻ + copy-on-write.
5. **Không quyền ngầm.** Thư viện chỉ chạm hệ thống qua capability nhận làm tham số.
6. **Lỗi là giá trị.** `panic` chỉ cho lỗi lập trình, không cho lỗi môi trường.
7. **Lõi không biết hệ điều hành.** Mọi thứ ra ngoài đi qua trait `Host`.
8. **Thông báo lỗi là tính năng.** Chỉ đúng vị trí, nói rõ nguyên nhân, gợi ý sửa; có tiếng Việt, tiếng Anh, tiếng Nhật.
9. **Tất định.** `map`/`set` duyệt theo thứ tự chèn; không hành vi phụ thuộc địa chỉ bộ nhớ.
10. **Mỗi tính năng phải có ví dụ thực tế và test trước khi vào SPEC.**

---

## 2. Từ vựng và cú pháp cơ bản

### 2.1 Tệp, mã hoá, định danh, từ khoá

- Phần mở rộng `.vis` (script), `.vish` (tệp ở chế độ lệnh, xem 9.1). UTF-8 bắt buộc. Dòng đầu tuỳ chọn `#!/usr/bin/env vis`.
- **Chuẩn hoá NFC trước khi lex** (QD §7.1): **toàn bộ** tệp nguồn được chuẩn hoá Unicode NFC **trước** khi lex. Hệ quả: định danh, literal `str`/`char` và **cột chẩn đoán** đều tính trên dạng NFC; `'ố'` gõ dạng tổ hợp hay dựng sẵn đều là **một** Unicode scalar và là một literal `char` hợp lệ; `số_lượng` viết dạng tổ hợp (NFD) và dạng dựng sẵn (NFC) là **cùng một** tên. `vis fmt` ghi ra NFC. Vị trí báo lỗi vẫn trỏ được về tệp gốc vì cả lexer và editor cùng chuẩn hoá một cách tất định.
- **Từ khoá tiếng Anh** (giống Python, Rust, JS/TS). Danh sách:
  `alias and async await break cmd const continue derives dyn elif else enum extern false fn for has if impl in let loop match newtype not or pub ref return scope self trait true type use var while with` (39 mục + dạng viết thường của `None` trong `KEYWORDS` 40 mục; `test` theo ngữ cảnh; `alias`/`newtype`/dạng viết thường của `None` báo `VS0203`)
  - **Thêm `const`** (dùng cho `const_decl`, Phụ lục A).
  - **Bỏ `as`**: bản này không có cú pháp alias trong `use`; `as` là định danh bình thường.
  - **`test` là từ khoá theo ngữ cảnh**: chỉ là từ khoá khi đứng đầu item và ngay sau là `fn` (`test fn name():`). Ở vị trí khác `test` là định danh, nên `test.run()` hợp lệ.
  - Module kiểm thử đổi tên `test` → **`std.testing`** (xem 13), nhờ vậy `use std.testing` lex được.
- **Định danh Unicode** theo UAX #31: được viết tiếng Việt, tiếng Nhật (`số_lượng`, `tính_tổng`). So sánh sau chuẩn hoá NFC, nên `ố` gõ bằng tổ hợp hay dựng sẵn đều là một tên.
- Lint cảnh báo định danh trộn chữ dễ nhầm (ví dụ Latin + Cyrillic giống nhau) để tránh tấn công homoglyph.

### 2.2 Khối và thụt lề

- Khối mở bằng `:` ở cuối dòng.
- **Đầu vào: thụt lề nhất quán bất kỳ.** Lexer **suy đơn vị thụt lề** từ **cấp thụt lề đầu tiên** trong tệp (dòng đầu tiên có thân khối); mọi mức sau phải là bội số của đơn vị đó. Trộn 2 và 4 dấu cách trong cùng tệp là lỗi (mã trong `ST-02b`). Nhờ vậy dán mã từ nơi khác không chết ngay dòng đầu, mà vẫn giữ "một kiểu duy nhất" ở đầu ra.
- **Đầu ra: `vis fmt` luôn 4 dấu cách** [TK].
- **Tab:** lexer báo **cảnh báo-lỗi `VS0107`**, quy ước **tab = 4 cột**, và **vẫn lex tiếp** (không dừng). `vis check` coi `VS0107` là **lỗi**; `vis fmt` **sửa** tab thành dấu cách. Chính vì "vẫn lex tiếp" mà `vis-fmt` có CST để sửa — đây là chỗ vá mâu thuẫn cũ "tab là lỗi từ vựng nhưng `vis fmt` tự sửa".
- Thân ngắn một dòng sau `:` được phép: `if x > 0: return x`. Khối một dòng **không** sinh `INDENT`/`DEDENT`.
- **Bốn ca biên** (luật cho lexer; golden token ở `SPEC-lex.md`):
  1. **Dòng trống hoặc chỉ có chú thích** không sinh `INDENT`/`DEDENT` và **không đóng khối**; chú thích ở cột 0 vẫn nằm trong khối đang mở.
  2. **Chuỗi nhiều dòng** (`"""..."""`, `r"""..."""`) được nuốt **trọn** thành một token **trước** khi tính cột, nên nội dung ở cột 0 không đóng khối và không sinh `DEDENT`.
  3. **Trong `()`, `[]`, `{}`** tắt `INDENT`/`DEDENT`: xuống dòng tự do, không sinh `NEWLINE` có nghĩa.
  4. **`DEDENT` ngầm** ở `EOF` và ở **cuối mỗi input REPL** (dán khối nhiều dòng vào shell rồi Enter là hết khối).
- **Nối dòng bằng `|>`:** một dòng bắt đầu bằng `|>` ở **độ sâu ngoặc 0** được nối với dòng trước (không sinh `NEWLINE`). Đây là ngoại lệ **duy nhất** của luật "xuống dòng ngoài ngoặc chỉ sau dấu `:`" (QD §7.4).
- CST giữ **độ rộng thụt lề gốc** (để `vis fmt` lossless); AST/HIR chỉ giữ cấu trúc khối.

### 2.3 Chú thích

- **Chế độ script:** `#` ngoài chuỗi **luôn** là chú thích, cắt tới cuối dòng.
- **Chế độ lệnh:** `#` chỉ là chú thích khi **đứng đầu từ** — đầu dòng hoặc ngay sau khoảng trắng. Ở giữa từ, `#` là ký tự thường: `https://x/y#frag` giữ nguyên `#frag` (QD §7.1, §7.2).
- `##` là tài liệu, gắn với khai báo kế tiếp (dùng cho `vis doc` và LSP). `##` chỉ có nghĩa khi đứng đầu dòng (sau thụt lề).
- `#|` mở đầu một dòng chú thích meta của script (`deps`, xem mục 8); phần còn lại của dòng là chú thích theo luật trên, định dạng do mục 8 quy định.

### 2.4 Literal

| Loại | Ví dụ | Kiểu / luật |
|---|---|---|
| Số nguyên | `42`, `1_000_000`, `0xff`, `0b1010` | `int` (i64). `_` **chỉ** đứng giữa hai chữ số (`1_0` đúng; `_1`, `1_`, `1__0` sai). **Literal tràn i64 là lỗi biên dịch** (khác tràn lúc chạy = panic) |
| Số thực | `3.14`, `1e-9` | `float` (f64). **Bắt buộc có chữ số sau `.`**: `1.` sai; `1..2` là **range** (`1` `..` `2`), không phải float |
| Bool | `true`, `false` | `bool` |
| Ký tự | `'a'`, `'ố'` | `char` (một Unicode scalar; nguồn đã NFC nên `'ố'` NFD thành một scalar) |
| Chuỗi | `"xin chào {name}"`, `r"C:\raw"`, `"""nhiều dòng"""`, `r"""thô"""` | `str` (xem bảng dưới) |
| Bytes | `b"\x00\x01"` | `bytes` (chỉ ASCII + `\xNN`) |
| Kích thước | `5kb`, `5kib`, `2mb`, `1gib` | `size`; đơn vị `b kb mb gb tb kib mib gib tib`, **không dấu cách**; `kb`=1000, `kib`=1024 |
| Thời lượng | `250ms`, `2h30m`, `1d` | `duration`; đơn vị `ns us ms s m h d w`; ghép **giảm dần** là **một token** (`2h30m` đúng, `30m2h` sai) |
| Phần trăm | `50pct` | `percent`; **bỏ literal `50%`** (QD §7.1): `%` **chỉ** là modulo; job spec viết `job 1`, không phải `%1` |
| Đường dẫn | `p"./data/a.txt"` (script), `./data/a.txt` (chế độ lệnh, từ trần) | `path` |
| List | `[1, 2, 3]` | `list[int]` |
| Map | `{"a": 1, "b": 2}` | `map[str, int]` |
| Set | `set{1, 2}` | `list[int]` khử trùng (kiểu `set[T]` chưa hiện thực — xem `SPEC.md` §12) |
| Tuple | `(1, "a")` | `(int, str)` |
| Bản ghi ẩn danh | `{name: "An", age: 20}` | `{name: str, age: int}` |

**Quy tắc `{…}` (VD-215)** — chế độ literal quyết theo **toàn bộ** khoá, không chỉ khoá đầu:

| Viết | Nghĩa |
|---|---|
| `{ten: 1, tuoi: 2}` (mọi khoá là định danh trần) | **bản ghi** |
| `{"ten": 1}` (khoá chuỗi literal) | **map** |
| `{(k): 1}`, `{(k + "_id"): 1}` (khoá trong ngoặc — **cú pháp khoá tính toán chính thức**) | **map**, khoá là giá trị của biểu thức |
| trộn chuỗi và `(expr)` | **map**, hợp lệ |
| trộn định danh trần với chuỗi hoặc `(expr)`, **bất kể thứ tự** | **lỗi `VS0207`** (kèm gợi ý theo khoá đầu tiên) |
| `{[k]: 1}` (khoá là danh sách — bẫy thường gặp từ JavaScript) | **map** với khoá là danh sách + **cảnh báo `VS0208`**; tắt cảnh báo bằng `{([k]): 1}` |
| `{}` | như hiện trạng hiện tại (map rỗng) |

**Năm dạng chuỗi** (QD §7.1):

| Dạng | Escape | Nội suy | Nhiều dòng |
|---|---|---|---|
| `"..."` | có | có | không |
| `r"..."` | **không** (thô) | **không** | không |
| `"""..."""` | có | có | có |
| `r"""..."""` | **không** | **không** | có |
| `b"..."` | chỉ ASCII + `\xNN` | không | không |
| `p"..."` | như `"..."`, kết quả là `path` | có | không |

- **Escape** (chỉ trong `"..."`, `"""..."""`, `b"..."`, `p"..."`): `\n` `\t` `\r` `\0` `\\` `\"` `\'` `\{` `\}` `\u{X..X}` (1–6 chữ số hex) [TK]; `\xNN` **chỉ** trong `b"..."`; `\` khác là lỗi. Trong `r"..."`/`r"""..."""` **không** có escape: `\` là ký tự thường.
- **Nội suy:** `{expr}` hoặc `{expr:spec}`, `spec` theo cú pháp Rust format (`{x:>8}`, `{n:.2}`); `{{` và `}}` cho ra `{` `}` thật. Biểu thức trong `{}` là biểu thức đầy đủ, được kiểm kiểu; giá trị in qua `Show` (3.5).
- **`set{` dính liền** là set literal; có khoảng trắng (`set {`, `set (`, `counter.set(...)`) thì `set` là **định danh**.
- **Maximal munch:** `??`, `?.`, `?` → `x??y` là `x ?? y`; `|>` dài nhất trước `|`.
- **Cột chẩn đoán** đếm theo **Unicode scalar, bắt đầu từ 1**, trên văn bản **đã NFC**; LSP đổi sang **UTF-16 ở biên** giao thức (`Position.character` của LSP là UTF-16), nội bộ `vis-diag` luôn là scalar (QD §7.1).
- `kb` = 1000, `kib` = 1024.

---

## 3. Hệ kiểu

### 3.1 Kiểu dựng sẵn

| Nhóm | Kiểu |
|---|---|
| Số | `int` (i64, tràn là panic; phép quấn tường minh `wrapping_add`), `float` (f64) |
| Logic, ký tự | `bool`, `char` |
| Văn bản | `str` (UTF-8 bất biến, **không có `s[i]`**, so sánh theo dãy scalar), `bytes` |
| Hệ thống | `path`, `size`, `duration`, `percent`, `instant`, `datetime` |
| Tập hợp | `list[T]`, `map[K, V]`, `set[T]`, `(A, B, ...)` |
| Rỗng, lỗi | `T?`, `Result[T, E]`, `AnyError`, `never`, `()` |
| Hàm | `fn(A, B) -> C` |
| Luồng, bất đồng bộ | `stream[T]` (lười, kéo), `Future[T]` (kết quả lười), `Task[T]` (future đã spawn) |
| Dữ liệu động | `Json` (enum: Null, Bool, Num, Str, Arr, Obj) |
| Tham chiếu chia sẻ | `ref[T]`, `weak[T]` |
| Quyền | `cap[Dir]`, `cap[File]`, `cap[Net]`, `cap[Proc]`, `cap[Env]`, `cap[Term]`, `cap[Service[P]]` |

- `Future[T]` là giá trị lười do gọi `async fn` sinh ra; `Task[T]` là future **đã được spawn** trong `scope`, có handle để `await`/huỷ (10.1).
- `AnyError` là **kiểu lỗi xoá kiểu** dùng ở ranh giới (6.1).
- `T??` là **`Option[Option[T]]` lồng thật** — optional **có** lồng (VD-241, đợt coercion Option 2026-11-19); xem (4.4).
- `percent` so sánh được với `float` **theo tỉ lệ** (`50pct == 0.5`, 3.6); `ps.cpu` có kiểu `percent`.
- `bigint`, `decimal` là thư viện, không nằm trong lõi.

### 3.2 Kiểu người dùng

```vis
type User derives Eq, Show, Json:
    name: str
    age: int
    email: str? = None

enum Shape derives Show:
    Circle(r: float)
    Rect(w: float, h: float)
    Empty

type UserId = int
type Email(str)                 # kiểu mới, không tự chuyển đổi với str
```

- `derives` sinh cài đặt trait chuẩn: `Eq`, `Show`, `Json` (chỉ 3 trait có sẵn trong implementation; `Ord`/`Hash`/`Default` chưa có). Kiểu chứa `float` **không** derive được `Eq`/`Hash` (3.6).
- Tạo bản ghi: `User(name: "An", age: 20)`; **mọi bản ghi bắt buộc truyền trường có tên** (đối số vị trí ⇒ `VS0412`, `VD-260`).
- Cập nhật: `u with age: 21` trả bản ghi mới. Trường **bất biến** ở bản này (không có `var` cho trường).
- `type X = T` là alias trong suốt; `type Email(str)` hiện thực là **newtype trong suốt** (`SPEC.md` §3.1/§4.1; đích danh nghĩa để sau);
  **R12a (VD-178)**: `alias`/`newtype` **đã bỏ** ⇒ `VS0203`.

### 3.3 Kiểu cấu trúc cho dữ liệu bảng

Bản ghi ẩn danh so khớp theo cấu trúc. Hàm có thể nhận "mọi bản ghi có trường `size: size`":

```vis
fn total[R: has {size: size}](rows: list[R]) -> size:
    rows.map(r => r.size).sum()
```

Dùng chủ yếu cho pipeline shell. Kiểu `type` có tên so khớp theo tên.

### 3.4 Suy kiểu

- Hai chiều cục bộ: kiểu mong đợi chảy từ ngữ cảnh vào biểu thức (closure, literal rỗng), kiểu thực tế chảy ngược lên.
- Tự suy: biến cục bộ, closure, kiểu trả về closure.
- Bắt buộc ghi: chữ ký hàm cấp cao nhất, trường bản ghi, hằng `pub`.
- `[]`, `{}` không đủ thông tin: lỗi yêu cầu ghi kiểu (`let xs: list[int] = []`).

### 3.5 Chuyển đổi

Không chuyển đổi ngầm giữa số. `float(x)`, `int.trunc(f)`, `int.parse(s) -> Result[int, ParseError]`. Ngoại lệ duy nhất: literal số nguyên ở vị trí `float`.

- **`str(x)` = `x.show()`** (QD §7.3) — cùng một đường, không có "ép kiểu chuỗi" riêng. Mọi kiểu in được đều cài `Show` (qua `derives Show` hoặc viết tay); nội suy `{expr}` dùng đúng `show()`.
- **Path từ chuỗi phải tường minh**: `path("...")` hoặc literal `p"..."`; **không** còn chuyển ngầm `str → path`, kể cả ở tham số mặc định. Tham số mặc định kiểu `path` viết `path = p"."`.
- `p"..."` là literal `path`; `path("...")` là hàm chuyển đổi tường minh cùng nghĩa (dùng khi chuỗi đến từ biến).
- `str` **không có** `s[i]`: dùng `.chars()`, `.graphemes()`, `.bytes()`, `.byte_at(i)?`; `byte_len()`, `char_count()`, `grapheme_count()` (3.1, 4.5).
- So sánh `str` theo **dãy Unicode scalar** (sau NFC), không theo grapheme.

### 3.6 Ngữ nghĩa số

Bảng bắt buộc (QD §7.3; đã đồng bộ thực tế `R7`/`SPEC.md` §4.5 ở `VD-291`):

| Biểu thức | Kiểu | Luật |
|---|---|---|
| `int / int`, `int // int` | `float` / `int` | `/` **luôn trả `float`** (`7 / 2 == 3.5`, `int / 0` ⇒ `VS0502`); `//` chia nguyên **làm tròn xuống** (`-7 // 2 == -4`, `// 0` ⇒ `VS0502`) |
| `int % int` | `int` | dấu theo **số chia** (`-7 % 2 == 1`, `7 % -2 == -1`, `SPEC.md` §4.5); `% 0` ⇒ `VS0502` |
| `int ** int` | `int` | **kết hợp phải**, **cao hơn** `*`; mũ âm **panic**; tràn **panic**; có `checked_pow -> int?` |
| `float` cơ bản | `float` | f64; `/0.0` theo IEEE 754 (±inf/NaN), **không panic** |
| NaN | — | `==` trả `false` (kể cả `nan == nan`); float **không** có `Eq`; kiểu chứa float không `derives Eq`; sắp xếp dùng `total_cmp` |
| Bit | `int` | `bit_and bit_or bit_xor bit_not shl shr ushr` trên 64 bit có dấu (`bit_not(0) == -1`); `shr` **số học** (giữ dấu), `ushr` **logic**; số đếm ngoài `0..63` **panic**; có `checked_shl`, `checked_shr` |
| `size ± size` | `size` | tràn panic; `size * int`, `size / int`; `size / size -> float` |
| `duration ± duration` | `duration` | `duration * int`, `duration / int`, `duration / duration -> float` |
| `datetime - datetime` | `duration` | `datetime ± duration -> datetime` **theo UTC**, không theo lịch (DST để thư viện `time`) |
| `percent * size` | `size` | `percent * int -> int` |
| `percent` vs `float` | — | so sánh **theo tỉ lệ**: `50pct == 0.5`, `25pct < 0.3`; `percent` lưu tỉ lệ 0..1 |

- `int` tràn lúc chạy = panic; literal tràn i64 = lỗi biên dịch (2.4).
- Lint: cảnh báo khi kết quả `int/int` được so sánh hoặc dùng với `float`/`percent` (lint `percent-of-int-division`); lint chia hai literal nguyên giữ nhưng **hạ mức** cảnh báo.
- `0 ** 0 == 1`; `float` luỹ thừa theo `f64.powf`.

---

## 4. Biểu thức, câu lệnh, pattern

### 4.1 Biến và scope

```vis
let x = 10            # bất biến
var count = 0         # biến đổi được
count += 1
let (a, b) = pair
let {name, age} = user
```

- `let` bất biến, `var` biến đổi được; `count += 1` là `count = count + 1`.
- **Shadowing** (`R16`/`SPEC.md` §4.7): **`let` được phép che tên** cả trong cùng scope lẫn scope trong (`let x = 1; let x = "a"` hợp lệ); **`var` khai lại trong cùng scope là lỗi `VS0302`**.
- Tham số, biến `for`, binding của arm `match` và `if let` cũng là khai báo: chúng che tên ngoài, không khai lại trong cùng scope.
- Gán cho `let` hoặc cho tham số là lỗi; `var self` là ngoại lệ duy nhất cho tham số (5.4).

### 4.2 Điều khiển

```vis
if x > 0: print("dương")
elif x < 0: print("âm")
else: print("không")

let label = if ok: "OK" else: "FAIL"

for i in 0..10: ...        # 0 tới 9
for i in 0..=10: ...
for (k, v) in m: ...
while cond: ...
loop:
    if done(): break
```

- `if`/`match` dùng được như **biểu thức** khi có `else`; như câu lệnh thì `else` tuỳ chọn (Phụ lục A).
- `..` không gồm cận trên, `..=` gồm cận trên.

### 4.3 match và pattern

```vis
match s:
    Circle(r) if r > 100.0: "lớn"
    Circle(r) | Rect(r, _): "tròn {r}"
    Rect(w, h): "chữ nhật {w}x{h}"
    Empty: "rỗng"
```

- Phải xét hết; thiếu nhánh là lỗi kiểm kiểu, liệt kê nhánh thiếu.
- **Or-pattern `|` giữ nguyên** (QD §7.3): `Circle(r) | Rect(w, h)` trong một arm. `|` **không bao giờ** là toán tử nhị phân trong biểu thức (Q8 sửa); bit-or là hàm `bit_or`.
- **Guard không tính vào coverage**: nhánh có `if` **không** chứng minh được phủ, nên `Circle(r) if r > 100.0:` không làm `Circle` được coi là đã xét; phải có nhánh `Circle(r)` không guard hoặc `_`.
- **Kiểu vô hạn** (`int`, `float`, `str`, `path`, `datetime`...) **bắt buộc** có `_`; range pattern **không** dùng để chứng minh phủ kiểu vô hạn.
- Pattern đầy đủ: literal (kể cả `-1`), biến, `_`, tuple `(a, b)`, bản ghi `{name, age: 18..}`, enum `Circle(r)` / `Shape.Circle(r)`, list `[first, ..rest]`, range `0..10` / `0..=10`, or `|`, guard `if`. Pattern cho optional/Result: **`None`**, **`Some(x)`**, **`Ok(v)`**, **`Err(e)`** (**VD-212**: sai hoa thường ⇒ **lỗi `VS0203`** + gợi ý dạng đúng; `vis fmt` tự sửa trước khi biên dịch).
- `if let PAT = EXPR:` là đường tắt của `match` một nhánh, **không** xét hết.

### 4.4 Optional

```vis
let e = user.email ?? "không có"
let domain = user.email?.split("@").last()
if let mail = user.email:
    send(mail)
```

- **Tự nâng `T → T?`** ở ba vị trí: **gán** (`let x: int? = 5`), **trả về** (`-> int?` với `5`), **đối số** (`f(x)` với tham số `int?`). Chiều ngược lại **không** có: `T?` không tự thành `T`.
- **`T?` ≡ `Option[T]`**; **`T??` ≡ `Option[Option[T]]`** — optional **có** lồng, **không làm phẳng**, không "bỏ lớp trong", không "gộp lớp". Mọi số lớp: `T???` ≡ `Option[Option[Option[T]]]`. `Some(x)` luôn thêm **đúng một** lớp.
- **Bảng giá trị** (đợt coercion Option, A0 2026-11-19): với đích `T??`, giá trị lúc chạy giữ **đúng số lớp**:

  | Nguồn | Đích `int??` | Kết quả |
  |---|---|---|
  | `None` | ✓ hợp lệ | `None` lớp **ngoài** (bước 1 — trực tiếp hợp lệ) |
  | `Some(None)` | ✓ hợp lệ | `Some(None)` (giữ) |
  | `Some(Some(42))` | ✓ hợp lệ | `Some(Some(42))` (giữ) |
  | `Some(42)` | ✓ hợp lệ | **nâng một lớp** ⇒ `Some(Some(42))` |
  | `42` | ✘ lỗi `VS0412` | cần nâng **hai** lớp — không lặp |

  **Thứ tự kiểm tra chuyển đổi** (áp dụng ở mọi biên — `let` · gán lại `var` · đối số · thân hàm · `return`):
  1. biểu thức hợp lệ **trực tiếp** theo kiểu đích ⇒ **giữ nguyên** cấu trúc giá trị (không nâng);
  2. chỉ xét nâng **một lớp** khi bước 1 không áp dụng và kiểu nguồn phù hợp với kiểu phần tử;
  3. **không** nâng lặp nhiều lớp một lần; **không** nâng ngầm trong pattern;
  4. `None` có thể định kiểu trực tiếp là `Option` ngoài ⇒ giữ là `None` lớp ngoài, **không** được định kiểu thành `Option` trong rồi bọc thêm lớp.
- **Sugar ≡ spelled-out ≡ alias** — `int??` ≡ `Option[Option[int]]` ≡ `type Y = Option[Option[int]]`: cùng coercion, cùng runtime (kiểu spelled-out/alias phân giải về `Option` ngay ở hạ tầng `lower`, như `list`/`map`/`Result`).
- `?` dùng được trên `T?` khi hàm đang viết trả `U?`; trên `Result[T, E]` khi trả `Result[U, F]` với `E: Error` (6.1).
- `?.` trên `T?` trả `T?`; `??` nhận toán hạng phải **cùng kiểu đã bỏ optional**.
- `.get(i)`, `.first()`, `.last()`, `xs[i]?` trả `T?`; `xs[i]` panic (4.5, Q5).

### 4.5 Toán tử

Số học `+ - * / // % **`; so sánh `== != < <= > >=`; logic `and or not`; bit bằng hàm `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shl`, `shr`, `ushr`; nối hàm `|>`: `xs |> filter(even) |> sum()`.

**R7 (VD-178)**: `/` **luôn** ra `float` (kể cả `int / int`); `//` chia lấy phần nguyên (làm tròn **xuống**, như Python); `%` khớp `//` nên phần dư **không âm** (`-7 % 2` = `1`); `//=` là gán ghép. `int / int` **không** còn ra `int`.

**`|` không bao giờ là toán tử nhị phân trong biểu thức** (Q8 sửa, QD §7.3). Biểu thức chỉ có `|>`. `|` còn nghĩa ở đúng hai chỗ: **or-pattern** (4.3) và **pipe của chế độ lệnh** (9.3). Hệ quả: bit-or **phải** viết `bit_or(a, b)`.

**Bảng ưu tiên 12 mức** [TK] (cao → thấp, đúng QD §7.3):

| Mức | Nhóm | Toán tử | Kết hợp |
|---|---|---|---|
| 1 | postfix | `.` `?.` `()` `[]` `?` `with` | trái |
| 2 | luỹ thừa | `**` | **phải** |
| 3 | một ngôi | `-` (đổi dấu) | phải |
| 4 | nhân | `* / %` | trái |
| 5 | cộng | `+ -` | trái |
| 6 | khoảng | `.. ..=` | không kết hợp |
| 7 | coalesce | `??` | phải |
| 8 | so sánh | `== != < <= > >=` | **không kết hợp** (`1 < x < 10` là lỗi cú pháp) |
| 9 | phủ định | `not` | phải |
| 10 | hội | `and` | trái, **ngắn mạch** |
| 11 | tuyển | `or` | trái, **ngắn mạch** |
| 12 | nối | `\|>` | trái |

Hệ quả, phải có golden test ở **ST-02a**:

- `-2 ** 2` = `-(2 ** 2)` = `-4` (một ngôi **thấp hơn** `**`).
- `2 ** 3 ** 2` = `2 ** (3 ** 2)` = `512`.
- `a ?? b == c` = `(a ?? b) == c`.
- `0..n+1` = `0..(n+1)`.
- `not a == b` = `not (a == b)`.
- `x? |> f` = `(x?) |> f`; `u with age: 21 |> f` = `(u with age: 21) |> f`.
- `a and b or c` = `(a and b) or c`.

- `and`/`or` **ngắn mạch** ("short-circuit"); đánh giá **trái sang phải** cho toán hạng, đối số, phần tử literal và trường bản ghi (4.6).
- `xs[i]` **panic** với thông điệp nêu chỉ số và độ dài; `xs[i]?` trả `T?` (checked, không panic); `xs[-1]` panic với thông điệp "chỉ số âm không hỗ trợ; dùng `xs.last()`".
- **Không có `s[i]`** trên `str` (lỗi kiểu, gợi ý `.chars()/.graphemes()/.byte_at(i)?`).
- `str * int` **không có**; dùng `s.repeat(n)` (QD §7.3).

### 4.6 Thứ tự đánh giá

- **Đánh giá trái sang phải** [TK], tất định: toán hạng nhị phân, phần tử trong literal list/map/set/tuple, trường trong bản ghi, đối số trong lời gọi (vị trí trước, tên sau, giữ nguyên thứ tự viết).
- `and`/`or` ngắn mạch: toán hạng phải **không được đánh giá** khi trái quyết định.
- `??` ngắn mạch theo cùng luật: toán hạng phải chỉ đánh giá khi trái là `None`.
- Thứ tự này là một phần của đặc tả: bộ vi sai interpreter/VM (18.2) dùng nó làm oracle.

---

## 5. Hàm, closure, generic, trait

### 5.1 Hàm

```vis
pub fn greet(name: str, times: int = 1, --loud: bool = false) -> str:
    let s = "Xin chào {name}".repeat(times)
    if loud: s.upper() else: s
```

- Tham số vị trí, tham số mặc định, tham số có tên bắt đầu bằng `--` (chỉ truyền theo tên; thành cờ trong chế độ lệnh). Gọi: `greet("An", 2, --loud: true)`.
- **Thứ tự đối số:** vị trí trước, tên sau; tên **không trùng**; không được bỏ tham số vị trí bắt buộc; `...rest: T` (nếu có) đứng **cuối**.
- Biểu thức cuối khối là giá trị trả về; `return` để trả sớm.
- Tham số **bất biến**; chỉ `var self` (5.4) là ngoại lệ.
- Không có quá tải theo kiểu; cùng tên trong cùng scope là lỗi (4.1).

### 5.2 Closure

`x => x * 2`, `(a, b) => a + b`, hoặc nhiều dòng:

```vis
let f = fn(x: int) -> int:
    let y = x * 2
    y + 1
```

Closure bắt biến theo giá trị. Muốn chia sẻ trạng thái biến đổi: `ref[T]`. Hai dạng closure (`x => expr` và `fn(...) -> T:` nhiều dòng) là **cùng một kiểu** `fn(A) -> B`.

### 5.3 Generic

```vis
fn first[T](xs: list[T]) -> T?:
    if xs.is_empty(): None else: xs[0]

fn max_by[T, K: Ord](xs: list[T], key: fn(T) -> K) -> T?: ...
```

Chỉ định tường minh khi cần: `json.parse[list[User]](text)`.

- **Generic vs index** (QD §7.3): `name[types](args)` chỉ được hiểu là **danh sách kiểu** khi ngay sau `]` là `(` **và** `name` là hàm generic đã biết; ngược lại là **index**. Nhờ vậy `xs[i]` và `f[T](x)` không mập mờ.

### 5.4 Trait

```vis
trait Show:
    fn show(self) -> str

impl Show for Shape:
    fn show(self) -> str: ...

trait Storage:
    fn get(self, key: str) -> bytes?
    fn put(var self, key: str, value: bytes)
```

- `self` bất biến, `var self` cho phương thức sửa.
- Ràng buộc generic `[T: Show]` hoặc giá trị động `dyn Show`.
- Không kế thừa cài đặt; trait có phương thức mặc định.
- Quy tắc mồ côi: `impl Trait for Type` chỉ trong module định nghĩa Trait hoặc Type.
- `trait Error: Show { message, source, span }` là trait lõi (6.1).

### 5.5 Phương thức

`impl User:` thêm phương thức. Gọi `u.method()`. Không UFCS. Phương thức thắng hàm trần cùng tên; hàm trần phải `use` tường minh.

---

## 6. Xử lý lỗi

### 6.1 Result, `?`, trait `Error`

```vis
fn read_config(dir: cap[Dir]) -> Result[Config, AnyError]:
    let text = dir.read_text("config.json")?
    let cfg = json.parse[Config](text)?
    Ok(cfg)
```

- `trait Error: Show { message, source, span }` (QD §7.3): mọi kiểu lỗi in được (`Show`) và cung cấp `message: str`, `source: Error?` (nguyên nhân lồng), `span: Span?` (vị trí nguồn).
- `AnyError` là **kiểu xoá kiểu** (boxed `dyn` là chi tiết cài đặt): bọc mọi `E: Error`, dùng ở ranh giới (main, plugin, task).
- **Mọi `E: Error` tự chuyển sang `AnyError` qua `?`** — không cần `impl Into`. `?` trên `Result[T, E]` trong hàm trả `Result[U, AnyError]` hợp lệ khi `E: Error`.
- `?` trên `T?` chỉ trong hàm trả `U?` (4.4). `?` **không** tự bọc `Result` vào `Result` lồng; `T??` là `Option[Option[T]]` lồng hợp lệ (bảng giá trị — 4.4).
- `main -> Result[(), AnyError]`. Phía plugin Rust, tên của cùng trait là **`vis::Error`** (17).

> **Hiện thực VS2 (VD-222, 18/11/2026 — quyết định proxy của Agent 1, A0 duyệt lại khi tiếp nhận)**:
> `trait Error: Show` mang **3 phương thức mặc định-less** (`message(self) -> str`, `source(self) -> Error?`, `span(self) -> str?`); mọi lỗi std là
> **bản ghi dựng sẵn `Error { message: str, source: Error?, span: str? }`** (đệ quy qua `Error?`; `span`
> là chuỗi `path:line:col`). `AnyError` là **alias bản ghi `Error`** (RecId(0)) — **VD-231** (A0 2026-11-19, thay nội dung proxy `VD-222 §5`; không có `dyn`; `?` không kiểm
> biến thể lỗi). `std.json.decode` → **`Result[Json, Error]`** với **enum dựng sẵn `Json`**
> (`Null/Bool/Num/Str/Arr/Obj`; `Num` giữ cả `int` lẫn `float` ở payload `{error}`). Giá trị `Json`
> dùng `match` được; bản ghi `Error` in `print` chỉ `{message}`. `main -> Result[_, AnyError]` compile
> sạch; `Err` ở `main` ⇒ exit 1 (đã có, VD-178).

### 6.2 `else` xử lý tại chỗ

```vis
let cfg = read_config(dir) else:
    # else phải thoát, không trả giá trị trực tiếp
    return Config.default()
```

Khối `else` phải **thoát trên mọi nhánh** (`return`/`break`/`continue`, hoặc `if`/`match` mọi nhánh thoát); không trả giá trị trực tiếp.

### 6.3 Optional sang Result

`x.ok_or("thiếu email")?`

### 6.4 panic

Cho vi phạm bất biến, kể cả lỗi số học: tràn, chia 0, `%0`, mũ âm với `int`, chỉ số ngoài phạm vi, `assert`. **Payload của panic là `AnyError`** (QD §7.3): `panic(err)` nhận `E: Error`; `panic("chuỗi")` là đường tắt tạo `AnyError` với `message`. panic dừng task hiện tại, in vết ngăn xếp có vị trí nguồn. Không bắt được trong code thường; chỉ ranh giới task/shell bắt để báo cáo.

> Mức hiện thực VS2: xem mục "Mức hiện thực VS2".

### 6.5 Lỗi trong `main` và mã thoát

`fn main(...) -> Result[(), AnyError]`: lỗi được in đẹp, mã thoát 1.

| Mã | Nghĩa | Nguồn |
|---|---|---|
| 0 | Thành công | `main` trả `Ok`, hoặc lệnh shell xong bình thường |
| 1 | Lỗi từ `main` | `Err` của `main` |
| 2 | Lỗi dùng / lỗi kiểu / lỗi cú pháp | `vis` trước khi chạy (cờ sai, tệp sai) |
| 101 | panic | task panic; ViShell đặt mã này cho lệnh bị panic |
| 126 | Không chạy được (không phải tệp thực thi, thiếu quyền) | host |
| 127 | Không tìm thấy lệnh | host |
| 130 | Bị huỷ (Ctrl-C, `Cancel`) | tín hiệu, job control |

Bảng này đúng QD §7.3 và khớp quy ước POSIX cho 126/127/130; `| complete` trả `code`/`how` theo cùng phân loại (9.5).

> Mức hiện thực VS2: xem mục "Mức hiện thực VS2".

### 6.6 Ranh giới lệnh trong ViShell

- ViShell bọc **mỗi lệnh** trong **một task có heap arena riêng** (QD §7.3). Ranh giới lỗi là **lệnh**, không phải tiến trình và không phải phiên.
- panic giải phóng arena của lệnh, in trace + span, đặt mã **101**, và **giữ** biến phiên, cwd, job, lịch sử.
- Tài nguyên mà lệnh mở (tệp, tiến trình con, kênh) là **cap của phiên**, đăng ký vào arena của lệnh và **tự đóng** khi arena giải phóng.
- **Chưa thêm `defer`** ở bản này (QD §7.3); nếu sau này cần là thay đổi ngữ nghĩa phải qua Agent 0 (VD-08).

---

## 7. Mô hình giá trị và bộ nhớ

### 7.1 Ngữ nghĩa giá trị

Mọi kiểu (trừ `ref`, `cap`, `stream`, kênh) có ngữ nghĩa giá trị:

```vis
var a = [1, 2, 3]
var b = a
b.push(4)        # a vẫn là [1, 2, 3]
```

Cài đặt: đối tượng heap đếm tham chiếu; ghi vào đối tượng có số tham chiếu > 1 thì sao chép trước (copy-on-write).

### 7.2 Không GC truy vết

Ngữ nghĩa giá trị không tạo được chu trình. Chu trình chỉ có qua `ref[T]`; dùng `weak[T]` để phá. Bản debug có bộ phát hiện chu trình báo rò rỉ trong test. Không GC truy vết nên không có khoảng dừng, phù hợp giao diện và âm thanh.

### 7.3 `ref[T]`

```vis
let counter = ref(0)
let inc = () => counter.set(counter.get() + 1)
```

Chỉ dùng trong một luồng. Chia sẻ giữa luồng: kênh hoặc `sync.Mutex[T]`.

### 7.4 Gửi giữa luồng

Giá trị có ngữ nghĩa giá trị là `Send`. Khi gửi, nếu chỉ có một tham chiếu thì chuyển quyền sở hữu, ngược lại sao chép sâu. Mỗi luồng có heap và bộ đếm tham chiếu không atomic riêng.

---

## 8. Module và gói

- Mỗi tệp là một module. `use std.fs`, `use ./util`, `use pkg.http`.
- `pub` để xuất; mặc định riêng tư.
- **Không có `as`** (đã bỏ khỏi từ khoá, 2.1): muốn tên ngắn thì `use` đúng mục cụ thể.
- Cấm vòng phụ thuộc giữa module.
- Gói: **mô hình phi tập trung kiểu Go** — tên gói = **đường dẫn**, phiên bản = **tag git semver**, chọn bằng **MVS**, `vis.lock` = **sha256 của cây tệp chuẩn hoá**, sổ hash `sum.vifast.org`; **`[thiết kế VS3-6, chưa triển khai]`** — chi tiết ở **Phụ lục C**, trạng thái mã đang chạy ở **C.2**.
- Script một tệp khai phụ thuộc ở đầu tệp:

```vis
#!/usr/bin/env vis
#| deps: http = "git+https://example.org/vis-http@a1b2c3"
```

- Gói không có mã chạy lúc cài đặt.
- Hash của **closure phụ thuộc** (tệp chính + mọi phụ thuộc + phiên bản compiler) là khoá của cache (14.5) **và** của consent quyền (11.3).

---

## 9. Chế độ lệnh (shell)

### 9.1 Ý tưởng và mô hình **hai pha**

Chế độ lệnh là **cú pháp thứ hai**, và được xử lý thành **hai pha** (QD §1 **Q-D**):

1. **`vis-syntax` → `CmdCST`**: lex + parser chế độ lệnh sinh CST **chưa định kiểu**; đơn vị cơ bản là `Word` giữ **nguyên văn** từ trần (để báo lỗi và để `vish-edit` tô màu). Ở pha này chưa biết `5mb` là `size` hay `str`, chưa biết `size` là trường hay tên lệnh.
2. **`cmd_lower` (trong `vis-types`) → HIR**: dùng **bảng chữ ký** để quyết định: literal theo kiểu tham số, glob theo kiểu tham số, `it` + viết tắt trường, `tên cmd` vs chương trình ngoài, binding `--flag`, `--help`.

Hệ quả thuật ngữ: hai chế độ ra **cùng HIR**, không phải "cùng AST" (sửa câu cũ ở 1.1 và 18.2). Dùng ở:
- Mỗi dòng gõ trong ViShell.
- Khối `cmd { ... }` trong tệp `.vis`.
- Tệp `.vish`.

Bảng "luật → pha":

| Luật | Pha |
|---|---|
| tách `word`, `"..."`, `'...'`, `$x`, `$env.NAME`, `--flag`, `--`, `;`, `&`, `\|`, `^` | `vis-syntax` (`CmdCST`) |
| `CmdCST` + vị trí nguồn + golden test từng hàng bảng 9.4 | `vis-syntax` |
| `5mb` → `size` theo kiểu tham số | `cmd_lower` |
| `*.txt` → glob theo kiểu tham số (`list[path]`/`glob`) | `cmd_lower` |
| `where size > 5mb` → `where it => it.size > 5mb` | `cmd_lower` |
| `ls` là `cmd` nội bộ, biến hàm, hay chương trình ngoài | `cmd_lower` |
| `--flag` binding vào tham số, sinh `--help` | `cmd_lower` |
| `-5` là số hay cờ (theo kiểu tham số) | `cmd_lower` |

### 9.2 Khai báo lệnh

```vis
## Liệt kê tệp
pub cmd ls(path: path = p".", --all: bool = false, --long: bool = false) -> stream[FileEntry]:
    ...
```

- `cmd` là hàm bình thường, gọi được bằng cú pháp lệnh, tham số `--x` thành cờ, `bool` thành cờ không giá trị *(tự sinh `--help` là đích thiết kế, chưa hiện thực — `SPEC.md` §12)*.
- Lệnh nhận `ctx: Ctx` ngầm (thư mục hiện tại, môi trường, terminal, quyền của phiên). Hàm thường không có `ctx`.
- Tham số mặc định kiểu `path` viết `p"."` (3.5), không viết `"."`.

### 9.3 Phân tích một dòng lệnh

```ebnf
pipeline   := stage ('|' stage)*  ['&']
stage      := command arg*   |   '(' expr ')'
command    := ten_cmd | bien_ham | chuong_trinh_ngoai | '^' ten_cmd
arg        := word | '--flag' [value] | '$' ident ('.' ident)* | '$env' '.' ident | '(' expr ')' | string | closure_arg
shell_item := use | fn | cmd | shell_let | pipeline    // .vish và REPL
shell_let  := 'let' IDENT [':' type] '=' pipeline NEWLINE   // vế phải là pipeline chế độ lệnh
```

- **Metachar**: khoảng trắng, `( ) [ ] { } ; & $ ' " |`; `#` khi đứng đầu từ. Từ trần là chuỗi liên tục không chứa metachar. `"..."` có nội suy; `'...'` thô; `\` chỉ trong chuỗi.
- `$x` biến phiên; `$env.NAME` biến môi trường. `;` tách pipeline; `&` nền chỉ khi là token cuối và có khoảng trắng trước; `--` kết thúc cờ; `-5` là số nếu tham số kiểu số, ngược lại là cờ.
- **Tham số hiểu theo chữ ký lệnh — pha `cmd_lower` (QD §1 Q-D)**: `vis-syntax` sinh `CmdCST` với từ trần **chưa định kiểu**; `cmd_lower` trong `vis-types` dùng bảng chữ ký quyết `./photos`→`path`, `5mb`→`size`, glob theo kiểu, `it` + viết tắt trường, `--flag` binding. Không hard-code chữ ký trong parser.
- Chương trình ngoài: mọi tham số là `str`, glob mở rộng trước khi truyền; `^ten` ép gọi ngoài.
- Closure-arg kéo tới `|` kế tiếp ở **độ sâu ngoặc 0**; or-pattern trong một stage phải đặt trong ngoặc.
- `from json` không tham số trả `Json`; `where` trên `Json` là lỗi kiểu, gợi ý `from json[T]`.

### 9.4 Xung đột ký hiệu và cách giải

| Ký hiệu | Chế độ lệnh | Chế độ script |
|---|---|---|
| `\|` | pipe ở độ sâu 0 | or-pattern trong pattern; **không** là toán tử nhị phân |
| `\|>` | — | pipe biểu thức |
| `>` `<` | so sánh trong tham số biểu thức; không redirect | so sánh |
| `#` | chú thích khi đứng đầu từ; `https://x#y` giữ nguyên | chú thích |
| `%` | modulo; jobspec dùng `job 1` | modulo |
| `*` `**` | glob (một/đệ quy) | nhân/luỹ thừa |
| `-x --x --` | cờ; `--` kết thúc cờ; `-5` là số nếu kiểu số | trừ |
| `$` | `$x`, `$env.NAME` | không dùng |
| `[` `(` | biểu thức/list literal phải trong `( )`; glob char-class | index/gọi |
| `;` `&` | tách pipeline / nền | không dùng |
| `^ten` | ép gọi chương trình ngoài | không dùng |
| Ghi tệp | `\| save out.txt` | `file.write(...)` |

### 9.5 Luồng dữ liệu

- `stream[T]` lười, kéo, có backpressure, huỷ khi bị bỏ. `take 10` dừng nguồn sớm; SIGPIPE/early-close do `take` **không phải lỗi** pipeline.
- Chương trình ngoài: stdout là `stream[bytes]`; chuyển đổi bằng `| lines`, `| from json[T]`, `| from csv`, `| from toml`; ngược lại `| to json`.
- Mã thoát khác 0 thành lỗi pipeline; `| complete` **chặn** lỗi pipeline và trả `{stdout, stderr, code, how}`.
- Khai chữ ký cho chương trình ngoài:

```vis
extern cmd git(sub: GitSub, --oneline: bool, ...rest: str)
```

### 9.6 Hiển thị

Giá trị cuối pipeline được hiển thị qua trait `Render`: `list` bản ghi thành bảng, bản ghi thành khối khoá-giá trị, `stream[bytes]` in thẳng. ViTerm trên ViFastOs nhận dữ liệu có cấu trúc thay vì văn bản.

### 9.7 Ví dụ

```vish-session
ls ./photos | where size > 5mb | sort_by modified --desc | take 10
let big = ls ./photos | where size > 5mb
big | each f => f.copy_to(p"./backup")
open users.json | from json[User] | where age >= 18 | get name
git log --oneline | lines | take 5
ps | where cpu > 50pct | each p => p.kill()
http get https://api.example.com/items | from json[Item] | to csv | save items.csv
```

Trong script:

```vis
fn backup_big(ctx: Ctx, dir: path) -> Result[int, AnyError]:
    let files = cmd { ls (dir) | where size > 5mb } |> collect()
    for f in files:
        f.copy_to(p"./backup")?
    Ok(files.len())
```

---

## 10. Bất đồng bộ và song song

### 10.1 async có cấu trúc

```vis
async fn fetch_all(net: cap[Net], urls: list[str]) -> list[Result[str, AnyError]]:
    scope s:
        let tasks = urls.map(u => s.spawn(net.get_text(u)))
        tasks.map(t => await t)
```

- **Kiểu:** `Future[T]` là **kết quả lười**; `Task[T]` là future **đã spawn** (có handle). Gọi một `async fn` **chỉ tạo `Future[T]`, không chạy** (QD §7.3); việc chạy bắt đầu ở `await` hoặc ở `s.spawn`.
- `s.spawn(fut: Future[T]) -> Task[T]` (QD §7.3); `await t: Task[T] -> T`; `await f: Future[T]` chạy nó.
- Mọi task con nằm trong `scope`; ra khỏi `scope` thì task con đã xong hoặc bị huỷ. Không task mồ côi.
- Huỷ (Ctrl-C, timeout) lan theo cây `scope`, điểm huỷ tại mỗi `await`.
- **Panic trong scope** (QD §7.3): **huỷ các task anh em** trong scope trước, rồi **lan** lên scope cha. Đây là ngữ nghĩa bắt buộc, có test ở 18.2.
- `timeout(5s, fut)`, `select` trên nhiều future/kênh.

### 10.2 Kênh

`chan[T](capacity)` trả `(Sender[T], Receiver[T])`. Receiver là `stream[T]`.

> Mức hiện thực VS2: xem mục "Mức hiện thực VS2".

### 10.3 Song song thật

`parallel.map(xs, f)` và `thread.spawn` chạy trên luồng OS; giá trị qua lại phải `Send`. Mỗi luồng một VM với heap riêng.

### 10.4 Lớp dưới

Vòng sự kiện trong runtime: POSIX dùng epoll/kqueue, Windows IOCP, ViFastOs notification + ring. Khác biệt nằm trong `Host`.

---

## 11. Capability và quyền

### 11.1 Mô hình

- Không hàm toàn cục nào chạm hệ thống. Không có `fs.read_text("x")`; phải là `dir.read_text("x")` với `dir: cap[Dir]`.
- Capability chỉ có ba nguồn: tham số `main`, `ctx` của phiên shell, hoặc dẫn xuất hẹp hơn từ capability đang có (`dir.subdir("logs")`, `net.restrict("api.example.com")`).
- Hệ kiểu bảo đảm thư viện chỉ có quyền được truyền vào.
- `print` là stdio của **chính tiến trình**, không phải capability; `sh "..."` cần `cap[Proc]` (QD §7.3).

> Mức hiện thực VS2: xem mục "Mức hiện thực VS2".

### 11.2 Khai báo trong `main`

```vis
fn main(data: cap[Dir] @ p"./data", out: cap[Dir] @ p"./out" (write), net: cap[Net] @ "api.example.com") -> Result[(), AnyError]:
    ...
```

- `@` khai đường dẫn/host mặc định yêu cầu: `cap[Dir]` dùng literal `path` (`p"./data"`), `cap[Net]` dùng **chuỗi host thường** (`"api.example.com"`, không phải path). Kiểm loại ở pha kiểm kiểu. Ghi đè bằng `vis run app.vis --grant data=./other`.
- `vis run --dry` in danh sách quyền chương trình yêu cầu.

### 11.3 Shell

- Phiên ViShell có quyền của người dùng (`ctx`).
- Chạy một tệp `.vis` từ shell: chỉ trao quyền nó khai trong `main`; shell hỏi khi quyền lần đầu được dùng và **nhớ consent theo hash closure** (QD §7.3): hash = **nguồn tệp chính + toàn bộ phụ thuộc (`use`/`deps`) + phiên bản compiler**, dùng **chung hash cache** với 14.5. Nhờ vậy sửa `./util.vis` là consent cũ **mất hiệu lực** — vá lỗ hổng "theo hash tệp chính, bỏ qua phụ thuộc".
- `cmd` trong cấu hình shell chạy với `ctx` của phiên.

### 11.4 Mức bảo đảm theo nền tảng

| Nền tảng | Bảo đảm bởi |
|---|---|
| ViFastOs | Kernel (capability thật); runtime chỉ giữ cap được trao |
| Linux | Runtime kiểm; tăng cường bằng Landlock + seccomp khi có |
| macOS | Runtime kiểm [GT: khả năng sandbox của hệ điều hành] |
| Windows | Runtime kiểm; AppContainer sau |
| Wasm | Môi trường trình duyệt |

Ở chế độ hạn chế quyền: **plugin động bị tắt**, **plugin tĩnh chỉ có trong bản `vis` người dùng tự build** (17).

---

## 12. Trait Host (đa nền tảng)

```rust
pub trait Host: Send + Sync {
    // tệp: luôn tương đối với một handle thư mục (kiểu openat)
    fn dir_open(&self, base: &DirHandle, rel: &VPath, mode: OpenMode) -> HResult<Handle>;
    fn dir_list(&self, d: &DirHandle) -> HResult<DirIter>;
    fn file_read(&self, f: &Handle, buf: &mut [u8], off: Option<u64>) -> HResult<usize>;
    fn file_write(&self, f: &Handle, buf: &[u8], off: Option<u64>) -> HResult<usize>;
    fn stat(&self, base: &DirHandle, rel: &VPath) -> HResult<Meta>;
    // rename, remove, mkdir, watch ...
    // tiến trình: stdio là ỐNG (pipe); không có pty ở bản này
    fn spawn(&self, spec: &ProcSpec) -> HResult<ProcHandle>;     // argv, env, cwd, pipe stdio
    // list_procs ...; pty/tty server: chưa có ở bản đầu, xem §15
    fn proc_wait(&self, p: &ProcHandle) -> HResult<ProcStatus>;   // { code: i32, how: Exited|Cancelled|Faulted|Killed }
    fn proc_suspend(&self, p: &ProcHandle) -> HResult<()>;
    fn proc_resume(&self, p: &ProcHandle) -> HResult<()>;
    fn proc_cancel(&self, p: &ProcHandle) -> HResult<()>;
    // mạng: tcp_connect, tcp_listen, udp_bind, dns_resolve ...
    // thời gian
    fn now_mono(&self) -> Instant;
    fn now_wall(&self) -> DateTime;
    // môi trường, terminal: env_get, env_vars, term_size, term_raw_mode, term_read_key ...
    fn reactor(&self) -> &dyn Reactor;
    fn sandbox_harden(&self, grants: &Grants) -> HResult<()>;
}
```

- **Tiến trình** (QD §3.1): `spawn` dựng stdio bằng **ống/pipe**, không cấp `cap[Term]` cho con; `proc_wait` trả **`{code, how}`** với `how` dùng chung với `| complete` (9.5) và job control (15); `proc_suspend/resume/cancel` là API bắt buộc của backend.
- **pty chưa có** ở bản này; pty + controlling terminal để **tty server** sau (15.1). Vì vậy chương trình toàn màn hình chưa hứa chạy.
- **Trên ViFastOs**, các thao tác tiến trình ở trên là **RPC tới `procsrv`**, không phải syscall: kernel chỉ có `Exit` (syscall 14) và `Tcb.Suspend/Resume`. Đừng đi tìm syscall `wait`.
- Đường dẫn trong lõi là `VPath` (luôn `/`, UTF-8; tên không UTF-8 giữ dạng bytes thoát). Backend chuyển sang đường dẫn gốc.
- Backend thực tế: `vis-host-native` (Linux/macOS/Windows), `vis-host-linux` (Landlock), `vis-host-wasm` (workspace riêng, `wasm32-wasip1`); `vis-host-vifast` ở repo ViFastOs.
- **Shell sở hữu tty**; tiến trình con nhận pipe. Chương trình toàn màn hình (vim/less) để sau với tty server riêng (QD §3.1).
- **Bộ hợp chuẩn Host** chạy giống nhau trên mọi backend (mục 18).

---

## 13. Thư viện chuẩn

| Module | Nội dung |
|---|---|
| `core` | kiểu dựng sẵn, helper Option/Result (**Option/Result hành xử như enum std** — tầng chạy là enum thật; trình kiểm kiểu xử lý như kiểu dựng sẵn để hiển thị `T?` và suy luận nhanh — VD-208), trait chuẩn (`Show`, `Error`, `Render`), `Future`/`Task` |
| `text` | chuỗi, grapheme, chuẩn hoá Unicode, regex, định dạng, so sánh theo locale cơ bản |
| `coll` | list, map, set, deque, heap, sắp xếp ổn định |
| `stream` | map, filter, take, skip, chunk, zip, group_by, sort_by, uniq, sum, count, collect |
| `fs` | Dir, File, đọc/ghi, duyệt, watch, glob |
| `path` | xử lý `path` |
| `proc` | chạy chương trình, pipe, suspend/resume/cancel, mã thoát + `how` |
| `net` | TCP, UDP, DNS, `http` client, TLS (thuần Rust) |
| `time` | `now()`, instant, datetime, múi giờ, duration |
| `fmt` | json, toml, csv, base64, hex (yaml là thư viện ngoài) |
| `crypto` | hash (SHA-2, BLAKE3), random an toàn |
| `term` | màu, bảng, prompt, tiến độ |
| `testing` | `test fn`, assert, snapshot (đổi tên từ `test`, QD §7.3) |
| `sync` | Mutex, kênh, Once |
| `shell` | `cmd` chuẩn: ls, cd, open, save, where, each, sort_by, get, select, take, lines, from, to, ps, kill, http, walk, ... |
| `vifast` | chỉ có trên ViFastOs: binding sinh từ IDL |

Viết bằng ViScript nhiều nhất có thể; phần cần nhanh (regex, hash, json parse) là Rust trong runtime. Phụ thuộc Rust phải thuần Rust và giấy phép tương thích MIT/Apache-2.0.

---

## 14. Kiến trúc cài đặt

### 14.1 Đường xử lý

```text
nguồn (.vis / .vish / dòng lệnh)
  └─ chuẩn hoá NFC (2.1)
       └─ lexer (2 chế độ, trạng thái thụt lề, VS0107)
            └─ parser (đệ quy xuống, phục hồi lỗi) ──> CST không mất thông tin (cho fmt, LSP)
                 ├─ (script) hạ xuống AST
                 └─ (lệnh)  CmdCST: `Word` chưa định kiểu
                      └─ phân giải tên + module
                           └─ kiểm kiểu + `cmd_lower` (bảng chữ ký)
                                └─ HIR có kiểu
                                     ├─ interpreter cây (mô hình tham chiếu)
                                     └─ sinh bytecode ──> xác minh bytecode ──> VM
                                            └─ cache theo hash closure
```

`cmd_lower` nằm trong `vis-types` (không phải trong parser) để giữ DAG crate: parser không cần bảng chữ ký, còn `vis-types` đã có kiểu.

### 14.2 Crate

| Crate | Vai trò | Phụ thuộc |
|---|---|---|
| `vis-syntax` | lexer, parser, CST, AST, `CmdCST`, vị trí nguồn | |
| `vis-diag` | chẩn đoán, mã lỗi, bản dịch vi/en/ja | |
| `vis-types` | phân giải tên, kiểm kiểu, `cmd_lower`, HIR | syntax, diag |
| `vis-interp` | interpreter cây trên HIR (mô hình tham chiếu, đơn giản) | types |
| `vis-bytecode` | định dạng bytecode, sinh mã, xác minh | types |
| `vis-vm` | VM, heap RC/CoW, scheduler task, FFI | bytecode |
| `vis-host` *(gốc)* | trait `Host` (nay ở `vis-runtime`) + mock FS (`vis-host-native::fsmock`) | |
| `vis-host-{native,linux,wasm}` | backend thực tế (thay tên gốc `posix`/`windows`) | host |
| `vis-std` | thư viện chuẩn (.vis + Rust) | vm, host |
| `vis-fmt` | định dạng mã từ CST | syntax |
| `vis-lsp` | language server | types, fmt |
| `vis-cli` | lệnh `vis` | tất cả |
| `vish-edit` | soạn dòng, tô màu, gợi ý | syntax, types |
| `vishell` | shell | cli, edit |
| `vis-plugin` | macro + ABI plugin Rust | vm |

> **Hiện trạng crate ở `main` (2026-11-26, mốc `0.6.0`, `VD-289`/`VD-291`)**: bảng trên là **đích thiết kế gốc**. Cây thật đã hoàn tất **Kiến trúc 5 Tầng DAG** với **23 crate trong workspace chính** (chung 1 `Cargo.lock`, `version.workspace = true`) + **1 workspace riêng** `vis-host-wasm` (target `wasm32-wasip1`):
> - **Tầng 0** (nền tảng thuần, 0 `unsafe`; riêng `vish-term` có dep `rustix`/`crossterm` theo target): `vis-diag`, `vis-syntax`, `vis-fmt`, `vis-plugin-abi`, `vish-term`.
> - **Tầng 1** (IR, lõi dữ liệu & giao thức thuần): `vis-hir` (dữ liệu HIR/Type/`TypeTable`/`StdId`+`FUNCS`), `vis-core` (`Value`/JSON/traits/lỗi, 0 HTTP), `vis-http` (HTTP/1.1 sans-IO + async state machine trên `NetHost`).
> - **Tầng 2** (biên dịch & thực thi, 0 coupling chéo): `vis-types` (chỉ `lower`+`tyck`), `vis-bytecode` (0 dep `vis-types`), `vis-runtime` (`builtin`/`stdlib` chia miền theo `StdId`/scheduler/chan/worker/render), `vis-interp` (tree-walker mỏng), `vis-vm` (0 dep `vis-interp` & `vis-types`).
> - **Tầng 3** (hạ tầng ứng dụng & host): `vis-loader`, `vis-lsp`, `vis-pkg` (tiêm `NetHost`, 0 dep `vis-host-native`), `vis-host-native` (FS `openat2`/`statat`, net/TLS/H2, SQLite), **`vis-host-linux`** (Landlock Linux-only, **đã nằm trong workspace chính** từ `ST-312b`), `vis-plugin-host`, `vis-plugin-macros`, `vish-edit`.
> - **Tầng 4** (đóng gói & kiểm chuẩn): `vis-cli` (vỏ mỏng, chỉ feature-forwarding), `vis-conformance` (harness dữ liệu `test/conformance/**` chạy tự động parity interp↔VM), và workspace riêng `vis-host-wasm`.
> Tên gọi `vishell`/`vis-plugin` ở bảng đích được tách thành `vish-edit` + `vish-term` (đấu nối qua `vis repl`) và `vis-plugin-{abi,host,macros}`.

- **`vis-host-vifast` ở repo `ViFastOs`** (QD §7.5 ST-01): repo này chứa lõi/thư viện + `vis-host-native`/`vis-host-linux` + workspace riêng `vis-host-wasm`; `vish-term` có dep OS theo target.
- **SPDX theo loại tệp** (QD §9.3): `//` cho Rust/asm, `#` cho `.vis .vish .vidl .toml`; tệp không có chú thích dùng sidecar `.license`; tệp sinh do generator phát header.
- **Giấy phép (D2-21)**: MIT OR Apache-2.0; phụ thuộc qua `cargo-deny` với allowlist MIT, Apache-2.0, BSD-2/3-Clause, ISC, 0BSD, Zlib, Unicode-3.0, Unicode-DFS-2016; cấm MPL/GPL/LGPL; `THIRD-PARTY.md` sinh tự động; LICENSE-MIT/APACHE một bản ở gốc repo; **không** tạo NOTICE.
- Luật: `vis-syntax`, `vis-types`, `vis-bytecode`, `vis-vm` không phụ thuộc hệ điều hành (cổng build target wasm32). **Tệp không quá 1.500 dòng** [TK]. **`unsafe` bị cấm theo R2 (danh sách đóng rỗng, 0 `unsafe` tại `0.6.0`; attribute `#![forbid(unsafe_code)]` hiện có ở 11/23 crate)**; **mỗi luật có case âm** chứng minh cổng bắt được vi phạm.

### 14.3 Kiểm kiểu

- Phân giải tên hai lượt (khai báo trước, thân sau).
- Suy kiểu hai chiều, biến kiểu trong phạm vi một hàm; hợp nhất cục bộ.
- Trait: tra cài đặt theo kiểu cụ thể; generic kiểm một lần với ràng buộc.
- Xét hết `match` bằng thuật toán ma trận pattern; **guard không tính coverage**, **kiểu vô hạn bắt buộc `_`** (4.3).
- Phục hồi lỗi: kiểu `{error}` lan truyền im lặng, chỉ báo lỗi gốc.
- Kiểm tăng dần cho LSP và shell: cache theo module.
- Sau khi có chữ ký, `cmd_lower` kiểm literal/glob/`it` của chế độ lệnh rồi mới sang HIR (9.1).

### 14.4 VM

- **Bytecode thanh ghi**, khung hàm có số thanh ghi cố định.
- Ô 64 bit: số nguyên, số thực, bool lưu thẳng; còn lại là con trỏ heap. Nhờ kiểu tĩnh, mỗi hàm có **bản đồ thanh ghi con trỏ** sinh lúc biên dịch; VM không cần thẻ kiểu lúc chạy.
- Generic: biểu diễn đồng nhất + **bảng chứng cứ trait** truyền ngầm (kiểu Swift). Chuyên biệt hoá hàm nóng là tối ưu sau, khi có số đo.
- Lệnh có kiểu (`add_i`, `add_f`, `call_static`, `call_trait`).
- Trình xác minh bytecode: bản đồ con trỏ, đích nhảy, kiểu thanh ghi; bytecode từ cache cũng phải qua xác minh.
- Heap theo luồng, RC không atomic, CoW cho list/map/str/bản ghi.
- Task async là coroutine không ngăn xếp (khung lưu trên heap).
- Giới hạn tài nguyên tuỳ chọn: số lệnh, bộ nhớ, độ sâu đệ quy.

### 14.5 Cache

`<thư mục cache>/vis/<hash>.vbc`, hash = **hash closure**: nguồn tệp chính + toàn bộ phụ thuộc + phiên bản trình biên dịch (cùng hash với consent ở 11.3). Mục tiêu khởi động script đã cache dưới 20 ms [ƯL].

### 14.6 Chẩn đoán

```text
error[VS0412]: kiểu không khớp
  ┌─ app.vis:12:18
12│     let n: int = user.email
  │                  ^^^^^^^^^^ đây là `str?`, cần `int`
  = gợi ý: dùng `int.parse(user.email ?? "0")?` nếu email chứa số
```

Mã lỗi ổn định (`VS` + 4 chữ số, quy tắc cấp ở `ST-02b`), `vis explain VS0412`. Cột theo Unicode scalar (2.4). Ngôn ngữ thông báo theo cấu hình (mặc định theo locale hệ thống).

---

## 15. Kiến trúc ViShell

```text
┌────────────────────────────────────────────────────────────┐
│ ViShell                                                     │
│  vish-edit: soạn dòng, tô màu theo CST, gợi ý theo kiểu,     │
│             gợi ý từ lịch sử, nhiều dòng, phím vi/emacs      │
│  phiên: biến, ctx (cwd, env, quyền), job, lịch sử            │
│  cấu hình: ~/.config/vishell/config.vis (prompt là hàm)      │
├────────────────────────────────────────────────────────────┤
│ vis-types (kiểm tăng dần + cmd_lower) │ vis-vm │ vis-std.shell │
├────────────────────────────────────────────────────────────┤
│ Terminal trait: ANSI (POSIX) │ Windows console │ ViTerm      │
└────────────────────────────────────────────────────────────┘
```

| Thành phần | Thiết kế |
|---|---|
| REPL | đọc dòng, phân tích chế độ lệnh, kiểm kiểu, chạy, hiển thị; lỗi kiểu thì không chạy gì; `DEDENT` ngầm ở cuối mỗi input (2.2) |
| Biến phiên | `let` trong shell sống hết phiên |
| Gợi ý | theo kiểu tham số: `path` gợi ý tệp, `enum` gợi ý biến thể, trường bản ghi trong `where`, cờ của `cmd`, lệnh ngoài theo `extern cmd` |
| Tô màu | theo CST + kết quả phân giải (lệnh không tồn tại tô đỏ) |
| Lịch sử | append-only + chỉ mục; lưu dòng, cwd, thời điểm, thời lượng, mã thoát; tìm mờ |
| Job | `&`, `jobs`, `fg`, `bg`, `kill` — POSIX dùng process group; ViFastOs qua **RPC procsrv** (15.1) |
| Huỷ | Ctrl-C huỷ pipeline qua token huỷ lan theo stream và scope |
| Tương thích | `^cmd` ép gọi chương trình ngoài; `sh "..."` chạy chuỗi qua `/bin/sh` khi thật cần, cần `cap[Proc]` |
| Prompt | hàm ViScript, có giới hạn thời gian |
| Khởi động | cấu hình cache bytecode; mục tiêu dưới 50 ms [ƯL] |
| Terminal | ViShell không tự là terminal; ViTerm nhận giao thức hiển thị có cấu trúc tuỳ chọn |

### 15.1 Job control và terminal

- **Shell sở hữu tty** (QD §3.1, §7.3, §15): ViShell giữ `cap[Term]`; tiến trình con nhận **pipe**, **không** nhận `cap[Term]`.
- Job control `&`, `jobs`, `fg`, `bg`, `kill` là lệnh của shell, thực hiện qua **RPC `procsrv`** (trên ViFastOs) hoặc process group (POSIX). RPC procsrv: `Spawn`, `Wait(pid|gid) -> {code, how}`, `Stop(gid)`, `Cont(gid)`, `Cancel(gid)`, `List`.
- **Ctrl-C huỷ pipeline**: huỷ từ **stage cuối về đầu**, chờ tối đa `T` [ƯL 2 s], rồi finalise; mã thoát **130**.
- **Chương trình toàn màn hình** (vim, less) **để sau**: cần **tty server** riêng cấp pty + controlling terminal. Bản này không hứa; `fg` chỉ hứa với chương trình dùng pipe.
- Ranh giới panic/arena của lệnh: xem 6.6.

---

## 16. Công cụ

| Lệnh | Chức năng |
|---|---|
| `vis run f.vis [args]` | kiểm kiểu + chạy |
| `vis check` | chỉ kiểm |
| `vis fmt` | định dạng (một kiểu duy nhất: 4 dấu cách, sửa tab) |
| `vis test` | chạy `test fn`, snapshot |
| `vis doc` | sinh tài liệu từ `##` |
| `vis explain VSxxxx` | giải thích mã lỗi |
| `vis lsp` | language server (extension VS Code mỏng) |
| `vis new`, `vis add` | tạo gói, thêm phụ thuộc |
| `vis repl` / `vish` | REPL thuần / ViShell |

> **Hiện trạng `0.6.0` (`VD-290`)**: `vis` có `run`, `check`, `fmt`, `test`, `doc`, `explain`,
> `lsp`, `pkg`, `plugin`, `new`, `repl` (đã đấu nối `vish-edit` + `vish-term`, hỗ trợ `--format viterm`),
> `doctor`, `cache`, `version`; **chưa** có `vis add` hay binary riêng `vish`. Thêm gói bằng `vis pkg add`.

---

## 17. Plugin Rust

```rust
#[vis::module(name = "image")]
mod image {
    #[vis::func]
    pub fn resize(data: Bytes, w: u32, h: u32) -> Result<Bytes, vis::Error> { ... }
}
```

- Macro sinh chữ ký ViScript từ chữ ký Rust, kiểm lúc build. Lỗi plugin dùng **`vis::Error`** — tên phía Rust của `trait Error` (6.1).
- Nạp: **liên kết tĩnh** vào bản `vis` tuỳ biến, hoặc **thư viện động** với ABI ổn định có số phiên bản.
- **Chế độ hạn chế quyền** (QD §7.3): **plugin động bị tắt**; **plugin tĩnh chỉ có** trong bản `vis` do **người dùng tự build** — bản phát hành mặc định không kèm plugin tĩnh nào.
- Plugin không nhận quyền ngầm; muốn chạm tệp phải nhận `cap[...]`.

---

## 18. Kiểm thử theo từng phần

### 18.1 Tầng

| Tầng | Nội dung | Mục tiêu |
|---|---|---|
| L0 | unit, property test từng crate | < 15 s |
| L1 | bộ test ngữ nghĩa `.vis` trên interpreter và VM | < 60 s |
| L2 | vi sai interpreter/VM trên chương trình sinh ngẫu nhiên; fuzz parser/typechecker; hợp chuẩn Host trên máy hiện tại | < 5 phút |
| L3 | ma trận Linux, macOS, Windows, wasm (và ViFastOs khi có) | CI |
| L4 | fuzz dài, benchmark *(Miri chưa cấu hình trong repo)* | đêm |

### 18.2 Theo từng phần

| Phần | Cách kiểm |
|---|---|
| Lexer | bảng token vàng (60 dòng ở `SPEC-lex.md`); fuzz không panic; **thụt lề suy đơn vị**, **tab = `VS0107` nhưng vẫn lex**, **NFC** (`'ố'` NFD thành một literal hợp lệ) |
| Parser | **vòng tròn**: parse → fmt → parse cho HIR bằng nhau; in lại CST **đúng văn bản gốc** (lossless); fuzz không panic; mỗi tệp lỗi trong `tests/parse-errors` cho **đúng một** lỗi đầu tại dòng ghi trong fixture |
| CST | **không mất thông tin**: giữ độ rộng thụt lề gốc, chú thích, dấu phẩy cuối, thứ tự trường; `fmt` idempotent |
| Chế độ lệnh | `bảng dòng lệnh → CmdCST` vàng cho **từng hàng bảng 9.4** + 10 ca mơ hồ (ST-06); "cùng HIR" chỉ kiểm sau khi có `cmd_lower` (vòng 2) |
| Kiểm kiểu | tệp `.vis` có chú thích kỳ vọng `# error: VS0412` hoặc `# ok`; mỗi mã lỗi có ca dương và ca âm; snapshot thông báo lỗi |
| Xét hết match | so với bộ liệt kê vét cạn trên enum nhỏ sinh ngẫu nhiên; **guard không tính**, **kiểu vô hạn cần `_`** |
| Optional | `T → T?` tự nâng; `T??` = `Option[Option[T]]` lồng hợp lệ (không làm phẳng; bảng giá trị — 4.4); `?` trên `T?`; `if let`; `.get/.last` khi rỗng; `xs[i]?` |
| Số | `%` dấu theo số chia (`SPEC.md` §4.5); `%0` `VS0502`; `**` phải-kết-hợp; mũ âm panic; bit count ≥ 64 panic; NaN `==` false |
| Interpreter | mô hình tham chiếu, giữ đơn giản |
| Bytecode + VM | **vi sai**: bộ sinh chương trình đúng kiểu theo seed, chạy trên interpreter và VM, so đầu ra, mã thoát, lỗi; tự thu nhỏ ca lệch |
| Trình xác minh | đột biến bytecode hợp lệ phải bị từ chối hoặc vẫn an toàn |
| Heap RC/CoW | test rò rỉ (đối tượng sống về 0); test ngữ nghĩa giá trị *(0 `unsafe` R2; Miri chưa cấu hình)* |
| async/scope | lập lịch tất định theo trace/seq trong `crates/vis-runtime/src/rt/frame_test.rs` + `crates/vis-conformance/tests/async_api_it` (`lat257_fairness` dùng seed) |
| Host | **bộ hợp chuẩn**: cùng tệp test chạy trên mọi backend; khác biệt hợp lệ khai báo rõ; `wait -> {code, how}`; suspend/resume/cancel |
| Quyền | test âm: `..`, symlink ra ngoài, dẫn xuất rộng hơn đều phải bị chặn; consent theo **hash closure** mất hiệu lực khi phụ thuộc đổi |
| Thư viện chuẩn | test `.vis` + so với triển khai tham chiếu trên host (ví dụ json với serde_json) |
| ViShell | phiên kịch bản qua pty giả: gõ phím, chụp màn hình văn bản, so snapshot; gợi ý; job; Ctrl-C; panic giữ biến/cwd |
| LSP | kịch bản JSON-RPC, snapshot; cột scalar ↔ UTF-16 ở biên |
| Hiệu năng | benchmark cố định (vòng lặp số, chuỗi, map, pipeline 1 triệu dòng, khởi động lạnh/ấm); lịch sử, cảnh báo hồi quy > 10% |

### 18.3 Hồi quy

Mỗi lỗi sửa có `tests/regress/<mã>.vis`. Ca lệch từ vi sai được thu nhỏ trước khi ghi.

### 18.4 Cổng

| Lệnh | Nội dung |
|---|---|
| `vis-dev check` | fmt, clippy, R1..R10, **DAG 5 tầng + self-test**, toolchain, release, fixtures, report-check, build, doc-examples, readme-examples (không chạy L0) |
| `vis-dev gate --fast` | `vis-dev check` + L0 test (nextest + doc-test); không build wasm32, chưa có L1 |
| `vis-dev gate` | chỉ nhận `gate --fast`; không có full gate/L2 (thiếu `--fast` ⇒ exit 2) |
| `vis-dev nightly` | `gate --fast` + fuzz parser (`--fuzz-minutes`, mặc định 2) + vòng tròn fmt; không L4/benchmark |

Không retry. Không `#[ignore]` để qua cổng.

- **Cổng "doc-examples parse"** (QD §7.4): trích **mọi** khối mã nhãn `vis`/`vish-session` trong `docs/`, chạy `vis check`; **danh sách ngoại lệ phải khai báo tường minh** trong `docs/doc-examples-allow.txt` — dự kiến: khối sơ đồ ASCII, Rust, EBNF và các khối cố ý sai. Không có ngoại lệ ngầm.
- **Tiêu chí lossless của ST-07**: (a) `fmt` in lại **đúng văn bản gốc** trên 100 % fixture đã đúng chuẩn (lossless CST→text); (b) `fmt` **idempotent** — `fmt(fmt(x)) == fmt(x)`; (c) tệp có tab: `fmt` sửa thành 4 dấu cách; (d) tệp có lỗi cú pháp: `fmt` **không sửa**, báo lỗi, mã thoát 2.

---

## 19. Lộ trình

| Mốc | Nội dung | Tiêu chí xong | Phụ thuộc |
|---|---|---|---|
| VS-SPEC | **Áp errata S1..S11/L1..L8 + APPROVED** cho `SPEC-lex.md` + **Phụ lục A** + bảng ưu tiên (Agent 1 soạn) + sổ mã lỗi (`ST-02b`); 60 golden token chuyển ST-04, 30 golden biểu thức chuyển ST-05 | `APPROVED <ngày> Agent 0` trong `agent/QUEUE.md`; 60 golden token + 30 golden biểu thức; mọi khối mã trong tài liệu parse được (ngoại lệ khai báo) | |
| VS0 | syntax 2 chế độ + diag + types (kiểu cơ bản, bản ghi, enum, `T?`, Result, list/map, match xét hết, hàm, closure) + interpreter + bộ test ngữ nghĩa | ≥ 300 test `.vis`; fuzz parser 1 giờ không panic; vòng tròn fmt; **100 % fixture tài liệu parse** | VS-SPEC |
| VS1 | generic, trait, module, bytecode + VM + xác minh + cache, `vis-runtime`, `vis-host-native`, `vis run/check/fmt/test`, `cmd_lower` | vi sai interp/VM 100.000 chương trình 0 lệch; khởi động ấm < 20 ms [ƯL] | VS0 |
| VSH1 | ViShell trên Linux/macOS: chế độ lệnh đầy đủ, stream, chương trình ngoài, gợi ý theo kiểu, lịch sử, job (chưa chương trình toàn màn hình) | dùng hằng ngày được; test pty xanh | VS1 |
| VS2 | async có cấu trúc, kênh, net/http, quyền + Landlock, `vis-host-native` (Linux/macOS/Windows), `vis-host-wasm`, LSP, gói | bộ hợp chuẩn Host xanh 4 nền tảng | VS1 |
| VSH2 | ViShell trên ViFastOs + vis-host-vifast (workspace ngoài) + binding IDL | thay shell tạm của ViFastOs | VS2, ViFastOs U1 |
| VS3 | plugin Rust, thread song song, binding toolkit, ViTerm hiển thị có cấu trúc | ứng dụng desktop nhỏ viết bằng ViScript | VS2, ViFastOs G3 |

VS-SPEC tới VS2 không phụ thuộc ViFastOs, chạy song song với kernel.

**Cổng chặn:** `ST-02a` ở trạng thái `REVIEW` **chặn `ST-04..ST-09`** (QD §7.5); lexer/parser/fmt không bắt đầu trước khi `ST-02a` được duyệt. `ST-02b`, `ST-03`, `ST-10` không bị chặn.

---

## 20. Quy trình Agent 2 và giao việc vòng 1

### 20.1 Quy trình

Dùng nguyên quy trình mục 11 tài liệu ViFastOs (QUEUE, STATE, JOURNAL, BLOCKED, DECISIONS, báo cáo MD + JSON, vòng 8 bước, luật cấm, ngân sách, chạy qua đêm), với các điểm riêng:

- Thư mục điều khiển `agent/` (gốc repo ViScript); hai dòng có QUEUE riêng, không giẫm nhau.
- Lệnh cổng là **`vis-dev ...`** thay cho `v2 ...` (`vis-dev check`, `vis-dev gate --fast`, `vis-dev nightly`).
- Thay đổi ngữ nghĩa ngôn ngữ (cú pháp, quy tắc kiểu) **luôn** qua Agent 0; Agent 2 cài đặt theo tài liệu này, `SPEC-lex.md` và Phụ lục A. Chỗ chưa rõ: ghi BLOCKED kèm đề xuất + ví dụ, làm task khác.
- Lỗi phát hiện từ fuzz/vi sai: thu nhỏ, ghi `tests/regress/`, test đỏ trước rồi mới sửa.
- Duyệt **chỉ** bằng dòng `APPROVED <YYYY-MM-DD> Agent 0` trong `agent/QUEUE.md` + một mục VD mới; không duyệt bằng chat (QD §4, D2-22).

### 20.2 Giao việc vòng 1

Nhãn task đổi **VT → ST** (QD §2.1); cột Trạng thái dùng `READY | BLOCKED | REVIEW | DONE`.

| ID | Task | Phụ thuộc | Ngân sách | Trạng thái | Tiêu chí xong |
|---|---|---|---|---|---|
| ST-01 | Repo ViScript (gốc) + `agent/` (không ghi đè) + SPDX **theo loại tệp** + cổng 1.500 dòng/`unsafe` có case âm + **`vis-host-vifast` ở repo ViFastOs** | — | 3 h | READY | cổng chạy; 3 case âm; `cargo build` workspace rỗng xanh |
| ST-02a | **Áp errata mục 3 + APPROVED** (Agent 1 soạn SPEC-lex/Phụ lục A/bảng ưu tiên) | — | 3 h (2 phiên) | **REVIEW** | errata áp xong; `APPROVED <ngày> Agent 0`; sau APPROVED là **DONE** |
| ST-02b | Sổ mã lỗi `VS` + 4 chữ số + quy tắc cấp | ST-01 | 2 h | READY | bảng mã; `vis explain` được |
| ST-03 | `vis-diag`: cột theo **Unicode scalar**, render, bảng vi/en/ja | ST-01 | 3 h | BLOCKED | snapshot 20 ca, có tiếng Việt/emoji; cột LSP đổi UTF-16 ở biên |
| ST-04 | Lexer theo `SPEC-lex` (mở ngay sau ST-02a DONE) | ST-02a | 3 h | BLOCKED | **60 golden token đỏ trước** + fuzz 10 phút + NFC/NFD; tab = `VS0107` vẫn lex |
| ST-05 | Parser + **CST lossless** | ST-04 | 3 h | BLOCKED | **30 golden biểu thức đỏ trước**; 100 % fixture tài liệu parse; mỗi tệp lỗi đúng 1 lỗi đầu |
| ST-06 | `CmdCST` + golden từng hàng bảng 9.4 + 10 ca mơ hồ | ST-05 | 3 h | BLOCKED | golden `CmdCST`; `cmd_lower` để vòng 2 |
| ST-07 | `vis-fmt`: lossless, idempotent, sửa tab | ST-05 | 3 h | BLOCKED | vòng tròn parse→fmt→parse; 4 tiêu chí ở 18.4 |
| ST-08 | Runner chỉ `--check` cú pháp (chưa interpreter) | ST-05 | 2 h | BLOCKED | TAP; chạy fixture |
| ST-09 | Fixture theo QD §7.4 + **cổng doc-examples parse** (1 fixture/khối mã + 1/quyết định; cấm `...`) | ST-06, ST-07, ST-08 | 2 h | BLOCKED | xanh; cổng doc-examples bật |
| ST-10 | Báo cáo `R1-viscript` (MD + JSON, có `project`) | các task | 1 h | READY | theo §11.7 tài liệu ViFastOs |

`ST-02a` **chặn `ST-04..ST-09`** cho tới khi có `APPROVED`; sau đó **DONE** và ST-04 mở ngay. Golden token là test đỏ đầu tiên của ST-04; golden biểu thức là test đỏ đầu tiên của ST-05; cổng doc-examples bật ở ST-09. `ST-02b/ST-03/ST-10` chạy song song. `cmd_lower` ở vòng 2 (sau `vis-types`).

---

## 21. Các lựa chọn đã chốt

| Mã | Câu hỏi | Chốt | Lý do |
|---|---|---|---|
| Q1 | Từ khoá tiếng Anh hay tiếng Việt? | **Tiếng Anh**; định danh Unicode cho phép tiếng Việt; thông báo lỗi có tiếng Việt; **thêm `const`, bỏ `as`, `test` là từ khoá theo ngữ cảnh** | Giống JS/TS, Python, Rust: từ khoá tiếng Anh, tên biến Unicode. Từ khoá có dấu gõ chậm, phụ thuộc bộ gõ |
| Q2 | `int / int` cho `int` hay `float`? | `int`, có lint khi chia hai literal (hạ mức) và lint khi kết quả dùng với `float`/`percent`; `%`/`**` theo bảng 3.6 | Nhất quán với kiểu tĩnh, không chuyển đổi ngầm |
| Q3 | Thụt lề | **Đầu vào: thụt lề nhất quán bất kỳ, đơn vị suy từ cấp đầu; đầu ra `vis fmt` luôn 4 dấu cách** [TK]. **Tab**: `VS0107` là cảnh báo-lỗi của lexer, coi tab = 4 cột, **vẫn lex tiếp**; `vis check` coi là lỗi; `vis fmt` sửa | Dán mã không chết ở dòng đầu; vẫn một kiểu ở đầu ra; vá mâu thuẫn "tab là lỗi từ vựng nhưng fmt tự sửa" |
| Q4 | Tên | ViScript (`.vis`, lệnh `vis`), ViShell (`.vish`, lệnh `vish`) | Ngắn, nhất quán với hệ ViFast |
| Q5 | Chỉ số ngoài phạm vi | **`xs[i]` panic** với thông điệp nêu chỉ số + độ dài; **`xs[i]?` trả `T?`**; `xs.get(i)` trả `T?`; `xs[-1]` panic có thông điệp; **cấm `s[i]`** trên `str` (dùng `.chars()/.graphemes()/.bytes()/.byte_at(i)?`) | Lỗi lập trình hiện rõ; vẫn có đường an toàn; `str` không có chỉ số theo byte/scalar |
| Q6 | Giấy phép | **MIT OR Apache-2.0** | Giống Rust; dễ dùng lại, có điều khoản **bằng sáng chế** (patent grant) của Apache |
| Q7 | `decimal` trong lõi | Không, là thư viện | Giữ lõi nhỏ |
| Q8 | Toán tử bit | Hàm `bit_and`/`bit_or`/`bit_xor`/`bit_not`/`shl`/`shr`/`ushr`, không ký hiệu. **`\|` không bao giờ là toán tử nhị phân trong biểu thức; pattern giữ `\|`** (or-pattern) và chế độ lệnh giữ `\|` cho pipe | Giải phóng `\|` khỏi bit-ops mà vẫn giữ or-pattern quen thuộc; sửa câu cũ "giải phóng `\|` cho pipe ở mọi chế độ" |

### 21.1 Chốt bổ sung sau review (trỏ QD §7)

| # | Chốt | QD |
|---|---|---|
| 1 | **NFC toàn tệp trước khi lex**; cột chẩn đoán theo scalar, LSP đổi UTF-16 ở biên | §7.1 |
| 2 | Float phải có chữ số sau `.`; `1..2` là range; `_` chỉ giữa hai chữ số; literal tràn i64 = lỗi biên dịch | §7.1 |
| 3 | Đơn vị `size` = `b kb mb gb tb kib mib gib tib`; `duration` = `ns us ms s m h d w`, ghép giảm dần là một token | §7.1 |
| 4 | **Bỏ `50%` → `50pct`**; `%` chỉ modulo; job spec `job 1` | §7.1 |
| 5 | Năm dạng chuỗi + bảng escape + nội suy `{expr}`/`{expr:spec}`/`{{`/`}}` | §7.1 |
| 6 | `#`: script luôn là chú thích; lệnh chỉ khi đứng đầu từ; `https://x/y#frag` giữ nguyên | §7.1 |
| 7 | `set{` dính liền là set literal; có khoảng trắng là định danh; `?` maximal munch | §7.1 |
| 8 | `%` dấu theo số bị chia, `%0` panic, có `rem_euclid`/`mod_floor`; `**` phải-kết-hợp, cao hơn `*`, mũ âm panic | §7.3 |
| 9 | Bit: thêm `bit_not`, `ushr`; `shr` số học; đếm ≥ 64 panic; có `checked_shl/shr` | §7.3 |
| 10 | Bảng ưu tiên **12 mức** (postfix → `**` → một ngôi → `* / %` → `+ -` → `..` → `??` → so sánh → `not` → `and` → `or` → `\|>`) | §7.3 |
| 11 | Optional: tự nâng `T → T?` ở gán/trả/đối số (nhiều lớp — `T??` hợp lệ); `?` trên `T?`; pattern `Some/None/Ok/Err` | §7.3 |
| 12 | Xét hết: guard **không** tính coverage; kiểu vô hạn **bắt buộc** `_` | §7.3 |
| 13 | `trait Error: Show { message, source, span }`; `AnyError` xoá kiểu; `?` tự chuyển; `main -> Result[(), AnyError]`; plugin dùng `vis::Error` | §7.3 |
| 14 | Mã thoát 0/1/2/101/126/127/130; panic payload `AnyError`; ViShell bọc **mỗi lệnh** trong task arena riêng, panic giải phóng arena, giữ biến/cwd/job/lịch sử; chưa có `defer` | §7.3 |
| 15 | Consent nhớ theo **hash closure** (nguồn + phụ thuộc + phiên bản compiler), dùng chung hash cache | §7.3 |

---

## 22. Quyết định

| Mã | Nội dung |
|---|---|
| VD-01 | ViScript có kiểu tĩnh bắt buộc, không `any`, không null |
| VD-02 | Một ngôn ngữ, hai chế độ cú pháp, cùng **HIR**/kiểm kiểu/VM; ViShell là chương trình riêng |
| VD-03 | Ngữ nghĩa giá trị + RC + copy-on-write; không GC truy vết; chu trình chỉ qua `ref`, phá bằng `weak` |
| VD-04 | Lõi (syntax, types, bytecode, vm) không phụ thuộc hệ điều hành, build được wasm32 |
| VD-05 | Mọi truy cập hệ thống qua capability; không hàm toàn cục chạm hệ thống |
| VD-06 | Interpreter cây là mô hình tham chiếu, giữ mãi để kiểm vi sai VM |
| VD-07 | Không JIT; không `eval` chuỗi trong chế độ quyền hạn chế |
| VD-08 | Thay đổi SPEC chỉ qua Agent 0; mỗi tính năng mới phải có ví dụ + test trước |
| VD-09 | Từ khoá tiếng Anh, định danh Unicode (NFC), thông báo lỗi vi/en/ja |
| VD-10 | Giấy phép MIT OR Apache-2.0; phụ thuộc phải tương thích |
| VD-11 | Chuẩn hoá: **toàn bộ tệp nguồn được chuẩn hoá NFC trước khi lex** — 'ố' gõ kiểu nào cũng là một scalar. |
| VD-12 | Thụt lề: đầu vào nhận thụt lề nhất quán bất kỳ, đơn vị suy từ cấp đầu; đầu ra `vis fmt` luôn **4**. Tab: lexer báo cảnh báo-lỗi **VS0107**, coi tab = 4, **vẫn lex tiếp**; `vis check` coi là lỗi, `vis fmt` sửa. |
| VD-13 | Phần trăm: **bỏ literal `50%`**, dùng `50pct`; `%` chỉ là modulo; job spec dùng `job 1`. |
| VD-14 | Chú thích: script — `#` ngoài chuỗi luôn là chú thích; lệnh — `#` chỉ là chú thích khi **đứng đầu từ** (sau khoảng trắng hoặc đầu dòng), nên `https://x/y#frag` giữ nguyên. |
| VD-15 | `|` **không bao giờ là toán tử nhị phân trong biểu thức**. Pattern: or-pattern dùng `|`; lệnh: pipe ở **độ sâu ngoặc 0**; `|>` là pipe script. (Sửa Q8.) |
| VD-16 | Bảng ưu tiên chốt (cao → thấp): postfix (`. ?. () [] ? with`) → `**` → `-` một ngôi → `* / %` → `+ -` → `.. ..=` → `??` → so sánh (không kết hợp) → `not` → `and` → `or` → `|>`. `**` kết hợp **phải**, cao hơn `*`; mũ âm với int panic; có `checked_pow`. |
| VD-17 | Float: NaN — `==` trả false; float **không** có `Eq/Ord/Hash`; kiểu chứa float không derive được `Eq/Hash`; dùng `total_cmp`. `percent` so sánh được với float theo tỉ lệ (`50pct == 0.5`); `ps.cpu` có kiểu `percent`. |
| VD-18 | Chuỗi: **cấm `s[i]`**; dùng `.chars() .graphemes() .bytes() .byte_at(i)?`; có `byte_len()`, `char_count()`, `grapheme_count()`; so sánh theo dãy scalar. Index: thêm `xs[i]?` trả `T?`; `xs[-1]` panic có thông điệp. |
| VD-19 | Optional: tự nâng `T → T?` ở gán, trả, đối số; `T??` là lỗi kiểu (**supersede bởi VD-241 / đợt coercion Option A0 2026-11-19** — `T?? = Option[Option[T]]` lồng hợp lệ; xem 4.4); `?` dùng được trên `T?` trong hàm trả `U?`; pattern `None`, `Some(x)`, `Ok(v)`, `Err(e)` (**R1a**: viết thường ⇒ `VS0111`). |
| VD-20 | Lỗi: `trait Error: Show { message, source, span }`; `AnyError` là kiểu xoá; mọi `E: Error` tự chuyển sang `AnyError` qua `?`; `main -> Result[(), AnyError]`; tên phía plugin Rust là `vis::Error`. Mã thoát: 0 ok, 1 lỗi từ main, 2 lỗi dùng/kiểu, 101 panic, 126 không chạy được, 127 không tìm thấy, 130 bị huỷ. |
| VD-21 | Chế độ lệnh (QD §7.2): metachar là khoảng trắng, `( ) [ ] { } ; & $ ' " |`, `#` ở đầu từ; `"..."` có nội suy, `'...'` thô; `$x` biến phiên, `$env.NAME` môi trường; `;` tách pipeline; `&` nền chỉ khi là token cuối có khoảng trắng phía trước; `--` kết thúc cờ; `-5` là số nếu tham số kiểu số, ngược lại là cờ; `.vish`/REPL: `shell_item := use | let | fn | cmd | pipeline`. |
| VD-22 | Parse chế độ lệnh **hai pha**: `vis-syntax` sinh `CmdCST` (từ trần chưa định kiểu) → `cmd_lower` trong `vis-types` dùng bảng chữ ký → **HIR**. Tiêu chí "cùng AST" đọc thành **"cùng HIR"**; vòng 1 chỉ làm `CmdCST` + golden, `cmd_lower` là task vòng 2. |
| VD-23 | `docs/SPEC-lex.md` + `docs/SPEC.md` §3 là nguồn từ vựng/cú pháp chuẩn tắc (Phụ lục A dưới đây giữ bản EBNF v1 lịch sử); ST-02a DONE sau APPROVED. |
| VD-24 | **Shell sở hữu tty**; tiến trình con nhận pipe, không nhận `cap[Term]`; chương trình toàn màn hình để sau với tty server. |
| VD-25 | `from json` không tham số trả `Json`; `where`/`get` trên `Json` là lỗi kiểu gợi ý `from json[T]`; SIGPIPE/`take` không phải lỗi; `| complete` trả `{stdout,stderr,code,how}`. |
| VD-26 | Consent và cache dùng chung **hash closure** (nguồn + phụ thuộc + phiên bản compiler). |

---

## 23. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Phạm vi ngôn ngữ phình | VD-08; lộ trình bậc; tính năng chỉ vào khi có ca dùng thật |
| Kiểm kiểu generic + trait phức tạp, thông báo lỗi khó hiểu | Suy kiểu cục bộ; generic kiểm một lần với ràng buộc; snapshot thông báo lỗi là test bắt buộc |
| Hai chế độ cú pháp mập mờ | Bảng xung đột 9.4 là một phần SPEC; mọi dòng lệnh mẫu có test `CmdCST`; hai pha tách bạch (VD-11) |
| VM chậm | Lệnh có kiểu, không thẻ kiểu; benchmark từ VS1; chuyên biệt hoá generic khi có số đo |
| Ngữ nghĩa giá trị gây sao chép tốn | CoW + chuyển quyền khi RC = 1; đo trong benchmark |
| Quyền trên OS khác không chặt bằng ViFastOs | Ghi rõ mức bảo đảm (11.4); tăng cường Landlock |
| Hai dòng ViScript và ViFastOs tranh tài nguyên Agent 2 | QUEUE riêng; ViScript làm nhánh độc lập khi dòng OS BLOCKED |
| Tài liệu lệch mã (như v1) | Cổng **doc-examples parse** (18.4) + fixture ST-09 |

---

## Phụ lục A. EBNF tự chứa (chế độ script + chế độ lệnh)

Đây là **bản EBNF gốc v1** (`ST-05`/`ST-06`, giữ nguyên để bảo toàn chỉ mục khối mẫu tài liệu); **văn phạm chuẩn tắc hiện hành `0.6.0`** (gồm `stmt` cấp tệp, `use ./`, `async cmd`, `spawn`, `while let`, `let … else`, `shell_item` mở rộng, bỏ `alias`/`newtype`) nằm tại **`docs/SPEC.md` §3**. Token viết HOA do `vis-syntax` sinh theo `SPEC-lex.md`.

```ebnf
(* ===== A.1 Khung tệp và item ===== *)

file            := NEWLINE* item* EOF
item            := use_decl | fn_decl | cmd_decl | type_item | enum_decl
                 | trait_decl | impl_decl | const_decl | test_decl | extern_decl

use_decl        := 'use' dotted_path NEWLINE
dotted_path     := IDENT ('.' IDENT)*

fn_decl         := ['pub'] ['async'] 'fn' IDENT generics? '(' params? ')' ['->' type] ':' suite
cmd_decl        := ['pub'] 'cmd' IDENT '(' params? ')' ['->' type] ':' suite
extern_decl     := 'extern' 'cmd' IDENT '(' params? ')'

params          := param (',' param)*
param           := '...' IDENT ':' type
                 | ['--'] IDENT ':' type ['@' path_lit] ['(' grant_list ')'] ['=' expr]
                 | ['var'] 'self'
grant_list      := IDENT (',' IDENT)*

generics        := '[' generic (',' generic)* ']'
generic         := IDENT [':' bound]
bound           := dotted_path | 'has' record_type

type_item       := type_decl | alias_decl | newtype_decl
type_decl       := ['pub'] 'type' IDENT generics? derives? ':' NEWLINE INDENT field+ DEDENT
field           := IDENT ':' type ['=' expr] NEWLINE
alias_decl      := 'alias' IDENT '=' type NEWLINE
newtype_decl    := 'newtype' IDENT '=' type NEWLINE

enum_decl       := ['pub'] 'enum' IDENT generics? derives? ':' NEWLINE INDENT variant+ DEDENT
variant         := IDENT ['(' variant_fields ')'] NEWLINE
variant_fields  := IDENT ':' type (',' IDENT ':' type)*
derives         := 'derives' dotted_path (',' dotted_path)*

trait_decl      := ['pub'] 'trait' IDENT generics? [':' supertraits] ':' NEWLINE INDENT trait_item+ DEDENT
supertraits     := dotted_path (',' dotted_path)*
trait_item      := ['pub'] 'fn' IDENT '(' params? ')' ['->' type] (':' suite | NEWLINE)

impl_decl       := 'impl' [dotted_path 'for'] type generics? ':' NEWLINE INDENT impl_item+ DEDENT
impl_item       := fn_decl

const_decl      := ['pub'] 'const' IDENT ':' type '=' expr NEWLINE
test_decl       := 'test' 'fn' IDENT '(' ')' ':' suite

(* ===== A.2 Khối và câu lệnh ===== *)

suite           := simple_stmt NEWLINE                  (* khối một dòng: `if x > 0: return x` *)
                 | NEWLINE INDENT stmt+ DEDENT
simple_stmt     := let_head | var_head | assign_head | return_stmt | break_stmt
                 | continue_stmt | expr

stmt            := let_stmt | var_stmt | assign_stmt | return_stmt | break_stmt
                 | continue_stmt | for_stmt | while_stmt | loop_stmt | scope_stmt
                 | if_stmt | match_stmt | expr_stmt

let_stmt        := let_head NEWLINE
let_head        := 'let' pattern [':' type] '=' expr [else_clause]
else_clause     := 'else' [IDENT] ':' suite

var_stmt        := var_head NEWLINE
var_head        := 'var' IDENT [':' type] '=' expr
assign_stmt     := assign_head NEWLINE
assign_head     := lvalue assign_op expr
assign_op       := '=' | '+=' | '-=' | '*=' | '/=' | '%='
lvalue          := IDENT postfix_op*

return_stmt     := 'return' [expr] NEWLINE
break_stmt      := 'break' NEWLINE
continue_stmt   := 'continue' NEWLINE

for_stmt        := 'for' pattern 'in' expr ':' suite
while_stmt      := 'while' expr ':' suite
loop_stmt       := 'loop' ':' suite
scope_stmt      := 'scope' [IDENT] ':' suite

if_stmt         := 'if' if_cond ':' suite elif_arm* else_arm?
if_cond         := 'let' pattern '=' expr | expr        (* `if let` = 6.3 *)
elif_arm        := 'elif' if_cond ':' suite
else_arm        := 'else' ':' suite

match_stmt      := 'match' expr ':' NEWLINE INDENT match_arm+ DEDENT
match_arm       := pattern ['if' expr] ':' suite
expr_stmt       := expr NEWLINE

(* ===== A.3 Biểu thức — đúng bảng ưu tiên A.5 ===== *)

expr            := lambda | pipe_expr
lambda          := 'fn' '(' params? ')' ['->' type] ':' suite
                 | lambda_params ['->' type] '=>' expr
lambda_params   := IDENT | '(' [lambda_param (',' lambda_param)* ','?] ')'
lambda_param    := IDENT [':' type]

pipe_expr       := or_expr ('|>' or_expr)*
or_expr         := and_expr ('or' and_expr)*
and_expr        := not_expr ('and' not_expr)*
not_expr        := 'not' not_expr | cmp_expr
cmp_expr        := coalesce [cmp_op coalesce]
cmp_op          := '==' | '!=' | '<' | '<=' | '>' | '>='
coalesce        := range_expr ('??' range_expr)*
range_expr      := add_expr [('..' | '..=') add_expr]
add_expr        := mul_expr (('+' | '-') mul_expr)*
mul_expr        := unary_expr (('*' | '/' | '%') unary_expr)*
unary_expr      := '-' unary_expr | power_expr
power_expr      := postfix ['**' unary_expr]
postfix         := primary postfix_op*
postfix_op      := '.' IDENT | '?.' IDENT | '(' args? ')' | '[' expr ']'
                 | '[' types ']' | '?' | 'with' field_updates

primary         := literal | 'self' | IDENT | 'ref' '(' expr ')' | '(' ')'
                 | '(' expr ')' | '(' expr ',' expr (',' expr)* ','? ')'
                 | list_lit | map_lit | set_lit | record_lit
                 | 'cmd' '{' pipeline '}' | if_expr | match_expr
                 | 'await' postfix

args            := positional_args? named_args?
positional_args := expr (',' expr)*
named_args      := (',' ('--' IDENT [':' expr] | IDENT ':' expr))+

field_updates   := IDENT ':' expr (',' IDENT ':' expr)*

list_lit        := '[' [expr (',' expr)* ','?] ']'
map_lit         := '{' [map_entry (',' map_entry)* ','?] '}'        (* chế độ xét TOÀN BỘ khoá (VD-215) *)
map_entry       := expr ':' expr                                    (* khoá (expr) = khoá tính toán chính thức *)
set_lit         := 'set' '{' [expr (',' expr)* ','?] '}'
record_lit      := '{' record_field (',' record_field)* ','? '}'
record_field    := IDENT ':' expr | IDENT                            (* trộn định danh trần với chuỗi trong cùng `{…}` ⇒ VS0207 *)

if_expr         := 'if' if_cond ':' suite elif_arm* else_arm      (* else bắt buộc *)
match_expr      := 'match' expr ':' NEWLINE INDENT match_arm+ DEDENT

(* ===== A.4 Pattern ===== *)

pattern         := or_pattern
or_pattern      := range_pattern ('|' range_pattern)*
range_pattern   := atom_pattern [ '..' [atom_pattern] | '..=' atom_pattern ]
atom_pattern    := '_' | literal | '-' INT | 'None' | dotted_path
                 | '(' pattern (',' pattern)* ')'
                 | '[' [list_pat] ']'
                 | '{' [record_pat (',' record_pat)*] '}'
                 | dotted_path '(' [pattern (',' pattern)*] ')'
list_pat        := pattern (',' pattern)* [',' '..' [IDENT]]
record_pat      := IDENT ':' pattern | IDENT | '..'

(* ===== A.5 Kiểu ===== *)

type            := type_primary ('?' | '??')*         (* Option lồng — `T?? = Option[Option[T]]`, không làm phẳng (VD-241, 4.4) *)
type_primary    := dotted_path ['[' types ']']
                 | 'ref' '[' type ']'
                 | 'weak' '[' type ']'
                 | 'cap' '[' cap_kind (',' grant_list)? ']'
                 | 'fn' '(' [types] ')' '->' type
                 | '(' ')'                            (* unit *)
                 | '(' type ',' type (',' type)* ')'  (* tuple *)
                 | '{' record_type '}'
types           := type (',' type)*
cap_kind        := dotted_path
record_type     := IDENT ':' type (',' IDENT ':' type)*

(* ===== A.6 Token ===== *)

literal         := INT | FLOAT | CHAR | BOOL
                 | STRING | RAW_STRING | TRIPLE_STRING | RAW_TRIPLE_STRING
                 | BYTES | PATH_STRING | SIZE | DURATION | PERCENT   (* terminal một token, theo SPEC-lex *)
path_lit        := PATH_STRING | STRING

(* SIZE     = INT + đơn vị, không cách: 5kb 5kib 2mb 1gib *)
(* DURATION = INT + đơn vị, ghép giảm dần: 250ms 2h30m 1d *)
(* PERCENT  = (INT | FLOAT) + 'pct': 50pct 12.5pct *)
(* PATH_STRING = p"..." *)

NEWLINE         := xuống dòng ngoài ngoặc và ngoài chuỗi; bị bỏ khi dòng này
                   **bắt đầu** bằng `|>` ở độ sâu 0 (nối với dòng trước)
INDENT          := một mức thụt lề mới; đơn vị suy từ cấp thụt lề đầu tiên của tệp
DEDENT          := hết mức thụt lề; ngầm ở EOF và ở cuối mỗi input REPL

(* ===== A.7 Chế độ lệnh ===== *)

pipeline        := stage ('|' stage)*
stage           := word_cmd arg* | '(' expr ')'
word_cmd        := NAME | '^' NAME | '$' IDENT ('.' IDENT)*
arg             := word | flag | '(' expr ')' | STRING | closure_arg
flag            := '--' IDENT ['=' expr] | '-' IDENT ['=' expr] | '--'
word            := WORD
closure_arg     := IDENT '=>' closure_body | field_shorthand
closure_body    := biểu thức kéo tới `|` / `;` / `&` / NEWLINE ở độ sâu 0
(* Ràng buộc: lambda `fn(...) -> T:` **nhiều dòng chỉ ở cấp câu lệnh**
   (vế phải let/var/gán/return). Trong ngoặc INDENT bị tắt nên chỉ dùng `=>`
   hoặc `fn` một dòng. *)
field_shorthand := biểu thức chế độ biểu thức với `it` ngầm

shell_file      := shell_item*
shell_let       := 'let' IDENT [':' type] '=' pipeline NEWLINE
shell_item      := use_decl | fn_decl | cmd_decl | shell_let | pipeline NEWLINE
```

### A.5 Bảng ưu tiên (bản chuẩn tắc, khớp 4.5)

| Mức | Nhóm | Toán tử | Kết hợp |
|---|---|---|---|
| 1 | postfix | `.` `?.` `()` `[]` `?` `with` | trái |
| 2 | luỹ thừa | `**` | phải |
| 3 | một ngôi | `-` | phải |
| 4 | nhân | `* / %` | trái |
| 5 | cộng | `+ -` | trái |
| 6 | khoảng | `.. ..=` | không kết hợp |
| 7 | coalesce | `??` | phải |
| 8 | so sánh | `== != < <= > >=` | không kết hợp |
| 9 | phủ định | `not` | phải |
| 10 | hội | `and` | trái, ngắn mạch |
| 11 | tuyển | `or` | trái, ngắn mạch |
| 12 | nối | `\|>` | trái |

### Ghi chú ràng buộc văn phạm

1. **Khối một dòng** (`suite := simple_stmt NEWLINE`) không sinh `INDENT`/`DEDENT`; dùng cho `if x > 0: return x`, `if loud: s.upper() else: s`.
2. **`if`/`match` vừa là câu lệnh vừa là biểu thức**: bản biểu thức (`if_expr`) **bắt buộc** có `else`; bản câu lệnh thì không.
3. **`elif`** có mặt ở cả hai dạng (`elif_arm`), và có thể lặp.
4. **Phân biệt bằng lookahead 2 token (LL(2)):**
   - `{ IDENT ':'` → `record_lit`; ngược lại `{` → `map_lit`. Map có khoá là định danh trần phải viết khoá không-trần (`{"a": 1}`, `{(k): v}`).
   - `IDENT '[' ... ']' '('` **và** `IDENT` là hàm generic đã biết → danh sách kiểu (gọi generic); ngược lại → index (5.3).
   - `'(' IDENT (',' IDENT)* ')' '=>'` → `lambda`; ngược lại → nhóm/tuple.
   - `set` **dính liền** `{` → `set_lit`; có khoảng trắng → định danh (2.4).
   - `cmd` `{` → khối lệnh; `cmd` khác → định danh.
5. **`|` không có luật sinh trong biểu thức** (chỉ có trong `or_pattern` và `pipeline`); đó là cách văn phạm cưỡng chế Q8/VD-16.
6. **Chế độ lệnh** dùng `CmdCST` chưa định kiểu (A.7); `closure_body` và `field_shorthand` được cắt theo **độ sâu ngoặc 0** và được phân giải ở `cmd_lower`, không ở parser. `word` không chứa metachar (9.3).
7. **`NEWLINE`, `INDENT`, `DEDENT`** do lexer sinh theo 2.2; "giả ngữ pháp" của bản trước (12 luật, thiếu `pattern`, `if_expr`, khối một dòng) **bị bỏ** — thay bằng văn phạm này.

---

## Phụ lục B. Chương trình mẫu

```vis
#!/usr/bin/env vis
use std.json
use std.time

type Entry derives Json, Show:
    path: str
    size: size
    modified: datetime

fn main(src: cap[Dir] @ p".", out: cap[Dir] @ p"./reports" (write)) -> Result[(), AnyError]:
    ## Tìm 20 tệp lớn nhất đã sửa trong 7 ngày, ghi báo cáo JSON
    let since = time.now() - 7d
    let files = src.walk()
        |> filter(e => e.is_file() and e.modified >= since)
        |> sort_by(e => e.size, --desc)
        |> take(20)
        |> map(e => Entry(path: str(e.path), size: e.size, modified: e.modified))
        |> collect()

    out.write_text("big-files.json", json.to_string(files, --pretty))?
    print("Đã ghi {files.len()} mục")
    Ok(())

test fn sort_desc_works():
    let xs = [3, 1, 2] |> sort_by(x => x, --desc) |> collect()
    assert xs == [3, 2, 1]
```

Ghi chú cho ví dụ trên (đều là sửa sau review):

- Dòng bắt đầu bằng `|>` **nối với dòng trước** (2.2, A.6) — không cần ngoặc.
- `str(e.path)` hợp lệ vì `str(x) = x.show()` (3.5).
- `time.now()` thay `now` trần; `is_file()` nhất quán ở cả hai chế độ (gọi phương thức, có `()`).
- `@ p"."` là literal `path` tường minh (3.5, 11.2).
- `Result[(), AnyError]` theo VD-20.

Cùng việc trong ViShell (mỗi dòng là **input hợp lệ**, không có tiền tố `>`):

```vish-session
walk . | where it => it.is_file() and it.modified >= time.now() - 7d | sort_by size --desc | take 20 | to json --pretty | save reports/big-files.json
ps | where cpu > 50pct | each p => p.kill()
ls ./photos | where size > 5mb | sort_by modified --desc | take 10
```

Định danh tiếng Việt:

```vis
fn tính_tổng(danh_sách: list[int]) -> int:
    var tổng = 0
    for số in danh_sách:
        tổng += số
    tổng
```

## Phụ lục C. Gói — mô hình **phi tập trung kiểu Go** `[thiết kế VS3-6, chưa triển khai]`

> **Nhãn `[thiết kế VS3-6, chưa triển khai]` áp cho TOÀN BỘ phụ lục này.** Đây là **đích thiết kế**
> (VD-180/VD-181; bản đầy đủ ở `agent/archive/journal-pre-v040/vs3-qd-6.md`), **không** phải hành vi của mã đang chạy.
> **Trạng thái hiện tại** của lệnh `vis pkg` ở **C.2** — đọc C.2 trước khi trích dẫn C.1. Mục 8 chỉ còn
> **một dòng trỏ** về đây.

### C.1 Thiết kế VS3-6

**Không có kho tập trung ở 1.0.** Mô hình giống Go: **tên gói là đường dẫn**, **phiên bản là tag git**.

| Thành phần | Thiết kế VS3-6 |
|---|---|
| Tên gói | **đường dẫn**: `vifast.org/vis/<tên>`, `github.com/<chủ>/<repo>`, hoặc domain riêng |
| Tên chính thức | `vifast.org/vis/<tên>` — **path trên một host**, **không** subdomain; `<tên>` chữ thường `[a-z0-9-]`, **không** `_`/viết hoa; **không** alias `/x/` |
| Phiên bản | **tag git semver** (`v1.2.3`); **major ≥ 2 phải có `/v2` trong đường dẫn** |
| Chọn phiên bản | **Minimal Version Selection (MVS)** — **không** bộ giải ràng buộc, **không** "chọn bản mới nhất" |
| `vis.toml` | `<tên ngắn> = "<đường dẫn>@<semver>"`; code chỉ `use <tên ngắn>`; **không** có trường "registry" |
| `vis.lock` | **sha256 của cây tệp chuẩn hoá** cho mỗi `gói@phiên bản` |
| Tin cậy | `sum.vifast.org` = sổ hash công khai **chỉ ghi thêm**; **không** có khoá ký registry |
| Proxy | `proxy.vifast.org` — **chỉ thiết kế, chưa vận hành**; `VIS_PROXY=direct` mặc định |

- **`vis.toml`**:

  ```toml
  [dependencies]
  json = "vifast.org/vis/json@v1.2.3"
  http = "github.com/vifast-oss/vis-http@v0.9.0"
  ```

  Code chỉ dùng **tên ngắn** (`use json`); major ≥ 2 nằm ở **đường dẫn**:
  `vifast.org/vis/json/v2@v2.0.1`.
- **`vifast.org/vis/<tên>`** = **trang tĩnh** trỏ nơi chứa mã (**meta tag**) để đổi nơi chứa mà **không**
  đổi tên gói. Hợp đồng công khai là **nội dung meta tag**, **không** phải reverse proxy (Traefik chỉ là
  lớp phục vụ, được phép thay). Tài liệu ở `vifast.org/docs/vis/…` để không đụng không gian tên gói.
- **MVS**: mỗi phụ thuộc khai **phiên bản tối thiểu**; `vis` chọn **phiên bản lớn nhất trong các mức tối
  thiểu** đó. Hai phụ thuộc cùng cần `X` `v1.2` và `v1.4` ⇒ chọn **`v1.4`**, **không** chọn `v1.9` dù có.
  Major khác nhau = **đường dẫn khác** (`/v2`) ⇒ cùng tồn tại được.
- **`pkg update X`** chỉ đổi **X và phụ thuộc bắt buộc của X**; `pkg update` không đối số cập nhật tất cả
  (`#142` đã đóng ở ST-288 — xem §C.2).
- **Tin cậy — thay khoá ký registry**: `vis.lock` ghi **sha256 của cây tệp chuẩn hoá** (đường dẫn tương
  đối sắp theo byte + nội dung + bit thực thi 0/1; **không** mtime, **không** quyền đầy đủ, **không**
  `.git`/`target`). **`sum.vifast.org`** = sổ hash công khai **chỉ ghi thêm** (giai đoạn đầu là repo git
  có commit ký; `vis` **ghim khoá công khai** của sổ). **Lần đầu** tải ⇒ hash phải khớp **sổ** (nếu sổ
  bật); **lần sau** ⇒ khớp **`vis.lock`**. Lệch ⇒ **VS0707** ("hash gói không khớp `vis.lock` hoặc sổ"),
  **không** ghi `.vis/pkg/`. **Không có lệnh bỏ qua**; chỉ có **`VIS_SUMDB=off`** (tắt hỏi sổ, **ghi cảnh
  báo** mỗi lần build). Gói riêng tư: **`VIS_PRIVATE=<mẫu đường dẫn>`** ⇒ **không** hỏi sổ, **không** qua
  proxy, vẫn ghi `vis.lock` và vẫn kiểm hash.
- **`proxy.vifast.org` — chỉ thiết kế, chưa vận hành ở VS3**: `GET /<đường_dẫn>@<phiên_bản>` ⇒
  `application/x-vis-pkg` (tar.gz **cây chuẩn hoá**) + header `X-Vis-Hash`; `GET /<đường_dẫn>/@v/list` ⇒
  danh sách phiên bản. Proxy **không** phải nguồn tin cậy duy nhất (hash luôn kiểm theo sổ/lock).
  **`VIS_PROXY=direct` là mặc định**; `VIS_PROXY=proxy` là tuỳ chọn.
- **Bảng host → vai trò**:

  | Host | Vai trò |
  |---|---|
  | `vifast.org` | site + **namespace module** (`/vis/*`); tài liệu ở `/docs/vis/*` |
  | `sum.vifast.org` | sổ hash công khai (chỉ ghi thêm) |
  | `proxy.vifast.org` | proxy tải gói (**chưa vận hành**) |
  | `os.` · `tts.` · `key.vifast.org` | **dịch vụ độc lập**, giữ subdomain; **không** phải nơi chứa gói |

  `sum.`/`proxy.vifast.org` đặt **ngang hàng**, **không** lồng dưới `vis.` (phục vụ **mọi** sản phẩm).
  `vis.vifast.org` **không** làm tiền tố module. `viscript.org` (nếu mua) chỉ là **tài sản thương hiệu**,
  **không** đưa vào đường dẫn gói ở 1.0.
- **Bất biến**: sau gói đầu tiên, tên/đường dẫn **không đổi** (đổi = phá mọi `use`). **Quyết định không
  đảo.**
- **Ca đỏ-trước bắt buộc** (VS3-6): (a) tag bị đổi nội dung sau khi ghi lock ⇒ **VS0707**; (b) MVS
  `v1.2`/`v1.4` ⇒ chọn `v1.4`; (c) gói `vifast.org/vis/…` trỏ GitHub ⇒ tải đúng; (d) mạng tắt + có cache
  ⇒ build chạy.
- **Ngoài phạm vi VS3**: proxy chạy thật, `pkg.vifast.org` (tìm kiếm/tài liệu), yank/thu hồi phiên bản.

### C.2 Trạng thái hiện tại của `vis pkg` (mã đang chạy, 2026-11-26)

**Không** phải mô hình C.1. Cái **đang có**:

- Lệnh: `vis pkg add <tên>[@<ràng buộc>] [--entry <path>] [--registry <dir|http://host:port|https://host[:port][/path]>]
  [--registry-key <64-hex>]`, `vis pkg install`,
  `vis pkg update [<tên>] [--registry <dir|http://host:port|https://host[:port][/path]>] [--registry-key <64-hex>]`,
  `vis pkg list [--json]`, `vis pkg remove <tên>`, `vis pkg gc [--dry-run]`, `vis pkg migrate`
  (`crates/vis-pkg/src/pkg.rs`; `vis-cli` dùng nội bộ qua `pub(crate) use vis_pkg::pkg`).
- **Registry CỤC BỘ** (thư mục; mặc định `./registry`, đổi bằng `--registry`): **không** mạng, **không**
  tải theo đường dẫn, **không** meta tag, **không** sổ hash, **không** proxy.
- **Registry HTTP(S) — VS3-5a + VS3-4a (VD-271)**: `--registry http://host:port[/đường]` (loopback)
  hoặc `https://host[:port][/path]` (mọi host, TLS/root store/deadline qua `vis-http` + `NetHost`) tải
  `index.json`, chọn phiên bản bằng **resolver semver hiện có**, rồi **chỉ** tải tarball của phiên
  bản đã chọn; kiểm **SHA-256 tarball** và **SHA-256 từng tệp** (canonical hoá như registry cục bộ)
  **trước khi** ghi `.vis`; lỗi hash là **`VS0707`**, không giải được ràng buộc là **`VS0704`**.
  Tarball là tar ustar đi qua base64 vì client HTTP hiện có trả `str`. TLS dùng cùng client `vis-http`
  + `NetHost` (HTTP/2 chỉ khi bật feature `http2`, mặc định tắt cho pkg; không proxy/cookie); `http://` vẫn chỉ loopback.
- **Chữ ký + GC + migrate — VS3-5b (VD-271)**: `--registry-key`/`VIS_REGISTRY_KEY` bật **bắt buộc**
  chữ ký **Ed25519** (`ring` đã có trong cây, feature `pkg-sig`): mọi phiên bản được chọn phải có
  `signature_ed25519` trên thông điệp chuẩn `vispkg-sig1` (phủ name/version/entry/deps/files/
  tarball sha), kiểm **trước khi tải tarball**; thiếu/sai ⇒ từ chối cài. Không cấu hình khoá ⇒ bỏ
  qua (registry cục bộ không đòi chữ ký). `vis pkg gc [--dry-run]` dọn blob/thư mục phiên bản không
  còn trong `vis.lock`, **idempotent**, không xoá bản đang dùng; `vis pkg migrate` nâng lock định
  dạng 1 → 2 (ghim `=<version>`, không nới ràng buộc), lock đã mới ⇒ không ghi lại. Lỗi chữ ký
  báo **`VS0708`** (ST-288; đã có trong sổ `vis explain`).
- `vis.lock` ghi **tất cả** gói đã cài, có **SHA-256** (băm cây tệp chuẩn hoá); `install` chỉ đọc
  `vis.lock` + kho blob `.vis/store/<sha256>` ⇒ **không** cần registry.
- Chọn phiên bản: **bộ giải ràng buộc** semver (`^`/`~`/so sánh), **không** phải MVS.
- **Chưa** có: tải theo đường dẫn, MVS, `sum.vifast.org`, `VIS_SUMDB`, `VIS_PRIVATE`, `VIS_PROXY`,
  proxy vận hành thật, sổ hash và chữ ký **bắt buộc theo sổ** (Ed25519 theo khoá cấu hình đã có, ST-288).
- Nợ liên quan: **#142** (đã đóng ở ST-288), **#143** (`NamePolicy::Strict`), **#125** (đã đóng Landlock Execute ở ST-295).

## Mức hiện thực hiện hành (đồng bộ 2026-11-26, `VD-292` / `0.6.0`)

Mục này mô tả ngữ nghĩa đã hiện thực; số đo chi tiết nằm trong `agent/reports/` và `agent/JOURNAL/` (chỉ giữ tại chỗ mốc kiểm chứng tối thiểu). Khi mục này khác phần thiết kế phía trên, mục này đúng với code hiện tại; phần phía trên là đích thiết kế.

> **Đồng bộ 2026-11-26 (`VD-289`/`VD-290`/`VD-291`/`VD-292`, mốc `0.6.0`, nền `8ff19b42` / mã `7014fb7b`)**: phiên bản workspace là **0.6.0** (chế độ phát triển kiến trúc tối ưu, chưa gắn tag `v0.6.0`; tag lịch sử gần nhất là `v0.5.5`), mọi crate thành viên dùng `version.workspace = true` (một nguồn ở `Cargo.toml`); `vis --version` in `vis 0.6.0`. Toàn bộ **23 crate** trong workspace chính (kể cả `vis-host-linux`, `vish-edit`, `vish-term`, `vis-plugin-{abi,host,macros}`, `vis-hir`, `vis-core`, `vis-http`, `vis-runtime`, `vis-conformance`) đã hợp nhất theo **Kiến trúc 5 Tầng DAG** (`./bin/vis-dag-check` + self-test nằm trong `./vis-dev check`), chỉ còn `vis-host-wasm` là workspace riêng. **Sóng 4 (`ST-315a..ST-315d`), Sóng 5 (`ST-316a`/`ST-316b`/`ST-316d`) và Sóng 6 (`ST-317a`/`ST-317b`/`ST-317c`) đã `DONE`**; `ST-316c` giữ `BLOCKED` (chờ `mps`/`psvn`).

- **Quyền cap[...]**: là kiểu thật từ vòng 11 (VD-106). Chỉ cưỡng chế khi chương trình khai báo, hoặc khi chạy với `--strict-caps` (mặc định siết khi dùng `use pkg.*`). Cưỡng chế ở biên host (tầng runtime), vi phạm báo `VS0604` exit 2. **Landlock `ABI::V3`** (`ST-314a`/`ST-315c`, `Truncate`/`Refer`, **`#197` đã đóng**: tệp đơn `(write)` cấp đủ `ReadFile|WriteFile|Truncate`, `vis-host-linux` **19/19**) đã có trên Linux (`vis-host-linux` nằm trong workspace chính từ `ST-312b`), bật bằng `--sandbox`; `--sandbox-check` báo trạng thái. Trên **Unix (Linux & macOS)**, cả đường **đọc, ghi và truy vấn siêu dữ liệu** (`size`/`list`/`exists`/`walk`/`read_link`/`canonicalize`) đều đi qua `openat`/`openat2` + `statat`/`readlinkat` theo `fd` (`ST-295`, `ST-309`, `ST-311b`; `#146`/`#140`/`#109b`/`#194` đóng, 0 `unsafe`, R9), `cap[Proc]` phân giải `PATH` một lần (`#108` đóng ở `ST-314a`); **Windows** chỉ kiểm theo đường dẫn (`FsGuard`) nên mức bảo đảm thấp hơn.
- **Async, Ngân sách & Dữ liệu**: chương trình **có** `async` chạy trên runtime frame (`hir_co_async`, cả interp và VM) với suspend/resume, reactor read/accept/connect/write + timer, cancellation (kể cả giữa HTTP h1/h2 — `ST-287`), `async fn` trong `impl` và `async cmd` (`ST-302`, `#13` đóng); chương trình không `async` giữ tuần tự một luồng. **Ngân sách mặc định 40M** (`ST-290`, `VS0509`/`VS0510`, cache `VFEE`) với chỉ mục phí `pc → (start, len)` **O(1)** + `Vm.budget_used` flush TLS 1 lần (`ST-315a`), và VM `Frame::loop_ends` `O(1)` + `MAX_ITER_DEPTH` + `deadline` (`ST-311a`, `#190` đóng, `#195` đã vá mã chờ watchdog 2h khi mở lại pha phát hành). **`Value::Map(Rc<VisMap>)`** dùng RC+CoW kèm chỉ mục băm lười ngưỡng 8 (`ST-315b`, Q1–Q3 giữ nguyên); **`ST-317a`** nén `Value` **64 → 32 B** (`Record`/`Enum` bọc `Rc`, `Cap` bọc `Box`, `size_of::<Value>() == 32`, CoW `Record` ghi tại chỗ qua `ptr_rc`); **`ST-317b`** tách `value/mod.rs` 1.415→**748**, `sqlite/mod.rs` 1.132→**282**, gom worker orchestration về **một nguồn** `vis-runtime/src/worker/orchestrate.rs`; `Value::List` CoW + hợp nhất `vis_runtime::value_ops` triển khai ở `ST-316a`. **Worker song song (`--workers`)** có pool affine + `SharedBudget` (`ST-291`/`ST-292`/`ST-301`), vẫn opt-in.
- **Kênh**: `chan(n)` với n ≥ 1 có `send`/`recv`/`close`, `recv_timeout`/`send_timeout` (`VS3-2b`), `select_recv*`/`select_send*` (`ST-293`) và wait-set/`chan(0)` trên đường frame (`VS3-2a`); đường đồng bộ mặc định vẫn từ chối `chan(0)` bằng `VS0505`.
- **assert <điều kiện>**: có từ ST-83.
- **.vish và fn main**: trong tệp .vish, fn main chỉ dùng để khai báo cap; thân có câu lệnh thì báo VS0201 (ST-93b). Thụt lề cấp tệp trong .vish có ngữ nghĩa; vis fmt không chuẩn hoá thụt lề .vish.
- **HTTP**: tách thành crate thuần sans-IO **`crates/vis-http`** (`ST-312d`, từ chối CRLF/CTL trong URL ở `ST-314a`) trên `NetHost`/`AsyncHttpEnv`. Hỗ trợ HTTP/1.1 (`http://` chỉ loopback, `https://` TLS mọi host qua `cap[Net]`), chunked, redirect GET có giới hạn, HEAD, deadline tổng monotonic (`ST-265`), keep-alive HTTP/1.1, cookie jar nội bộ (đọc đủ toàn bộ `Set-Cookie` thô; `res.headers` kiểu `map[str, str]` áp last-wins — `VD-292`), Basic auth, HTTP/2 (`http2` default-on từ `v0.3.0`) và **`async-h2` default-on trên non-wasm** (`ST-294`, Linux + Windows + macOS).
- **Gói**: `vis pkg add|install|update|list|remove|gc|migrate` (`crates/vis-pkg`, 0 dep `vis-host-native`, tiêm `&mut dyn NetHost` từ `ST-312d`) trên **registry cục bộ** (`--registry`) và **registry HTTP(S)** (`http://` loopback hoặc `https://` mọi host; index + tarball, SHA-256 tarball/từng tệp trước khi cài), **chữ ký Ed25519 tuỳ chọn/bắt buộc** (`VS0708`), `vis.lock` có SHA-256, resolver semver, GC store + migrate lock. **Chưa** có tải theo đường dẫn, MVS, sổ hash `sum.vifast.org`, proxy — mô hình đó là **`[thiết kế VS3-6, chưa triển khai]`** (Phụ lục C).
- **LSP**: `crates/vis-lsp` + extension VS Code (`editors/vscode/`, `ST-305`); publish chẩn đoán module-aware cho mọi tài liệu đang mở phụ thuộc (overlay buffer, `didClose` quay lại đĩa), incremental sync (`change:2` UTF-16), definition/references/rename/signatureHelp/folding/workspaceSymbol/formatting/typeDefinition/implementation/hover/completion `std.*`. **Còn mở**: publish chẩn đoán cho tệp phụ **không mở**.
- **Nền tảng**: **3-OS Tier 1** — **Linux** (`ps`; host suite 54/54, Landlock `vis-host-linux` **19/19**), **Windows x86_64** (`Tier 1` từ `v0.4.5`/`ST-298`; full gate **3.779/0/4 @`7014fb7b`**; caveat `FsGuard` chỉ kiểm đường dẫn), **macOS arm64** (`Tier 1` đã công bố từ `v0.5.0`/`ST-300m3`; caveat không Landlock, chỉ arm64; clippy macOS **PASS @`311d2288`**; full gate `0.6.0` hoãn theo chỉ đạo khi `mps` bận, bù ở `ST-316c`). **`wasm32-wasip1`**: **có runner runtime có phạm vi** (`bin/vis-wasm-suite` 28/28, `bin/vis-wasm-sem` **390/390** sau khi đóng `#193` ở `ST-313d` với `-zstack-size=12 MiB` + `node --stack-size=4096`, `bin/vis-wasm-conformance` **393×2** thật 2 engine); `wasm32-unknown-unknown` vẫn chỉ `cargo check`.
- **Ngôn ngữ & Hệ sinh thái đã hiện thực thêm**: `let … else` (`VS0206`), list rest pattern `[a, ..]`/`[a, ..r]`, lambda param/return annotation (`ST-301`), `derives Json` codegen thật (`ST-302`, `#8` đóng), `async` method/`cmd` (`ST-302`), plugin tĩnh Rust (`vis-plugin-abi`/`vis-plugin-macros`) & plugin động WASI sandbox (`vis-plugin-host`, `ST-306`/`ST-307`/`ST-310c`, độ sâu codec 64 cấp, quyền tệp 0700/0400/0600, `Stdio::piped()` trần 8 MiB/luồng + kill `VS0501` + `ThuMucDriver` RAII + cắt stderr biên UTF-8 ở `ST-315c`), ViShell/REPL + ViTerm (`vish-edit`/`vish-term`, `ST-304`/`ST-308`/`ST-310b`), khởi tạo top-level `let`/`var` trước `fn main`, `const` bắt buộc `: type` (`VS0204`) + kiểm chu trình **tĩnh** **`VS0304`** bằng Tarjan lặp (`ST-315d`, 57 mã đóng băng trong `API-CODES.txt`), gán lồng `x.f.g`/`x[i][j]`, `panic(msg)` kiểu `never`, `recv?.m()`, generic field instantiation.
- **Thư viện chuẩn & Kiểm chuẩn**: `std.fs/path/str/list/map/sqlite/json/net/time/...` (167 hàm định danh một nguồn qua `StdId` trong `vis-hir`, match vét cạn 167/167 tại `vis-runtime/src/stdlib/`, 0 tệp `_a.._e`); SQLite là **feature tùy chọn** (`default = ["sqlite"]`). API std đóng băng kiểm bằng `agent/API-STD.txt`; bộ kiểm chuẩn dữ liệu `crates/vis-conformance` + `test/conformance/**` (**563 ca**, `.trap` + so thông điệp) + harness parity **66/66 hàm host** (`ST-315d`) chạy tự động parity `interp ↔ VM`.
