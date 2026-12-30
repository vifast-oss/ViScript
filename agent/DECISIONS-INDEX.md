<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# DECISIONS-INDEX — chỉ mục quyết định `VD`

> **Sinh tự động** từ `agent/DECISIONS.md` (ST-296d, cập nhật tới `VD-1211`, 2026-12-30). Không sửa nội dung `VD` ở đây;
> nguồn sự thật vẫn là `agent/DECISIONS.md`. Mỗi `VD` một dòng: tiêu đề 1 dòng + trạng thái.
> Có **1199** mục định nghĩa; dải **VD-230..VD-240** không có mục định nghĩa riêng (một số số chỉ được nhắc trong văn bản, không bịa).

| VD | Tiêu đề 1 dòng | Trạng thái | Dòng |
|---|---|---|---:|
| VD-01 | ViScript có kiểu tĩnh bắt buộc, không `any`, không null | đã chốt | 12 |
| VD-02 | Một ngôn ngữ, hai chế độ cú pháp, cùng **HIR**/kiểm kiểu/VM; ViShell là chương trình riêng | đã chốt | 13 |
| VD-03 | Ngữ nghĩa giá trị + RC + copy-on-write; không GC truy vết; chu trình chỉ qua `ref`, phá bằng `weak` | đã chốt | 14 |
| VD-04 | Lõi (syntax, types, bytecode, vm) không phụ thuộc hệ điều hành, build được wasm32 | đã chốt | 15 |
| VD-05 | Mọi truy cập hệ thống qua capability; không hàm toàn cục chạm hệ thống | đã chốt | 16 |
| VD-06 | Interpreter cây là mô hình tham chiếu, giữ mãi để kiểm vi sai VM | đã chốt | 17 |
| VD-07 | Không JIT; không `eval` chuỗi trong chế độ quyền hạn chế | đã chốt | 18 |
| VD-08 | Thay đổi SPEC chỉ qua Agent 0; mỗi tính năng mới phải có ví dụ + test trước | đã chốt | 19 |
| VD-09 | Từ khoá tiếng Anh, định danh Unicode (NFC), thông báo lỗi vi/en/ja | đã chốt | 20 |
| VD-10 | Giấy phép MIT OR Apache-2.0; phụ thuộc phải tương thích | đã chốt | 21 |
| VD-11 | Chuẩn hoá: **toàn bộ tệp nguồn được chuẩn hoá NFC trước khi lex** — 'ố' gõ kiểu nào cũng là một scalar. | đã chốt | 38 |
| VD-12 | Thụt lề: đầu vào nhận thụt lề nhất quán bất kỳ, đơn vị suy từ cấp đầu; đầu ra `vis fmt` luôn **4**. Tab: lexer báo cảnh báo-lỗi **VS0107**, coi tab = 4, **vẫn lex tiếp**; `vis c… | đã chốt | 39 |
| VD-13 | Phần trăm: **bỏ literal `50%`**, dùng `50pct`; `%` chỉ là modulo; job spec dùng `job 1`. | đã chốt | 40 |
| VD-14 | Chú thích: script — `#` ngoài chuỗi luôn là chú thích; lệnh — `#` chỉ là chú thích khi **đứng đầu từ** (sau khoảng trắng hoặc đầu dòng), nên `https://x/y#frag` giữ nguyên. | đã chốt | 41 |
| VD-15 | `\|` **không bao giờ là toán tử nhị phân trong biểu thức**. Pattern: or-pattern dùng `\|`; lệnh: pipe ở **độ sâu ngoặc 0**; `\|>` là pipe script. (Sửa Q8.) | đã chốt | 42 |
| VD-16 | Bảng ưu tiên chốt (cao → thấp): postfix (`. ?. () [] ? with`) → `**` → `-` một ngôi → `* / %` → `+ -` → `.. ..=` → `??` → so sánh (không kết hợp) → `not` → `and` → `or` → `\|>`.… | đã chốt | 43 |
| VD-17 | Float: NaN — `==` trả false; float **không** có `Eq/Ord/Hash`; kiểu chứa float không derive được `Eq/Hash`; dùng `total_cmp`. `percent` so sánh được với float theo tỉ lệ (`50pct… | đã chốt | 44 |
| VD-18 | Chuỗi: **cấm `s[i]`**; dùng `.chars() .graphemes() .bytes() .byte_at(i)?`; có `byte_len()`, `char_count()`, `grapheme_count()`; so sánh theo dãy scalar. Index: thêm `xs[i]?` trả… | đã chốt | 45 |
| VD-19 | Optional: tự nâng `T → T?` ở gán, trả, đối số; `T??` là lỗi kiểu; `?` dùng được trên `T?` trong hàm trả `U?`; pattern `none`, `some(x)`, `ok(v)`, `err(e)`. | đã chốt | 46 |
| VD-20 | Lỗi: `trait Error: Show { message, source, span }`; `AnyError` là kiểu xoá; mọi `E: Error` tự chuyển sang `AnyError` qua `?`; `main -> Result[(), AnyError]`; tên phía plugin Rus… | đã chốt | 47 |
| VD-21 | Chế độ lệnh (QD §7.2): metachar là khoảng trắng, `( ) [ ] { } ; & $ ' " \|`, `#` ở đầu từ; `"..."` có nội suy, `'...'` thô; `$x` biến phiên, `$env.NAME` môi trường; `;` tách pip… | đã chốt | 48 |
| VD-22 | Parse chế độ lệnh **hai pha**: `vis-syntax` sinh `CmdCST` (từ trần chưa định kiểu) → `cmd_lower` trong `vis-types` dùng bảng chữ ký → **HIR**. Tiêu chí "cùng AST" đọc thành **"c… | đã chốt | 49 |
| VD-23 | `docs/viscript/SPEC-lex.md` + **Phụ lục A** là nguồn từ vựng/cú pháp duy nhất; Agent 0 duyệt qua errata; ST-02a DONE sau APPROVED. | đã chốt | 50 |
| VD-24 | **Shell sở hữu tty**; tiến trình con nhận pipe, không nhận `cap[Term]`; chương trình toàn màn hình để sau với tty server. | đã chốt | 51 |
| VD-25 | `from json` không tham số trả `Json`; `where`/`get` trên `Json` là lỗi kiểu gợi ý `from json[T]`; SIGPIPE/`take` không phải lỗi; `\| complete` trả `{stdout,stderr,code,how}`. | đã chốt | 52 |
| VD-26 | Consent và cache dùng chung **hash closure** (nguồn + phụ thuộc + phiên bản compiler). | đã chốt | 53 |
| VD-27 | Mã lỗi `VS` + 4 chữ số: `01xx` từ vựng, `02xx` cú pháp, `03xx` tên, `04xx` kiểu, `05xx` runtime. `VS0412` giữ nghĩa "kiểu không khớp" (thiết kế §9). ST-02b được sửa **bảng mã lỗ… | đã chốt | 55 |
| VD-28 | `b"…"` **chỉ** có escape `\xNN` (SPEC-lex §1 hàng `BYTES`, §3 dòng 54). Mọi escape khác — kể cả `\\`, `\n`, `\u{…}` — là **VS0102**; muốn một byte `\` thì viết `\x5c`. Chốt câu… | đã chốt | 57 |
| VD-29 | `_` **trong phần lẻ** của `FLOAT` theo luật chung của §2: chỉ được **giữa hai chữ số** ⇒ `1.2_3` hợp lệ, `1.2_` và `1.2__3` là **VS0104**. (Chốt Q5: §1 viết phần lẻ là `[0-9]+`;… | đã chốt | 58 |
| VD-30 | `char` **không** có escape ở vòng 1 (đúng §1 "`'` scalar `'`" và §3 chỉ định nghĩa escape cho các dạng chuỗi) ⇒ `'\n'` là VS0105 và không viết được literal dấu nháy đơn. Xem lại… | đã chốt | 59 |
| VD-31 | Phiên giải kind khi §1 và §5–§8 lệch nhau (chốt Q3): `..`/`..=` là **`PUNCT`** (golden §8 gọi `RANGE`/`RANGE_EQ` là bí danh của cùng token); `$`, `^`, `set{` là **kind riêng** `… | đã chốt | 60 |
| VD-32 | Ba ví dụ của SPEC-lex §8 là **văn bản minh hoạ**, không phải danh sách đầy đủ: #56 (`\tif`) và #58 (`(1 +\n 2)`) **lược** token ⇒ golden ghi danh sách **đầy đủ** (`!VS0107 INDEN… | đã chốt | 61 |
| VD-33 | Ba phụ thuộc Unicode của `vis-syntax` được duyệt theo allowlist QD §9.3: `unicode-normalization` (MIT OR Apache-2.0 AND Unicode-3.0) cho NFC toàn tệp (VD-11), `unicode-ident` (n… | đã chốt | 62 |
| VD-34 | **30 golden biểu thức** của ST-05 do **Agent 0** soạn tại `viscript/test/expr/golden.expr` (kỳ vọng, **Agent 2 không sửa**: thấy sai thì báo). Định dạng: `<nguồn> => <sexp>` / `… | đã chốt | 63 |
| VD-35 | **Mã lỗi cú pháp (02xx)** cho parser ST-05 nằm ở **sổ riêng** trong `vis-diag` (`SYNTAX_CODES`), | đã chốt | 64 |
| VD-36 | **Bộ fixture tài liệu của ST-05** (chốt sau khi kiểm 22 khối ```vis trong `docs/viscript/ViScript-thiet-ke.md`): | đã chốt | 72 |
| VD-37 | **Năm chỗ Phụ lục A không tự chứa** khi đối chiếu với chính ví dụ trong tài liệu (chốt cho ST-05, | đã chốt | 82 |
| VD-38 | **Sổ lỗ hổng đã biết, hoãn có ý thức** (ghi để không ai "phát hiện lại" rồi tưởng là hồi quy; mỗi mục | đã chốt | 96 |
| VD-39 | **Phạm vi `vis fmt` vòng 1** (ST-07). Chỉ chuẩn hoá **thụt lề**, không định dạng lại trong dòng: | đã chốt | 107 |
| VD-40 | **Chế độ lệnh vòng 1 (ST-06) — 5 chỗ §A.7/§9.3 cần chốt** (kèm 22 golden ở | đã chốt | 114 |
| VD-41 | **Đính chính 3 ca của bộ golden chế độ lệnh** (sau khi hiện thực pha B va vào 2 khối | đã chốt | 131 |
| VD-42 | **Sổ mã lỗi vòng 2** (theo VD-27: `03xx` tên, `04xx` kiểu, `05xx` runtime) — vẫn là **sổ riêng** trong | đã chốt | 146 |
| VD-43 | **Phạm vi ngữ nghĩa VS0** (chốt để ST-11..ST-15 có hợp đồng; thiết kế §3–§6 là nguồn, chỗ nào | đã chốt | 152 |
| VD-44 | **Hạ CST→HIR phải PERMISSIVE** (ST-11): HIR biểu diễn **mọi** thứ trong Phụ lục A ở mức cú pháp — | đã chốt | 171 |
| VD-45 | **Chính sách giải tên** (ST-11): `NamePolicy::Permissive` là **mặc định** — dùng tên tự do được phép | đã chốt | 177 |
| VD-46 | **Chốt 3 câu hỏi của ST-12** (kiểm kiểu VS0): | đã chốt | 183 |
| VD-47 | **Ngữ nghĩa VS0 chốt ở ST-13**: (1) **khối cho giá trị của câu lệnh cuối** — `Expr`, `If`, `Match`, khối | đã chốt | 194 |
| VD-48 | **Phạm vi kiểu VS0 (chốt sau review ST-12)**: `AnyError`, `cap`, `ref`, `Json` **không** thuộc VS0 — | đã chốt | 203 |
| VD-49 | **Chốt sau review ST-13** (ST-13b): (1) thêm `Type::Never` — `return`, nhánh `if`/`match` toàn phân kỳ | đã chốt | 213 |
| VD-50 | **Chốt ST-14**: nội suy `{expr}` nằm ở **HIR** (`HExpr::Interp(Vec<InterpPart>)`), hạ **trong cùng | đã chốt | 220 |
| VD-51 | **Closure chụp theo snapshot (VS0)** — ST-15b chọn: `HExpr::Lambda` chụp **bản sao** các biến đang sống | đã chốt | 258 |
| VD-52 | **Phạm vi vòng 3 (khung VS1)** — chốt trước khi làm: (1) **bytecode** tự chứa, có **magic `VBC1`** + | đã chốt | 265 |
| VD-53 | **Chế độ lệnh chạy được (ST-18)**: (1) **khe ống** = tham số **vị trí đầu tiên theo thứ tự khai báo** của | đã chốt | 276 |
| VD-54 | **Bytecode VBC1 (ST-19)**: (1) hash nguồn 32 byte = **FNV-1a×4** (không thêm dep) — **không** phải SHA-256; | đã chốt | 288 |
| VD-55 | **VM dùng chung ngữ nghĩa (ST-20/20b)**: (1) `vis-vm` **không** chép ngữ nghĩa — gọi `vis-interp` | đã chốt | 296 |
| VD-56 | **Chốt VS1-khung (ST-21..ST-23)**: (1) verifier **kiểm lại từ byte stream** và codegen dùng **chính** | đã chốt | 307 |
| VD-57 | **Phạm vi vòng 4 (VS1b)**: (1) **module** = **mỗi tệp một module** (§7.10); `use ./util` **đường dẫn tương | đã chốt | 317 |
| VD-58 | **Module (ST-25)**: (1) **mỗi tệp một module**; `use ./x` tương đối (thử `.vish` trước nếu tệp chính là | đã chốt | 330 |
| VD-59 | **vis-std lõi (ST-26)**: (1) tên **đầy đủ theo module** (`str.split`, `path.join`, `time.now_ms`, | đã chốt | 340 |
| VD-60 | **Chương trình ngoài (ST-27)**: (1) tên lệnh **lạ** trong `.vish` = **chương trình ngoài** (§9.3); chạy | đã chốt | 350 |
| VD-61 | **Generic VS1b (ST-28)**: (1) **xoá kiểu (erase) + hợp nhất ở call-site**, **không** đơn hình hoá — | đã chốt | 361 |
| VD-62 | **Trait/impl VS1b (ST-29)**: (1) **dispatch TĨNH ở tầng hạ** — `x.m(…)` với `x` có kiểu **tĩnh** | đã chốt | 372 |
| VD-63 | **`vis test` + SHA-256 + đồng bộ chẩn đoán (ST-30/30b)**: (1) **SHA-256 thật** (`sha2 0.10`, MIT OR | đã chốt | 384 |
| VD-64 | **Phạm vi vòng 5 (VS1c — đóng nợ `R4` §5)**: (1) **harness chẩn đoán biên dịch**: so **đủ** | đã chốt | 395 |
| VD-65 | **Harness chẩn đoán 3 đường (ST-32)**: (1) mọi ca `.vis`/`.vish` được phân loại **cứng** thành 3 tầng — | đã chốt | 407 |
| VD-66 | **`json.decode` + `std.fs` (ST-33)**: (1) `json.decode(s) -> Result[Any, str]` (tyck dùng `Ty::Any` ⇒ **bỏ | đã chốt | 416 |
| VD-67 | **Pipe→stdin + `\| complete` (ST-34)**: (1) `a \| b` khi `b` là **chương trình ngoài** ⇒ stdout của `a` được | đã chốt | 427 |
| VD-68 | **Chữ ký lệnh generic (ST-37)**: (1) `CmdSig` mang **tham số kiểu** `[T]`; so khớp tham số khi hạ | đã chốt (+1 mục) | 436 |
| VD-69 | **Closure-arg trong chế độ lệnh (ST-38)**: (1) `closure_arg` (§A.7) hạ **trong `cmd_lower`** bằng | đã chốt (+1 mục) | 444 |
| VD-70 | **Ngữ nghĩa verb shell (ST-38)**: (1) **một** ngữ nghĩa, **hai** tên: `where` ≡ `.filter`, | đã chốt (+1 mục) | 451 |
| VD-71 | **`sort_by` (ST-39)**: (1) Mở rộng `list.sort_by` cho khoá `K ∈ {int, size, duration, str}` (hiện | đã chốt (+1 mục) | 459 |
| VD-72 | **`it` + viết tắt trường (ST-40a)**: (1) Chỉ áp cho **tham số closure** của `cmd` đã biết chữ ký; | đã chốt (+1 mục) | 464 |
| VD-73 | **Prelude bản ghi + `Host` proc (ST-40a)**: (1) `FileEntry{name: str, path: path, size: size, | đã chốt (+1 mục) | 471 |
| VD-74 | **`Render` (ST-41)**: (1) Giá trị cuối pipeline in qua `Render`: `list[bản ghi]` ⇒ **bảng** (tiêu đề | đã chốt (+1 mục) | 479 |
| VD-75 | **`ls`/`open` qua `Host` (ST-42)**: (1) `FsHost::list_entries(dir) -> Result[list[FileEntry], str]` | đã chốt (+1 mục) | 485 |
| VD-76 | **`ls`/`open` + `--fs-mock` (ST-42)**: (1) `ls [p] [--all] [--long]` ⇒ `list[FileEntry]` (prelude VD-73), | đã chốt | 566 |
| VD-77 | **Phạm vi vòng 7 (VSH1b)**: (1) **`.vish` có khai báo kiểu** — `type`/`enum`/`let x: T`/`cmd f(…) -> T` được | đã chốt | 575 |
| VD-78 | **Khai báo trong `.vish` (ST-44)**: (1) `.vish` = **vùng item ở đầu tệp** + **vùng stage** phía sau; ranh giới là | đã chốt | 584 |
| VD-79 | **`where` kiểm tĩnh / `each` không kiểm (ST-45)**: (1) **`where`** kiểm ở **`tyck`** (`coerce` thân lambda, | đã chốt | 593 |
| VD-80 | **`ls --long` + nhóm-đối-số (ST-46)**: (1) `ls --long` ⇒ **`list[FileEntryLong]`** (`name,size,modified,is_file, | đã chốt | 601 |
| VD-81 | **Phạm vi vòng 8 (VSH1c)**: (1) **thân `cmd` bằng pipeline lệnh**: khối thụt sau `cmd f(...) -> T:` parse ở | đã chốt | 609 |
| VD-82 | **Thân `cmd` bằng pipeline (ST-48)**: (1) Parser **thử `Mode::Script`** trên thân (bỏ thụt): sạch ⇒ **script** | đã chốt | 618 |
| VD-83 | **Nhóm-lệnh + nhóm nhiều dòng (ST-49)**: (1) **một** đường hạ nhóm duy nhất (`lower_nhom_lenh` tự-dựng-Call | đã chốt | 625 |
| VD-84 | **Trường là lỗi kiểu ⇒ `VS0405` (ST-50)**: (1) mã "không có trường" nằm ở sổ **`04xx`** (**`VS0405`**), không ở | đã chốt | 631 |
| VD-85 | **Stage đầu là biểu thức (ST-51)**: (1) Nhận **hẹp nhất** trong chế độ lệnh: token **đầu dòng** là `[`, `{`, hoặc | đã chốt | 639 |
| VD-86 | **Phạm vi vòng 9 (VSH2)**: (1) **Bản ghi ẩn danh đi được JSON**: `select`/literal ẩn danh phải `json.encode` | đã chốt | 646 |
| VD-87 | **`to json` + hợp nhất `sort_by` (ST-53)**: (1) **`to json`** là **stage lệnh** (hạ `Call(std.json.encode, | đã chốt | 654 |
| VD-88 | **Codegen từ chối HIR có chẩn đoán (ST-54)**: (1) **Không** chặn bằng soi `Type::Error`/`TypeRef` — walker chứng | đã chốt | 661 |
| VD-89 | **Phạm vi vòng 10**: (1) Sáu task **ST-56..ST-61** + **ST-62 (R10)**, chạy **tuần tự** (đụng chung | đã chốt | 668 |
| VD-90 | **Async — tác vụ chạy tới hoàn tất, một luồng, tất định (ST-60)**: (1) `async fn` khai báo được; **gọi** | đã chốt | 673 |
| VD-91 | **Kênh — đệm hữu hạn + deadlock có chẩn đoán (ST-61)**: (1) `chan[T](n)`, `n ≥ 0`; `send(v)`, | đã chốt | 682 |
| VD-92 | **`&self`/`&expr` — không mượn thật (ST-56)**: (1) `&self` trong `impl` là receiver **không mượn thật**, | đã chốt | 688 |
| VD-93 | **`derives` sinh mã ở `lower` (ST-57)**: (1) Sinh **HIR** trong `lower` (không macro, không sửa parser). | đã chốt | 693 |
| VD-94 | **Bỏ `Ty::Any` bằng biến kiểu trong chữ ký std (ST-58)**: (1) `stdlib.rs` dùng **biến kiểu** thay `Any` | đã chốt | 698 |
| VD-95 | **Hiện thực async — builtin nội bộ, không thêm tag `VBC1` (ST-60)**: (1) `async`/`await` **đã** lex+parse+lower | đã chốt | 704 |
| VD-96 | **Hiện thực kênh + ba mã runtime mới (ST-61)**: (1) `$kenh` tạo `Chan` (**một** hiện thực trong `builtin`), | đã chốt | 715 |
| VD-97 | **Một ngữ nghĩa cho phép gán (ST-56b)**: (1) `self` là **tham số bất biến** như mọi tham số ⇒ `self.x = v` | đã chốt | 722 |
| VD-98 | **Mồ côi đa tệp + siêu trait + derives sinh mã (ST-57)**: (1) **Mồ côi**: cho `impl` khi **trait hoặc | đã chốt | 729 |
| VD-99 | **Bỏ `Ty::Any`: biến kiểu trong chữ ký `std.*` (ST-58)**: (1) `Ty` const-friendly giữ `Copy`, thêm | đã chốt | 740 |
| VD-100 | **Net/HTTP: socket thô ở host, giao thức ở `vis-interp` (ST-63..ST-66, vòng 11)**: (1) Thêm `NetHost` cạnh | đã chốt | 750 |
| VD-101 | **Gói + registry local (VS2 #6, ST-6x)**: (1) **Không mạng**: registry là **thư mục local** (mặc định `./registry`, | đã chốt | 761 |
| VD-102 | **LSP `vis lsp` (VS2 #5, ST-6x)**: (1) **Tự viết framing** `Content-Length` trên `stdin/stdout` nhị phân; **không** | đã chốt | 771 |
| VD-103 | **Quyền: `cap[Dir]`/`cap[Proc]`/`cap[Net]` cưỡng chế ở **biên host** (ST-72, ST-73)**: (1) Ngôn ngữ **đã** có cú | đã chốt | 782 |
| VD-104 | **Đa nền tảng: bằng chứng theo **mức** (ST-74, ST-75)**: (1) `x86_64-pc-windows-msvc` + `wasm32-unknown-unknown` | đã chốt | 790 |
| VD-105 | **`Host` mở rộng: `NetHost` + quyền của phiên (ST-63..ST-66)**: (1) Thêm `NetHost` cạnh `FsHost` trong | đã chốt | 797 |
| VD-106 | **`cap[...]` là kiểu thật, cưỡng chế **chỉ khi khai báo** (ST-72/ST-72b)**: (1) `cap[Dir\|File\|Net\|Proc\|Env\|Term]` là | đã chốt | 808 |
| VD-107 | **Landlock: chỉ **probe** + khung, **không** giả vờ (ST-73)**: (1) Máy phát triển là macOS ⇒ **không** có Landlock để | đã chốt | 818 |
| VD-108 | **Vòng 12 — "nhất quán hoá" tính năng mới (ST-77..ST-82)**: (1) Sau vòng 11, các tính năng VS2 **chạy được** nhưng chưa | đã chốt | 828 |
| VD-109 | **Vòng 13 — đóng nợ nhỏ + kiểm chứng sâu (ST-83..ST-88)**: (1) Ba nợ nhỏ phải đóng: `fs.exists` ngoài quyền **không** | đã chốt | 836 |
| VD-110 | **Vòng 14 — đóng khoảng lệch cuối (ST-89..ST-92)**: (1) **`Ngoai` cho VM**: đây là **khoảng lệch interp ↔ VM duy nhất | đã chốt | 843 |
| VD-111 | **Vòng 15 — đóng nốt mô hình quyền + ngữ nghĩa kênh (ST-93..ST-95)**: (1) **`cap[Proc]`**: chương trình ngoài (`^cmd`, | đã chốt | 850 |
| VD-112 | **Vòng 16 — nhất quán sổ mã + allowlist `cap[Proc]` + soak + bàn giao (ST-96..ST-99)**: (1) **Bất biến sổ mã**: mọi chuỗi | đã chốt | 857 |
| VD-113 | **Vòng 17 — đầu ra máy đọc + LSP hoàn thiện nhỏ + pkg update (ST-100..ST-103)**: (1) **`--json`** cho `vis check` và `vis test`: | đã chốt | 865 |
| VD-114 | **Vòng 18 — HTTP thật hơn + timeout ca test + R1 headroom (ST-104..ST-107)**: (1) HTTP client (loopback) phải xử lý | đã chốt | 871 |
| VD-115 | **Vòng 19 — hạ R1 max + HTTP/Location + `--json` chẩn đoán theo tệp (ST-108..ST-111)**: (1) Tách `lower.rs` để **R1 max ≤ 1.200** | đã chốt | 878 |
| VD-116 | **Vòng 20 — đóng nợ correctness chẩn đoán đa tệp, rồi soak cuối + R20 (ST-112..ST-113)**: (1) **Chẩn đoán trước, sửa sau**: | đã chốt | 884 |
| VD-117 | **Vòng 21 — đóng nợ correctness `Span` (ST-114a/b, ST-115)**: theo kế hoạch `st112-ke-hoach.md`. (1) `Span` thêm **`file: u16`** | đã chốt | 891 |
| VD-118 | **Vòng 22 — hạ R1 lần cuối, LSP đa tệp, soak chốt + R22 (ST-116..ST-118)**: (1) Tách `parse/mod.rs` (**1.452**) để **R1 max ≤1.200**, | đã chốt | 898 |
| VD-119 | Quy trình: Agent 0 soạn, Agent 2 dán (2026-11-16) | đã chốt | 904 |
| VD-120 | Runner Linux bằng container + Landlock có điều kiện (2026-11-16) | đã chốt | 907 |
| VD-121 | wasm và Windows: chỉ cargo check trong VS2 (2026-11-16) | đã chốt | 910 |
| VD-122 | HTTP: chưa có HTTPS trong VS2 (2026-11-16) | đã chốt | 913 |
| VD-123 | Async và chan(0) trong VS2 (2026-11-16) | đã chốt | 916 |
| VD-124 | Siết caps mặc định cho chương trình dùng gói (2026-11-16) | đã chốt | 919 |
| VD-125 | Semver ranges + resolver tối giản (2026-11-16) | đã chốt | 922 |
| VD-126 | LSP publish một tài liệu (2026-11-16) | đã chốt | 925 |
| VD-127 | Span tổng hợp phải mang file (2026-11-16) | đã chốt | 928 |
| VD-128 | R1 chỉ có một ngưỡng: ≤1.500 dòng/tệp (2026-11-16) | đã chốt | 931 |
| VD-129 | Đóng băng API std và cam kết tương thích (2026-11-16) | đã chốt | 934 |
| VD-130 | Kết luận review độc lập vòng 10+ (2026-11-16) | đã chốt | 937 |
| VD-131 | Định nghĩa VS2 đóng + 5 câu bắt buộc (2026-11-16) | đã chốt | 940 |
| VD-132 | Ca test phụ thuộc nền (2026-11-16) | đã chốt | 943 |
| VD-133 | ST-130: chi tiết siết caps khi dùng gói (2026-11-16) | đã chốt | 946 |
| VD-134 | Runner Linux tái lập được (2026-11-16) | đã chốt | 949 |
| VD-135 | Gói: ghim khi thêm và khi migration (2026-11-16) | đã chốt | 952 |
| VD-136 | Máy đo thật qua SSH: Linux (ps) và Windows (psvn) (2026-11-16) | đã chốt | 955 |
| VD-137 | Phân vai dán văn bản và đối chiếu duyệt (2026-11-16) | đã chốt | 959 |
| VD-138 | Chấp nhận runner Linux qua SSH cho ST-121 (2026-11-16) | đã chốt | 962 |
| VD-139 | Agent 1 thêm chú thích theo văn bản quyết định (2026-11-16) | đã chốt | 965 |
| VD-140 | Cập nhật công cụ trên psvn cho ST-136 (2026-11-16) | đã chốt | 968 |
| VD-141 | Rò rỉ TOCTOU đường đọc trên Linux là lỗi chặn VS2 (2026-11-16) | đã chốt | 971 |
| VD-142 | Báo cáo đã commit không sửa; đính chính ở báo cáo kế tiếp (2026-11-16) | đã chốt (đính chính) | 974 |
| VD-143 | Task chốt không lật DONE trước điều kiện (2026-11-16) | đã chốt | 977 |
| VD-144 | Ca symlink_canonicalize_hai_phia không phụ thuộc chương trình hệ thống (2026-11-16) | đã chốt | 980 |
| VD-145 | macOS không có fd→path trong VS2 (2026-11-16) | đã chốt | 983 |
| VD-146 | Windows trong VS2: chỉ đo, cổng chạy được (2026-11-16) | đã chốt | 986 |
| VD-147 | Quy trình sau đợt 24 (2026-11-16) | đã chốt | 989 |
| VD-148 | Chốt VS2 (2026-11-16) | đã chốt | 992 |
| VD-149 | Cấp số nợ 142/143 (2026-11-17) | đã chốt | 995 |
| VD-150 | Windows: UTF-8 cho mọi lần gọi python của cổng (2026-11-17) | đã chốt | 998 |
| VD-151 | VS2 đóng về kỹ thuật (2026-11-17) | đã chốt | 1001 |
| VD-152 | Sửa tên gốc khi check để `--syntax` lọc đúng trên Windows (2026-11-17) | đã chốt | 1004 |
| VD-153 | Cấp số #144 + mở điều tra VS3 (2026-11-17) | đã chốt | 1007 |
| VD-154 | Đính chính hiến chương VS3 + #143 → VS3 + số #145 (2026-11-17) | đã chốt | 1010 |
| VD-155 | Đính chính số sổ sau ST-154 (2026-11-17) | đã chốt | 1013 |
| VD-156 | Đợt 28: parity argv (#110) + một nguồn đếm khối (#129) (2026-11-17) | đã chốt | 1016 |
| VD-157 | Hợp thức hoá quyết định đêm 17/11 + giới hạn quyền ban hành thay Agent 0 (2026-11-17) | đã chốt | 1019 |
| VD-158 | Ca đua symlink đỏ 1/50 000 KHÔNG xếp T-INFRA (2026-11-17) | đã chốt | 1022 |
| VD-159 | Ca thời gian đo min của 5 lần (2026-11-17) | đã chốt | 1025 |
| VD-160 | VS3 mục 1: heap riêng mỗi luồng, bộ đếm không atomic (2026-11-17) | đã chốt | 1028 |
| VD-161 | VS3 mục 3/4: chính sách crate, giấy phép, unsafe (2026-11-17) | đã chốt | 1031 |
| VD-162 | VS3 mục 5: định nghĩa "Windows hỗ trợ thật" (2026-11-17) | đã chốt | 1034 |
| VD-163 | VS3 mục 2: select là hàm std `recv_any` (2026-11-17) | đã chốt | 1037 |
| VD-164 | VS3: xác nhận nợ đường GHI và ma trận phụ thuộc (2026-11-17) | đã chốt | 1040 |
| VD-165 | Tách ViScript thành repo riêng "ViScript" (2026-11-17) | đã chốt | 1046 |
| VD-166 | Luật chung: Agent 1 quyết định thay Agent 0 (2026-11-17) | đã chốt | 1049 |
| VD-167 | Tài liệu công thái học ViScript + bổ sung VD-165(4b) (2026-11-17) | đã chốt (bổ sung) | 1052 |
| VD-168 | Mở rộng công thái học ViScript (thay mục 2, 4 của VD-167) (2026-11-17) | đã chốt | 1055 |
| VD-169 | Chia ST-172 thành 172a (dữ kiện) và 172b (đề xuất) (2026-11-17) | đã chốt | 1058 |
| VD-170 | Phân tích vs-ergo-facts, mở ST-172b (2026-11-17) | đã chốt | 1061 |
| VD-171 | Bộ quy tắc công thái học ViScript (R1–R10) (2026-11-17) | đã chốt | 1064 |
| VD-172 | Cú pháp còn lại R11–R21 (bổ sung VD-171) (2026-11-17) | đã chốt (bổ sung) | 1067 |
| VD-173 | Chia pha công thái học + R19c + R14 (2026-11-17) | đã chốt | 1070 |
| VD-174 | Nguyên tắc mô hình ViScript (bổ sung R14) (2026-11-17) | đã chốt (bổ sung) | 1073 |
| VD-175 | ST-166, landlock, #146 (2026-11-17) | đã chốt | 1076 |
| VD-176 | #146: vá (A) + chứng minh tất định (2026-11-17) | đã chốt | 1079 |
| VD-177 | ST-167, nợ #147, cây ps (2026-11-17) | đã chốt | 1082 |
| VD-178 | Duyệt 6 tài liệu VS3, bảng Windows, vs-ergo.md (17/11) | đã chốt | 1086 |
| VD-179 | Cây ps, phạm vi tách repo, đóng băng (17/11) | đã chốt | 1089 |
| VD-180 | Mô hình gói ViScript (thay QĐ-6 mục 1, 2 của VD-178) (17/11) | đã chốt | 1092 |
| VD-181 | Tên miền cho mô hình gói ViScript (17/11) | đã chốt | 1095 |
| VD-182 | Tối ưu script dev + đo lại #147 (2026-11-18) | đã chốt | 1098 |
| VD-183 | HTTP: mặc định timeout/redirect/body (2026-11-18) | đã chốt | 1102 |
| VD-184 | Ngoại lệ VD-146 cho `check.rs:82` (2026-11-18) | đã chốt | 1105 |
| VD-185 | Mở VS3 chính thức (2026-11-18) | đã chốt | 1108 |
| VD-186 | Tài liệu mô tả mã hiện tại (2026-11-18) | đã chốt | 1111 |
| VD-187 | Thứ tự pha 1 + tiêu chí đóng pha 1 (2026-11-18) | đã chốt | 1114 |
| VD-188 | Windows "hỗ trợ thật" (2026-11-18) | đã chốt | 1117 |
| VD-189 | VS3-6 gói (2026-11-18) | đã chốt | 1120 |
| VD-190 | #145 | đã chốt | 1123 |
| VD-191 | #140/#109b | đã chốt | 1126 |
| VD-192 | psvn `audit_span` (2026-11-18) | đã chốt | 1129 |
| VD-193 | Khoảng trắng quanh `.` (2026-11-18) | đã chốt | 1132 |
| VD-194 | Xác nhận 9 nhóm quyết định / 16 `[SỬA]` (2026-11-18) | đã chốt | 1135 |
| VD-195 | `SO-NO.md` §8 phải khớp §4 (2026-11-18) | đã chốt | 1138 |
| VD-196 | Thẩm quyền Agent 1 trong đợt này (2026-11-18) | đã chốt | 1141 |
| VD-197 | Q1 · Nợ #147 → câu chữ **B**, nhưng **mở lại cho tới khi đo đủ** (2026-11-18) | đã chốt | 1144 |
| VD-198 | Q2 · Nội dung gói → **B: viết thẳng vào §8**, kèm nợ mới (2026-11-18) | đã chốt | 1147 |
| VD-199 | Q3 · "§4" của `HOST-BAO-DAM.md` → **A: không đổi tiêu đề**, sửa chỗ trỏ (2026-11-18) | đã chốt | 1150 |
| VD-200 | Q4 · 3 chỗ sửa ngoài §4 → **giữ cả 3** (2026-11-18) | đã chốt | 1153 |
| VD-201 | Q5 · Câu "macOS còn khe hở" → **xác nhận** (2026-11-18) | đã chốt | 1156 |
| VD-202 | Q6 · Số liệu Windows → **giữ số, ghi nguồn**, nhưng **đối chiếu self-test trước** (2026-11-18) | đã chốt | 1159 |
| VD-203 | Q7 · Nhãn `[thiết kế VS3-6]` → **giữ 4 chỗ** (2026-11-18) | đã chốt | 1162 |
| VD-204 | Q8 + Q9 · Hiển thị `None`/`Some` và enum std thật → **đổi trong R2b, khai thật**, **chia R2b** (2026-11-18) | đã chốt | 1165 |
| VD-205 | Q10 · Cheat-sheet → **sửa ngay** + thêm luật cổng (2026-11-18) | đã chốt | 1168 |
| VD-206 | Quy tắc đo hiệu năng (2026-11-18) | đã chốt (bổ sung) | 1171 |
| VD-207 | Thứ tự tiếp theo (2026-11-18) | đã chốt | 1174 |
| VD-208 | đến VD-214 (2026-11-18) | đã chốt (+1 mục) | 1190 |
| VD-209 | Mục 2 · Nợ #152 chậm hơn 10 % → **(c) đo chuẩn trước, rồi (b) nếu cần** | đã chốt | 1215 |
| VD-210 | Mục 3 · R5b → **(ii) huỷ R5b**, chốt quy tắc khoá trong `{…}` | đã chốt | 1226 |
| VD-211 | Mục 4 (a) · `Foo.A(5) == Bar.A(5)` nay là false → **chấp nhận**, kèm kiểm tầng kiểu | đã chốt | 1254 |
| VD-212 | Mục 4 (b) · VM khớp biến thể **không phân biệt hoa thường** → **PHỦ QUYẾT** | đã chốt | 1262 |
| VD-213 | Mục 4 (c) · `let-err` ra VS0412 → **chấp nhận**, kèm gợi ý | đã chốt | 1281 |
| VD-214 | Thứ tự tiếp theo | đã chốt | 1286 |
| VD-215 | đến VD-219 (2026-11-18) | đã chốt (+1 mục) | 1322 |
| VD-216 | Mục 2 · VS0111 | đã chốt | 1368 |
| VD-217 | Mục 3 · #152 và cách đo khi máy không rảnh được → **(c)**, thêm cách đo A/B xen kẽ | đã chốt | 1377 |
| VD-218 | Mục 4 · `$value:<tên>` → **ghi nhận**, thêm điều kiện không lộ tên nội bộ | đã chốt | 1400 |
| VD-219 | Thứ tự tiếp theo | đã chốt | 1409 |
| VD-220 | LỆNH CHẠY QUA ĐÊM (2026-11-18, hiệu lực 19:00 → 09:00 sáng 2026-11-19) | đã chốt | 1440 |
| VD-221 | Uỷ quyền Agent 0 cho Agent 1 trong khung đêm 2026-11-18→19 (proxy A0) | đã chốt | 1614 |
| VD-222 | R4a chốt theo **uỷ quyền A0-proxy** (VD-221) | đã chốt | 1626 |
| VD-223 | R5d chốt theo **uỷ quyền A0-proxy** (VD-221) | đã chốt | 1643 |
| VD-224 | Đảo ngược VD-223 (phần (i)) | đã chốt | 1655 |
| VD-225 | Uỷ quyền kết thúc | đã chốt | 1664 |
| VD-226 | `while let` | đã chốt (bổ sung) | 1674 |
| VD-227 | Interp tự nâng `T → T?` tại `let` annotate | đã chốt (bổ sung) | 1683 |
| VD-228 | Function-return `-> T?` lift `T → T?` | đã chốt | 1691 |
| VD-229 | Argument-biên lift `T → T?` + closure-biên lift | đã chốt | 1701 |
| VD-241 | Uỷ quyền chạy tự động (thay VD-221/VD-225) | đã chốt (+1 mục) | 1716 |
| VD-242 | Mở đợt “Ổn định sau pha 1” | đã chốt | 1922 |
| VD-243 | Số học `percent`: lỗi có kiểm soát, không bão hoà | đã chốt (bổ sung) | 2026 |
| VD-244 | Bytecode/cache tương thích: tăng VERSION, phân biệt cache | đã chốt | 2083 |
| VD-245 | Global chưa khởi tạo: runtime trap, không trả Unit | đã chốt | 2139 |
| VD-246 | #189 capture/local ngoài miền: verifier + runtime trap | đã chốt | 2195 |
| VD-247 | Nghiệm thu kỹ thuật có phạm vi cho `dbae70a` | đã chốt | 2236 |
| VD-248 | Tạm dừng phát hành; đánh giá mức sẵn sàng sử dụng thực tế | đã chốt | 2303 |
| VD-249 | Đầu tư cơ chế async thực dụng; hợp đồng ngân sách; #148; đo vòng đời | đã chốt | 2343 |
| VD-250 | Duyệt frame heap + Lát 0 có kiểm soát; sửa 3 bất biến; #148 chọn A | đã chốt | 2433 |
| VD-251 | Nghiệm thu checkpoint; duyệt Lát 1 nối runtime thật có kiểm soát | đã chốt | 2536 |
| VD-252 | Nhận Lát 1 có giới hạn; duyệt Lát 2 reactor; chốt 5 quy tắc tính phí; ghim toolchain | đã chốt | 2619 |
| VD-253 | Override VD-252 §6 | đã chốt | 2704 |
| VD-254 | Duyệt `mio` và Lát 3 | đã chốt | 2719 |
| VD-255 | Nhận Lát 3 chức năng; chưa đóng checkpoint tích hợp; khép coverage frame | đã chốt | 2787 |
| VD-256 | Khép checkpoint Lát 3; chốt D1–D9; mở ngân sách, connect/write, sửa final-join | đã chốt | 2865 |
| VD-257 | Ủy quyền tự chủ cuối tuần trên máy `ps` | đã chốt | 2952 |
| VD-258 | Nhận stream A (checker/record/None) | đã chốt | 3053 |
| VD-259 | Nhận stream A (frame/async) | đã chốt | 3059 |
| VD-260 | Nhận stream A (rest pattern + refutable) | đã chốt | 3065 |
| VD-261 | SQLite: cache schema + chính sách đọc | đã chốt | 3071 |
| VD-262 | Method body + globals + exit code | đã chốt | 3077 |
| VD-263 | Let-else/with/`[]`/generic + method-return | đã chốt | 3082 |
| VD-264 | Range lười + suy kiểu pattern/call | đã chốt | 3090 |
| VD-265 | Duyệt 5 helper stdlib thực dụng | đã chốt | 3096 |
| VD-266 | Duyệt pexpr/intlit/fs/db/method-ret | đã chốt | 3105 |
| VD-267 | Duyệt test filter + format size/duration + fmt stdin | đã chốt (+2 mục) | 3121 |
| VD-268 | `std.fs.walk` | đã chốt (+3 mục) | 3141 |
| VD-269 | `std.str.pad_*` + trim một phía | đã chốt (+3 mục) | 3167 |
| VD-270 | `list.windows` + R5c buộc biến kiểu; `vis run --stdin` | đã chốt (+41 mục) | 3215 |
| VD-271 | Mở chương trình VS3 | đã chốt (+4 mục) | 3660 |
| VD-272 | Lộ trình dài hạn hậu `v0.3.5` & cổng chặn cứng R0 Refactor | đã chốt | 3756 |
| VD-273 | Chốt Ngân sách mặc định (`VS3-1a`), 3 mã lỗi mới & Hook Huỷ HTTP (`VS3-1b`) | đã chốt | 3771 |
| VD-274 | Kênh `select` (`VS3-2c`): API hàm tĩnh trước, không đổi EBNF ở `v0.4.0` | đã chốt | 3780 |
| VD-275 | Chốt triển khai Worker Pool `P2b` + `P4` & cờ CLI `--workers` (`VS3-3b`) | đã chốt | 3790 |
| VD-276 | Đóng khe hở TOCTOU đường ghi Unix (`VS3-QĐ-4`, `#109b`/`#140`) & Landlock `#125` | đã chốt | 3800 |
| VD-277 | Tiêu chí công nhận Windows Tier 1 & WASI Runtime (`VS3-6`, `v0.4.5`) | đã chốt | 3809 |
| VD-278 | Phạm vi Gói, Ngôn ngữ Pha 2, ViShell & Plugin ABI tới `v1.0` | đã chốt | 3822 |
| VD-279 | Chuẩn hoá phân vai theo Quyền hạn (độc lập môi trường, mở rộng `VD-119`/`VD-137`) | đã chốt | 3835 |
| VD-280 | Duyệt đóng Giai đoạn 0 (`v0.3.6`) & Mở Giai đoạn 1 (`v0.4.0`) kèm 6 tinh chỉnh điều phối | đã chốt | 3852 |
| VD-281 | Duyệt `ST-290`/`ST-294`, Chèn Giai đoạn 1.5 (`v0.4.1` Tối ưu Repo & DevEx) & Tinh chỉnh GĐ 1–4 | đã chốt | 3869 |
| VD-282 | Duyệt `ST-293`/`ST-295`, Đóng 12 Nợ Sổ, Luật R7, Cơ chế Zero-Idle & Kế hoạch Chạy Đêm 22–23/11 | đã chốt | 3887 |
| VD-283 | Phê chuẩn `v0.4.0`/`v0.4.1`, Chốt `P2b-3/4 NO-GO` & WASI Runtime, Điều kiện Tag `v0.4.5` (`R35`), & Mở Zero-Idle GĐ 3 (`v0.5.0`) | đã chốt | 3917 |
| VD-284 | Phê chuẩn `v0.4.5` & `ST-300b/301/303`, Mở Chính thức Hỗ trợ macOS arm64 (`mps` Tier 1) & Điều phối GĐ 3 (`v0.5.0` — 3-OS Tier 1) | đã chốt | 3957 |
| VD-285 | Phê chuẩn Đợt tính năng GĐ 3–4, Mở Đợt Refactor Kiến trúc & Cấu trúc Kho `v0.5.5` (`ST-310a..ST-310f`) & Trình tự `v0.5.0 → v0.5.5 → v1.0.0-rc1` | đã chốt | 3984 |
| VD-286 | Phê chuẩn `v0.5.0` & `v0.5.5`, Đăng ký `#195` (VM O(n²)) & Mở Đợt Hoàn thiện Tiền-`v0.6.0` (`ST-311a..ST-311d`) | đã chốt | 4002 |
| VD-287 | Quy trình Điều độ Công việc theo Khung giờ DeepSeek (Cao điểm = Chạy nặng 0-LLM · Thấp điểm = Phát triển) | đã chốt | 4017 |
| VD-288 | Phê chuẩn `ST-311b/d/e/f`, Chốt `H4 = db67eab` (`0.6.0`), Tối ưu Quy trình Đóng băng/QA 3-OS & Chính sách Dọn Nhánh/Worktree | đã chốt | 4029 |
| VD-289 | Chuyển sang Chế độ Phát triển Kiến trúc Tối ưu (Hủy Kế hoạch Phát hành Cũ & Mở Đợt Tái kiến trúc `ST-312a..ST-313d`) | đã chốt | 4047 |
| VD-290 | Phê chuẩn Sóng 0–3 Tái kiến trúc 5 Tầng DAG (`ST-312a..ST-313d`), Chốt 5 Quyết định Gói Duyệt & Mở Lát Hậu-kiểm `ST-314a` | đã chốt | 4064 |
| VD-291 | Phê chuẩn `ST-314a` (`DONE`), Đồng bộ SPEC/Thiết kế, Đăng ký `#197` & Mở Chương trình Tối ưu – Cứng hoá Sóng 4–5 (`ST-315a..ST-316c`) | đã chốt | 4081 |
| VD-292 | Phê chuẩn Sóng 4 (`ST-315a..ST-315d` `DONE`), Phán quyết F1/F-R1, Đăng ký `#198`/`#199` & Tối ưu Kế hoạch Sóng 5–6 hướng Kiến trúc Sạch – Dễ Bảo trì – Dễ Mở rộng | đã chốt | 4096 |
| VD-293 | Phê chuẩn Sóng 5 (`ST-316a`/`ST-316b`/`ST-316d` `DONE`), Đăng ký `#200`/`#201` & Mở Sóng 6 (`ST-317a`/`ST-317c` song song, `ST-317b` chờ tệp) | đã chốt | 4118 |
| VD-294 | Phê chuẩn `ST-317a`/`ST-317c` `DONE`, Giữ `ST-317b` `READY` (P2b đang chạy), `ST-316c` `BLOCKED` & Đăng ký `#202` | đã chốt | 4135 |
| VD-295 | Phê chuẩn `ST-317b` `DONE`, Chốt Sóng 6 (`ST-317a`/`ST-317b`/`ST-317c`) `DONE`, Giữ `ST-316c` `BLOCKED` & Đăng ký `#203`/`#204` | đã chốt | 4147 |
| VD-296 | Mở Sóng 7 — Đóng nợ Correctness (`#202`/`#203`/`#204`) & R1 mềm (`ST-318a..d`) | đã chốt | 4159 |
| VD-297 | Mở đợt 2 Sóng 7 — R1 mềm (`ST-318e`/`ST-318f`/`ST-318g`) | đã chốt | 4172 |
| VD-298 | Mở đợt 3 Sóng 7 — `ST-318h` (R1 `vis-interp/frame.rs`) & `ST-318i` (rustdoc `vis-hir`) | đã chốt | 4184 |
| VD-299 | Phê chuẩn `ST-318a`/`ST-318h` `DONE`, Chốt Sóng 7 9/9, Đăng ký `#206`/`#207`/`#208` | đã chốt | 4195 |
| VD-300 | Mở Sóng 8 — Đóng nợ Parity/Rustdoc hậu Sóng 7 (`ST-319a`/`ST-319b`/`ST-319c`) | đã chốt | 4208 |
| VD-301 | Mở `ST-319d` (đóng `#208` theo thiết kế codegen) & Đăng ký `#210` | đã chốt | 4221 |
| VD-302 | Mở `ST-319e` — đóng `#210` (closure gọi hàm tên, interp non-frame) | đã chốt | 4232 |
| VD-303 | Phê chuẩn `ST-319d`/`ST-319e` `DONE`, Chốt Sóng 8 5/5, Đóng `#208`/`#210` | đã chốt | 4242 |
| VD-304 | Mở Sóng 9 nhỏ — `ST-320a` (`var self`+`push`) & `ST-320b` (frame env module) | đã chốt | 4253 |
| VD-305 | Chốt Sóng 9 (`ST-320a`/`ST-320b` `DONE`, gate 3940, 38 test), numbering nợ `#211`..`#215` theo R1, giữ `ST-316c` `BLOCKED` (chain exit=1) | đã chốt | 4263 |
| VD-306 | Chốt Sóng 10 — 4 merge fix (`ST-321a..d` `DONE`, HEAD `0b32c5dc`, gate 3942, 40 test), đóng `#200`/`#201` (sổ 82/114), giữ `ST-316c` `BLOCKED` chờ re-run full-gate | đã chốt | 4274 |
| VD-307 | Chốt bằng chứng 3-OS (`ps` gate 3942 + `psvn` peak3 + `mps` peak4), mở `ST-316c` `DONE` (sổ giữ 215 = 82/114; `ST-309` vẫn BLOCKED; không tag) | đã chốt | 4284 |
| VD-308 | Chốt Sóng 12 (`ST-323a/b/d/c` `DONE`, HEAD `358621ef`, gate 3948/4 skip, audit 6/6), đóng `#213`/`#214`/`#215` (sổ 79/117), không tag, `ST-309` BLOCKED | đã chốt | 4302 |
| VD-309 | Mở Sóng 13 (`ST-324a/b/c/d` `READY`: `#88` timeout process-group, rustdoc `vis-http`, R1 `fmt.rs`, repro-first `#1`) | đã chốt | 4315 |

## Ghi chú

- `VD-01`..`VD-10`: bảng Phần I; `VD-11`..`VD-118`: bullet Phần III; `VD-119` trở đi: mục `###`.
- Nhiều mục cùng số (đặc biệt `VD-270`, `VD-271`) là **bổ sung/đính chính** cùng một quyết định;
  index giữ tiêu đề mục đầu và ghi số mục bổ sung trong cột trạng thái.
- Khoảng trống `VD-230`..`VD-240` không xuất hiện trong `DECISIONS.md`; không tự sinh nội dung.
| VD-310 | Chốt Sóng 13 (ST-324a/b/c/d DONE, HEAD ba2d3e4f, gate 3949/3949), đóng #88/#1, sổ 77/119, caveat Windows | đã chốt | 4326 |
| VD-311 | Mở Sóng 14 (ST-325a/b/c/d) — A0, 2026-11-28 | đã chốt | 4338 |
| VD-312 | Chốt Sóng 14 (ST-325a/b/c/d/e, HEAD 2f330a0f, gate 3952/3952), đóng #2/#145, sổ 75/121, ST-325b DỪNG/churn 23 | đã chốt | 4349 |
| VD-313 | Mở Sóng 15 (ST-326a/b/c/d) — A0, 2026-11-28 | đã chốt | 4360 |
| VD-314 | Chốt Sóng 15 (ST-326a/b/c/d DONE, HEAD 14acff55, gate 3955/3955), đóng #96/#58, sổ 73/123, không vis-diff (doc/test/CLI/host) | đã chốt | 4371 |
| VD-315 | Mở Sóng 16 (ST-327a/b/c/d) — A0, 2026-11-28 | đã chốt | 4382 |
| VD-316 | Chốt Sóng 16 (ST-327a/b/c/d DONE, HEAD a9c12470, gate 3955/3955), đóng #24/#29, sổ 71/125 | đã chốt | 4393 |
| VD-317 | Mở Sóng 17 (ST-328a/b/c/d) — A0, 2026-11-28 | đã chốt | 4404 |
| VD-318 | Chốt Sóng 17 (ST-328a/b/c/d DONE, HEAD c158e17a, gate 3955/3955), đóng #3/#14/#20 (hết hạn VD-268), sổ 68/128 | đã chốt | 4415 |
| VD-319 | Mở Sóng 18 (ST-329a/b/c/d) — A0, 2026-11-28 | đã chốt | 4426 |
| VD-320 | Chốt Sóng 18 (ST-329a/b/c/d DONE, HEAD 3eaa595b, gate 3955/3955), đóng #39/#45/#51 + đính chính #198/#199, sổ 63/133 | đã chốt | 4437 |
| VD-321 | Mở Sóng 19 (ST-330a/b/c/d) — A0, 2026-11-28 | đã chốt | 4448 |
| VD-322 | Chốt Sóng 19 (ST-330a/b/c/d DONE, HEAD f061fb68, gate 3955/3955), đóng #7/#46/#63, sổ 60/136 | đã chốt | 4459 |
| VD-323 | Mở Sóng 20 (ST-331a/b/c/d) — A0, 2026-11-28 | đã chốt | 4469 |
| VD-324 | Chốt Sóng 20 (ST-331a/b/c/d DONE, HEAD fe35b4dd, gate 3955/3955), đóng #10/#70/#76, sổ 57/139 | đã chốt | 4480 |
| VD-325 | Mở Sóng 21 (ST-332a/b/c/d) — A0, 2026-11-28 | đã chốt | 4490 |
| VD-326 | Chốt Sóng 21 (ST-332a/b/c/d DONE, HEAD 0fb8151a, gate 3955/3955), đóng #4/#5/#48, sổ 54/142 | đã chốt | 4501 |
| VD-327 | Mở Sóng 22 (ST-333a/b/c/d) — A0, 2026-11-28 | đã chốt | 4511 |
| VD-328 | Chốt Sóng 22 (ST-333a/b/c/d DONE, HEAD a60a9858, gate 3955/3955), đóng #15/#18, #53 không làm, sổ 51/144/3 | đã chốt | 4522 |
| VD-329 | Mở Sóng 23 (ST-334a/b/c/d) — A0, 2026-11-28 | đã chốt | 4533 |
| VD-330 | Chốt Sóng 23 (ST-334a/b/c/d DONE, HEAD f776c89b, gate 3955/3955), đóng #6, giữ #9/#57 mở (gap thật), sổ 50/145/3 | đã chốt | 4544 |
| VD-331 | Mở Sóng 24 (ST-335a/b/c/d) — fix parity #9 sort_by — A0, 2026-11-28 | đã chốt | 4555 |
| VD-332 | Chốt Sóng 24 (ST-335a/b/c/d DONE, HEAD f9596953, gate 3956/3956), FIX #9 sort_by arity, giữ #9/#57 mở, sổ 50/145/3 | đã chốt | 4566 |
| VD-333 | Mở Sóng 25 (ST-336a/b/c/d) — A0, 2026-11-28 | đã chốt | 4576 |
| VD-334 | Chốt Sóng 25 (ST-336a/b/c/d DONE, HEAD 2d2eb8e9, gate 3956/3956), đóng #32, giữ #9/#57, sổ 49/146/3 | đã chốt | 4587 |
| VD-335 | Mở Sóng 26 (ST-337a/b/c/d) — A0, 2026-11-28 | đã chốt | 4597 |
| VD-336 | Chốt Sóng 26 (ST-337a/b/c/d DONE, HEAD daea2e75, gate 3956/3956), đóng #38/#41, sổ 47/148/3 | đã chốt | 4608 |
| VD-337 | Mở Sóng 27 (ST-338a/b/c/d) — A0, 2026-11-28 | đã chốt | 4618 |
| VD-338 | Chốt Sóng 27 (ST-338a/b/c/d DONE, HEAD ce632ad2, gate 3956/3956), đóng #22/#47, sổ 45/150/3 | đã chốt | 4629 |
| VD-339 | Mở Sóng 28 (ST-339a/b/c/d) — A0, 2026-11-28 | đã chốt | 4639 |
| VD-340 | Chốt Sóng 28 (ST-339a/b/c/d DONE, HEAD 94e3e6f4, gate 3956/3956), đóng #59/#61, sổ 43/152/3 | đã chốt | 4650 |
| VD-341 | Mở Sóng 29 (ST-340a/b/c/d) — A0, 2026-11-28 | đã chốt | 4660 |
| VD-342 | Chốt Sóng 29 (ST-340a/b/c/d DONE, HEAD c3b34d3e, gate 3956/3956), đóng #28, giữ #23, sổ 42/153/3 | đã chốt | 4671 |
| VD-343 | Mở Sóng 30 (ST-341a/b/c/d) — A0, 2026-11-28 | đã chốt | 4681 |
| VD-344 | Chốt Sóng 30 (ST-341a/b/c/d DONE, HEAD 3e291b74, gate 3956/3956), đóng #35/#50, sổ 40/155/3 | đã chốt | 4692 |
| VD-345 | Mở Sóng 31 (ST-342a/b/c/d) — A0, 2026-11-28 | đã chốt | 4702 |
| VD-346 | Chốt Sóng 31 (ST-342a/b/c/d DONE, HEAD 7186d178, gate 3956/3956), đóng #42/#54, sổ 38/157/3 | đã chốt | 4713 |
| VD-347 | Mở Sóng 32 (ST-343a/b/c/d) — A0, 2026-11-28 | đã chốt | 4723 |
| VD-348 | Chốt Sóng 32 (ST-343a/b/c/d DONE, HEAD 7336ecdc, gate 3956/3956), đóng #52/#64, sổ 36/159/3 | đã chốt | 4734 |
| VD-349 | Mở Sóng 33 (ST-344a/b/c/d) — A0, 2026-11-28 | đã chốt | 4744 |
| VD-350 | Chốt Sóng 33 (ST-344a/b/c/d DONE, HEAD 39392ccb, gate 3956/3956), KHÔNG đóng nợ — 2 gap thật #25/#65, sổ 36/159/3 | đã chốt | 4755 |
| VD-351 | Mở Sóng 34 (ST-345a/b/c/d) — FIX gap header cap #25 + LSP receiver #65 — A0, 2026-11-28 | đã chốt | 4765 |
| VD-352 | Chốt Sóng 34 (ST-345a/b/c/d DONE, HEAD d48abafc, gate 3963/3963), 2 FIX thật #25 header cap + #65 LSP receiver, sổ 34/161/3 | đã chốt | 4776 |
| VD-353 | Mở Sóng 35 (ST-346a/b/c/d) — A0, 2026-11-28 | đã chốt | 4786 |
| VD-354 | Chốt Sóng 35 (ST-346a/b/c/d DONE, HEAD fbe9f907, gate 3965/3965), đóng #85/#87, sổ 32/163/3, đính chính gate 3965 | đã chốt | 4797 |
| VD-355 | Mở Sóng 36 (ST-347a/b/c/d) — A0, 2026-11-28 | đã chốt | 4807 |
| VD-356 | Chốt Sóng 36 (ST-347a/b/c/d DONE, HEAD 8d0701a5, gate 3965/3965), đóng #80/#74 (#74 caveat), sổ 30/165/3 | đã chốt | 4818 |
| VD-357 | Mở Sóng 37 (ST-348a/b/c/d) — A0, 2026-11-28 | đã chốt | 4828 |
| VD-358 | Chốt Sóng 37 (ST-348a/b/c/d DONE, HEAD c7e66a9f, gate 3965/3965), đóng #93/#75, sổ 28/167/3 | đã chốt | 4839 |
| VD-359 | Mở Sóng 38 (ST-349a/b/c/d) — A0, 2026-11-28 | đã chốt | 4849 |
| VD-360 | Chốt Sóng 38 (ST-349a/b/c/d DONE, HEAD ac253fa1, gate 3965/3965), đóng #67/#82 kèm caveat, sổ 26/169/3 | đã chốt | 4860 |
| VD-361 | Mở Sóng 39 (ST-350a/b/c/d) — A0, 2026-11-28 | đã chốt | 4870 |
| VD-362 | Chốt Sóng 39 (ST-350a/b/c/d DONE, HEAD 108b2848, gate 3965/3965), đóng #37/#69 kèm caveat, sổ 24/171/3 | đã chốt | 4881 |
| VD-363 | Mở Sóng 40 (ST-351a/b/c/d) — A0, 2026-11-28 | đã chốt | 4891 |
| VD-364 | Chốt Sóng 40 (ST-351a/b/c/d DONE, HEAD 6026c99a, gate 3965/3965), đóng #94/#97 kèm caveat, sổ 22/173/3 | đã chốt | 4902 |
| VD-365 | Mở Sóng 41 (ST-352a/b/c/d) — A0, 2026-11-28 | đã chốt | 4912 |
| VD-366 | Chốt Sóng 41 (ST-352a/b/c/d DONE, HEAD c2e62b26, gate 3965/3965), đóng #103/#105/#106 kèm caveat, sổ 19/176/3 | đã chốt | 4923 |
| VD-367 | Mở Sóng 42 (ST-353a/b/c/d) — A0, 2026-11-28 | đã chốt | 4933 |
| VD-368 | Chốt Sóng 42 (ST-353a/b/c/d DONE, HEAD 7dc282d3, gate 3965/3965), đóng #107, #99 GIỮ MỞ (VM≠interp), sổ 18/177/3 | đã chốt | 4944 |
| VD-369 | Mở Sóng 43 (ST-354a/b/c/d) — A0, 2026-11-28 | đã chốt | 4954 |
| VD-370 | Chốt Sóng 43 (ST-354a/b/c/d DONE, HEAD 87fda4e7, gate 3965/3965), đóng #117, #66 GIỮ MỞ (gap LSP 68x), sổ 17/178/3 | đã chốt | 4965 |
| VD-371 | Mở Sóng 44 (ST-355a/b/c/d) — A0, 2026-11-28 | đã chốt | 4975 |
| VD-372 | Chốt Sóng 44 (ST-355a/b/c/d DONE, HEAD f9e277e3, gate 3965/3965), đóng #55/#81 kèm caveat, sổ 15/180/3 | đã chốt | 4986 |
| VD-373 | Mở Sóng 45 (ST-356a/b/c/d) — A0, 2026-11-28 | đã chốt | 4996 |
| VD-374 | Chốt Sóng 45 (ST-356a/b/c/d DONE, HEAD e67943e1, gate 3965/3965), đóng #91/#95, #57 GIỮ MỞ, 2 link rustdoc thật, sổ 13/182/3 | đã chốt | 5007 |
| VD-375 | Mở Sóng 46 (ST-357a/b/c/d) — A0, 2026-11-28 | đã chốt | 5017 |
| VD-376 | Chốt Sóng 46 (ST-357a/b/c/d DONE, HEAD 3334304f, gate 3965/3965), đóng #100/#102, #23 GIỮ MỞ, sổ 11/184/3 | đã chốt | 5028 |
| VD-377 | Mở Sóng 47 (ST-358a/b/c/d) — A0, 2026-11-28 | đã chốt | 5038 |
| VD-378 | Chốt Sóng 47 (ST-358a/b/c/d DONE, HEAD 5e93be79, gate 3965/3965), đóng #101/#77 kèm caveat, sổ 9/186/3 | đã chốt | 5049 |
| VD-379 | Mở Sóng 48 (ST-359a/b/c/d) — A0, 2026-11-28 | đã chốt | 5059 |
| VD-380 | Chốt Sóng 48 (ST-359a/b/c/d DONE, HEAD f585c8e1, gate 3965/3965), đóng #154, #9 GIỮ MỞ, sổ 8/187/3 | đã chốt | 5070 |
| VD-381 | Mở Sóng 49 (ST-360a/b/c/d) — A0, 2026-11-28 | đã chốt | 5080 |
| VD-382 | Chốt Sóng 49 (ST-360a/b/c/d DONE, HEAD 2926050c, gate 3965/3965), không đóng nợ, sổ 8/187/3 | đã chốt | 5091 |
| VD-383 | Mở Sóng 50 (ST-361a/b/c/d) — A0, 2026-11-29 | đã chốt | 5101 |
| VD-384 | Chốt Sóng 50 (ST-361a/b/c/d DONE, HEAD 77ae5791, gate 3965/3965), không đóng nợ, sổ 8/187/3 | đã chốt | 5112 |
| VD-385 | Mở Sóng 51 (ST-362a/b/c/d) — A0, 2026-11-29 | đã chốt | 5122 |
| VD-386 | Chốt Sóng 51 (ST-362a/b/c/d DONE, HEAD 8ef64287, gate 3965/3965), không đóng nợ, sổ 8/187/3 | đã chốt | 5133 |
| VD-387 | Mở Sóng 52 (ST-363a/b/c/d) — A0, 2026-11-29 | đã chốt | 5143 |
| VD-388 | Chốt Sóng 52 (ST-363a/b/c/d DONE, HEAD b6e4a71c, gate 3965/3965), không đóng nợ, sổ 8/187/3 | đã chốt | 5154 |
| VD-389 | Mở Sóng 53 (ST-364a/b/c/d) — TÀI TRỢ FIX THẬT #66 cache LSP, A0 2026-11-29 | đã chốt | 5164 |
| VD-390 | Chốt Sóng 53 (ST-364a/b/c/d DONE, HEAD 6450bb33, gate 3969/3969), đóng #66 FIX THẬT cache ThanhVien (55.73x->1.28x), sổ 7/188/3 | đã chốt | 5175 |
| VD-391 | Mở Sóng 54 (ST-365a/b/c/d) — A0, 2026-11-29 | đã chốt | 5186 |
| VD-392 | Chốt Sóng 54 (ST-365a/b/c/d DONE, HEAD 555ec528, gate 3971/3971), đóng #9 FIX THẬT get_or/remove Var(1) + diff lech=0, sổ 6/189/3 | đã chốt | 5197 |
| VD-393 | Mở Sóng 55 (ST-366a/b/c/d) — A0, 2026-11-29 | đã chốt | 5208 |
| VD-394 | Chốt Sóng 55 (ST-366a/b/c/d DONE, HEAD f32daa0e, gate 3971/3971), không đóng nợ (#23 HOLD, #99 handled), sổ 6/189/3 | đã chốt | 5219 |
| VD-395 | Mở Sóng 56 (ST-367a/b/c/d) — A0, 2026-11-29 | đã chốt | 5229 |
| VD-396 | Refine Sóng 56 — tài trợ FIX THẬT #99 (VBC1 Span file), A0 2026-11-29 | đã chốt | 5240 |
| VD-397 | Chốt Sóng 56 (ST-367a/b/c/d DONE, HEAD 45f91b5f, gate 3973/3973), đóng #99 FIX THẬT bytecode Span file_id + diff lech=0, sổ 5/190/3 | đã chốt | 5251 |
| VD-398 | Mở Sóng 57 (ST-368a/b/c/d) — A0, 2026-11-29 | đã chốt | 5262 |
| VD-399 | Chốt Sóng 57 (ST-368a/b/c/d DONE, HEAD 81709444, gate 3973/3973), đóng #57/#23 kèm caveat đo được, sổ 3/192/3 | đã chốt | 5273 |
| VD-400 | Mở Sóng 58 (ST-369a/b/c/d) — A0, 2026-11-29 | đã chốt | 5285 |
| VD-401 | Chốt Sóng 58 (ST-369a/b/c/d DONE, HEAD d0ddc11e, gate 3973/3973), đóng #186 stale, A0 defer #31, sổ 2/193/3 | đã chốt | 5296 |
| VD-402 | Mở Sóng 59 (ST-370a/b/c/d) — A0, 2026-11-29 | đã chốt | 5307 |
| VD-403 | Chốt Sóng 59 (ST-370a/b/c/d DONE, HEAD d07b1b63, gate 3973/3973), đóng #31/#150 — sổ chính 0 nợ mở (0/195/3) | đã chốt | 5318 |
| VD-404 | Mở Sóng 60 (ST-371a/b/c/d) — A0, 2026-11-29 | đã chốt | 5330 |
| VD-405 | Chốt Sóng 60 (ST-371a/b/c/d DONE, HEAD 5497929a, gate 3973/3973), audit VS3 không đóng, cổng định kỳ xanh, sổ 0/195/16 | đã chốt | 5341 |
| VD-406 | Mở Sóng 61 (ST-372a/b/c/d) — A0, 2026-11-29 | đã chốt | 5352 |
| VD-407 | Chốt Sóng 61 (ST-372a/b/c/d DONE, HEAD 7442d9ce, gate 3973/3973), #113 HOLD + audit VS3, không đóng, sổ 0/195/16 | đã chốt | 5363 |
| VD-408 | Mở Sóng 62 (ST-373a/b/c/d) — A0, 2026-11-29 | đã chốt | 5374 |
| VD-409 | Chốt Sóng 62 (ST-373a/b/c/d DONE, HEAD cf45daf6, gate 3973/3973), #115 HOLD + repro #33/#43, không đóng, sổ 0/195/16 | đã chốt | 5385 |
| VD-410 | Mở Sóng 63 (ST-374a/b/c/d) — A0, 2026-11-29 | đã chốt | 5396 |
| VD-411 | Chốt Sóng 63 (ST-374a/b/c/d DONE, HEAD 6d44c165, gate 3973/3973), 2 FIX THẬT (race vrepfx.out + link rustdoc), sổ 0/195/16 | đã chốt | 5407 |
| VD-412 | Mở Sóng 64 (ST-375a/b/c/d) — A0, 2026-11-29 | đã chốt | 5420 |
| VD-413 | Chốt Sóng 64 (ST-375a/b/c/d DONE, HEAD c7d2f023, gate 3973/3973), 2 FIX THẬT script cổng + cổng định kỳ xanh, sổ 0/195/16 | đã chốt | 5431 |
| VD-414 | Mở Sóng 65 (ST-376a/b/c/d) — A0, 2026-11-29 | đã chốt | 5444 |
| VD-415 | Chốt Sóng 65 (ST-376a/b/c/d DONE, HEAD 4fc9118d, gate 3973/3973), #12 HOLD + audit #30-82, sổ 0/195/16 | đã chốt | 5455 |
| VD-416 | Mở Sóng 66 (ST-377a/b/c/d) — A0, 2026-11-29 | đã chốt | 5466 |
| VD-417 | Chốt Sóng 66 (ST-377a/b/c/d DONE, HEAD e343e1fa, gate 3973/3973), #119 HOLD + audit #114, sổ 0/195/16 | đã chốt | 5477 |
| VD-418 | Mở Sóng 67 (ST-378a/b/c/d) — A0, 2026-11-29 | đã chốt | 5489 |
| VD-419 | Điều chỉnh kế hoạch hậu-0-nợ-mở: ngưng VS3-HOLD/HEAD-chase, mở lộ trình Sóng 68–70 & tiêu chí thoát VD-289 — A0, 2026-11-29 | đã chốt | 5500 |
| VD-420 | Chốt Sóng 67 (ST-378a/b/c/d DONE, merge cuối abc26990, gate 3973/3973), #109 HOLD + audit #71/#83 + FIX 7 fence docs, sổ 0/195/16 | đã chốt | 5532 |
| VD-421 | Mở Sóng 68 (ST-379a/b/c/d) — 3/4 luồng mã thật theo VD-419 — A0, 2026-11-29 | đã chốt | 5541 |
| VD-422 | Chốt Sóng 68 (ST-379a/b/c/d DONE, HEAD 5f68223d, gate fresh 3974/3974), FIX automation + VM + HOLD measured, sổ 0/195/16 | đã chốt | 5552 |
| VD-423 | Chốt Sóng 69 (ST-380a/b/c/d DONE, HEAD 2a95c326, gate fresh 3989/3989), 3 FIX thật + R40, 4/4 luồng mã, sổ 0/195/16 | đã chốt | 5564 |
| VD-424 | Mở Sóng 70 (ST-381a/b/c/d) — Pre-Freeze & tiêu chí thoát VD-289 — A0, 2026-11-29 | đã chốt | 5576 |
| VD-425 | Chốt Sóng 70 (ST-381a/b/c/d DONE, HEAD 79b8fdfb, gate 3989/3989), No-Go tam 2/4 + phát hiện lỗi rustdoc 3-OS thật, sổ 0/195/16 | đã chốt | 5587 |
| VD-426 | Mở Sóng 71 (ST-382a/b/c/d) — FIX lỗi rustdoc 3-OS thật — A0, 2026-11-29 | đã chốt | 5597 |
| VD-427 | Chốt Sóng 71 (ST-382a/b/c/d DONE, HEAD e72a9432, gate 3989/3989), FIX lỗi rustdoc 3-OS thật, No-Go 2/4, sổ 0/195/16 | đã chốt | 5608 |
| VD-428 | Mở Sóng 72 (ST-383a/b/c/d) — hoàn tất 2 tiêu chí thoát VD-289 — A0, 2026-11-29 | đã chốt | 5618 |
| VD-429 | Chốt Sóng 72 (ST-383a/b/c/d DONE, HEAD 1e77db0c, gate 3989/3989), No-Go 2/4 với bằng chứng tươi, full gate 3-OS đỏ do harness, bench không hồi quy, sổ 0/195/16 | đã chốt | 5629 |
| VD-430 | Mở Sóng 73 (ST-384a/b/c/d) — FIX 2 lỗi harness đa nền thật — A0, 2026-11-29 | đã chốt | 5639 |
| VD-431 | Chốt Sóng 73 (ST-384a/b/c/d DONE, HEAD f354867f, gate 3989/3989), 2 FIX thật đa nền (mps cap + psvn realpath), 4/4 tiêu chí VD-289 đạt, sổ 0/195/16 | đã chốt | 5650 |
| VD-432 | Mở Sóng 74 (ST-385a/b/c/d) — hồ sơ Go trình A0/người dùng — A0, 2026-11-29 | đã chốt | 5661 |
| VD-433 | Chốt Sóng 74 (ST-385a/b/c/d DONE, HEAD 5c0b9414, docs-only), hồ sơ Go hoàn tất — CHỜ A0/người dùng quyết, KHÔNG tự tag | đã chốt | 5671 |
| VD-434 | Ký phiếu Go Q1–Q6 (ST-385c), đồng bộ CHANGELOG/SPEC §12, chốt & tag annotated v0.6.0, lộ trình v1.0.0-rc1 → v1.0.0 GA — A0, 2026-11-30 | đã chốt | 5680 |
| VD-435 | Mở Sóng 75 (ST-386a/b/c/d — chuẩn bị & gia cố v1.0.0-rc1: version/cache bump, fuzz Span.file_id + diff, README/CHEAT-SHEET/vscode, docs/COMPATIBILITY-v1.md) — A0, 2026-11-30 | đã chốt | 5700 |
| VD-436 | Chốt Sóng 75 (ST-386a/b/c/d DONE, merge cuối f198e6e7, gate 3997), bump 1.0.0-rc1 + fuzz Span.file_id, sổ 0/195/16 | đã chốt | 5727 |
| VD-437 | Mở Sóng 76 (ST-387a/b/c/d) — RC1 verification & R41 — A0, 2026-11-30 | đã chốt | 5737 |
| VD-438 | Chốt Sóng 76 (ST-387a/b/c/d DONE, HEAD 3d9712b0, gate 3997), 3-OS + smoke + R41, DỪNG trước tag rc1 — A0, 2026-11-30 | đã chốt | 5748 |
| VD-439 | Ký chốt Q1–Q7 (tag-v100-rc1.md), cắt & đẩy tag annotated v1.0.0-rc1, đóng ST-309 (BLOCKED → DONE), kích hoạt feature-freeze 1.x — A0, 2026-11-30 | đã chốt | 5760 |
| VD-440 | Mở Sóng 77 (ST-388a/b/c/d — vá flake Windows 10053, bin/vis-release .exe+SHA256SUMS, dogfooding E2E, docs/MIGRATION-v06-to-v1.md) & khung Sóng 78 v1.0.0 GA — A0, 2026-11-30 | đã chốt | 5781 |
| VD-441 | Chốt Sóng 77 (ST-388a/b/c/d DONE, HEAD bb6981a3, gate 4002), FIX flake 10053 + packaging + dogfooding + docs GA, sổ 0/195/16 | đã chốt | 5813 |
| VD-442 | Mở Sóng 78 (ST-389a/b/c/d) — v1.0.0 GA Pre-Freeze — A0, 2026-11-30 | đã chốt | 5824 |
| VD-443 | Chốt Sóng 78 (ST-389a/b/c/d DONE, HEAD 0680830e, gate 4002), bump v1.0.0 + R42, 2 caveat (psvn release / bench +1.5%), DỪNG trước tag GA | đã chốt | 5834 |
| VD-444 | Phán quyết NO-GO tạm v1.0.0 GA (Q1–Q6 Sóng 78), ban hành Luật 2 Pha Pre-Freeze & mở Sóng 79 (ST-390a..d: fix MINGW run.sh, csv-join-smoke, Pre-Freeze 3-OS trên 1.0.0 thật, R43) — A0, 2026-12-01 | đã chốt | 5846 |
| VD-445 | Chốt Sóng 79 (ST-390a/b/c/d DONE, HEAD c3ec1cb1, gate 4002), 2 Pha tuân thủ + R43, DỪNG trước tag GA | đã chốt | 5883 |
| VD-446 | Ký GO Q1–Q6 Sóng 79 (tag-v100.md), cắt & đẩy tag annotated v1.0.0 GA (3-OS lượt 1 xanh trên H_code 1.0.0, R43 41/660) — A0, 2026-12-01 | đã chốt | 5894 |
| VD-447 | Mở Track v1.1.0 (SemVer 1.x additive-only, ADR-gated), duyệt ADR-001 (#31 vis.lock parent-walk) & mở Sóng 80 (ST-391a..d) — A0, 2026-12-01 | đã chốt | 5913 |
| VD-448 | Chốt Sóng 80 (ST-391a/b/c/d DONE, HEAD 8ce5213a, gate 4002), 1.1.0-dev + #31 parent-walk + ADR-002/003, DỪNG chờ A0 duyệt ADR | đã chốt | 5948 |
| VD-449 | Duyệt ADR-002/003 (hiệu đính seam cmd --help & schema GoiKhoa.deps), ban hành kế hoạch dài hạn v1.1–v2.0 (docs/ROADMAP-LONG-TERM.md), mở Sóng 81 (ST-392a..d) & hành lang tự trị Sóng 82–83 tới Pre-Freeze v1.1.0 — A0, 2026-12-01 | đã chốt | 5960 |
| VD-450 | Nghiệm thu Sóng 81 (bfcde4b1/4f4e626a), tháo HOLD ADR-002 sang Bước 2 (cherry-pick + fast.rs + OutcomeBoard), vá 3 điểm ST-392b, xoá st392b-fast/st392c-help, mở Sóng 82 (ST-393a..c + ST-392d) → Sóng 83 Pre-Freeze v1.1.0 — A0, 2026-12-01 | đã chốt | 5987 |
| VD-451 | Kiểm toán Sóng 82 (8da0edf9): duyệt sạch ST-393b, bác viết lại ADR-004/005 (sai hiện trạng mã), mở Sóng 82b (ST-393d..g chạy ngay trên ps khi mps bận) khép 4 khoảng hở trước Pre-Freeze v1.1.0 Sóng 83 — A0, 2026-12-01 | đã chốt | 6025 |
| VD-452 | Kiểm toán logic toàn diện Sóng 81–82b (894864c2), A0 chốt SPEC/SO-NO & biên soạn ACCEPTED ADR-004/005 (cho v1.2.0 sau tag v1.1.0), dời nối engine ADR-002 sang v1.2.0 & mở Sóng 83 (ST-394a..d) Pre-Freeze 2 Pha v1.1.0 — A0, 2026-12-01 | đã chốt | 6058 |
| VD-453 | Kiểm toán 17181b74 (ST-394a bán phần), yêu cầu vá lỗi hồi quy pool.rs (Sequential W=1 + clone thừa + 2 board tests), uỷ quyền rõ trọn Pha 1 v1.1.0 (ST-394a+b) cho Builder & ban hành luật commit tiếng Việt có dấu — A0, 2026-12-01 | đã chốt | 6088 |
| VD-454 | Kiểm toán Sóng 83 Pha 1 (3ab21151..9d283515), A0 trực tiếp hoàn tất ST-394b (bab7c912) & yêu cầu khép 2 điểm nhỏ cuối ST-394a (vis-host-wasm/Cargo.lock + fast_boards_parallel_w4) trước Pha 2 — A0, 2026-12-01 | đã chốt | 6112 |
| VD-455 | Nghiệm thu chốt Sóng 83 Pha 1 (ST-394a+b DONE 2/2), đóng băng H_code 1.1.0 = 9feb4d82 & mở đèn xanh Pha 2 (ST-394c+d) khi mps rảnh — A0, 2026-12-01 | đã chốt | 6133 |
| VD-456 | Cập nhật H_code 1.1.0 = f42c6c08 (đóng băng tuyệt đối) & ban hành hướng dẫn từng bước Sóng 83 Pha 2 (Đợt 2A ps+psvn chạy ngay / Đợt 2B mps+R44) — A0, 2026-12-01 | đã chốt | 6152 |
| VD-457 | Ghi nhận Đợt 2A ST-394c PASS 9/9 (ps+psvn), giữ main đóng băng cho v1.1.0 & mở Sóng 84 (ST-395a..c: ADR-005 + #127 Landlock V5) trên nhánh cách ly track/v1.2 — A0, 2026-12-01 | đã chốt | 6165 |
| VD-458 | Kiểm toán từng dòng Sóng 84 (5 lỗi thật ⇒ ST-395d), ký ACCEPTED ADR-006 (#114/#118 cục bộ) & mở Sóng 85 (ST-396a..c) trên nhánh cách ly track/v1.2 (giữ main đóng băng 176926ba) — A0, 2026-12-01 | đã chốt | 6180 |
| VD-459 | Nghiệm thu chốt Sóng 84 (ST-395a..d DONE 4/4) & Sóng 85 (ST-396a..c DONE 3/3), mở Sóng 86 (ST-397a..c: ADR-004 #83 gzip + async keep-alive + pool.rs <= 700) trên track/v1.2 — A0, 2026-12-01 | đã chốt | 6197 |
| VD-460 | Kiểm toán từng dòng Sóng 86 (ST-397a/c DONE, bắt 4 lỗi nghiêm trọng ST-397b ⇒ ST-397d) & mở ST-398a E2E liên chuỗi v1.2.0 trên track/v1.2 — A0, 2026-12-01 | đã chốt | 6211 |
| VD-461 | Nghiệm thu chốt 100% Track v1.2.0 (ST-397b/d + ST-398a/b DONE), đồng bộ SPEC.md & SO-NO.md (202/9), ký ACCEPTED ADR-007 & mở Sóng 89 (ST-399a..c) trên track/v1.3 — A0, 2026-12-01 | đã chốt | 6229 |
| VD-462 | Kiểm toán từng dòng Sóng 89 (4 lỗi L1..L4 ⇒ ST-399d), ký ACCEPTED ADR-008 (đích danh +9 hàm std.* 167→176: std.time UTC + std.crypto) & mở Sóng 90 (ST-400a..c) trên track/v1.3 — A0, 2026-12-01 | đã chốt | 6251 |
| VD-463 | Kiểm toán ST-399d + Sóng 90 (mã sạch, ps đầy đĩa chặn gate/psvn ⇒ gỡ chặn + ST-400d), ký ACCEPTED ADR-009 (vis fmt --normalize-space & vis doc) & mở Sóng 91 (ST-401a..c) trên track/v1.3 — A0, 2026-12-01 | đã chốt | 6268 |
| VD-464 | Nghiệm thu chốt Sóng 89-90 DONE (8/8) + ST-401a/c DONE, ký ACCEPTED ADR-010 & mở hành lang tự trị dài hạn khép trọn Track v1.3.0 (ST-401d + Sóng 92 ST-402a..d) trên track/v1.3 — A0, 2026-12-01 | đã chốt | 6283 |
| VD-465 | Nghiệm thu chốt 100% Track v1.3.0 (ST-401b/d + Sóng 92 DONE), đồng bộ SPEC.md & đóng băng track/v1.3; ký ACCEPTED ADR-011 (visup) & mở Sóng 94 (ST-403a..c) trên track/v1.4 — A0 + Người dùng, 2026-12-01 | đã chốt | 6299 |
| VD-466 | Kiểm toán Sóng 94 Pha 1 visup (ST-403a..c DONE + 6 điểm gia cố ST-403d), chốt kiến trúc feature net-sig & mở Hành lang Tự trị Sóng 95 Pha 2 (ST-404a..c) trên track/v1.4 — A0, 2026-12-01 | đã chốt | 6312 |
| VD-467 | Kiểm toán bảo mật Sóng 95 (ST-403d DONE, bắt 7 lỗi S1..S7 ⇒ ST-404d) & mở Hành lang Tự trị Sóng 96 Pha 3 (ST-405a..c) khép trọn Track v1.4.0 trên track/v1.4 — A0, 2026-12-01 | đã chốt | 6327 |
| VD-468 | Nghiệm thu chốt 100% Track v1.4.0 (visup: ST-404a..d + ST-405a..c DONE), đồng bộ SPEC.md & đóng băng track/v1.4 — khép trọn toàn bộ lộ trình tính năng dòng 1.x — A0, 2026-12-01 | đã chốt | 6342 |
| VD-469 | Mở Sóng 97 Đánh bóng & Hoàn thiện Thực chiến Track v1.4.0 (ST-406a..c: tải mạng install.sh/ps1, triệt ETXTBSY + test HTTPS TLS rustls, show/list --json & test PowerShell thật trên psvn) trên track/v1.4 — A0 + Người dùng, 2026-12-01 | đã chốt | 6357 |
| VD-470 | Nghiệm thu Sóng 97 Đánh bóng Thực chiến v1.4.0 (ST-406a..c DONE: tải mạng SHA-256, triệt ETXTBSY 10/10+6/6+3/3, VISUP_CA_CERT/TLS rustls, show/list --json, install.ps1 thật trên psvn), đồng bộ SPEC.md & tái đóng băng track/v1.4 — A0, 2026-12-01 | đã chốt | 6366 |
| VD-471 | Chốt phát hành v1.1.0–v1.4.0 theo uỷ quyền người dùng khi A0 vắng mặt (tag annotated v1.1.0-v1.4.0, FF main 176926ba..517b2fde, ST-394c/d DONE, minh bạch governance) — Agent 2 thay A0 theo uỷ quyền người dùng, 2026-12-03 | đã chốt | 6378 |
| VD-472 | Hậu kiểm VD-471 (phát hiện 4 khoảng hở F1..F4: Cargo/vscode/cache còn 1.1.0, D1 install.sh/ps1, CHANGELOG/README, dọn 3 nhánh track/v1.*), mở Sóng 98 (ST-407a..d) bản vá đồng bộ v1.4.1 trên main & khung tiền thiết kế v2.0.0 (VS4, ADR-012..014) — A0, 2026-12-06 | đã chốt | 6389 |
| VD-473 | Kiểm toán Sóng 98 (ST-407a..d DONE, A0 hiệu đính trực tiếp 3 tệp docs ST-407c sai SPEC/QUEUE), phán quyết NO-GO tạm Q4 do psvn đầy đĩa C: 100% & mps bận, mở ST-407e (dọn đĩa psvn + chạy psvn/mps trên H_code 1.4.1) trước tag v1.4.1 — A0, 2026-12-06 | đã chốt | 6405 |
| VD-474 | Chốt ST-407e DONE, chẩn đoán căn nguyên flake timing http148 trên Windows (CreateProcess overhead, 0 lỗi mã), ký GO có phạm vi Q1–Q6 (2 caveat minh bạch psvn http148 & mps bận thừa kế v1.4.0) & cắt tag annotated v1.4.1 khép trọn dòng 1.x — A0, 2026-12-06 | đã chốt | 6421 |
| VD-475 | Uỷ quyền toàn phần, A0 trực tiếp biên soạn & ký ACCEPTED ADR-012/013/014 (VS4 / v2.0.0) và mở Hành lang Tự trị Sóng 99 (ST-408a..c trên main: sửa http148 + xuất bản GitHub Release v1.4.1) → Sóng 100 (ST-409a..d trên track/v2.0: 2.0.0-alpha.1 Pha 1) — A0, 2026-12-06 | đã chốt | 6436 |
| VD-476 | Nghiệm thu Sóng 99 DONE 100% (GitHub Release v1.4.1 sống + E2E ps/psvn), kiểm toán Sóng 100 trên track/v2.0 (ST-409a/c DONE, duyệt BUILTIN_VALUE_NAMES=14), chẩn đoán tận dòng mã 3 điểm tắc (#143 expr.rs, #33 strict-caps/vistest, chan(0) hir_can_frame) & mở Sóng 100B (ST-409e, ST-409f) — A0, 2026-12-06 | đã chốt | 6456 |
| VD-477 | Nghiệm thu Sóng 100B DONE 100% (ST-409e/f trên track/v2.0, đóng 8/9 nợ chuyển VS3), hiệu đính ADR-014 (#155 đã đóng ST-301, VBC1 v3) & mở Sóng 101 trên track/v2.0 (ST-410a MVS + vis pkg lock + manifest_hash, ST-410b Error.span: Span?, ST-410c set[T] + Value::Set 32B + VBC1 v3) — A0, 2026-12-07 | đã chốt | 6476 |
| VD-478 | Kiểm toán Sóng 101 (ST-410a..c trên track/v2.0 @ 57dfcf1f): phát hiện panic thật co_so.rs:558 trên .vish (left: 5, right: 2 — nguyên nhân sập doc-examples) + 4 khe hở Type::Set & mở lát vá ST-410d khép trọn 7/7 cổng trước Sóng 102 — A0, 2026-12-07 | đã chốt | 6491 |
| VD-479 | Nghiệm thu Sóng 101 DONE 100% (ST-410d 48964c45 trên track/v2.0, doc-examples xanh & khép 4 khe hở Type::Set) & mở Sóng 102 (ST-411a..c: ADR-012 Pha 2–3 SendValue/SharedChan, M:N Work-Stealing + VIS_WORKERS + KPI >= 1.6x, CycleTracker 0 unsafe khép mục nợ chuyển VS3 cuối cùng #12) — A0, 2026-12-07 | đã chốt | 6505 |
| VD-480 | Kiểm toán Sóng 102 (ST-411a..c trên track/v2.0 @ c3947775): bắt 3 lỗi P0 (gc.rs unsound/panic Bẫy 4, run_cmd.rs:276 VIS_WORKERS vượt --max-budget, steal.rs:125-135 ABBA deadlock & chưa nối WorkerPool) + 1 P1 + thiếu Cổng 7 psvn & mở lát vá chốt ST-411d — A0, 2026-12-07 | đã chốt | 6516 |
| VD-481 | Nghiệm thu ST-411d (402af71c trên track/v2.0, 7/7 cổng xanh gồm psvn & KPI 6,60x qua StealPool thật), bắt 1 khe hở 15 dòng Value::Fn/Value::Enum ở gc.rs:216 & mở Hành lang Liên hoàn ST-411e (khép 100% #12 = 9/9 VS3) + Sóng 103 (ST-412a..d tiền v2.0.0-beta.1) — A0, 2026-12-07 | đã chốt | 6535 |
| VD-482 | Nghiệm thu ST-411e (cc8bd956 trên track/v2.0), chính thức chốt Sóng 102 DONE 100% (9/9 mục nợ chuyển VS3 đóng sạch: #109a/#116/#113/#143/#33/#115/#71/#72/#12) & tách Sóng 103 thành 2 chặng Sóng 103A (ST-412a..b) → Sóng 103B (ST-412c..d) tiền v2.0.0-beta.1 — A0, 2026-12-07 | đã chốt | 6549 |
| VD-483 | Kiểm toán Sóng 103A (ST-412a f0f86d49 & ST-412b f90a30b9 trên track/v2.0): duyệt BUILTIN_VALUE_NAMES=15 & ABI v2, bắt 3 lỗi P0 + 3 P1 ở stream[T] (frame/proc_expr, for treo/OOM, GC StreamSrc::items, 6 khe Type::Stream, take(0), thiếu E2E) & thứ tự Windows registry_http.rs, mở ST-412e trước Sóng 103B — A0, 2026-12-07 | đã chốt | 6562 |
| VD-484 | Nghiệm thu ST-412e (21b007b2 trên track/v2.0), chính thức chốt Sóng 103A DONE 100% (#118 Ed25519+SumDB, VIS_PLUGIN_ABI_V2=2, stream[T] lười 3 đường + GC sound) & mở Sóng 103B (ST-412c dyn Trait + ST-412d vis migrate + MIGRATION-v1-to-v2.md + trọn 7/7 cổng gồm psvn) tiền v2.0.0-beta.1 — A0, 2026-12-07 | đã chốt | 6578 |
| VD-485 | Kiểm toán Sóng 103B (ST-412c a49963dd & ST-412d f3b537f1 trên track/v2.0, 6/7 cổng ps xanh): bắt 2 P0 (migrate.rs:230-242 hỏng tệp lệch offset + fallback [deps]; gc.rs quên Value::Dyn ở visit_edges) + 2 P1 + thiếu Cổng 7 psvn (/c/Users/ps/viscript-moi qua bin/vis-remote psvn), mở lát chốt ST-412f trước cắt v2.0.0-beta.1 — A0, 2026-12-07 | đã chốt | 6589 |
| VD-486 | Nghiệm thu ST-412f (76977d32 trên track/v2.0, 7/7 cổng xanh gồm psvn Windows EXIT 0, DIRTY=0, C: 65G), chính thức chốt Sóng 103 DONE 100% (trọn bộ ADR-012/013/014 + 9/9 VS3) & mở Sóng 104 (ST-413a..b) đóng băng & xuất bản pre-release v2.0.0-beta.1 — A0, 2026-12-08 | đã chốt | 6601 |
| VD-487 | Nghiệm thu ST-413a (c7739c0d trên track/v2.0, 7/7 cổng xanh gồm psvn Windows lượt 1 EXIT 0), A0 hiệu đính CHANGELOG.md ([ST-00] 061f37a9, 0 byte mã đổi), ký GO & cắt tag annotated v2.0.0-beta.1 trên origin/track/v2.0, phát lệnh ST-413b xuất bản GitHub Pre-Release — A0, 2026-12-08 | đã chốt | 6611 |
| VD-488 | Nghiệm thu ST-413b (4bfd27df) & chốt Sóng 104 DONE 100% (GitHub Pre-Release v2.0.0-beta.1 sống đủ 9 asset Linux/Windows, E2E ps/psvn PASS, v1.4.1 giữ Latest, A0 hiệu đính ghi chú Release sống) & mở Sóng 105 (ST-414a..c: LSP/VSCode v2.0, E2E liên chuỗi, COMPATIBILITY-v2/SPEC/SO-NO & 8/8 cổng gia cố tiền v2.0.0 GA) — A0, 2026-12-08 | đã chốt | 6625 |
| VD-489 | Kiểm toán Sóng 105 (ST-414a..c @ fdbad616 trên track/v2.0, 8/8 cổng xanh, fuzz 15,3M): bắt 1 P0 deadlock interp+VIS_WORKERS=4+SharedChan (INTERP_EXIT=124 vì exec.pending chưa flush trước method_shared) + 2 P1 (assert LSP & sai sự thật COMPATIBILITY-v2/SPEC) + race mau.wasm Windows, mở lát chốt ST-414d tiền v2.0.0 GA — A0, 2026-12-08 | đã chốt | 6636 |
| VD-490 | Nghiệm thu ST-414d (eae6dc17 trên track/v2.0, dứt P0 deadlock INTERP_FIXED_OK, vis-lsp 184/184, v20_e2e 5/5, clippy 0 warning), chốt Sóng 105 DONE 100% & mở Sóng 106 (ST-415a..b) Đóng băng & Phát hành Chính thức v2.0.0 GA (tạo release/v1.4, ghép main, tag v2.0.0, Release Latest, báo cáo R45) — A0, 2026-12-08 | đã chốt | 6648 |
| VD-491 | Nghiệm thu ST-415a (266553ae, 8/8 cổng Pre-Freeze GA gồm psvn lượt 1 EXIT 0), tạo nhánh bảo trì release/v1.4, ghép sạch 0 xung đột track/v2.0 lên main, ký GO 100% GA & cắt tag annotated v2.0.0, phát lệnh ST-415b xuất bản GitHub Release v2.0.0 Latest & báo cáo R45 — A0, 2026-12-08 | đã chốt | 6663 |
| VD-492 | Nghiệm thu ST-415b (0c44e18f) & chốt Sóng 106 + Toàn bộ Chu kỳ ViScript v2.0.0 GA DONE 100% (GitHub Release v2.0.0 Latest sống đủ 9 asset, E2E ps/psvn PASS, báo cáo R45 43/759, 0 nợ mở / 0 VS3, dọn sạch track/v2.0 giữ release/v1.4 & plan/st309-qa, IDLE sạch) — A0, 2026-12-08 | đã chốt | 6680 |
| VD-493 | Theo chỉ thị chủ dự án (0 người dùng ngoài): mở Sóng 107 (ST-416a..d trên main) tái đặt mốc công khai đầu tiên về ViScript v0.1.0 & tối ưu toàn diện cấu trúc/kiến trúc kho (hợp nhất vis-host-linux vào crates/, tách gc_tests.rs đạt 0 tệp src > 1000 LOC, giảm R8 40→37/40, gỡ CLI v1→v2 migrate/v2-compat, dọn 26 MB agent/archive/journal-pre-v040, hợp nhất docs/COMPATIBILITY.md, thêm .github/workflows/ci.yml, bump 0.1.0 + re-pin cache gọn + 8/8 cổng gồm psvn → DỪNG CỨNG cho A0 dọn 3 release/26 tag cũ & cắt tag duy nhất v0.1.0) — A0, 2026-12-08 | đã chốt | 6692 |
| VD-494 | Nghiệm thu ST-416a..c (dcc9f115..34162bf7, 8/8 cổng xanh gồm psvn Windows EXIT 0, R8=37/40, 0 src > 1000 LOC, agent/ -26 MB), A0 hiệu đính docs-only (0 byte mã đổi), dọn sạch 3 GitHub Release + 26 tag cũ + origin/release/v1.4, ký GO 100% & cắt tag annotated duy nhất v0.1.0 trên origin/main, phát lệnh ST-416d xuất bản GitHub Release v0.1.0 Latest & báo cáo R46 — A0, 2026-12-08 | đã chốt | 6715 |
| VD-495 | Nghiệm thu ST-416d (7c6e10b3) & chốt Sóng 107 + Phát hành Công khai Đầu tiên Duy nhất ViScript v0.1.0 Latest DONE 100% (duy nhất 1 Release & 1 tag v0.1.0 sống đủ 9 asset, E2E ps/psvn PASS, báo cáo R46 44/763, 763/763 QUEUE DONE, R8=37/40, 0 src > 1000 LOC, IDLE sạch) — A0, 2026-12-08 | đã chốt | 6734 |
| VD-496 | Rà soát, làm sạch và tối ưu đồng bộ toàn bộ 19 tài liệu hiện hành cho ViScript v0.1.0 ([ST-00] docs-only, 0 byte mã đổi: SPEC.md, ViScript-thiet-ke.md, COMPATIBILITY.md, VISUP.md, README.md, CHEAT-SHEET, CONTRIBUTING, AGENTS, bin/test/vscode/wasm/infra/agent; 0 liên kết hỏng, 7/7 cổng PASS) — A0, 2026-12-08 | đã chốt | 6745 |
| VD-497 | Mở Sóng 108 (ST-417a..c trên main): bổ sung bộ benchmark so sánh công bằng ViScript (interp/vm/vm-cached) vs Python 3 vs Rust (-O) gồm 10 bài đo (8 bài 3 chiều thuần std + 2 bài 2 chiều stdlib) tại test/bench/compare/, harness bin/vis-bench-compare (--json/--markdown/--self-test, tách runtime_ms & wall_ms, kiểm parity stdout tuyệt đối) và đo chính thức xuất bản docs/BENCHMARKS.md (giữ BLOCK_COUNT=31, R8=37/40, 0 unsafe, 0 dep mới) — A0, 2026-12-08 | đã chốt | 6754 |
| VD-498 | Nghiệm thu ST-417a..c (0a6e74ce..67d6100f) & chốt Sóng 108 DONE 100% (766/766 QUEUE DONE, 0 byte sửa crates/, --self-test PASS 10 case/5 engine, docs/BENCHMARKS.md xuất bản với số đo ps vis 0.1.0 vs Python 3.14.4 vs Rust 1.93.1 -O: wall_ms thắng Python 4/10 bài, phát hiện điểm nghẽn O(N²) ở Value::Set 135x & per-frame heap alloc ở vis-vm, IDLE sạch) — A0, 2026-12-08 | đã chốt | 6773 |
| VD-499 | Mở Sóng 109 (ST-418a..d trên main): Tối ưu hiệu năng toàn diện VisSet (chỉ mục băm lười + CoW O(1)) + vis-vm (cache hằng decoded_consts, ten_str 0-alloc, ngăn xếp & locals phẳng, loop_ends lười, tối ưu closure/stream) + đường nóng Th::exec (lazy Span, budget_fast_w, fast_ops Int/List/Interp/CallMethod, VIS_TIME_US=1) + đo lại chính thức docs/BENCHMARKS.md & 8/8 cổng gồm vis-diff 100k lech=0 và psvn Windows (0 đổi VBC1, 0 unsafe, 0 dep mới, R8=37/40, mọi src ≤ 1000 dòng) — A0, 2026-12-08 | đã chốt | 6786 |
| VD-500 | Nghiệm thu Sóng 109 (ST-418a..d @ a66aea12..9e98ea9c, 8/8 cổng PASS gồm psvn Windows vis-remote-exit=0 DIRTY=0 C: 61G): VisSet hạ set_ops 26,0→2,592 ms (10,03x), VIS_TIME_US=1, wall_ms thắng Python 5/10 bài; ghi nhận chuyển tiếp phần tối ưu VM sâu sang Sóng 110 — A0, 2026-12-08 | đã chốt | 6808 |
| VD-501 | Mở Sóng 110 (ST-419a..b trên nhánh cách ly plan/perf-vm-v2): A0 dựng trực tiếp bản tối ưu lõi vis-vm v2 (khung phẳng st/locals, loop_ends lười, Th pool, lazy Span, budget_fast_w, fast_ops CallMethod/Index/Set/Interp, FastCode superinstructions trong RAM, 0 đổi VBC1/0 unsafe) → Agent 2 kiểm chứng, hoàn thiện, chạy 8/8 cổng ps+psvn & đo chính thức docs/BENCHMARKS.md → A0 review ghép main — A0, 2026-12-08 | đã chốt | 6816 |
| VD-502 | Nghiệm thu Sóng 110 (ST-419a..b @ 3ffba3a2..e1fb9ca7, 8/8 cổng PASS gồm vis-diff 100k lech=0, WASI 390/390 + 400×2, fuzz_mutate, worker_leak_it 50k, psvn Windows EXIT 0 DIRTY=0 C: 49G), ghép fast-forward plan/perf-vm-v2 vào origin/main, xoá nhánh plan/perf-vm-v2 theo VD-288 & chốt 772/772 QUEUE DONE (ps i5-1235U geomean 19,98→5,72 ms = 3,49x, fib_iter 0,81x Python, wall_ms thắng Python 9/10, set_ops 1,289 ms, vá BindLocal + 7 test biên, IDLE sạch) — A0, 2026-12-09 | đã chốt | 6826 |
| VD-503 | Mở Sóng 111 (ST-420a..d trên nhánh cách ly plan/perf-v3, Agent 2 thực thi toàn bộ): tối ưu hiệu năng đợt 3 gồm std.* O(1) & 0-alloc CallBuiltin + str/crypto + JSON 1-pass (ST-420a), VisSet/VisMap IdHash+get_str & sort_by chuyên biệt int/str (ST-420b), vis-vm v3 FrameExtras gọn + register-hoist exec_fast_loop + eval_vm_func_1_fast + FastOp mở rộng + test biên (ST-420c), và 8/8 cổng ps+psvn + đo chính thức docs/BENCHMARKS.md (ST-420d) (0 đổi VBC1/0 unsafe/0 dep mới/R8=37/40/src ≤ 1000 dòng) — A0, 2026-12-09 | đã chốt | 6846 |
| VD-504 | Nghiệm thu Sóng 111 (ST-420a..d, VD-503) và ghép plan/perf-v3 vào main (8/8 cổng, geomean 5.300 ms = −7,3% so S110) — A0, 2026-12-09 | đã chốt | 6864 |
| VD-505 | Mở Sóng 112 (plan/perf-v4): khép trọn phần hoãn ST-420c, vệ sinh vm.rs và đo lại benchmark — A0, 2026-12-09 | đã chốt | 6870 |
| VD-506 | Nghiệm thu Sóng 112 (ST-421a..d, ST-422..424, VD-505) và ghép plan/perf-v4 vào main (official geomean 5.300→5.096 ms, A/B ghim −14,4%) — A0, 2026-12-09 | đã chốt | 6878 |
| VD-507 | Mở Sóng 113 (plan/dx-v011): CLI DX nhanh, mặc định vis run/vis test sang VM và phát hành v0.1.1 — A0, 2026-12-09 | đã chốt | 6887 |
| VD-508 | Nghiệm thu Sóng 113 (ST-425..427) và phát hành v0.1.1 (tag + Release Latest 9 asset, E2E ps/psvn, R47 45/786) — A0, 2026-12-09 | đã chốt | 6894 |
| VD-509 | Mở Sóng 114 (`plan/perf-v5`): tối ưu 4 benchmark đa ngôn ngữ | đã chốt | 6904 |
| VD-510 | Mở Sóng 115 (`plan/perf-v6`): vá `sieve`, băm số, `json`; nghiệm thu | đã chốt | 6923 |
| VD-511 | Cơ chế subagent cặp đôi Beam `#max` + Iceman Free | đã chốt | 6951 |
| VD-512 | Mở Sóng 116 (`plan/perf-v7`) & điều chỉnh lộ trình thực dụng `v0.1.1 → v0.5.0` | đã chốt | 6966 |
| VD-513 | Nghiệm thu Sóng 116 (`plan/perf-v7`): string builder, `set_ops`, `json` | đã chốt | 6987 |
| VD-514 | Sóng 117 (`plan/std-math`): `std.math` + `std.base64`, API-STD 208 | đã chốt | 7018 |
| VD-515 | Sóng 118 (`plan/std-sys-a`): `std.env` + `std.io` qua `EnvHost`/`IoHost`, API-STD 218 | đã chốt | 7039 |
| VD-516 | Sóng 119 (`plan/std-http-v2`): `std.http` v2, `HttpResp`, API-STD 227 | đã chốt | 7071 |
| VD-517 | Sóng 120 (`plan/std-rand`): `std.rand` 8 hàm qua `RandHost`, API-STD 235 | đã chốt | 7097 |
| VD-518 | Sóng 121 (`plan/std-time-io`): `time.sleep_ms` sync-only + `io.read_stdin`, API-STD 237 | đã chốt | 7123 |
| VD-519 | Sóng 122 (`plan/std-url`): `std.url` 4 hàm percent/query, API-STD 241 | đã chốt | 7143 |
| VD-520 | Sóng 123 (`plan/std-csv`): `std.csv` RFC 4180, API-STD 243 | đã chốt | 7162 |
| VD-521 | ADR ngoại lệ `regex-lite` cho `std.regex` (Sóng 124), API-STD 250 | đã chốt | 7179 |
| VD-522 | Sóng 125 (`plan/std-url2`): `url.parse` + `url.join` RFC 3986, API-STD 252 | đã chốt | 7198 |
| VD-523 | Sóng 126 (`plan/std-proc`): `proc.run` qua `Host::ngoai_day_du`, API-STD 253 | đã chốt | 7214 |
| VD-524 | Sóng 127 (`plan/qa-debt`): dọn nợ audit + `time.parse_duration`/`format_duration`, API-STD 255 | đã chốt | 7231 |
| VD-525 | Sóng 128 (`plan/std-crypto512`): SHA-512/HMAC-SHA512, API-STD 258 | đã chốt | 7252 |
| VD-526 | Sóng 129 (`plan/release-v020`): bump `0.1.1 → 0.2.0`, mốc thư viện thực dụng | đã chốt | 7264 |
| VD-527 | Sóng 130 (`plan/release-v020-tag`): phát hành `v0.2.0`, 9 asset, E2E 2 nền | đã chốt | 7283 |
| VD-528 | Sóng 131 (`plan/std-bytes`): `std.bytes` trên kiểu `bytes` thật, API-STD 268 | đã chốt | 7305 |
| VD-529 | Sóng 132 (`plan/std-json-helpers`): 8 helper `std.json`, API-STD 276 | đã chốt | 7333 |
| VD-530 | Sóng 133 (`plan/std-toml`): `std.toml` subset thực dụng, API-STD 278/22 | đã chốt | 7354 |
| VD-531 | Sửa flake `vs3_worker::spawn_shared_stress_rounds_read_only` (budget chunk) | đã chốt | 7384 |
| VD-532 | Sóng 134 (`plan/std-args`): `std.args` parse/help, API-STD 280/23 | đã chốt | 7400 |
| VD-533 | Sóng 135 (`plan/std-log`): `std.log` 5 hàm, API-STD 285/24 | đã chốt | 7429 |
| VD-534 | Sóng 136 (`plan/std-json-patch`): `json.pointer` + `json.merge_patch`, API-STD 287/24 | đã chốt | 7456 |
| VD-535 | Sóng 137 (`plan/std-csv-delim`): `csv.parse_with`/`csv.encode_with`, API-STD 289/24 | đã chốt | 7477 |
| VD-536 | Sóng 138 (`plan/vi-du-moi`): 3 ví dụ thực dụng + smoke 2 engine | đã chốt | 7496 |
| VD-537 | Sóng 139 (`plan/std-regex-captures`): `regex.captures`/`captures_all`, API-STD 291/24 | đã chốt | 7514 |
| VD-538 | Sóng 140 (`plan/std-env-utils`): `env.get_or`/`require`/`parse`, API-STD 294/24 | đã chốt | 7535 |
| VD-539 | Sóng 141 (`plan/std-ini2`): `ini.parse`/`ini.encode`, API-STD 296/25 | đã chốt | 7559 |
| VD-540 | Sóng 142 (`plan/vi-du-etl`): ví dụ ETL SQLite + log analyzer | đã chốt | 7580 |
| VD-541 | Sóng 143 (`plan/std-proc-with`): `proc.run_with` (cwd + env), API-STD 297/25 | đã chốt | 7594 |
| VD-542 | Sóng 144 (`plan/std-list-analytics`): `list.frequency`/`group_by`/`partition`, API-STD 300/25 | đã chốt | 7613 |
| VD-543 | Sóng 145 (`plan/std-str-parse`): `str.parse_bool` + `str.to_fixed`, API-STD 302/25 | đã chốt | 7638 |
| VD-544 | Sóng 146 (`plan/std-semver`): module `std.semver` (SemVer 2.0.0), API-STD 304/26 | đã chốt | 7659 |
| VD-545 | Sóng 147 (`plan/std-math-int`): `math.gcd`/`lcm`/`is_prime`, API-STD 307/26 | đã chốt | 7680 |
| VD-546 | Sóng 148 (`plan/vi-du-version-math`): 2 ví dụ SemVer + báo cáo số | đã chốt | 7698 |
| VD-547 | Sóng 149 (`plan/std-list-sort-desc`): `list.sort_desc` + `sort_by_desc`, API-STD 309/26 | đã chốt | 7712 |
| VD-548 | Sóng 150 (`plan/std-fs-json`): `fs.read_json` + `fs.write_json`, API-STD 311/26 | đã chốt | 7731 |
| VD-549 | Sóng 151 (`plan/std-str-chars`): `str.chars` + `str.from_chars`, API-STD 313/26 | đã chốt | 7750 |
| VD-550 | Sóng 152 (`plan/vi-du-json-unicode`): ví dụ JSON cấu hình + Unicode | đã chốt | 7768 |
| VD-551 | Sóng 153 (`plan/std-map-invert`): `map.invert`, API-STD 314/26 | đã chốt | 7784 |
| VD-552 | Sóng 154 (`plan/std-list-reduce`): `list.reduce`, API-STD 315/26 | đã chốt | 7798 |
| VD-553 | Sóng 155 (`plan/vi-du-tong-hop`): ví dụ tổng hợp reduce/sort_desc/map.invert | đã chốt | 7817 |
| VD-554 | Sóng 156 (`plan/std-map-filter`): `map.filter`, API-STD 316/26 | đã chốt | 7829 |
| VD-555 | Sóng 157 (`plan/std-hardening`): vá P1 `list.reduce` tyck + `map.invert` O(n) | đã chốt | 7846 |
| VD-556 | Sóng 158 (`plan/std-map-insert`): `map.insert`, API-STD 317/26 | đã chốt | 7868 |
| VD-557 | Sóng 159 (`plan/std-security-walk`): fs.walk strict-cap + async_net Result + forbid unsafe | đã chốt | 7885 |
| VD-558 | Sóng 160 (`plan/std-map-insert-polish`): chuẩn hoá `map.insert` | đã chốt | 7904 |
| VD-559 | Sóng 161 (`plan/std-async-safety`): `AsyncNet::try_new` + `VS0415` cho async sai chỗ | đã chốt | 7920 |
| VD-560 | Sóng 162 (`plan/std-list-group-perf`): `list.unique/frequency/group_by` O(n) | đã chốt | 7936 |
| VD-561 | Sóng 163 (`plan/std-map-insert-fastpath`): fast path `map.insert/remove/merge` | đã chốt | 7954 |
| VD-562 | Sóng 164 (`plan/std-field-of`): một nguồn đọc trường cho frame/async | đã chốt | 7977 |
| VD-563 | Sóng 165 (`plan/std-explain-vs0204`): `explain VS0204` khớp emitter | đã chốt | 7990 |
| VD-564 | Sóng 166 (`plan/std-dead-code`): xoá 5 hàm chết đã audit | đã chốt | 8002 |
| VD-565 | Sóng 167 (`plan/std-dead-code-2`): xoá dead-code worker part 2 | đã chốt | 8015 |
| VD-566 | Sóng 168 (`plan/std-allow-cleanup`): gỡ allow(dead_code) thừa | đã chốt | 8026 |
| VD-567 | Sóng 169 (`plan/std-async-place`): `VS0415` cho async trên `use`/`impl`/`extern` | đã chốt | 8042 |
| VD-568 | Sóng 170 (`plan/std-list-entries`): `list_entries` qua openat/statat | đã chốt | 8055 |
| VD-569 | Sóng 171 (`plan/std-worker-dedup`): một nguồn `same_top_val`/`worker_tick` | đã chốt | 8067 |
| VD-570 | Sóng 172 (`plan/std-hash-index`): lõi `HashIndex` chung cho Map/Set | đã chốt | 8082 |
| VD-571 | Sóng 173 (`plan/std-bind-pat`): một nguồn khớp pattern `khop_pat` | đã chốt | 8097 |
| VD-572 | Sóng 174 (`plan/std-docs-freeze`): vá ba lệch tài liệu đóng băng | đã chốt | 8113 |
| VD-573 | Sóng 175 (`plan/std-smoke-vidu`): smoke ví dụ 48 → 78 ca | đã chốt | 8127 |
| VD-574 | Sóng 176 (`plan/std-map-filter`): callback trap của `map.filter` | đã chốt | 8140 |
| VD-575 | Sóng 177 (`plan/std-fmt-path`): `fmt --check` không lộ path nội bộ | đã chốt | 8151 |
| VD-576 | Sóng 179 (`plan/std-help-install`): cài mặc định dùng được + `--help` đúng chuẩn | đã chốt | 8162 |
| VD-577 | Sóng 180 (`plan/std-getting-started`): bắt đầu nhanh + smoke vào cổng nhanh | đã chốt | 8181 |
| VD-578 | Sóng 181 (`plan/std-diag-honest`): chẩn đoán đúng mã, đúng lúc | đã chốt | 8198 |
| VD-579 | Sóng 182 (`plan/std-remove-index`): xoá khỏi chỉ mục tăng dần + gom `index_of` | đã chốt | 8218 |
| VD-580 | Sóng 183 (`plan/std-tempdir`): thư mục tạm độc quyền, tên không đoán được | đã chốt | 8237 |
| VD-581 | Sóng toolchain (`plan/std-toolchain-1101`): nâng ghim 1.100.0 → 1.100.1 | đã chốt | 8261 |
| VD-582 | Sóng 185 (`plan/std-error-policy`): chính sách lỗi đồng nhất cho stdlib | đã chốt | 8278 |
| VD-583 | Lát G2 Pha 2 (`plan/phase2-g2-leftover`): sửa chữ `VS0501`→`VS0507` + khóa biên NaN/rỗng | đã chốt | 8304 |
| VD-584 | Sóng 186 (`plan/std-parser-recovery`): parser thu hồi theo câu lệnh thay fail-fast VD-35 | đã chốt | 8337 |
| VD-585 | Legacy purge P2+P3 (`plan/legacy-purge`): xoá `AsyncNet::new` + atomic sổ mã | đã chốt | 8372 |
| VD-586 | Bin-hardening đợt 1 (`plan/bin-hardening`): vá đường nuốt lỗi lặng của script cổng (A1+1b) | đã chốt | 8400 |
| VD-587 | Bin-hardening đợt 2 (`plan/bin-hardening`): `pipefail` + kiểm-mã process-substitution | đã chốt | 8442 |
| VD-588 | Web W1 (`plan/web-w1-playground`): chép pack playground vào repo + rebuild wasm | đã chốt | 8476 |
| VD-589 | Web redesign (`plan/web-redesign`): giao diện hoàn chỉnh + nhúng playground, mặc định VM | đã chốt | 8511 |
| VD-590 | Web play-button + favicon (`plan/web-play-button`): nút Chạy nổi trong khung code, icon ViScript | đã chốt | 8562 |
| VD-591 | Web homepage + highlight + logo + bỏ chọn engine (`plan/web-play-button`): trang chủ giới thiệu, tô cú pháp đúng lexer, luôn chạy VM | đã chốt | 8585 |
| VD-592 | Web mini-game + tách sân chơi (`plan/web-mini-game`): game điều khiển nhân vật bằng code mobile-first, sân chơi trang riêng, widget bỏ lặp, gạch dài chỉ ở tiêu đề | đã chốt | 8641 |
| VD-593 | Web ví dụ nâng cao 19 bài (`plan/web-mini-game`): thêm type/with, Result, enum, closure, async, trait và bài đặt tên tiếng Việt có dấu | đã chốt | 8706 |
| VD-594 | Phát hành v0.3.0 (`main` sau đợt web): bump minor, thêm asset macOS | đã chốt | 8749 |
| VD-595 | Nhập bàn phím: io.read_line + dữ liệu đầu vào trên web (`plan/web-stdin-input`) | đã chốt | 8808 |
| VD-596 | Phát hành v0.4.0 (`main` sau VD-595): bump minor cho nhập bàn phím | đã chốt | 8839 |
| VD-597 | Sóng ST-514: chốt Q1–Q8 sau recon VD-241/B′ | đã chốt | 8856 |
| VD-598 | Đợt ST-513: dynlit→B′, đóng lỗ hổng trường ẩn danh, trait mặc định và Show nhất quán | đã chốt | 8869 |
| VD-599 | Đợt ST-514 đóng sóng: đảo Q2 hợp lệ, luật dừng ST-514n/#242/#243 | đã chốt | 8880 |
| VD-600 | Chốt Q-F/Q-A/Q-E: cấm trùng tên method là luật, không khoá bộ ba gần, bỏ vtable, dispatch tra tên runtime | đã chốt | 8887 |
| VD-601 | Mở Đợt 2 ST-515 kiến trúc kiểu: thứ tự lát rẻ trước E sau cùng, giữ PAUSED phát hành | đã chốt | 8894 |
| VD-602 | Chốt thiết kế Đợt 2 ST-515 sau recon: đóng #243 ở ST-515a, thứ tự #242 → Unknown có fence → E tối thiểu | đã chốt | 8902 |
| VD-603 | Mở Đợt 3 ST-516 nguyên thủy/builtin: upcast #238 lõi tyck, VS0302 xuyên module #236, bảng builtin theo recon | đã chốt | 8912 |
| VD-604 | Mở Đợt 4 ST-517 hiệu năng: đóng #232 hash đệ quy khoá phức hợp, giữ PAUSED phát hành | đã chốt | 8919 |
| VD-605 | Chốt thứ tự lát soundness sau recon #245/#248/#249/#250: #248-A trước, #249-B/C defer có fence, #245-R1, #249-A sau spike | đã chốt | 8926 |
| VD-606 | Thu hẹp #249: đóng B-khai-báo (cấm mặc-định concrete cho trường chứa `T`), hoãn C vì C1 còn lỗ bind-only lặng | đã chốt | 8934 |
| VD-607 | Đóng #249-A: `self` của `impl Hop[T]` mang `T` thật trong thân, khoá VD-265 cho impl không-generic | đã chốt | 8942 |
| VD-608 | Đóng #245-R1: cờ `pat_err` arm-local sống qua if/match, H1/H2 của Iceman bị bác bỏ vì chặn oan | đã chốt | 8951 |
| VD-609 | Đóng #248-B: container chứa `Unknown` qua Call/Method bị bắt; không mở ngoại lệ Opt, mở `rong` qua phương thức giữ-rỗng | đã chốt | 8962 |
| VD-610 | Đóng #250: concrete → `dyn` trong Opt/map/Result/tuple/lồng hai lớp; nâng `Opt` đúng một lớp có guard, Tier B generic record/enum hoãn | đã chốt | 8972 |
| VD-611 | Mở Sóng ST-518: `str.slice`/`list.slice` (API 318→320), bộ ví dụ thư viện, tài liệu thư viện chuẩn, và kết luận về chẩn đoán đa ngữ | đã chốt | 8982 |
| VD-612 | Mở Sóng ST-519: `regex.escape` + `json.decode_lines` (API 320→322), tài liệu CLI/web, báo cáo R134 | đã chốt | 8995 |
| VD-613 | Sóng ST-520: tối ưu `str.slice` tiền tố/hậu tố (một lượt `chars()` thay vì `count()+skip`), giữ nguyên ngữ nghĩa | đã chốt | 9006 |
| VD-614 | Sóng ST-521: hợp nhất đếm scalar `char_count`, sổ tay phương thức lõi, `bytes.from_list` | đã chốt | 9014 |
| VD-615 | Sóng ST-522: fast-path ASCII cho `str.slice` và `str.char_at` | đã chốt | 9023 |
| VD-616 | Sóng ST-523: 4 phương thức lõi `list.to_set`, `set.symmetric_diff`, `set.is_subset`, `set.is_superset` | đã chốt | 9034 |
| VD-617 | Sóng ST-524: vá #239/#240 literal `int` cho `float`/`float?` (tyck + lowering đồng bộ) | đã chốt | 9046 |
| VD-618 | Cổng `psvn`/3-OS chỉ ở Pha Phát hành; phát triển kiến trúc chỉ `ps` + `vis-diff` | đã chốt | 9061 |
| VD-619 | Sóng ST-525: `math.signum`, `math.is_finite`, `bytes.from_hex` | đã chốt | 9068 |
| VD-620 | Sóng ST-526: `Unknown` ≠ `{error}` ở so sánh/logic/`?.` và phantom Bin (nợ #248 phần hẹp) | đã chốt | 9079 |
| VD-621 | Sóng ST-527: xoá biểu diễn chết `Value::Dyn`/`VisDyn` (nợ #241) | đã chốt | 9093 |
| VD-622 | Sóng ST-528: `math.atan/cbrt/tanh`, `json.encode_lines`, `str.is_alphabetic` (API 326→331) | đã chốt | 9106 |
| VD-623 | Sóng ST-529 P0: chặn trùng phương thức generic khác trait (`lower_fn` full Type + điểm B) | đã chốt | 9121 |
| VD-624 | Sóng ST-531: đóng #245 R6 (hết `VS0412` kép khi subject `{error}` + pattern tuple/list); chốt ngữ nghĩa annot `let … else` | đã chốt | 9134 |
| VD-625 | Sóng ST-530: contextual typing cho lambda HOF + lan `Unknown` qua toán tử; đóng #251 | đã chốt | 9146 |
| VD-626 | Sóng ST-532: tách ô đích cho `set.add/remove` ở interp (A/B thật) | đã chốt | 9159 |
| VD-627 | Sóng ST-536: 6 hàm `math.*` hyperbolic + exp2, API-STD 331→337 | đã chốt | 9172 |
| VD-628 | Sóng ST-543: fast-path `HashIndex::xoa` xoá-phần-tử-cuối | đã chốt | 9182 |
| VD-629 | Sóng ST-546: chặn upcast generic record/enum khác đối số (soundness) | đã chốt | 9191 |
| VD-630 | Sóng ST-549: suy instantiation ctor generic bottom-up, đóng #252 | đã chốt | 9200 |
| VD-631 | Sóng ST-538 F1: fusion VM `xs[i] = xs[i] + c` trên ô global | đã chốt | 9208 |
| VD-632 | Sóng ST-553: thêm `list.first`/`list.last`/`map.get` (API-STD 337→340) | đã chốt | 9216 |
| VD-633 | Sóng ST-550 F2: fusion VM nhánh đọc `acc = acc + xs[i]` | đã chốt | 9224 |
| VD-634 | Sóng ST-552: chốt i18n phase 1 (catalog + `vis explain --lang`), KHÔNG mở `VIS_LANG` | đã chốt | 9232 |
| VD-635 | Sóng ST-554 F3: bitmap BMP cho `str.trim*_matches` chuỗi dài | đã chốt | 9239 |
| VD-636 | Sóng ST-556 F4: FastOp `UnwrapOrConstInt` cho `x ?? const_int` | đã chốt | 9247 |
| VD-637 | Sóng ST-557: hai API mới `fs.remove_dir` / `fs.remove_all` (API-STD 342) | đã chốt | 9255 |
| VD-638 | Sóng ST-558 F5: FastOp gộp 10 lệnh `acc += m[prefix + str(idx % c)]` (mapbench) | đã chốt | 9264 |
| VD-639 | Sóng ST-559 F6: FastOp gộp 18 lệnh dựng khoá + `m.get(k) ?? def` + cộng (map_lookup) | đã chốt | 9272 |
| VD-640 | Sóng ST-559b F7: FastOp gộp 13 lệnh `acc += m[str(k)] ?? def` với map/acc global (opt-bench) | đã chốt | 9280 |
| VD-641 | Sóng ST-560: sáu hàm thư viện thường dùng (`list.find/position/any/all`, `map.keys_sorted`, `str.reverse`) | đã chốt | 9288 |
| VD-642 | Sóng ST-564: `list.stdev` (độ lệch chuẩn dân số), giữ `xs.get()` là method lõi | đã chốt | 9297 |
| VD-643 | Sóng ST-565: `time.format(ms, fmt)` định dạng UTC tuỳ biến | đã chốt | 9305 |
| VD-644 | Sóng ST-566: `fs.modified(path)` trả mốc sửa epoch ms | đã chốt | 9313 |
| VD-645 | Sóng ST-568: `VisMap::get_str` trong FastOp map (bỏ cấp phát mỗi vòng) | đã chốt | 9322 |
| VD-646 | Sóng ST-567: predicate list + xoá tiền tố/đuôi str (API 356) | đã chốt | 9330 |
| VD-647 | Sóng ST-569: `list.min_by/max_by/remove_at` (API 359) | đã chốt | 9338 |
| VD-648 | Sóng ST-570 F8: gộp 4 lệnh rotate local `a = b; b = t` (fib_iter) | đã chốt | 9346 |
| VD-649 | ST-573: vá 3 lỗi review API + alias F6, chặn fuse chết | đã chốt | 9354 |
| VD-650 | Sóng ST-575: API vòng 3 (7 hàm) + F10 `IterNext; StoreLocal` | đã chốt | 9362 |
| VD-651 | Sóng ST-579: API vòng 4 (5 hàm JSON/str) | đã chốt | 9371 |
| VD-652 | Sóng ST-580: API vòng 5 (4 `json.pointer_*` + `str.parse_bool_or`) | đã chốt | 9378 |
| VD-653 | ST-582: F11 tái dùng buffer khoá; NO-GO FibLike direct-eval | đã chốt | 9385 |
| VD-654 | Sóng ST-583: API vòng 6 (5 hàm fs/csv/regex/sqlite/list) | đã chốt | 9391 |
| VD-655 | ST-586: thử F12 borrow `trim*_matches` rồi **hoàn nguyên** | đã chốt | 9399 |
| VD-656 | Sóng ST-585: API vòng 7 (`list.drop_last/split_at/repeat`, `sqlite.as_str/as_float`) | đã chốt | 9407 |
| VD-657 | ST-590: gợi ý "không có kiểu hợp" khi gặp `A | B` | đã chốt | 9416 |
| VD-658 | ST-593: vá phòng thủ #235 — tra `sym` theo chiều trait ở `lower_fn`/`chuan_bi_impl` | đã chốt | 9423 |
| VD-659 | ST-591: annot `T` trong thân generic — giữ `generic_scope` suốt thân | đã chốt | 9431 |
| VD-660 | ST-592: chẩn đoán UX — module std gọi như hàm + gợi ý JSON nội suy | đã chốt | 9440 |
| VD-661 | ST-595: trang "Hạn chế ngôn ngữ & cách xử lý" + sửa cheat-sheet/SPEC lỗi thời | đã chốt | 9449 |
| VD-662 | ST-596: đọc trường trên `Hop[T]`/`Pair[B,A]` trả từ hàm generic (nợ #249b) | đã chốt | 9456 |
| VD-663 | Sóng ST-594: API vòng 8 (`json.get_path_list/map`, `csv.column`, `fs.copy_all`, `sqlite.row_maps`) | đã chốt | 9465 |
| VD-664 | ST-597: `json.set_path` đặt giá trị tại dot-path | đã chốt | 9474 |
| VD-665 | ST-598: chốt 3 hàm treo — hoãn `http.get_json`, NO-GO `io.prompt`/`list.sort_by_float` | đã chốt | 9482 |
| VD-666 | ST-599: method/chuỗi generic trên kết quả trả `TypeRef` | đã chốt | 9489 |
| VD-667 | ST-600: `json.remove_path` | đã chốt | 9497 |
| VD-668 | ST-601: `http.get_json` bằng composition trên `http.get` | đã chốt | 9505 |
| VD-669 | ST-601a: ví dụ CSV cột / `fs.copy_all` + recipe nhập bàn phím | đã chốt | 9513 |
| VD-670 | ST-604: gợi ý chẩn đoán `map.a` và `if x =` | đã chốt | 9519 |
| VD-671 | ST-603: `json.set_pointer`/`json.remove_pointer` | đã chốt | 9527 |
| VD-672 | ST-605: trang hướng dẫn `docs/xu-ly-json.md` | đã chốt | 9535 |
| VD-673 | ST-606: F13 — HOF 1 đối số dùng `Host::call_1` | đã chốt | 9543 |
| VD-674 | ST-607: `csv.records` (CSV có header → `list[map[str, str]]`) | đã chốt | 9552 |
| VD-675 | ST-608: `http.get_json_timeout` | đã chốt | 9561 |
| VD-676 | ST-609: `csv.encode_records` (map → CSV có schema) | đã chốt | 9568 |
| VD-677 | ST-610: sửa sổ tay phương thức lõi | đã chốt | 9576 |
| VD-678 | ST-611: sửa khoá `Obj` của `derives Json` | đã chốt | 9582 |
| VD-679 | ST-612: gợi ý `str + int` dùng f-string/`str(x)` | đã chốt | 9591 |
| VD-680 | ST-613: fast-op nối chuỗi biến `s = s + t` | đã chốt | 9599 |
| VD-681 | ST-615: banner SQLite đi theo `--sqlite-debug`, không theo `--explain-perms` | đã chốt | 9609 |
| VD-682 | ST-616: `for` trên kiểu không duyệt được báo tĩnh `VS0412` | đã chốt | 9617 |
| VD-683 | ST-617: trang `docs/xu-ly-csv.md` | đã chốt | 9626 |
| VD-684 | ST-618: trang `docs/xu-ly-thoi-gian.md` | đã chốt | 9634 |
| VD-685 | ST-619: trang `docs/xu-ly-chuoi.md` | đã chốt | 9642 |
| VD-686 | ST-620: trang `docs/xu-ly-loi.md` | đã chốt | 9650 |
| VD-687 | ST-621: trang `docs/xu-ly-tep.md` | đã chốt | 9658 |
| VD-688 | ST-622: sửa gợi ý `s[i]` trỏ method không tồn tại | đã chốt | 9666 |
| VD-689 | ST-623: `assert` sai kiểu bị từ chối tĩnh | đã chốt | 9674 |
| VD-690 | ST-624: range không `int` báo `VS0416` dễ hiểu | đã chốt | 9682 |
| VD-691 | ST-625: toán tử cùng kiểu nhưng không hỗ trợ ⇒ câu rõ kiểu | đã chốt | 9690 |
| VD-692 | ST-626: gợi ý `!x` → `not x` và `else if` → `elif` | đã chốt | 9698 |
| VD-693 | ST-627: trang `docs/xu-ly-http.md` + mở rộng mock | đã chốt | 9706 |
| VD-694 | ST-628: trang `docs/xu-ly-sqlite.md` | đã chốt | 9714 |
| VD-695 | ST-629: gợi ý tên quen Python/JS/Rust | đã chốt | 9722 |
| VD-696 | ST-630: gợi ý cú pháp Python (`import`/`def`/`class`/f-string) | đã chốt | 9730 |
| VD-697 | ST-631: `vis explain --lang all` (vi/en/ja cùng lúc) | đã chốt | 9739 |
| VD-698 | ST-632: gợi ý thói quen C/JS/Python ở parser + kiểu | đã chốt | 9747 |
| VD-699 | ST-633/634: trang regex + gợi ý tyck Option/arity/match | đã chốt | 9760 |
| VD-700 | ST-635/636: trang ngẫu nhiên/băm và CLI/môi trường | đã chốt | 9773 |
| VD-701 | ST-639: gợi ý `x++`/`x--` | đã chốt | 9782 |
| VD-702 | ST-637/638: trang danh sách + số/tiền | đã chốt | 9790 |
| VD-703 | ST-642: gợi ý tên kiểu viết hoa (`String`/`Int`/`Float`/`Bool`) | đã chốt | 9799 |
| VD-704 | ST-640/641: trang kiểu/match + tổ chức dự án | đã chốt | 9807 |
| VD-705 | ST-645: gợi ý hàm dựng sẵn kiểu Python (`sorted`/`sum`/`min`/`max`/`zip`/`enumerate`) | đã chốt | 9816 |
| VD-706 | ST-643/644: trang trait và bất đồng bộ | đã chốt | 9825 |
| VD-707 | ST-646: gợi ý từ khoá ngôn ngữ khác (`switch`/`try`/`throw`/`lambda`/`True`/`nil`) | đã chốt | 9834 |
| VD-708 | ST-647/648: trang cấu hình và URL/TCP | đã chốt | 9845 |
| VD-709 | ST-649: gợi ý tên container (`dict`/`Dict`/`Map`/`List`/`array`/`Set`) | đã chốt | 9854 |
| VD-710 | ST-650/651: trang hiệu năng và kiểm thử | đã chốt | 9862 |
| VD-711 | ST-652: gợi ý method kiểu Python/JS trên list/map | đã chốt | 9871 |
| VD-712 | ST-653: trang hàm/closure thực hành | đã chốt | 9879 |
| VD-713 | ST-654: gợi ý method chuỗi kiểu Python/Java/JS | đã chốt | 9886 |
| VD-714 | ST-655: bổ sung mục literal `Duration` | đã chốt | 9894 |
| VD-715 | ST-656: trang Unicode/tiếng Việt thực hành | đã chốt | 9901 |
| VD-716 | ST-657: gợi ý thuộc tính `.length`/`.size`/`.keys` | đã chốt | 9908 |
| VD-717 | ST-658: trang vòng lặp thực hành | đã chốt | 9916 |
| VD-718 | ST-659: gợi ý `in`/`is`/mẫu tuple khi parse | đã chốt | 9923 |
| VD-719 | ST-660/661: trang map/set và biến đổi dãy | đã chốt | 9931 |
| VD-720 | ST-662/663: trang bytes/mã hoá và generic | đã chốt | 9940 |
| VD-721 | ST-666: gợi ý `get(k, mặc_định)` kiểu Python | đã chốt | 9948 |
| VD-722 | ST-664/665: trang bảo mật và dữ liệu lớn | đã chốt | 9956 |
| VD-723 | ST-669: gợi ý method chuỗi Python có tham số phụ | đã chốt | 9964 |
| VD-724 | ST-667/668: trang chuyển từ Python + cheat sheet chạy được | đã chốt | 9972 |
| VD-725 | ST-670/671: trang chuyển từ JavaScript và Rust | đã chốt | 9981 |
| VD-726 | ST-672/673: lộ trình học + dự án mẫu | đã chốt | 9989 |
| VD-727 | ST-674/675: trang tra lỗi theo mã + cookbook | đã chốt | 9998 |
| VD-728 | ST-676: `min_by`/`max_by` nhận khoá float và mọi khoá so sánh được | đã chốt | 10006 |
| VD-729 | ST-677: `sort_by` nhận khoá float | đã chốt | 10014 |
| VD-730 | ST-680: `VIS_LANG` mặc định cho `vis explain` | đã chốt | 10022 |
| VD-731 | ST-681: sửa lambda thân biểu thức trả `()` trên frame driver | đã chốt | 10030 |
| VD-732 | ST-682: `sum_by`/`group_by` chối khoá sai tại `check` | đã chốt | 10038 |
| VD-733 | ST-678: trang chuyển từ Java | đã chốt | 10046 |
| VD-734 | ST-679: số học và thống kê — sửa tài liệu theo đo thật | đã chốt | 10053 |
| VD-735 | ST-683: trang chuyển từ Go | đã chốt | 10059 |
| VD-736 | ST-684: sửa bảng phương thức lõi theo audit | đã chốt | 10066 |
| VD-737 | ST-685: gợi ý cụ thể cho lệch `list[int]`/`float` | đã chốt | 10073 |
| VD-738 | ST-686: sửa gợi ý truthiness `if xs:` / `if not xs:` | đã chốt | 10079 |
| VD-739 | ST-687: gợi ý `//`/`%` trên `float` | đã chốt | 10085 |
| VD-740 | ST-688: trang chuyển từ C/C++ | đã chốt | 10092 |
| VD-741 | ST-689: kiểm kê "check xanh nhưng trap" | đã chốt | 10099 |
| VD-742 | ST-690: chặn sớm lambda sai kiểu + arity `map` | đã chốt | 10104 |
| VD-743 | ST-691: gợi ý thuộc tính Java/JS trên map/str/list | đã chốt | 10111 |
| VD-744 | ST-692: trang chuyển từ Kotlin | đã chốt | 10117 |
| VD-745 | ST-693: sửa bảng lỗi theo audit | đã chốt | 10123 |
| VD-746 | ST-694: FAQ `size` từ comment cộng đồng | đã chốt | 10131 |
| VD-747 | ST-695: trang FAQ từ câu hỏi cộng đồng | đã chốt | 10137 |
| VD-748 | ST-696: trang chuyển từ C#/.NET | đã chốt | 10144 |
| VD-749 | ST-697: `list.flat_map` (method) | đã chốt | 10151 |
| VD-750 | ST-698: trang chuyển từ Swift/iOS | đã chốt | 10158 |
| VD-751 | ST-699: đo lại 11 bài sau Sóng 150 | đã chốt | 10165 |
| VD-752 | ST-700: `list.filter_map` (method) | đã chốt | 10172 |
| VD-753 | ST-702: `std.hash.crc32` (module 27) | đã chốt | 10179 |
| VD-754 | ST-703: gợi ý `bytes` cho `hash.crc32` | đã chốt | 10187 |
| VD-755 | ST-704: `vis watch` (DX) | đã chốt | 10193 |
| VD-756 | ST-705: `map.entries()` | đã chốt | 10200 |
| VD-757 | ST-706: `map.from_entries` + buộc biến kiểu trong `tuple` ở vị trí tham số | đã chốt | 10208 |
| VD-758 | ST-707: gợi ý API map mới + cố định harness HTTP/2 | đã chốt | 10216 |
| VD-759 | ST-708: `vis watch` chặn thư mục với `check`/`run` | đã chốt | 10223 |
| VD-760 | ST-709: benchmark `map_build` (12 bài) | đã chốt | 10231 |
| VD-761 | ST-710: `vis repl :doc` + một nguồn in kiểu `ten_ty` | đã chốt | 10238 |
| VD-762 | ST-711: `vis bundle` + chạy `.visb` (phase 1, container `VISB` v1) | đã chốt | 10246 |
| VD-763 | ST-712: `vis bundle --verify` / `--list` | đã chốt | 10256 |
| VD-764 | Kế hoạch tương lai `v0.5.0 → v1.0.0` (Agent 0, 2026-12-13) | đã chốt | 10265 |
| VD-765 | Chấp thuận PA-A ADR-015..018: CSPRNG, `proc.pid/exit`, thời gian dân dụng (Agent 0, 2026-12-13) | đã chốt | 10273 |
| VD-766 | ST-732: server HTTP/1.1 trong `std.http` PA-A + `http.resp` (Agent 0, 2026-12-13) | đã chốt | 10284 |
| VD-767 | ST-733: `vis new --template cli|http|etl` (Agent 0, 2026-12-13) | đã chốt | 10294 |
| VD-768 | ST-734: `time.parse_with(s, fmt)` nghịch đảo `time.format` (Agent 0, 2026-12-13) | đã chốt | 10304 |
| VD-769 | ST-735: `vis doc --format html` (Agent 0, 2026-12-13) | đã chốt | 10311 |
| VD-770 | ST-736: `vis doc --format html --out <thư-mục>` (Agent 0, 2026-12-13) | đã chốt | 10318 |
| VD-771 | ST-737: `vis doc --std` tra cứu `FUNCS` (Agent 0, 2026-12-13) | đã chốt | 10325 |
| VD-772 | ST-738: tài liệu triển khai webhook + ví dụ nhiều tuyến (Agent 0, 2026-12-13) | đã chốt | 10332 |
| VD-773 | ST-739: hướng dẫn đầu-cuối webhook + JSON + timestamp (Agent 0, 2026-12-13) | đã chốt | 10339 |
| VD-774 | ST-740: `vis doc --std --module` + đồng bộ help (Agent 0, 2026-12-13) | đã chốt | 10346 |
| VD-775 | ST-741: `vis check --json` phát gợi ý sửa có cấu trúc (Agent 0, 2026-12-13) | đã chốt | 10355 |
| VD-776 | ST-742: template `cli`/`http` + ví dụ dùng `proc.exit` cho mã thoát thật (Agent 0, 2026-12-13) | đã chốt | 10362 |
| VD-777 | ST-743: hướng dẫn đầu-cuối ETL CSV → JSON (Agent 0, 2026-12-13) | đã chốt | 10369 |
| VD-778 | ST-744: đồng bộ số API 401 → 413 trong tài liệu người dùng (Agent 0, 2026-12-13) | đã chốt | 10376 |
| VD-779 | ST-745: `http.json(status, value)` cho handler (Agent 0, 2026-12-13) | đã chốt | 10383 |
| VD-780 | ST-746: README đồng bộ API 414 + ví dụ webhook dùng `http.json` (Agent 0, 2026-12-13) | đã chốt | 10390 |
| VD-781 | ST-747: FAQ `http.json` + ghi nhận A/B `str.split` không đạt ngưỡng (Agent 0, 2026-12-13) | đã chốt | 10397 |
| VD-782 | ST-748: `vis-state-check` kiểm cả README và tài liệu API người dùng (Agent 0, 2026-12-13) | đã chốt | 10405 |
| VD-783 | ST-749: hướng dẫn đầu-cuối API JSON + SQLite (Agent 0, 2026-12-13) | đã chốt | 10412 |
| VD-784 | ST-750: đồng bộ mục lục ví dụ + lối học tài liệu mới (Agent 0, 2026-12-13) | đã chốt | 10419 |
| VD-785 | ST-751: `vis check --fix` áp gợi ý sửa (Agent 0, 2026-12-13) | đã chốt | 10426 |
| VD-786 | ST-752: bài học A/B trong hướng dẫn hiệu năng + FAQ `check --fix` (Agent 0, 2026-12-13) | đã chốt | 10433 |
| VD-787 | ST-753: bảo mật server + CSPRNG trong tài liệu bảo mật (Agent 0, 2026-12-13) | đã chốt | 10440 |
| VD-788 | ST-754: `check --fix` sửa cả module được `use` (Agent 0, 2026-12-13) | đã chốt | 10447 |
| VD-789 | ST-755: hướng dẫn đầu-cuối CLI quản lý việc bằng JSON (Agent 0, 2026-12-13) | đã chốt | 10454 |
| VD-790 | ST-756: `check --fix` chèn `use std.<module>` còn thiếu (Agent 0, 2026-12-13) | đã chốt | 10461 |
| VD-791 | ST-757: `--fix` chèn `use` sau khối `use` sẵn có + test module CRLF (Agent 0, 2026-12-13) | đã chốt | 10468 |
| VD-792 | ST-758: log + đo độ trễ khi bọc handler server (Agent 0, 2026-12-13) | đã chốt | 10476 |
| VD-793 | ST-759: `str.escape_html` (thoát HTML khi trả trang) (Agent 0, 2026-12-13) | đã chốt | 10483 |
| VD-794 | ST-760: retry + backoff cho HTTP GET (Agent 0, 2026-12-13) | đã chốt | 10492 |
| VD-795 | ST-761: hướng dẫn webhook idempotent với SQLite (Agent 0, 2026-12-13) | đã chốt | 10500 |
| VD-796 | ST-762: `fs.replace` — đổi tên ghi đè đích (Agent 0, 2026-12-13) | đã chốt | 10508 |
| VD-797 | ST-763: hướng dẫn nhập CSV vào SQLite bằng một transaction (Agent 0, 2026-12-13) | đã chốt | 10517 |
| VD-798 | ST-764: hướng dẫn gọi API phân trang an toàn (Agent 0, 2026-12-13) | đã chốt | 10525 |
| VD-799 | ST-765: hướng dẫn xác thực webhook bằng HMAC-SHA256 (Agent 0, 2026-12-13) | đã chốt | 10533 |
| VD-800 | ST-766: playbook gỡ lỗi chương trình ViScript (Agent 0, 2026-12-13) | đã chốt | 10541 |
| VD-801 | ST-767: hướng dẫn migration SQLite idempotent (Agent 0, 2026-12-13) | đã chốt | 10549 |
| VD-802 | ST-768: mẫu lỗi ứng dụng đa ngữ (khác chẩn đoán biên dịch) (Agent 0, 2026-12-13) | đã chốt | 10557 |
| VD-803 | ST-769: hướng dẫn validate JSON đầu vào cho API (Agent 0, 2026-12-13) | đã chốt | 10565 |
| VD-804 | ST-770: `vis explain --long` — nguyên nhân + cách sửa 3 ngôn ngữ (Agent 0, 2026-12-13) | đã chốt | 10573 |
| VD-805 | ST-771: mở `explain --long` lên 10 mã (Agent 0, 2026-12-13) | đã chốt | 10581 |
| VD-806 | ST-772: hướng dẫn chạy việc định kỳ (scheduler) (Agent 0, 2026-12-13) | đã chốt | 10589 |
| VD-807 | ST-773: `vis explain --search <từ khoá>` (Agent 0, 2026-12-13) | đã chốt | 10597 |
| VD-808 | ST-774: `list.dedup` — bỏ trùng liền kề (Agent 0, 2026-12-13) | đã chốt | 10605 |
| VD-809 | ST-775: mở `explain --long` lên 20 mã (Agent 0, 2026-12-13) | đã chốt | 10613 |
| VD-810 | ST-776: hướng dẫn HTTP server nhiều tuyến + middleware (Agent 0, 2026-12-13) | đã chốt | 10621 |
| VD-811 | ST-777: `vis check --json --with-help` (Agent 0, 2026-12-13) | đã chốt | 10629 |
| VD-812 | ST-778: hướng dẫn cache HTTP bằng ETag + 304 (Agent 0, 2026-12-13) | đã chốt | 10637 |
| VD-813 | ST-779: mở `explain --long` lên 30 mã (Agent 0, 2026-12-13) | đã chốt | 10645 |
| VD-814 | ST-780: `--lang` cho `check --json --with-help` (Agent 0, 2026-12-13) | đã chốt | 10653 |
| VD-815 | ST-781: mở `explain --long` lên 40 mã (Agent 0, 2026-12-13) | đã chốt | 10661 |
| VD-816 | ST-782: hướng dẫn log có cấu trúc (Agent 0, 2026-12-13) | đã chốt | 10669 |
| VD-817 | ST-783: đợt ổn định ngôn ngữ (Agent 0, 2026-12-13) | đã chốt | 10676 |
| VD-818 | ST-784: range mở, lambda trả record, nội suy escape, nhãn bench (Agent 0, 2026-12-13) | đã chốt | 10706 |
| VD-819 | ST-785: `VIS_LANG` cho `check --with-help` (Agent 0, 2026-12-13) | đã chốt | 10728 |
| VD-820 | ST-786: nội suy chứa `}` trong chuỗi và `if` (Agent 0, 2026-12-13) | đã chốt | 10743 |
| VD-821 | ST-787: `explain --long` phủ cả 57 mã (Agent 0, 2026-12-13) | đã chốt | 10759 |
| VD-822 | ST-788: `..rest` và `spawn <literal>` báo lỗi rõ (Agent 0, 2026-12-13) | đã chốt | 10773 |
| VD-823 | ST-789: `?.show()` parity + `json.encode` handle (Agent 0, 2026-12-13) | đã chốt | 10785 |
| VD-824 | ST-790: `float.nan`/`float.inf` + chặn literal tràn (Agent 0, 2026-12-13) | đã chốt | 10801 |
| VD-825 | ST-791: `int`/`float` builtin + chặn trường trên builtin (Agent 0, 2026-12-13) | đã chốt | 10819 |
| VD-826 | ST-792: `[diagnostics] lang` trong `vis.toml` (Agent 0, 2026-12-13) | đã chốt | 10831 |
| VD-827 | ST-793: `list.min_max` + `map.values_sorted` (Agent 0, 2026-12-13) | đã chốt | 10847 |
| VD-828 | ST-794: `50%` trước so sánh + gợi ý `from … import` (Agent 0, 2026-12-13) | đã chốt | 10862 |
| VD-829 | ST-795: nội suy dạng escape `\"…\"` (Agent 0, 2026-12-13) | đã chốt | 10875 |
| VD-830 | ST-796: `[diagnostics] lang` cho `vis explain` (Agent 0, 2026-12-13) | đã chốt | 10889 |
| VD-831 | ST-797: nội suy escape lồng đúng ngữ cảnh (Agent 0, 2026-12-13) | đã chốt | 10900 |
| VD-832 | ST-798: thông điệp `$x`/`$env.NAME` có đường thay thế (Agent 0, 2026-12-13) | đã chốt | 10915 |
| VD-833 | ST-799: thông điệp quyền `cap` đúng đường (Agent 0, 2026-12-13) | đã chốt | 10925 |
| VD-834 | ST-800: HOF lệnh ở biểu thức thiếu đối số là lỗi tĩnh (Agent 0, 2026-12-13) | đã chốt | 10934 |
| VD-835 | ST-801: khoá parity hai engine trên toàn bộ `test/sem` (Agent 0, 2026-12-13) | đã chốt | 10949 |
| VD-836 | ST-802: `fmt` giữ nguyên nội suy lồng/escape lồng (Agent 0, 2026-12-13) | đã chốt | 10962 |
| VD-837 | ST-803: sentinel đầu mút mở qua `encode`/`decode` (Agent 0, 2026-12-13) | đã chốt | 10972 |
| VD-838 | ST-804: parity phủ thêm `test/conformance` (Agent 0, 2026-12-13) | đã chốt | 10985 |
| VD-839 | ST-805: sửa panic UTF-8 trong bộ quét nội suy (Agent 0, 2026-12-13) | đã chốt | 10995 |
| VD-840 | ST-806: tách dự phòng R1-mềm `lower/expr.rs` và `vm_frame.rs` (Agent 0, 2026-12-13) | đã chốt | 11007 |
| VD-841 | ST-807: chẩn đoán chính xác cho `enumerate` và kiểu dựng sẵn thiếu tham số (Agent 0, 2026-12-13) | đã chốt | 11017 |
| VD-842 | ST-808: định kiểu `self` thật cho mọi `impl` và kiểm kiểu phép gán trong phương thức (Agent 0, 2026-12-13) | đã chốt | 11028 |
| VD-843 | ST-809: đóng `#235` (tra `sym` `impl` O(1) theo `Span`) và vá phòng thủ `#225` (Agent 0, 2026-12-13) | đã chốt | 11041 |
| VD-844 | ST-810: ràng buộc generic trait bounds `[T: Trait + ...]` (đóng `#249`) (Agent 0, 2026-12-13) | đã chốt | 11053 |
| VD-845 | Chốt kế hoạch bàn giao Agent 2 hướng tới `v0.5.0 → v0.6.0 → v1.0.0` (Agent 0, 2026-12-13) | đã chốt | 11069 |
| VD-846 | ST-811: `sum` của `list[float]` rỗng trả `0.0` + chốt K3 ghi ngược `push` (Agent 2, 2026-12-13) | đã chốt | 11080 |
| VD-847 | ST-812: `const` nâng `Option` một lớp như `let` + dọn thông điệp lỗi thời (Agent 2, 2026-12-13) | đã chốt | 11097 |
| VD-848 | ST-813: đóng `#225`/`#237`/`#250` và `#234` “không làm có lý do” (Agent 2, 2026-12-13) | đã chốt | 11110 |
| VD-849 | ST-813b: mở rộng bộ sinh `vis-diff` cho generic / `dyn` / `Option`-`Result` (Agent 2, 2026-12-13) | đã chốt | 11126 |
| VD-850 | ST-817: pipe `|>` đa đối số và placeholder `_` (Agent 0, 2026-12-13) | đã chốt | 11136 |
| VD-851 | ST-818: `with` lồng đường dẫn chấm `a with b.c.d: 1` (Agent 0, 2026-12-13) | đã chốt | 11147 |
| VD-852 | ST-819: format spec nội suy mở rộng (Agent 0, 2026-12-13) | đã chốt | 11156 |
| VD-853 | ST-820: nối dòng chuỗi `.method()` / `?.method()` ở chế độ script (Agent 0, 2026-12-13) | đã chốt | 11166 |
| VD-854 | ST-821: toán tử `in` / `not in` (Agent 0, 2026-12-13) | đã chốt | 11175 |
| VD-855 | ST-822: cắt lát `xs[a..b]` / `xs[..b]` / `xs[a..]` / `xs[a..=b]` (Agent 0, 2026-12-13) | đã chốt | 11185 |
| VD-856 | ST-823: `Config()` toàn mặc định và unit variant trần theo kiểu đích (Agent 0, 2026-12-13) | đã chốt | 11195 |
| VD-857 | ST-824: REPL thế hệ 2 (Agent 0, 2026-12-13) | đã chốt | 11205 |
| VD-858 | ST-825: chẩn đoán đa ngữ `MsgId` và chốt chính sách fallback cho `v0.5.0` (Agent 0, 2026-12-13) | đã chốt | 11215 |
| VD-859 | ST-826: LSP nâng cao, VSIX closure và quyết định TẮT quick-fix `VS0402` cho `v0.5.0` (Agent 0, 2026-12-13) | đã chốt | 11229 |
| VD-860 | Chốt 5 mục kỹ thuật A0 trước đóng băng `v0.5.0` (`R160 §6 #3, #5, #7, #8, #9` + `visup update`) (Agent 0, 2026-12-13) | đã chốt | 11244 |
| VD-861 | Đồng bộ `docs/SPEC.md` và `docs/SPEC-lex.md` cho mốc chuẩn bị `v0.5.0` (`R160 §6 #4`) (Agent 0, 2026-12-13) | đã chốt | 11266 |
| VD-862 | Mở khoá CÓ ĐIỀU KIỆN (Conditional GO) cho chặng đóng băng & phát hành `v0.5.0` (`R160 §6 #1, #10`) (Agent 0, 2026-12-13) | đã chốt | 11278 |
| VD-863 | Ban hành chỉ thị Sóng W (`ST-829..ST-834`): cải thiện Web UI/UX ưu tiên Tải xuống & Chạy thử đầu trang + Web/README/Tài liệu đa ngữ `VI`/`EN`/`JA` (Agent 0, 2026-12-13) | đã chốt | 11295 |
| VD-864 | Công nhận Sóng W2 5 ngôn ngữ (`ST-836..838`, `R163`), đồng bộ `SPEC.md` và cập nhật lộ trình `ST-835` + `ST-839..ST-855` (Agent 0, 2026-12-14) | đã chốt | 11318 |
| VD-865 | Sóng B `v0.5.1`: CST `VS0402`, REPL state bền, preflight exit 3, `HttpHeadResp`, web hardening (Agent 2, 2026-12-14) | đã chốt | 11353 |
| VD-866 | Web 5 ngữ: cài đặt full-width, cờ emoji, sans-serif, bỏ em dash; chẩn đoán runtime đa ngữ; mini-game 5 ngữ (`ST-841`, 2026-12-14) | đã chốt | 11363 |
| VD-867 | Máy chủ ViScript bind `0.0.0.0`/IP LAN; web production bỏ nginx, chạy trực tiếp ViScript (Agent 2, 2026-12-14) | đã chốt | 11376 |
| VD-868 | Tên biến ví dụ web dùng tiếng Anh (trừ bài tên tiếng Việt có dấu), mini-game phản hồi tức thì, nút tải mở trang release (Agent 2, 2026-12-14) | đã chốt | 11402 |
| VD-869 | Sửa hộp cài đặt trang chủ VI, căn chỉnh cuộn editor, bỏ footer tra cứu, i18n JSON và gom web server/deploy (Agent 2, 2026-12-14) | đã chốt | 11434 |
| VD-870 | Hướng tài liệu markdown theo ngữ + renderer runtime trong web server (Agent 2, 2026-12-14) | đã chốt (pha 0) | 11464 |
| VD-871 | Renderer markdown runtime + pilot nội dung VI/EN trong web server (Agent 2, 2026-12-14) | đã chốt | 11492 |
| VD-872 | Hoàn tất markdown runtime 15 trang guide 5 ngữ, bỏ `vi-du/`, deploy live (Agent 2, 2026-12-14) | đã chốt | 11518 |
| VD-873 | Gom web vào `web/server/static`, slug VI tiếng Anh, URL sạch (Agent 2, 2026-12-14) | đã chốt | 11549 |
| VD-874 | Phát hành `v0.5.1`: bản vá web/máy chủ, giữ nguyên ngôn ngữ và API (Agent 2, 2026-12-14) | đã chốt | 11572 |
| VD-875 | Mở Pha 3 mới: Async v2, HTTP Server Sản xuất & `async trait` (`ST-842..845`); dời hiệu năng sang Pha 7 (Agent 2, 2026-12-14) | đã chốt | 11591 |
| VD-876 | Nghiệm thu Pha 3 mới phase A: ST-842/843/845 DONE, ST-844 REVIEW (Agent 2, 2026-12-14) | đã chốt | 11627 |
| VD-877 | Mở sóng Async v2 phase B: ST-845b/843b/844b/844c, tối đa 4 subagent, không tag (Agent 0, 2026-12-14) | đã chốt | 11655 |
| VD-878 | Nghiệm thu sóng Async v2 phase B/C: `scope:`, `spawn d.m()`, h2 có thân, `spawn` closure (Agent 0, 2026-12-14) | đã chốt | 11670 |
| VD-879 | Mở sóng Async v2 phase B2/C2: `scope` + `--workers > 1`, capture tĩnh của closure (Agent 0, 2026-12-14) | đã chốt | 11696 |
| VD-880 | Nghiệm thu sóng Async v2 phase B2/C2: `scope` + worker, async closure đầy đủ (Agent 0, 2026-12-14) | đã chốt | 11711 |
| VD-881 | Mở sóng Async v2 C3: sửa lỗi audit closure/scope sau R169 (Agent 0, 2026-12-15) | đã chốt | 11736 |
| VD-882 | Nghiệm thu `R170`/`ST-844c3`: sửa lỗi audit closure + scope (Agent 0, 2026-12-15) | đã chốt | 11753 |
| VD-883 | Sóng Pha 7 hiệu năng (`ST-857..860`, `VD-511`): mở sóng + kết quả A/B (Agent 0, 2026-12-15) | đã chốt | 11770 |
| VD-884 | Nghiệm thu `R171`: sóng Pha 7 hiệu năng `ST-857..860` (Agent 0, 2026-12-15) | đã chốt | 11806 |
| VD-885 | Sóng Pha 7 bổ sung `ST-861`: tách `fast_exec`, tối ưu vòng fast/stream (thay IC) (Agent 0, 2026-12-15) | đã chốt | 11820 |
| VD-886 | Nghiệm thu `R172`: đóng Pha 7 hiệu năng `ST-857..861` (Agent 0, 2026-12-15) | đã chốt | 11863 |
| VD-887 | Phát hành `v0.6.0`: Async v2 + Pha 7 hiệu năng, API-STD 420/27 (Agent 0, 2026-12-14) | đã chốt | 11880 |
| VD-888 | Sóng Pha 7 bổ sung `ST-863..865`: `str_transform`, `json_roundtrip`, `set_ops` (Agent 0, 2026-12-15) | đã chốt | 11917 |
| VD-889 | Nghiệm thu `R173`: sóng Pha 7 bổ sung `ST-863..865` (Agent 0, 2026-12-15) | đã chốt | 11966 |
| VD-890 | Sóng Pha 7 bổ sung `ST-866..867`: `set_ops` gộp vòng while + `fib_rec` guard/self-call (Agent 0, 2026-12-15) | đã chốt | 11984 |
| VD-891 | Nghiệm thu `R174`: sóng Pha 7 bổ sung `ST-866..867` (Agent 0, 2026-12-15) | đã chốt | 12036 |
| VD-892 | Phê duyệt tổng thể Kế hoạch Hoàn thiện Ngôn ngữ, Module DX, Stdlib & Công cụ (`ST-868..882`, `ADR-024`/`ADR-025`); hoãn tối ưu hiệu năng thêm (Agent 0, 2026-12-15) | đã chốt | 12052 |
| VD-893 | Sửa đổi `ADR-024` §2 (`ST-868`): cú pháp `use a, b` & `use prefix:` (bỏ `{}`), ghi rõ vì sao không có `use std.*` (Agent 0, 2026-12-15) | đã chốt | 12114 |
| VD-894 | Thiết kế lại sạch Hệ thống Module v2 (`ADR-024` / `ST-868` + `ST-868b`): cô lập `mod_id`, namespace mặc định, `as`, `from ... use`, `../` (Agent 0, 2026-12-15) | đã chốt | 12134 |
| VD-895 | Chốt Pha 4A (`ST-868..872`): Module v2, `pub(test)`, cảnh báo đa ngữ, Generic derives & upcast `T → dyn Trait` (Agent 0, 2026-12-15) | đã chốt | 12151 |
| VD-896 | Bổ sung Module v2.1 (`ST-872b`: `/` thống nhất + `pub use`, `ADR-024` §6) & Thiết kế lại Hệ sinh thái Gói/`vis.lock` v4/`visup` v2 (`ADR-026`, `ST-880..880c`) (Agent 0, 2026-12-15) | đã chốt | 12161 |
| VD-897 | Chốt `ST-873` (`ADR-027`): thêm `fs.read_raw`, `fs.write_raw`, `proc.run_out`, `proc.run_with_out` (`ProcOut`), CSPRNG Windows (Agent 0, 2026-12-15) | đã chốt | 12175 |
| VD-898 | Chốt `ST-874` (`ADR-028`): streaming O(1) RAM `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream` (Agent 0, 2026-12-15) | đã chốt | 12200 |
| VD-899 | Chốt `ST-875` (`ADR-029`): `std/bit` 7 phép bit & đọc/ghi `u16/u32/u64` LE/BE trên `std/bytes` (Agent 0, 2026-12-15) | đã chốt | 12217 |
| VD-900 | Chốt `ST-876` (`ADR-030`): `sqlite.transaction` tự `COMMIT`/`ROLLBACK` + `sqlite.as_bool` + `sqlite.row_map` (Agent 0, 2026-12-15) | đã chốt | 12233 |
| VD-901 | Chốt `ST-877` (`ADR-031`): `fs.temp_dir`/`fs.temp_file`, `proc.spawn` streaming & module `std/term` (Agent 0, 2026-12-15) | đã chốt | 12251 |
| VD-902 | Chốt kế hoạch Đóng gói Phát hành **`v0.7.0`** & nâng cấp Pha 5 (`ST-878..882`) (Agent 0 & Chủ dự án, 2026-12-15) | đã chốt | 12271 |
| VD-903 | Đại tu 100% sạch 0-legacy Hệ quản lý Gói, `vis.lock` v4 & `visup` v2 cho **`v0.7.0`** (Agent 0 & Chủ dự án, 2026-12-15) | đã chốt | 12290 |
| VD-904 | Chốt `ST-878` (`ADR-032`): `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench` & `time.monotonic_ns` (Agent 0, 2026-12-15) | đã chốt | 12306 |
| VD-905 | Chốt `ST-879`: Công cụ DX (`fmt --normalize-use`, LSP Module v2.1/`pub(test)`, REPL test, grammar VS Code, dogfood `use std:`, bin-hardening đợt 3 `-e`) | đã chốt | 12329 |
| VD-906 | Chốt `ST-880`: `vis.toml` v2 duy nhất, `$VIS_HOME` Atomic Store, `vis.lock` v4 TOML & Strict Loader đa major (Agent 0, 2026-12-15) | đã chốt | 12368 |
| VD-907 | Chốt `ST-880b`: CLI gói cấp 1, Sparse Index `vispkg-sparse2`, 4 nguồn, auto-sync & gỡ `--vm` (Agent 0, 2026-12-15) | đã chốt | 12380 |
| VD-908 | Chốt `ST-880c`: `visup` v2 thuần `$VIS_HOME`, kênh `visup-channel2`, đóng gói phát hành & viết lại tài liệu 5 ngữ (Agent 0, 2026-12-15) | đã chốt | 12395 |
| VD-909 | Chốt `ADR-033` (`ST-880d`: thay `pub(test)` → `pub(pkg)` + khoá cổng `entry` Phương án A) & duyệt mở Pha Phát hành **`v0.7.0`** (`ST-881`..`ST-882` READY) (Agent 0 & Chủ dự án, 2026-12-15) | đã chốt | 12408 |
| VD-910 | Chốt `ST-880d` (`ADR-033`): `pub(pkg)` 3 mức tầm nhìn, `pub(pkg) use/from` & khoá cổng `entry` Phương án A (Agent 2, 2026-12-15) | đã chốt | 12426 |
| VD-911 | Chốt `ST-881`: Pre-Freeze `v0.7.0` (bump `0.7.0`, tài liệu 5 ngữ, rà soát Module v2.1, 3-OS gates, soak/fuzz) (Agent 2, 2026-12-15) | đã chốt | 12438 |
| VD-912 | Chốt `ST-882`: Phát hành `v0.7.0` Latest (3-OS + VSIX, 13 asset `visup-channel2`, tag annotated, smoke 3 máy, web 5 ngữ) (Agent 2, 2026-12-15) | đã chốt | 12450 |
| VD-913 | Chốt sóng cứng hoá hậu `v0.7.0` ST-883..984: vá đúng đắn/bảo mật, trần tài nguyên, cache lớp 1, memo DAG, siết ST-935/939, ghi nguyên tử gói ST-949, chẩn đoán/HTTP/API gap/GC/nội suy và sửa lặt vặt ST-984 (Agent 2, 2026-12-16) | đã chốt | 12463 |
| VD-914 | Chốt chính sách chữ ký nguồn `url+`/`github:` (A2/U1′): chỉ `--require-sig` mới ép, sửa verify `duoc_mien=true` (Agent 2, 2026-12-16) | đã chốt | 12531 |
| VD-915 | Chốt `proc.spawn` áp hạn idle giữa hai dòng (không hạn sống toàn phiên), bổ sung ADR-031 §2 (Agent 2, 2026-12-16) | đã chốt | 12563 |
| VD-916 | Ghi nhận tồn dư mở: toàn vẹn cache bytecode lớp 2 (MAC) chưa đóng; giới hạn đã biết của ST-907 lớp 1 (Agent 2, 2026-12-16) | đã chốt | 12596 |
| VD-917 | Đợt siết bảo mật ST-935/ST-939: `cap[Net]` bỏ tự phát loopback, trần độ sâu JSON 512, trần khuếch đại regex, `fs.temp_*` qua cap ghi, registry kiểm chữ ký trước fast-path, tmp visup/bundle `create_new` (Agent 2, 2026-12-16) | đã chốt | 12626 |
| VD-918 | Ghi nguyên tử cho gói (ST-949): vendor staging bak-first theo từng gói, publish gom tmp-rename và dọn tmp mồ côi dưới khoá, `sua_toml` ghi nguyên tử dọn tmp khi lỗi ghi (Agent 2, 2026-12-16) | đã chốt | 12654 |
| VD-919 | Sóng chẩn đoán đa ngữ D1–D4: đóng kín `MsgId` runtime (ST-955), LSP dịch theo locale (ST-956 D2), `vis test/bench --lang` (ST-956 D4), `DivByZero` (ST-963) (Agent 2, 2026-12-16) | đã chốt | 12678 |
| VD-920 | HTTP server/client khung hình H0/H1/H2/H4 (ST-953): đếm header theo dòng, HEAD/204/304 không-thân, bộ giải chunked thuần byte chưa nối runtime, client không treo với đáp không-thân (Agent 2, 2026-12-16) | đã chốt | 12708 |
| VD-921 | `proc.run` đọc stdout/stderr song song kèm trần 8 MiB mỗi chiều (ST-950 Phần A); Phần B idle timeout chờ VD-915 (Agent 2, 2026-12-16) | đã chốt | 12741 |
| VD-922 | API-STD 457→461 (ST-975): thêm `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` bằng append cuối bảng StdId; `Option.unwrap`/`Result.unwrap`/`Result.unwrap_err`; `url.parse` port 0..=65535 (Agent 2, 2026-12-16) | đã chốt | 12760 |
| VD-923 | Nội suy chuỗi quote-aware ST-945: quét bare/escaped theo vùng, offset-map dịch span mảnh, bỏ đệm của `ha_manh`, hợp bản đồ theo ngăn xếp cho nội suy lồng (Agent 2, 2026-12-16) | đã chốt | 12781 |
| VD-924 | GC Pha 1A/1B ST-966: cache cây-con theo ptr trong `dem_container`, cắt lặp duyệt cạnh theo gốc ở Pha 1B, trần summary 128 kèm fallback duyệt cũ cho chuỗi sâu (Agent 2, 2026-12-16) | đã chốt | 12805 |
| VD-925 | Sửa lặt vặt và cứng hoá lưới test ST-984: pid tmp publish, staging vendor, `sua_toml` create_new, HTTP HEAD CL 0, test chẩn đoán/locale/proc.run và alias clippy (Agent 2, 2026-12-16) | đã chốt | 12835 |
| VD-926 | Chốt sóng cứng hoá hậu `v0.7.0` ST-993..1166 (R185): 172 ID / 185 commit ST, siết đúng đắn-bảo-mật-IO có trần/HTTP/TOML/LSP/gói/chẩn đoán, cổng `gate --fast` + `vis-diff 100k lech=0` (Agent 2, 2026-12-16) | đã chốt | 12868 |
| VD-927 | Định hướng `v0.8.0`: bản sạch nợ và chín công thái học trước `1.0` (Agent 0, 2026-12-16) | đã chốt | 12910 |
| VD-928 | A0 chốt 2026-12-16: **không làm `vis migrate`** và **bỏ qua tương thích 0.7** | đã chốt | 12954 |
| VD-929 | A0 (antigravity-planner) chốt kế hoạch thực thi hậu `v0.8.0` (đích `v0.9.0`) và sửa cổng tài liệu/sổ (2026-12-17) | đã chốt | 12961 |
| VD-930 | Agent 2 tiếp tục sóng `0.10.0`: chốt sự thật tài liệu, cổng chống trôi phiên bản & hợp đồng mô hình lỗi (2026-12-18) | đã chốt | 12976 |
| VD-931 | Agent 2 chốt sóng `0.10-1`: vá review `0.10-0`, siết cổng drift phiên bản và dọn drift tài liệu/web (2026-12-18) | đã chốt | 13000 |
| VD-932 | Agent 2 chốt sóng `0.10-2`: vá lỗi biên runtime/công cụ/phát hiện từ recon 0.9 (2026-12-18) | đã chốt | 13024 |
| VD-933 | Agent 2 chốt sóng `0.10-3`: đa ngữ hoá tiêu đề gợi ý sửa CLI/LSP (2026-12-18) | đã chốt | 13047 |
| VD-934 | Agent 2 chốt sóng `0.10-4`: đồng bộ `examples.json` web và vá NIT review `0.10-2`/`0.10-3` (2026-12-18) | đã chốt | 13062 |
| VD-935 | Agent 2 chốt sóng `0.10-5`: vá lỗi LSP/REPL/CLI/vish-edit/vis-fmt/loader từ audit đọc-only (2026-12-18) | đã chốt | 13079 |
| VD-936 | Agent 2 chốt sóng `0.10-6`: vá BLOCKER review `0.10-5` và các lỗi an toàn tooling/vis-up/CLI (2026-12-18) | đã chốt | 13104 |
| VD-937 | A0 (phiên chính theo uỷ quyền chủ dự án 2026-12-18): tự phê duyệt bàn giao 2026-12-18, sửa SPEC và mở đường `0.10.0` | đã chốt | 13126 |
| VD-938 | Agent 2 chốt sóng `0.10-7`: vá nốt 8 finding tooling còn lại theo Q3-A (`VD-937`) (2026-12-18) | đã chốt | 13156 |
| VD-939 | Phát hành `v0.10.0`: vá audit runtime/http, vá finding 3-OS Pre-Freeze, tag local và push theo uỷ quyền chủ dự án (2026-12-18) | đã chốt | 13179 |
| VD-940 | Mở Sóng 0.11.0: dọn tài liệu, tổ chức đa ngôn ngữ ưu tiên tiếng Anh, tối ưu kiến trúc web và loại bỏ thành phần trùng lặp (Agent 0/2, 2026-12-18) | đã chốt | 13229 |
| VD-941 | Phát hành `v0.11.0`: dọn tài liệu đa ngôn ngữ ưu tiên tiếng Anh, tối ưu web và đồng bộ phổ phát hành (Agent 0/2, 2026-12-18) | đã chốt | 13260 |
| VD-942 | Điều chỉnh chiến lược `0.11.0`: tiếng Việt là chuẩn, giữ đủ 5 ngữ, cấu trúc docs/vi|en|ja|zh|ko + archive (Agent 0/2, 2026-12-18) | đã chốt | 13278 |
| VD-943 | Phát hành `v0.11.0` (bản cuối): tài liệu tiếng Việt là chuẩn, giữ đủ 5 ngữ, tối ưu web (Agent 0/2, 2026-12-18) | đã chốt | 13300 |
| VD-944 | Tài liệu web một nguồn + tinh gọn quy trình còn Agent 0/2, bỏ vai Agent 0 của antigravity-planner (Agent 2/Agent 0 theo uỷ quyền, 2026-12-18) | đã chốt | 13315 |
| VD-945 | Agent 0 chốt Q1–Q4 gói VD-944: dời tag local theo điều kiện, bỏ vai Agent 0 của antigravity-planner, giữ phạm vi web + sổ lớn và mở backlog sau 1.0.0 (Agent 0/Agent 2, 2026-12-18) | đã chốt | 13327 |
| VD-946 | Admin dashboard đồng bộ múi giờ theo trình duyệt qua cookie `vis-tz` (Agent 2 theo yêu cầu chủ dự án, 2026-12-18) | đã chốt | 13339 |
| VD-947 | Ngôn ngữ SSR hoàn toàn (giảm JS), nút GitHub theo ngôn ngữ và admin timezone chọn máy chủ/tên IANA (Agent 2 theo yêu cầu chủ dự án, 2026-12-18) | đã chốt | 13351 |
| VD-948 | Chủ dự án uỷ quyền push `v0.11.0` sau test web, build và kiểm tra phát hành xanh (Agent 2, 2026-12-18) | đã chốt | 13362 |
| VD-949 | Phát hành GitHub Release `v0.11.0` (Latest, 14 asset, ký Ed25519) và deploy website `build-20261218133646` (Agent 2 theo yêu cầu chủ dự án, 2026-12-18) | đã chốt | 13369 |
| VD-950 | Không vội `1.0.0`; tiếp tục dòng 0.x và chốt kế hoạch phát triển `v0.12.0` (Agent 0, 2026-12-18) | đã chốt | 13380 |
| VD-951 | ST-1296: đặt lại VM safety fuel theo từng yêu cầu HTTP, giữ ngân sách ngữ nghĩa tích lũy (Agent 0, 2026-12-18) | đã chốt | 13391 |
| VD-952 | Sóng bổ sung `0.12-5`: `PathLike` cho std/fs+std/path, tìm kiếm tài liệu web, nốt hiệu năng Pha 8 (Agent 0, 2026-12-18) | đã chốt | 13397 |
| VD-953 | Sóng bổ sung `0.12-6`: `PathLike` cho SQLite, LSP `documentLink`, `vis doc --std --search` (Agent 0, 2026-12-18) | đã chốt | 13413 |
| VD-954 | Sóng `0.12-6` mở rộng: `PathLike` cho `cwd` của `proc.*`, LSP `semanticTokens/range` (Agent 0, 2026-12-18) | đã chốt | 13423 |
| VD-955 | LSP `codeAction` `source.organizeImports` dùng formatter `--normalize-use` (Agent 0, 2026-12-18) | đã chốt | 13432 |
| VD-956 | Sóng bổ sung `0.12-7`: REPL `:doc` khai báo phiên, LSP `signatureHelp` phương thức, `documentLink` URL (Agent 0, 2026-12-18) | đã chốt | 13439 |
| VD-957 | Sóng bổ sung `0.12-8`: REPL Tab hoàn thành đối số `:doc` (Agent 0, 2026-12-18) | đã chốt | 13449 |
| VD-958 | Sóng bổ sung `0.12-9`: tìm kiếm nhiều từ khoá AND cho `vis explain --search` và `vis doc --std --search` (Agent 0, 2026-12-18/19) | đã chốt | 13457 |
| VD-959 | Sóng bổ sung `0.12-10`: `vis explain --search` tìm cả mô tả dài `cause`/`fix` (Agent 0, 2026-12-18/19) | đã chốt | 13466 |
| VD-960 | Sóng bổ sung `0.12-11`: `PathLike` cho `cmd` của `proc.*`, LSP completion đường dẫn module (Agent 0, 2026-12-18/19) | đã chốt | 13473 |
| VD-961 | Sóng bổ sung `0.12-12`: `vis doc --std --methods` liệt kê 85 phương thức lõi (Agent 0, 2026-12-18/19) | đã chốt | 13482 |
| VD-962 | Sóng bổ sung `0.12-13`: lọc receiver cho `vis doc --std --methods`, query `workspace/symbol` không phân biệt hoa/thường/AND (Agent 0, 2026-12-19) | đã chốt | 13489 |
| VD-963 | Sóng bổ sung `0.12-14`: LSP `foldingRange` gộp cụm chú thích liên tiếp (Agent 0, 2026-12-19) | đã chốt | 13498 |
| VD-964 | Sóng bổ sung `0.12-15`: LSP `signatureHelp` cho hàm `std/<module>` và phương thức lõi/sugar (Agent 0, 2026-12-19) | đã chốt | 13505 |
| VD-965 | Sóng bổ sung `0.12-16`: LSP `hover` hàm `std/<module>` gọi qua module (Agent 0, 2026-12-19) | đã chốt | 13512 |
| VD-966 | Sóng bổ sung `0.12-17`: REPL `:doc <receiver>.` liệt kê thành viên (Agent 0, 2026-12-19) | đã chốt | 13519 |
| VD-967 | Sóng bổ sung `0.12-18`: LSP `definition` trên đường dẫn module địa phương (Agent 0, 2026-12-19) | đã chốt | 13526 |
| VD-968 | Sóng bổ sung `0.12-19`: ổn định phép đo deadline test `st972_chunked` (Agent 0, 2026-12-19) | đã chốt | 13533 |
| VD-969 | Sóng bổ sung `0.12-20`: REPL `:doc Type.field` và `:doc Enum.Variant` (Agent 0, 2026-12-19) | đã chốt | 13540 |
| VD-970 | Sóng bổ sung `0.12-21`: REPL Tab `:doc` hoàn thành trường bản ghi/biến thể enum (Agent 0, 2026-12-19) | đã chốt | 13547 |
| VD-971 | Sóng bổ sung `0.12-22`: `vis bench --filter` không phân biệt hoa/thường + nhiều từ AND (Agent 0, 2026-12-19) | đã chốt | 13554 |
| VD-972 | Sóng bổ sung `0.12-23`: LSP `hover` tên module chuẩn `std/<module>` (Agent 0, 2026-12-19) | đã chốt | 13561 |
| VD-973 | Sóng bổ sung `0.12-24`: LSP `hover` thành viên namespace module đã `use` (Agent 0, 2026-12-19) | đã chốt | 13568 |
| VD-974 | Sóng bổ sung `0.12-25`: LSP `signatureHelp` hàm nhập từ module (Agent 0, 2026-12-19) | đã chốt | 13575 |
| VD-975 | Sóng bổ sung `0.12-26`: LSP `foldingRange` khối điều khiển nhiều dòng (Agent 0, 2026-12-19) | đã chốt | 13582 |
| VD-976 | Sóng bổ sung `0.12-27`: `vis test --filter` không phân biệt hoa/thường + nhiều từ AND (Agent 0, 2026-12-19) | đã chốt | 13589 |
| VD-977 | Sóng bổ sung `0.12-28`: LSP completion tên hàm sau `from std/<module> use` (Agent 0, 2026-12-19) | đã chốt | 13596 |
| VD-978 | Sóng bổ sung `0.12-29`: LSP completion item module địa phương sau `from` (Agent 0, 2026-12-19) | đã chốt | 13603 |
| VD-979 | Sóng bổ sung `0.12-30`: LSP `hover` + `signatureHelp` cho builtin `panic` (Agent 0, 2026-12-19) | đã chốt | 13610 |
| VD-980 | Sóng bổ sung `0.12-31`: LSP `hover` tên module địa phương trong `use`/`from` (Agent 0, 2026-12-19) | đã chốt | 13617 |
| VD-981 | Sóng bổ sung `0.12-32`: LSP `workspace/symbol` trả cả ký hiệu lồng (Agent 0, 2026-12-19) | đã chốt | 13624 |
| VD-982 | Sóng bổ sung `0.12-33`: LSP `foldingRange` thêm nhánh `elif`/`else`/`match arm` (Agent 0, 2026-12-19) | đã chốt | 13631 |
| VD-983 | Sóng bổ sung `0.12-34`: LSP `hover` item nhập từ module (chữ ký sạch + nguồn) (Agent 0, 2026-12-19) | đã chốt | 13638 |
| VD-984 | Sóng bổ sung `0.12-35`: LSP `hover` namespace alias (`use … as`) (Agent 0, 2026-12-19) | đã chốt | 13645 |
| VD-985 | Sóng bổ sung `0.12-36`: LSP detail/hover/signatureHelp giữ đúng loại `cmd`/`async`/`test`/`bench` (Agent 0, 2026-12-19) | đã chốt | 13652 |
| VD-986 | Sóng bổ sung `0.12-37`: `vis doc <path> --search` lọc item tài liệu nguồn (Agent 0, 2026-12-19) | đã chốt | 13659 |
| VD-987 | Sóng bổ sung `0.12-38`: LSP completion biến thể enum sau `TenEnum.` (Agent 0, 2026-12-19) | đã chốt | 13666 |
| VD-988 | Sóng bổ sung `0.12-39`: LSP hover/signatureHelp cho `extern cmd` đủ tham số `--tên`/`...rest` (Agent 0, 2026-12-19) | đã chốt | 13673 |
| VD-989 | Sóng bổ sung `0.12-40`: REPL `:doc <Enum>.` liệt kê biến thể enum (Agent 0, 2026-12-19) | đã chốt | 13680 |
| VD-990 | Sóng bổ sung `0.12-41`: REPL `:doc <extern cmd>` giữ đủ `--tên`/`...rest: T` (Agent 0, 2026-12-19) | đã chốt | 13687 |
| VD-991 | Sóng bổ sung `0.12-42`: LSP hover/signatureHelp giữ `--tên`/`...rest: T` cho tham số hàm (Agent 0, 2026-12-19) | đã chốt | 13694 |
| VD-992 | Sóng bổ sung `0.12-43`: REPL `:doc std.` liệt kê module chuẩn kèm số hàm (Agent 0, 2026-12-19) | đã chốt | 13701 |
| VD-993 | Sóng bổ sung `0.12-44`: LSP completion trường bản ghi trong literal `Ten { ...` (Agent 0, 2026-12-19) | đã chốt | 13708 |
| VD-994 | Sóng bổ sung `0.12-45`: LSP hover trường bản ghi trong literal xác định đúng chủ (Agent 0, 2026-12-19) | đã chốt | 13715 |
| VD-995 | Sóng bổ sung `0.12-46`: LSP `definition` nhãn trường trong literal nhảy đúng chủ bản ghi (Agent 0, 2026-12-19) | đã chốt | 13722 |
| VD-996 | Sóng bổ sung `0.12-47`: LSP `signatureHelp` hàm dựng biến thể enum có trường (Agent 0, 2026-12-19) | đã chốt | 13729 |
| VD-997 | Sóng bổ sung `0.12-48`: LSP hover biến thể enum có trường hiện chữ ký đầy đủ (Agent 0, 2026-12-19) | đã chốt | 13736 |
| VD-998 | Sóng bổ sung `0.12-49`: LSP `definition` biến thể enum nhảy đúng chủ dù trùng tên (Agent 0, 2026-12-19) | đã chốt | 13743 |
| VD-999 | Sóng bổ sung `0.12-50`: REPL `:doc std.<module>[.<fn>]` bí danh module chuẩn (Agent 0, 2026-12-19) | đã chốt | 13750 |
| VD-1000 | Chốt phát hành `v0.12.0` và chuyển sang lập kế hoạch `v0.13.0` (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13757 |
| VD-1001 | Kế hoạch `v0.13.0`: chuyên đề `ref[T]`/`weak[T]` sau ADR, giữ dòng `0.x` (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13768 |
| VD-1002 | `antigravity-planner` mặc định dùng `gemini-helium-xhigh` (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13775 |
| VD-1003 | Gia cố test timeout cây cháu cho macOS: nới timeout fixture 1500ms (ST-1367, Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13781 |
| VD-1004 | Sửa tương thích Windows cho path.join_all/join và sua_lien trong Pre-Freeze 0.12.0 (ST-1368, Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13788 |
| VD-1005 | Phát hành `v0.12.0` hoàn tất: tag/push, GitHub Release `Latest` 14 asset ký, deploy web và E2E live (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13795 |
| VD-1006 | Phân tích lại kế hoạch `v0.13.0`: bản feature-complete hướng `1.0.0`, phá vỡ tương thích có kiểm soát, chỉ tag `0.13.0` (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13804 |
| VD-1007 | Chủ dự án chấp thuận triển khai kế hoạch `v0.13.0`; chốt `ADR-035..ADR-041` và mở sóng thực thi (Agent 0 + Agent 2, 2026-12-19) | đã chốt | 13817 |
| VD-1008 | Phát hành `v0.13.0` (bản feature-complete hướng `1.0.0`, chỉ tag `0.13.0`, phá vỡ tương thích có kiểm soát) — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13824 |
| VD-1009 | Hoàn tất phát hành `v0.13.0`: tag/push, GitHub Release `Latest` 14 asset ký, E2E live, deploy web và ghi nhận sửa lỗi Pre-Freeze — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13833 |
| VD-1010 | Mục tiêu giai đoạn tiếp theo: triển khai đủ cả bộ kiểu thời gian + múi giờ/DST trong `v0.14.0`, phát hành, rồi lập kế hoạch các bản tiếp theo tới 10:00 JST thứ Hai 2026-12-21 — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13841 |
| VD-1011 | Chốt phát hành `v0.14.0`: bản bổ sung bộ kiểu thời gian hạng nhất + múi giờ IANA/DST + TOML local date-time (chỉ tag `v0.14.0`) — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13850 |
| VD-1012 | Hoàn tất phát hành `v0.14.0`: tag/push, GitHub Release `Latest` 14 asset ký Ed25519, E2E live, deploy web + live check — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13858 |
| VD-1013 | Bản thảo kế hoạch `v0.15.0` (hardening & production readiness) và lộ trình `v0.16.0` → `1.0.0` sau phát hành `v0.14.0` — chủ dự án + Agent 2, 2026-12-19 | đã chốt | 13865 |
| VD-1014 | Chủ dự án giao Agent 0/Agent 2 quyền quyết định và triển khai các cải tiến tiếp theo (hiệu năng, ổn định, công thái học, bảo mật), cho phép refactor phá vỡ tương thích cũ — chủ dự án, 2026-12-19 | đã chốt | 13871 |
| VD-1015 | `defer` chạy LIFO khi trap/`panic` (giữ trap gốc); `Pending` chỉ treo; đồng nhất interp/frame/VM — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13880 |
| VD-1016 | `Error` có `kind`/`code` máy đọc được, giữ cú pháp 3 trường cũ; `Result.context` kế thừa `kind`/`code` — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13890 |
| VD-1017 | `std/sync` MVP: `AtomicInt`/`AtomicBool`/`Mutex` closure-scoped, `Value::Sync` 32B, `API-STD = 579/35` — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13900 |
| VD-1018 | Bổ sung `std/sync` `RwLock`/`Once` closure-scoped; `API-STD = 584/35` — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13906 |
| VD-1019 | `std/sync` thêm `WaitGroup` (4 hàm); `API-STD = 588/35` — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13912 |
| VD-1020 | `stream.flat_map` nhận callback trả `stream[U]` (bung lười từng phần tử) — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13918 |
| VD-1021 | `std/sync` thêm `Semaphore` (3 hàm); `API-STD = 591/35` — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13924 |
| VD-1022 | `CycleTracker` thu hồi chu trình `ref[T]` (thêm `Ref` vào trial-deletion) — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13930 |
| VD-1023 | `vis test` fixture `after_each` chạy cả khi test trap (sinh `defer after_each()`) — Agent 0/2 theo `VD-1014`, 2026-12-19 | đã chốt | 13936 |
| VD-1024 | Hoàn tất phân loại `Error.kind`/`code` toàn bộ stdlib (helper còn lại + `fs_net/dispatch.rs`) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13942 |
| VD-1025 | Mở rộng `bin/vis-bench` lên 11 chương trình (thêm stream/sync/ref) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13948 |
| VD-1026 | `std/crypto` thêm BLAKE3 keyed (`blake3_keyed`/`blake3_keyed_bytes`); `API-STD = 593/35` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13954 |
| VD-1027 | `vis lint --fix` sửa thêm `L001 unused-var` (đổi tên `_tên`) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13960 |
| VD-1028 | Guard SSRF/DNS-pinning tùy chọn `VIS_SSRF_GUARD` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13966 |
| VD-1029 | HTTP server SSE streaming `http.sse(stream[str])`; `API-STD = 594/35` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13972 |
| VD-1030 | Graceful drain `http.serve` qua header nội bộ `X-Vis-Shutdown` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13979 |
| VD-1031 | HTTP server event loop không ngủ 1 ms khi kết nối có tiến triển — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13986 |
| VD-1032 | Hook tín hiệu OS (`SIGINT`/`SIGTERM`/Ctrl-C) cho `http.serve` drain — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 13993 |
| VD-1033 | Audit `cap[Net]` fail-closed toàn module (test + tài liệu bảo mật) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14000 |
| VD-1034 | Huỷ hợp tác tại safe point 1024 bước khi có tín hiệu dừng mềm — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14006 |
| VD-1035 | Stress 100 plugin ác ý (vòng lặp vô hạn + phình bộ nhớ) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14013 |
| VD-1036 | Nhịp nghỉ thích nghi HTTP server (100 µs trong 20 ms sau hoạt động, 1 ms khi nhàn rỗi) — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14020 |
| VD-1037 | Cú pháp `select:` cho nhiều kênh/timer/else/guard — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14027 |
| VD-1038 | `select:` hỗ trợ nhánh `await <Task[T]>` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14034 |
| VD-1039 | Dự thảo hướng dẫn nâng cấp `0.14 → 0.15` — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14041 |
| VD-1040 | Chuẩn bị phát hành `v0.15.0`: bump phiên bản, cache, đồng bộ tài liệu 5 ngữ — Agent 0/2 theo `VD-1014`, 2026-12-20 | đã chốt | 14048 |
| VD-1041 | Hoàn tất phát hành `v0.15.0` (tag, Release, E2E, deploy web) — Agent 0/2 theo `VD-1014`, 2026-12-21 | đã chốt | 14055 |
| VD-1042 | Mục tiêu giai đoạn tiếp theo tới 10:00 JST thứ Ba 2026-12-22 — Agent 0/2 theo `VD-1014`, 2026-12-21 | đã chốt | 14062 |
| VD-1043 | `http.parse_multipart(content_type, body)` cho `multipart/form-data` văn bản — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14069 |
| VD-1044 | Tối ưu `stream.fold` trên VM (`Host::call_2` + `TinyLambda` 2 tham số) — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14077 |
| VD-1045 | `http.get_bytes`/`http.get_bytes_timeout` (GET nhị phân) — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14085 |
| VD-1046 | Async reactor cho `http.get_bytes`/`http.get_bytes_timeout` — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14093 |
| VD-1047 | Tối ưu `json.get_path*` bằng mượn node con — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14101 |
| VD-1048 | `vis lint --fix` sửa `L003 unused-import` đơn dòng — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14109 |
| VD-1049 | `http.get_bytes*` sync ≡ async thông điệp lỗi + test redirect/gzip/loop — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14116 |
| VD-1050 | Tối ưu `toml.decode` bằng tiêu thụ cây `Node` + nội bộ hoá tên `Json` — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14123 |
| VD-1051 | Fuzz decoder `json`/`toml`/`ini` + sửa lỗi INI NUL/quote — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-21 | đã chốt | 14131 |
| VD-1052 | `http.parse_multipart` hỗ trợ `filename*` RFC 5987 UTF-8 + obs-fold — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-22 | đã chốt | 14139 |
| VD-1053 | `vis-state-check` khoá máy các hằng đóng băng cho `1.0.0` — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-22 | đã chốt | 14146 |
| VD-1054 | Không dùng phiên bản `1.0.0`; nếu cần thêm bản mới dùng `0.17.0` — chủ dự án, 2026-12-22 | đã chốt | 14153 |
| VD-1055 | Tối ưu `toml.encode` ghi trực tiếp vào chuỗi đích — Agent 0/2 theo `VD-1042`/`VD-1014`, 2026-12-23 | đã chốt | 14159 |
| VD-1056 | Chuỗi phát hành `0.x` tăng dần tới 10:00 JST thứ Hai 2026-12-28 — chủ dự án, 2026-12-25 | đã chốt | 14167 |
| VD-1057 | Hoàn tất phát hành `v0.16.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14174 |
| VD-1058 | Phạm vi `v0.17.0`: `http.request_bytes`/`http.request_bytes_timeout` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14181 |
| VD-1059 | Hoàn tất phát hành `v0.17.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14188 |
| VD-1060 | Phạm vi `v0.18.0`: `http.get_resp_bytes`/`get_resp_bytes_timeout` + tối ưu giải mã base64 — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14195 |
| VD-1061 | Hoàn tất phát hành `v0.18.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14202 |
| VD-1062 | Phạm vi `v0.19.0`: `base64.encode_url_bytes`/`decode_url_bytes` + tối ưu mã hoá base64/hex — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14208 |
| VD-1063 | Hoàn tất phát hành `v0.19.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14215 |
| VD-1064 | Phạm vi `v0.20.0`: `compress.deflate_encode`/`deflate_decode` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14221 |
| VD-1065 | Hoàn tất phát hành `v0.20.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14228 |
| VD-1066 | Phạm vi `v0.21.0`: `compress.{gzip,zlib,deflate}_encode_level(bytes, level)` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14234 |
| VD-1067 | Hoàn tất phát hành `v0.21.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14241 |
| VD-1068 | Phạm vi `v0.22.0`: `base64.encode_url_str`/`decode_url_str` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14247 |
| VD-1069 | Hoàn tất phát hành `v0.22.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14254 |
| VD-1070 | Phạm vi `v0.23.0`: `bytes.split`/`bytes.replace` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14260 |
| VD-1071 | Hoàn tất phát hành `v0.23.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14267 |
| VD-1072 | Phạm vi `v0.24.0`: `bytes.join`/`split_once`/`rsplit_once` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14273 |
| VD-1073 | Hoàn tất phát hành `v0.24.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14280 |
| VD-1074 | Phạm vi `v0.25.0`: `bytes.rsplit`/`replace_first`/`replace_last` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14286 |
| VD-1075 | Hoàn tất phát hành `v0.25.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14293 |
| VD-1076 | Phạm vi `v0.26.0`: `bytes.trim`/`trim_start`/`trim_end` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14299 |
| VD-1077 | Hoàn tất phát hành `v0.26.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14306 |
| VD-1078 | Phạm vi `v0.27.0`: `bytes.last_index_of`/`contains`/`count` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14312 |
| VD-1079 | Hoàn tất phát hành `v0.27.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14319 |
| VD-1080 | Phạm vi `v0.28.0`: `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14325 |
| VD-1081 | Hoàn tất phát hành `v0.28.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14332 |
| VD-1082 | Phạm vi `v0.29.0`: `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14338 |
| VD-1083 | Hoàn tất phát hành `v0.29.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14345 |
| VD-1084 | Phạm vi `v0.30.0`: `bytes.splitn`/`bytes.replace_n` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14351 |
| VD-1085 | Hoàn tất phát hành `v0.30.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14356 |
| VD-1086 | Phạm vi `v0.31.0`: `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14362 |
| VD-1087 | Hoàn tất phát hành `v0.31.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14367 |
| VD-1088 | Phạm vi `v0.32.0`: `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14373 |
| VD-1089 | Hoàn tất phát hành `v0.32.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14378 |
| VD-1090 | Phạm vi `v0.33.0`: `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14384 |
| VD-1091 | Hoàn tất phát hành `v0.33.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14389 |
| VD-1092 | Phạm vi `v0.34.0`: `bytes.count_ignore_ascii_case` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14395 |
| VD-1093 | Hoàn tất phát hành `v0.34.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14400 |
| VD-1094 | Phạm vi `v0.35.0`: `bytes.rsplitn` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14406 |
| VD-1095 | Hoàn tất phát hành `v0.35.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14411 |
| VD-1096 | Phạm vi `v0.36.0`: `bytes.split_inclusive` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14417 |
| VD-1097 | Hoàn tất phát hành `v0.36.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14422 |
| VD-1098 | Phạm vi `v0.37.0`: `bytes.split_terminator` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14428 |
| VD-1099 | Hoàn tất phát hành `v0.37.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14433 |
| VD-1100 | Phạm vi `v0.38.0`: `bytes.is_ascii*` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14439 |
| VD-1101 | Hoàn tất phát hành `v0.38.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14444 |
| VD-1102 | Phạm vi `v0.39.0`: `bytes.is_ascii_*` lớp phân loại — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14450 |
| VD-1103 | Hoàn tất phát hành `v0.39.0` — Agent 0/2 theo `VD-1056`, 2026-12-25 | đã chốt | 14455 |
| VD-1104 | Phạm vi `v0.40.0`: `bytes.is_empty`/`repeat`/`reverse` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14461 |
| VD-1105 | Hoàn tất phát hành `v0.40.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14466 |
| VD-1106 | Phạm vi `v0.41.0`: `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14472 |
| VD-1107 | Hoàn tất phát hành `v0.41.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14477 |
| VD-1108 | Phạm vi `v0.42.0`: `bytes.chunks`/`bytes.windows` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14483 |
| VD-1109 | Hoàn tất phát hành `v0.42.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14488 |
| VD-1110 | Phạm vi `v0.43.0`: `bytes.chunks_exact`/`bytes.rchunks` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14494 |
| VD-1111 | Hoàn tất phát hành `v0.43.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14499 |
| VD-1112 | Phạm vi `v0.44.0`: refactor `stream_pull` (kiến trúc & hiệu năng, API giữ 665/35) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14505 |
| VD-1113 | Hoàn tất phát hành `v0.44.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14510 |
| VD-1114 | Phạm vi `v0.45.0`: nội suy chuỗi ghi trực tiếp buffer (`show_into`, kiến trúc & hiệu năng, API giữ 665/35) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14516 |
| VD-1115 | Hoàn tất phát hành `v0.45.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14521 |
| VD-1116 | Phạm vi `v0.46.0`: định dạng `Show`/JSON không cấp phát tạm — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14527 |
| VD-1117 | Hoàn tất phát hành `v0.46.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14534 |
| VD-1118 | Phạm vi `v0.47.0`: băm FNV cho môi trường ký hiệu interpreter (`EnvMap`) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14540 |
| VD-1119 | Hoàn tất phát hành `v0.47.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14547 |
| VD-1120 | Phạm vi `v0.48.0`: fast-path ngân sách tắt + `#[inline]` `charge` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14553 |
| VD-1121 | Hoàn tất phát hành `v0.48.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14560 |
| VD-1122 | Phạm vi `v0.49.0`: đường nóng interpreter (worker_tick guard + index nhanh) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14566 |
| VD-1123 | Hoàn tất phát hành `v0.49.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14573 |
| VD-1124 | Phạm vi `v0.50.0`: băm FNV cho các bảng ký hiệu nội bộ interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14579 |
| VD-1125 | Hoàn tất phát hành `v0.50.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14586 |
| VD-1126 | Phạm vi `v0.51.0`: đường nhanh `assign_depth` cho gán `xs[i] = v` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14592 |
| VD-1127 | Hoàn tất phát hành `v0.51.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14599 |
| VD-1128 | Phạm vi `v0.52.0`: đường nhanh `int op int` cho `+`/`-`/`*` ở evaluator interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14605 |
| VD-1129 | Hoàn tất phát hành `v0.52.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14612 |
| VD-1130 | Phạm vi `v0.53.0`: đường nhanh gán biến `var` đơn + `#[inline]` value-ops — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14618 |
| VD-1131 | Hoàn tất phát hành `v0.53.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14625 |
| VD-1132 | VD-1132 — Phạm vi `v0.54.0`: đường nhanh `x = x + rhs` trong `HStmt::Assign` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14631 |
| VD-1133 | Hoàn tất phát hành `v0.54.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14638 |
| VD-1134 | Phạm vi `v0.55.0`: chụp trạng thái ngân sách vào `Interp` để bỏ `charge` khi ngân sách tắt — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14644 |
| VD-1135 | Hoàn tất phát hành `v0.55.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14651 |
| VD-1136 | Phạm vi `v0.56.0`: tách `charge` thành fast path inline + `charge_cham` `#[inline(never)]` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14657 |
| VD-1137 | Hoàn tất phát hành `v0.56.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14664 |
| VD-1138 | Phạm vi `v0.57.0`: guard `steps & 1023` inline cho `worker_tick` + `worker_tick_cham` `#[inline(never)]` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14670 |
| VD-1139 | Hoàn tất phát hành `v0.57.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14677 |
| VD-1140 | Phạm vi `v0.58.0`: cấp phát sẵn bộ đệm cho nội suy chuỗi `HExpr::Interp` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14683 |
| VD-1141 | Hoàn tất phát hành `v0.58.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14690 |
| VD-1142 | Phạm vi `v0.59.0`: đường nhanh so sánh `int op int` và `%` không âm trong `HExpr::Bin` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14696 |
| VD-1143 | Hoàn tất phát hành `v0.59.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14703 |
| VD-1144 | Phạm vi `v0.60.0`: ước lượng sức chứa O(1) cho nội suy chuỗi `HExpr::Interp` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14709 |
| VD-1145 | Hoàn tất phát hành `v0.60.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14716 |
| VD-1146 | Phạm vi `v0.61.0`: ghi trực tiếp ô env cho `xs[i] = v` (`list`/`map`) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14722 |
| VD-1147 | Hoàn tất phát hành `v0.61.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14729 |
| VD-1148 | Phạm vi `v0.62.0`: đường nhanh đọc literal số nguyên thập phân + bỏ cấp phát float không `_` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14735 |
| VD-1149 | Hoàn tất phát hành `v0.62.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14742 |
| VD-1150 | Phạm vi `v0.63.0`: đường nhanh gán ghép `x += rhs` trên biến đơn — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14748 |
| VD-1151 | Hoàn tất phát hành `v0.63.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14755 |
| VD-1152 | Phạm vi `v0.64.0`: đường nhanh `.len()` không đối số trên giá trị dựng sẵn — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14761 |
| VD-1153 | Hoàn tất phát hành `v0.64.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14768 |
| VD-1154 | Phạm vi `v0.65.0`: đường nhanh `map.get(k)`/`map.has(k)` một đối số — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14774 |
| VD-1155 | Hoàn tất phát hành `v0.65.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14781 |
| VD-1156 | Phạm vi `v0.66.0`: `.len()` chuỗi ASCII nhanh trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14787 |
| VD-1157 | Hoàn tất phát hành `v0.66.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14794 |
| VD-1158 | Phạm vi `v0.67.0`: đường nhanh `.is_empty()` không đối số — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14800 |
| VD-1159 | Hoàn tất phát hành `v0.67.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14807 |
| VD-1160 | Phạm vi `v0.68.0`: đường nhanh `set.has(k)` một đối số — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14813 |
| VD-1161 | Hoàn tất phát hành `v0.68.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14820 |
| VD-1162 | Phạm vi `v0.69.0`: đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14826 |
| VD-1163 | Hoàn tất phát hành `v0.69.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14833 |
| VD-1164 | Phạm vi `v0.70.0`: pool `Vec` tạm cho `call_hfn_than` (bỏ `HashSet` SipHash mỗi lời gọi hàm tên) — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14839 |
| VD-1165 | Hoàn tất phát hành `v0.70.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14846 |
| VD-1166 | Phạm vi `v0.71.0`: đường nhanh `list.push(v)` một đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14852 |
| VD-1167 | Hoàn tất phát hành `v0.71.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14859 |
| VD-1168 | Phạm vi `v0.72.0`: đường nhanh `set.add(v)`/`set.remove(v)` một đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14865 |
| VD-1169 | Hoàn tất phát hành `v0.72.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14872 |
| VD-1170 | Phạm vi `v0.73.0`: tra `sig_of(std/*)` O(1) qua `StdId::from_name` thay quét tuyến tính — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14878 |
| VD-1171 | Hoàn tất phát hành `v0.73.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14885 |
| VD-1172 | Phạm vi `v0.74.0`: đường nhanh `str.contains(sub)` một đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14891 |
| VD-1173 | Hoàn tất phát hành `v0.74.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14898 |
| VD-1174 | Phạm vi `v0.75.0`: đường nhanh `str.starts_with`/`str.ends_with` một đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14904 |
| VD-1175 | Hoàn tất phát hành `v0.75.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14911 |
| VD-1176 | Phạm vi `v0.76.0`: đường nhanh `str.is_ascii()` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14917 |
| VD-1177 | Hoàn tất phát hành `v0.76.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14924 |
| VD-1178 | Phạm vi `v0.77.0`: đường nhanh họ vị từ `str` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14930 |
| VD-1179 | Hoàn tất phát hành `v0.77.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14937 |
| VD-1180 | Phạm vi `v0.78.0`: đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14943 |
| VD-1181 | Hoàn tất phát hành `v0.78.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14950 |
| VD-1182 | Phạm vi `v0.79.0`: đường nhanh `str.upper`/`str.lower` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14956 |
| VD-1183 | Hoàn tất phát hành `v0.79.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14963 |
| VD-1184 | Phạm vi `v0.80.0`: đường nhanh `str.byte_len`/`char_count`/`reverse` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14969 |
| VD-1185 | Hoàn tất phát hành `v0.80.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14976 |
| VD-1186 | Phạm vi `v0.81.0`: đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14982 |
| VD-1187 | Hoàn tất phát hành `v0.81.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14989 |
| VD-1188 | Phạm vi `v0.82.0`: đường nhanh vị từ `bytes` một đối số trong interpreter — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 14995 |
| VD-1189 | Hoàn tất phát hành `v0.82.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15002 |
| VD-1190 | Phạm vi `v0.83.0`: mở rộng đường nhanh `bytes` cho `index_of`/`count`/`find_ignore_ascii_case`/`count_ignore_ascii_case` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15008 |
| VD-1191 | Hoàn tất phát hành `v0.83.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15015 |
| VD-1192 | Phạm vi `v0.84.0`: đường nhanh tra cứu một đối số `list`/`map`/`bytes` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15021 |
| VD-1193 | Hoàn tất phát hành `v0.84.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15028 |
| VD-1194 | Phạm vi `v0.85.0`: mở rộng đường nhanh `str` một đối số — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15034 |
| VD-1195 | Hoàn tất phát hành `v0.85.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15041 |
| VD-1196 | Phạm vi `v0.86.0`: mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15047 |
| VD-1197 | Hoàn tất phát hành `v0.86.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15054 |
| VD-1198 | Phạm vi `v0.87.0`: gom đường nhanh `str` vào `goi_ham_str.rs` + thêm `split`/`trim*_matches`/`lines`/`split_whitespace` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15060 |
| VD-1199 | Hoàn tất phát hành `v0.87.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15067 |
| VD-1200 | Phạm vi `v0.88.0`: đường nhanh phương thức không đối số map/list/bytes — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15073 |
| VD-1201 | Hoàn tất phát hành `v0.88.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15080 |
| VD-1202 | Phạm vi `v0.89.0`: đường nhanh str.replace/replace_first/replace_last — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15086 |
| VD-1203 | Hoàn tất phát hành `v0.89.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15093 |
| VD-1204 | Phạm vi `v0.90.0`: mở rộng đường nhanh bytes cho so khớp/affix và hoa-thường ASCII — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15099 |
| VD-1205 | Hoàn tất phát hành `v0.90.0` — Agent 0/2 theo `VD-1056`, 2026-12-26 | đã chốt | 15106 |
| VD-1207 | Phạm vi v0.91.0: std/decimal — Agent 0/2 theo `VD-1056`, 2026-12-30 | đã chốt | 15107 |
| VD-1208 | Phạm vi v0.91.0: HTTP multipart nhị phân & GET bytes redirect — Agent 0/2 theo `VD-1056`, 2026-12-30 | đã chốt | 15114 |
| VD-1209 | Phạm vi v0.91.0: nhãn vòng lặp break/continue — Agent 0/2 theo `VD-1056`, 2026-12-30 | đã chốt | 15121 |
| VD-1210 | Phạm vi v0.91.0: tài liệu & chuẩn bị phát hành — Agent 0/2 theo `VD-1056`, 2026-12-30 | đã chốt | 15128 |
| VD-1211 | Hoàn tất phát hành `v0.91.0` — Agent 0/2 theo `VD-1056`, 2026-12-30 | đã chốt | 15141 |
