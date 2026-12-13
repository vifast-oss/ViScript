<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Tối ưu & Thực thi Phát hành ViScript (`ST-811 → v0.5.0 → v0.6.0 → v1.0.0`)

> **Vai trò tệp**: Bản bàn giao thực thi trực tiếp cho **Agent 2** (tiếp nối [`KE-HOACH-v0.5-v1.0.md`](KE-HOACH-v0.5-v1.0.md) sau khi Pha A, Pha B, ổn định fuzz `ST-804..805` và nửa đầu Pha 1 Core Soundness `ST-806..810` đã hoàn tất).
> **Ngày lập**: 2026-12-13 · **Báo cáo mốc**: [`reports/R159-viscript.md`](reports/R159-viscript.md) · **Uỷ quyền kiến trúc**: Chủ dự án duyệt lộ trình 4 pha (*Core → Cú pháp & Công thái học → Hiệu năng → Thư viện & Ứng dụng*) và uỷ quyền tự chốt giải pháp tối ưu (kể cả thay thế/nâng cấp `VBC1` nếu thật sự cần).
> **Luật bất biến**: 0 `unsafe` (R2) · 1 dep ngoài duy nhất `regex-lite` (`VD-521`) · `size_of::<Value>() == 32` · `R8 ≤ 40` (hiện `37/40`, **cấm thêm tệp `.rs` cấp 1** dưới `crates/*/tests/`, mọi test mới đặt trong thư mục con `tests/<domain>/`) · `R1-mềm ≤ 1.000` (chỉ allowlist `fast_exec.rs` 1.130) / `R1-cứng ≤ 1.500` · commit tiếng Việt có dấu UTF-8 (`VD-453`) · tách `[ST-###]` mã khỏi `[ST-00]` sổ (`VD-279`) · **tag/release giữ PAUSED** (`VD-600`/`VD-640`) tới khi chủ dự án bật khoá.

---

## 0. Mốc bàn giao hiện tại (đã hoàn tất & kiểm chứng xanh)

| Task | Commit | Nội dung chính | Kết quả kiểm chứng |
|---|---|---|---|
| **ST-806** | `37900f9d` | Tách dự phòng R1-mềm: `lower/expr.rs` (999→786) → `lower/expr/khoi.rs`; `vm_frame.rs` (985→766) → `vm_frame/vong_pt.rs` | 0 đổi hành vi, `vis-dev check` PASS |
| **ST-807** | `d384866c` | Sửa chẩn đoán lỗi thời (`enumerate` → gợi ý `xs.enumerate()`); gỡ `cap`/`set`/`stream` khỏi danh sách "ngoài VS0"; báo `VS0303` rõ khi kiểu tham số thiếu đối số | `vi-du-smoke` 256/256, `vis-diff 100k` lech=0 |
| **ST-808** | `8a7d2ef3` | Định kiểu `self` thật cho mọi `impl` không-generic + kiểm kiểu đầy đủ phép gán trong phương thức + `match self` xét hết (`VS0402`) | `lang_it` 731/731, `vm_it` 57/57, `parity-sem` 514/0 |
| **ST-809** | `a94bf335` | **Đóng `#235`**: tra `sym` phương thức `impl` O(1) theo `Span` (bỏ `.find()`); vá phòng thủ `#225` bịt khe `VS0302` xuyên module khi `diff_type_same_name` | `types_it` 229/229, `lang_it` 733/733, `parity-sem` 514/0 |
| **ST-810** | `c3c988a0` | **Đóng `#249`**: ràng buộc generic `[T: Trait + ...]` (parser, HIR, lower, tyck); kiểm call-site + `type`/`enum` instantiation; gọi method trên `T` có bound; upcast `T → dyn Trait`; `impl Box[T]` kế thừa bound; `static_ty` cho trường `TypeRef` | `lang_it` 739/739, `bytecode_it` 110/110, `vm_it` 57/57, `vi-du-smoke` 256/256, `vis-diff 100k` `lech=0`, `parity-sem` 0 lệch |

**Sổ nợ `SO-NO.md` sau `ST-810`**: `252 = 4 mở (#225, #234, #237, #250) / 243 đóng / 0 VS3 / 4 không làm / 1 điều hướng`.

---

## 1. Các quyết định kiến trúc đã chốt (Agent 2 thực thi thẳng, không chờ hỏi)

1. **Ngữ nghĩa `push` / `add` / `insert` (K3)**:
   - Giữ mô hình **giá trị CoW** nhất quán, đồng thời bảo toàn tương thích mã cũ: `var xs; xs.push(v)` chỉ tự ghi ngược (auto-writeback) khi nằm ở **vị trí câu lệnh độc lập (`HStmt::Expr`)**. Khi dùng làm **biểu thức** (`let ys = xs.push(v)`), trả danh sách mới và **không** làm đổi ngầm `xs`!
   - Bổ sung cảnh báo tĩnh **`must_use`** (không chặn biên dịch) khi gọi các phương thức thuần trả về giá trị mới (`set.add`, `set.remove`, `map.insert`, `map.remove`, `str.trim`, `list.push` trên biến `let` bất biến…) ở vị trí câu lệnh mà bỏ kết quả.
2. **Biểu diễn bytecode `VBC1`**:
   - Toàn bộ **Pha 1 (`ST-811..813`)** và **Pha 2 (`ST-814..826`)** giữ **`VBC1 VERSION = 2` (0 đổi bytecode)** bằng cách desugar ở Lowerer (`|>`, `with b.c`, `in`, slicing) và tận dụng `CallMethod` sẵn có (`Option`/`Result` methods, `Bytes` sugar).
   - **Chỉ** nâng `VBC1 VERSION = 2 → 3` (hoặc thay thế cấu trúc bytecode) ở **Pha 3** nếu đo A/B thực tế ≥ 10% (ví dụ opcode chuyên biệt/Inline Cache không thể làm thuần RAM).
3. **Hợp đồng `main() -> Result[(), Error]` (`VD-241 §3/T5`)**:
   - **BẪY QUAN TRỌNG**: test `crates/vis-cli/tests/cli_it/vis_run_stdin.rs:309-321` đang khẳng định `main() -> Result::Err` thoát mã `1` với **stderr rỗng** (`assert_eq!(err, "")`).
   - Do đó ở Sóng E-1 **không** tự ý đổi stderr mặc định của `main() -> Err` (tránh vỡ hợp đồng `VD-241`); thay vào đó cung cấp `.context(msg)` trên `Result` để chuỗi lỗi gọn sạch, và chỉ đổi hành vi in lỗi của `main()` nếu chốt rõ VD thay `VD-241 §3/T5` kèm cập nhật test đồng bộ.
4. **Cột mốc phát hành**:
   - **`v0.5.0` ("Core Soundness + Ergonomics")**: Hoàn tất **Sóng C-4 (`ST-811..813`) + Sóng E-1..E-4 (`ST-814..826`)** → chạy checklist §3 → chờ chủ dự án bật khoá tag.
   - **`v0.6.0` ("Performance + Stdlib Production")**: Hoàn tất **Pha 3 (`ST-827..832`) + Pha 4 (`ST-833..840`)**.
   - **`v1.0.0`**: Freeze `COMPATIBILITY.md` 1.0 + Pre-Freeze 3-OS + soak 24h + fuzz 8h.

---

## 2. Lộ trình thực thi từng lát cho Agent 2 → Ứng viên `v0.5.0` (`ST-811..ST-826`)

### 2.1 Sóng C-4 — Khép Pha 1 Core Soundness (`ST-811..813`, ~2–3 ngày)

| Task | Mục tiêu & Chỗ sửa chính xác (`file:line`) | Test & Tiêu chí xong |
|---|---|---|
| **ST-811** | **(1) Vá bug `list[float]` rỗng `.sum()`**: [`crates/vis-runtime/src/builtin/method.rs`](../crates/vis-runtime/src/builtin/method.rs) (vùng `sum` ~dòng 458) đang trả `Value::Int(0)` khi rỗng dù `tyck` định kiểu `Type::Float` ⇒ `Int` trá hình trong ô `float`! Xử lý đồng bộ interp≡VM và cho `list.sum` nhận cả `list[float]` (đồng nhất `xs.sum()` với `list.sum(xs)`).<br>**(2) Chốt K3 (`push`/`add`/`insert`)**: chỉ cho phép `push` auto-writeback ở `HStmt::Expr` (kiểm [`crates/vis-interp/src/interp/goi_ham.rs`](../crates/vis-interp/src/interp/goi_ham.rs), [`crates/vis-interp/src/frame/proc.rs`](../crates/vis-interp/src/frame/proc.rs), [`crates/vis-bytecode/src/codegen/expr.rs`](../crates/vis-bytecode/src/codegen/expr.rs)); thêm cảnh báo tĩnh `must_use` ở `tyck/stmt.rs` cho `set.add`/`set.remove`/`map.insert`/`map.remove`/`list.push` trên `let` khi bỏ kết quả. | Test 2 engine interp≡VM: `let ys = xs.push(4)` không đổi `xs`, `var xs; xs.push(4)` vẫn đổi `xs`; `let xs: list[float] = []; json.encode(xs.sum())` ra `"0.0"`; cảnh báo `must_use` xuất hiện đúng chỗ không phá chương trình xanh; `vis-diff 100k lech=0`. |
| **ST-812** | **Dọn "nút giả" & vết nứt Core**:<br>(a) `const X: int? = 1`: bổ sung nâng `Option` 1 lớp ở lower + [`crates/vis-types/src/tyck/truong.rs`](../crates/vis-types/src/tyck/truong.rs) (~dòng 501) khớp `let` (`VD-258`).<br>(b) `if let v = x` irrefutable: phát cảnh báo tĩnh gợi ý dùng `let v = x`.<br>(c) Rà soát toàn bộ `crates/` chuỗi `"chưa có"`/`"chưa hỗ trợ"` để không còn thông điệp lỗi thời.<br>(d) Kiểm tra `http.head` (`agent/API-STD.txt:101-102`): ghi ADR/chuẩn hoá kiểu trả về hết rò `{error}` (nếu đổi `API-STD` nhớ cập nhật `vis-state-check` + `COMPATIBILITY.md`). | Test đỏ-trước + 2 engine cho `const X: int? = 1` và `if let` cảnh báo; `vis-dev check` + `vis-parity-sem --with-conformance` 0 lệch. |
| **ST-813** | **Khép sổ nợ `SO-NO` (4→0 mở chưa quyết) + mở rộng `vis-diff`**:<br>(a) **`#237`**: kiểm xét-hết `match` tại instantiation cho thân generic/lambda (hoặc chốt rõ giới hạn nếu chỉ còn ca không khả thi).<br>(b) Chốt VD chính thức cho `#225` (giữ phòng thủ hoặc đóng theo `VD-600/Q-F` sau khi `ST-809` bịt khe), `#250` (`Box[N]→Box[dyn]` nghịch biến ⇒ "không làm có lý do"), `#234` (gắn lát variadic trait).<br>(c) Mở rộng bộ sinh [`crates/vis-vm/tests/diff_100k.rs`](../crates/vis-vm/tests/diff_100k.rs) (của `bin/vis-diff`) sinh thêm biểu thức `impl`/`generic`/`Option`/`Result`/`match`. | `SO-NO.md` 0 nợ mở P0/P1; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`; tách `[ST-00]` cập nhật `SO-NO` + báo cáo `R160`. |

---

### 2.2 Sóng E-1 — Bộ phương thức `Option`/`Result` + `Bytes` sugar (`ST-814..816`, ~2–3 ngày)

> **Kiến trúc 0-VBC1**: `Option` và `Result` được biểu diễn là `Value::Enum(e)` với `e.enum_name == "Option" | "Result"` ([`crates/vis-core/src/value/mod.rs`](../crates/vis-core/src/value/mod.rs)). Cả interp lẫn VM đều gọi qua `CallMethod` → [`crates/vis-runtime/src/builtin/method.rs`](../crates/vis-runtime/src/builtin/method.rs)!

| Task | Mục tiêu & Chỗ sửa chính xác | Test & Tiêu chí xong |
|---|---|---|
| **ST-814** | **Phương thức lõi `Option[T]`**: thêm `RecvKind::Option` vào [`crates/vis-hir/src/builtin_method.rs`](../crates/vis-hir/src/builtin_method.rs), xử lý tyck ở [`crates/vis-types/src/tyck/expr/goi.rs`](../crates/vis-types/src/tyck/expr/goi.rs) (đẩy contextual typing `muc_tieu_lambda` cho `map`/`and_then`/`filter` giống `list`!), cài runtime ở [`crates/vis-runtime/src/builtin/method.rs`](../crates/vis-runtime/src/builtin/method.rs) (+ callback runner chung của interp & VM):<br>`is_some() -> bool`, `is_none() -> bool`, `unwrap_or(d: T) -> T`, `unwrap_or_else(f: fn() -> T) -> T`, `map(f: fn(T) -> U) -> U?`, `and_then(f: fn(T) -> U?) -> U?`, `filter(f: fn(T) -> bool) -> T?`, `ok_or(err: E) -> Result[T, E]`, `expect(msg: str) -> T`. | Test 2 engine interp≡VM cho cả 9 phương thức (kể cả `Some`/`None`, closure bắt biến, `unwrap_or_else` lười không gọi closure khi `Some`, `expect` trap `VS0501` kèm `msg`); LSP completion gợi ý đủ 9 method trên `T?`; `vis-diff 100k lech=0`. |
| **ST-815** | **Phương thức lõi `Result[T, E]`**: thêm `RecvKind::Result` vào `builtin_method.rs`, `tyck/expr/goi.rs` (kèm contextual typing lambda), `vis-runtime/src/builtin/method.rs`:<br>`is_ok() -> bool`, `is_err() -> bool`, `ok() -> T?`, `err() -> E?`, `unwrap_or(d: T) -> T`, `unwrap_or_else(f: fn(E) -> T) -> T`, `map(f: fn(T) -> U) -> Result[U, E]`, `map_err(f: fn(E) -> F) -> Result[T, F]`, `and_then(f: fn(T) -> Result[U, E]) -> Result[U, E]`, `context(msg: str) -> Result[T, Error]`, `expect(msg: str) -> T`. | Test 2 engine interp≡VM cho cả 11 phương thức; `.context("lỗi đọc cấu hình")` bọc `Error` giữ nguyên `source`/`cause`; LSP completion & hover khớp 100%; `parity-sem --with-conformance` 0 lệch. |
| **ST-816** | **Sugar R5c cho `Bytes` + cập nhật ví dụ thực tế**:<br>(1) Bật `"bytes"` trong [`crates/vis-types/src/tyck/expr/phu.rs`](../crates/vis-types/src/tyck/expr/phu.rs) (~dòng 274 `kiem_std_method`) và [`crates/vis-runtime/src/builtin/method.rs`](../crates/vis-runtime/src/builtin/method.rs) (~dòng 31 `Value::Bytes(_) => ("bytes", false)`).<br>(2) Rà soát & tinh gọn [`vi-du/args-log.vis`](../vi-du/args-log.vis) và [`vi-du/etl-sqlite.vis`](../vi-du/etl-sqlite.vis) dùng `Option`/`Result` methods mới (giữ nguyên hành vi & `vi-du-smoke.sh` 256/256 PASS); cập nhật `docs/phuong-thuc-loi.md`. | Test `b.hex()`, `b.to_str()`, `b.slice(0, 4)` 2 engine; `vi-du-smoke.sh </dev/null` 256/256 PASS; `vis-dev check` PASS. |

---

### 2.3 Sóng E-2 — Pipe `|>` đa đối số, Nested `with`, Format Spec (`ST-817..819`, ~2–3 ngày)

| Task | Mục tiêu & Chỗ sửa chính xác | Test & Tiêu chí xong |
|---|---|---|
| **ST-817** | **Pipe `|>` đa đối số & placeholder `_`**:<br>Gỡ hạn chế 1 đối số tại [`crates/vis-types/src/tyck/expr/mod.rs`](../crates/vis-types/src/tyck/expr/mod.rs) (~dòng 96) và desugar trong [`crates/vis-types/src/lower/expr.rs`](../crates/vis-types/src/lower/expr.rs):<br>• `x |> f(a, b)` → `f(x, a, b)` (chèn `x` vào vị trí đối số đầu).<br>• `x |> f(a, _, b)` → `f(a, x, b)` (thay đúng 1 placeholder `_`; nhiều hơn 1 `_` ⇒ báo lỗi tĩnh rõ ràng).<br>• Giữ nguyên `x |> f` → `f(x)` và chuỗi nhiều tầng xuống dòng `x\n|> f(a)\n|> g(b)`. | Test 2 engine interp≡VM (kể cả pipe với `std.list.filter`, `sort_by(..., --desc)`, closure, placeholder `_`, báo lỗi khi > 1 `_`); cập nhật test cũ `st783_pipe_vao_loi_goi_bi_tu_choi_tinh` (ghi rõ VD thay đổi); `vis fmt --check` lossless; `vis-diff 100k lech=0`. |
| **ST-818** | **Cập nhật lồng `a with b.c: 1`**:<br>Mở rộng `WithField` ở [`crates/vis-syntax/src/parse/expr.rs`](../crates/vis-syntax/src/parse/expr.rs) (~dòng 436) cho phép đường dẫn chấm `b.c.d: expr`; desugar trong [`crates/vis-types/src/lower/expr.rs`](../crates/vis-types/src/lower/expr.rs) (~dòng 658) thành `HExpr::With` lồng nhau (gom đường dẫn chung tiền tố như `a with b.x: 1, b.y: 2` → `a with b: (a.b with x: 1, y: 2)` và kiểm trùng đường dẫn như `VD-260`). | Test 2 engine: 2 cấp `a with b.c: 1`, 3 cấp `a with b.c.d: 2`, cùng tiền tố `a with b.x: 1, b.y: 2`, không đột biến bản ghi gốc, sai kiểu/trường lạ ⇒ `VS0412`/`VS0405`, trùng đường dẫn ⇒ `VS0412`; `vis fmt` roundtrip xanh. |
| **ST-819** | **Format spec nội suy mở rộng**:<br>Tạo module dùng chung `crates/vis-core/src/fmt_spec.rs` (parse + format) và nối vào [`crates/vis-types/src/tyck/expr/phu.rs`](../crates/vis-types/src/tyck/expr/phu.rs) (~dòng 113) + interp + VM:<br>Hỗ trợ `[fill][<|>|^][0][width][,][.prec][x|X|b|o]` (vd `{n:04}`, `{s:>10}`, `{s:^8}`, `{n:x}`, `{n:X}`, `{n:b}`, `{n:,}`, `{f:.2}`, `{f:>8.2}`). Kiểm tĩnh kiểu hợp lệ cho spec số/hex/float (vd `{s:x}` trên `str` ⇒ `VS0412`). | Test 2 engine interp≡VM cho mọi tổ hợp căn lề Unicode (đếm ký tự scalar, không đếm byte), đệm 0 với số âm (`{-5:04}` → `"-005"`), hex/bin/oct, phân tách nghìn, và ca âm spec sai cú pháp/sai kiểu. |

---

### 2.4 Sóng E-3 — Mài phẳng các gai cú pháp (`ST-820..823`, ~2–3 ngày)

| Task | Mục tiêu & Chỗ sửa chính xác | Test & Tiêu chí xong |
|---|---|---|
| **ST-820** | **Nối dòng chuỗi `.method()` / `?.method()`**:<br>Mở rộng `peek_join_next` tại [`crates/vis-syntax/src/lex/scan.rs`](../crates/vis-syntax/src/lex/scan.rs) (~dòng 313, ngay cạnh luật `|>`): nếu dòng tiếp theo (bỏ khoảng trắng/comment) bắt đầu bằng `.` hoặc `?.` (không phải `..`), tự nối dòng trước (chú ý **không** áp cho chế độ lệnh `.vish` nơi `./script` là đường dẫn tương đối!). | Test lexer + parser + `vis fmt --check` + 2 engine cho chuỗi nhiều dòng `xs\n    .filter(x => x > 0)\n    .map(x => x * 2)`; đảm bảo `./util` ở `use` và `.vish` không bị ảnh hưởng; chạy fuzz parser. |
| **ST-821** | **Toán tử `in` / `not in`**:<br>Mở rộng parser biểu thức so sánh (`parse/expr.rs`) nhận `a in b` và `a not in b` (cùng độ ưu tiên `==`/`<`, không gộp liên tiếp `a in b in c`); hạ trong Lowerer + kiểm kiểu `tyck` cho 5 kiểu: `list[T]` (kiểm `a: T`), `set[T]` (kiểm `a: T`), `map[K, V]` (kiểm `a: K`), `str` (kiểm `a: str`), và `range` (`a in lo..hi` / `lo..=hi`, kiểm `a: int`). Cập nhật gợi ý cũ `st592_chan_doan::toan_tu_python_in_is_duoc_goi_y` (chỉ còn gợi ý cho `is`). | Test 2 engine interp≡VM đủ 5 kiểu + `not in` + sai kiểu (`1 in "abc"` ⇒ `VS0412`); `vis fmt` roundtrip; `vis-diff 100k lech=0`. |
| **ST-822** | **Cắt lát `xs[a..b]` / `xs[..b]` / `xs[a..]` / `xs[a..=b]`**:<br>Mở rộng `Index` trong `parse/expr.rs` nhận biểu thức range (đóng/mở/nửa mở) bên trong `[...]`; hạ trong Lowerer sang gọi helper/method `slice` cho `list[T]`, `str` (theo scalar UTF-8 như `str.slice`), `bytes`. Chốt quy tắc chỉ số biên nhất quán giữa 2 engine (khớp `list.slice`/`str.slice` hiện có). | Test 2 engine interp≡VM cho `list`, `str` (có Unicode tiếng Việt/emoji), `bytes`, cả 4 dạng `a..b`, `..b`, `a..`, `a..=b`; `vis fmt` roundtrip. |
| **ST-823** | **(1) Record literal mặc định**: ở [`crates/vis-types/src/tyck/expr/phu.rs`](../crates/vis-types/src/tyck/expr/phu.rs) (~dòng 670 `kiem_goi_ban_ghi`) cho phép `Config()` khi mọi trường của `Config` đều có `has_default`, và ở [`crates/vis-types/src/lower/expr.rs`](../crates/vis-types/src/lower/expr.rs) (~dòng 341) tự điền default cho record literal ẩn danh `{host: "x"}` có kiểu đích `Config`.<br>**(2) Enum unit variant theo kiểu đích**: khi `expect` là `Type::Enum(eid)` và ident chưa bind trong scope khớp đúng 1 unit variant của `eid` (vd `let m: Mau = Do`, `f(Do)`), phân giải thành `HExpr::EnumLit`. Nếu thiếu kiểu đích vẫn báo `VS0301` gợi ý `Mau.Do`. | Test 2 engine interp≡VM: `Config()`, `let c: Config = {host: "a"}`, `let m: Mau = Do`, `f(Do)`; biến cục bộ cùng tên (`let Do = 1`) vẫn thắng (không phá scoping); cập nhật `record_ctor_rong_bi_tu_choi` cho record có trường bắt buộc vẫn bị chối! |

---

### 2.5 Sóng E-4 — DX: REPL v2, `MsgId` đa ngữ, LSP (`ST-824..826`, ~4–5 ngày)

| Task | Mục tiêu & Chỗ sửa chính xác | Test & Tiêu chí xong |
|---|---|---|
| **ST-824** | **REPL thế hệ 2** ([`crates/vis-cli/src/repl.rs`](../crates/vis-cli/src/repl.rs)):<br>(1) Nhập đa dòng tự động khi dòng kết thúc bằng `:` hoặc còn ngoặc `( [ {` chưa đóng → prompt `... `, kết thúc bằng dòng trống.<br>(2) Tự in giá trị biểu thức khác `()` theo dạng `=> <val> : <type>`.<br>(3) Tách khai báo (`fn`/`type`/`enum`/`trait`/`impl`/`use`/`const`/`let`/`var`) khỏi câu lệnh biểu thức dùng 1 lần để lệnh `print(...)`/I/O cũ **không** chạy lặp lại ở lượt sau.<br>(4) Thêm lệnh `:env` và `:load <file>`. | Test `cli_it::repl_term` cho nhập đa dòng (`fn f(x: int) -> int:\n    x + 1\n\nf(4)`), auto-print `1 + 2`, không lặp `print` cũ, `:env`, `:load`. |
| **ST-825** | **Chẩn đoán đa ngữ `MsgId` (Pha C5 theo [`docs/chan-doan-da-ngu.md`](../docs/chan-doan-da-ngu.md))**:<br>Thêm `msg_id: Option<MsgId>` + `args: Vec<String>` vào `Diagnostic`; triển khai bảng mẫu `vi`/`en`/`ja` cho nhóm lỗi phổ biến nhất (`VS04xx`, `VS03xx`); mặc định `vi` giữ **byte-identical** với toàn bộ golden/test hiện có; kích hoạt `--lang`/`VIS_LANG`/`[diagnostics] lang` trên `vis check` và `vis run`. | Test golden `vi` 0 đổi byte; test `check --lang en` và `--lang ja` không trộn tiếng Việt cho các lỗi `VS0412`/`VS0401`/`VS0402`/`VS0403`/`VS0405`/`VS0301`/`VS0303`. |
| **ST-826** | **LSP nâng cao** ([`crates/vis-lsp`](../crates/vis-lsp)):<br>(1) Quick-fix tự sinh các nhánh `match` còn thiếu từ chẩn đoán `VS0402`.<br>(2) Goto-definition & hover xuyên gói `vis.toml` (đọc mã trong `.vis/pkg/`).<br>(3) Inlay hints cho biến `let` suy kiểu và tham số lambda. | Test unit + integration trong `vis-lsp` (không tạo thêm binary cấp 1, tôn trọng `R8 ≤ 40`). |

---

## 3. Checklist chuẩn bị bản phát hành `v0.5.0` (Agent 2 làm sau `ST-826`)

1. **Cổng Pre-Freeze (`VD-288`)**:
   - `./vis-dev gate --fast </dev/null` → **PASS** (100% rules R1..R11, `vis-state-check`, `vis-docs-check`, `report-check`, `doc-examples`, `doc-python-smoke`, `readme-examples`).
   - `cargo clippy --workspace --all-targets -- -D warnings` → **0 warning**.
   - `VIS=target/debug/vis bash test/vi-du-smoke.sh </dev/null` → **100% PASS**.
   - `VIS_DIFF_N=100000 ./bin/vis-diff </dev/null` → **`lech=0`**.
   - `./bin/vis-parity-sem --with-conformance --jobs 8 </dev/null` → **0 lệch**.
   - `target/debug/vis fmt --check --stat test vi-du` → **0 cần sửa**.
   - `./bin/vis-targets` (gồm WASI smoke) → **PASS**.
2. **Đồng bộ tài liệu & phiên bản**:
   - Nâng version workspace `Cargo.toml` từ `0.4.0` → `0.5.0` và cập nhật khoá cache `PHIEN_BAN`.
   - Cập nhật `CHANGELOG.md` mục `[0.5.0]` tổng hợp toàn bộ Pha A + Pha B + Pha 1 (`ST-806..813`) + Pha 2 (`ST-814..826`).
   - Cập nhật `docs/COMPATIBILITY.md`, `docs/SPEC.md`, `docs/han-che-ngon-ngu.md` (gỡ mục generic bounds/`self`/Option methods đã xong!), `docs/phuong-thuc-loi.md`, `README.md`.
   - Chạy `bin/vis-release --dry-run` (và staging kiểm `SHA256SUMS`, xác nhận **không có `test-child`**).
3. **Điểm dừng bắt buộc (`VD-600`/`VD-640`)**:
   - Commit `[ST-00]` chốt báo cáo `R<n>`, cập nhật `ACTIVE.md`/`STATE.md`/`ROADMAP.md`, chạy `./vis-dev check </dev/null`.
   - **KHÔNG** tự tạo git tag `v0.5.0` hay đăng GitHub Release — báo cáo cho chủ dự án duyệt và mở khoá phát hành.

---

## 4. Lộ trình hậu `v0.5.0` → `v0.6.0` → `v1.0.0` (Pha 3 & Pha 4)

### 4.1 Pha 3 — Hiệu năng VM & Runtime (`ST-827..832`, mục tiêu thắng Python ≥ 9/11 runtime)
*Luật bắt buộc (`VD-511`): A/B ≥ 5%, hồi quy ≤ 2%, stdout sha256 12/12 không đổi, `vis-diff 100k lech=0`.*

- **ST-827**: Tối ưu `str_transform` (2,23× Python) — ASCII fast-path cho `split`/`trim`/`replace`/`upper`/`lower`, xác minh `+=` trên `str` khớp `StrAppendLocal`, tái dùng scratch buffer.
- **ST-828**: **Direct `derives Json`** (`to_json_str` / `from_json_str`) + tối ưu single-pass JSON parser/serializer trong `vis-core/src/json` (đánh `json_roundtrip` 1,54× Python và tăng tốc 2–4× cho REST/ETL thật).
- **ST-829**: `VisMap::from_entries_sized` cấp phát `HashIndex` 1 lần + tối ưu đường nóng khoá `str`/`int` tránh `Value::clone` (`map_build` 2,22× và `set_ops` 1,80× Python).
- **ST-830**: Fused `stream.map + filter` giảm đóng gói frame + nhận diện key-extractor đơn giản (`r => r.field`) cho `sort_by`/`group_by`/`min_by`/`max_by` (`stream_pipeline` 1,28×, `sort_records` 1,17×).
- **ST-831**: Tách `crates/vis-vm/src/vm/fast_exec.rs` (1.130 dòng → ≤ 950 dòng, giữ hot-loop `#[inline(always)]`, cold fallback sang tệp riêng, đo A/B ≤ 2%) → đưa allowlist `R1-mềm` về **0 mục**!
- **ST-832**: Nghiên cứu & thử nghiệm **Monomorphic Inline Cache (IC)** trong RAM (hoặc đề xuất ADR `VBC1 VERSION = 3` nếu đo A/B ≥ 10%) cho `GetField`/`CallMethod` trên record và `dyn Trait`.

### 4.2 Pha 4 — Thư viện chuẩn & Trường hợp sử dụng sản xuất (`ST-833..840`)
*Ưu tiên khắc phục API di sản và 4 trụ cột ứng dụng thực tế thay vì thêm hàm lẻ:*

- **ST-833**: Chuẩn hoá API di sản trước `1.0` — `fs.read_raw` / `fs.write_raw` dùng kiểu `bytes` thật (thay vì `list[int]` 32B/byte), `ProcOut{code: int, stdout: str, stderr: str}` cho `std.proc`.
- **ST-834**: **Streaming I/O O(1) RAM** — `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream`.
- **ST-835**: **`std.bit`** (7 phép bit từ `SPEC.md` §12) + đọc/ghi số nhị phân `u16/u32/u64` LE/BE trên `std.bytes`.
- **ST-836**: **`sqlite.transaction(h, fn(): ...)`** (tự `COMMIT`/`ROLLBACK`) + helper `as_bool` / decode record gọn.
- **ST-837**: **HTTP server sản xuất** — router param `/users/:id`, query parser, body size limit, CORS, graceful shutdown (`SIGINT`/`SIGTERM`).
- **ST-838**: **CLI / DevOps** — `fs.temp_file` / `fs.temp_dir` (`0700`), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).
- **ST-839**: **Kiểm thử & Benchmark người dùng** — `assert_eq(a, b)` / `assert_ne` / `assert_err` in diff rõ, `vis test --filter`, `bench fn`.
- **ST-840**: **Hệ sinh thái & `v1.0.0` readiness** — registry mẫu `vis pkg`, gỡ legacy `--vm` theo chính sách deprecate, chốt `COMPATIBILITY.md` 1.0 + soak 24h + fuzz 8h khi mở khoá phát hành.

---

## 5. Hướng dẫn khởi động nhanh & Bẫy kỹ thuật cho Agent 2

### 5.1 Quy trình chuẩn mỗi lát (`ST-###`)
1. Đọc [`ACTIVE.md`](ACTIVE.md), tệp này (§2), và phần đuôi [`QUEUE.md`](QUEUE.md) / [`DECISIONS.md`](DECISIONS.md).
2. Thực thi **1 lát nhỏ gọn** (`ST-###`), viết test đỏ-trước (đặt trong `tests/<domain>/`, **không** thêm tệp `.rs` cấp 1 để giữ `R8 ≤ 40`).
3. Chạy cổng bắt buộc:
   ```bash
   cargo fmt
   ./vis-dev check </dev/null
   cargo test -p vis-types -p vis-bytecode -p vis-vm --test vm_it -p vis-cli --test lang_it
   VIS=target/debug/vis bash test/vi-du-smoke.sh </dev/null
   VIS_DIFF_N=100000 ./bin/vis-diff </dev/null       # khi chạm compiler/runtime/VM
   ./bin/vis-parity-sem --with-conformance --jobs 8 </dev/null
   ```
4. Commit mã `[ST-###] ...` (tiếng Việt có dấu UTF-8).
5. Cập nhật sổ `[ST-00]` theo 2 commit tách bạch (để `check_report.py` khớp `head:agent/QUEUE.md`):
   - Commit `[ST-00]` sổ: `DECISIONS.md` → `python3 test/report/gen_decisions_index.py --write-missing` (cập nhật tổng dòng header) → `QUEUE.md` → `SO-NO.md` (nếu đổi nợ).
   - Commit `[ST-00]` báo cáo `R<n>`: tạo `agent/reports/R<n>-viscript.{md,json,json.license}` với `"head"` trỏ vào commit sổ vừa tạo + `## 1.`..`## 6.` → đồng bộ `ACTIVE.md` / `STATE.md` / `ROADMAP.md` → xác minh `./bin/vis-state-check` + `./vis-dev check </dev/null` đều **PASS**.

### 5.2 Các bẫy môi trường & kho cần tránh
- **LUÔN truyền `</dev/null`** khi chạy `test/vi-du-smoke.sh` và `./vis-dev check` (vì `vi-du/nhap-ban-phim.vis` đọc stdin; để stdin mở sẽ treo vô hạn).
- **Môi trường container thiếu Landlock LSM**: nếu host không bật Landlock (`LSM: lockdown,capability`), 25 test Landlock ở `vis-host-linux`, `vis-host-native`, và `v12_e2e_sandbox_check_strict_va_dry_tuyet_doi` sẽ đỏ do kernel — **tuyệt đối không sửa hay nới lỏng các test này**.
- **Đếm fixture cứng**: nếu một sửa đổi chuyển fixture `.err` từ runtime (`VS0501`) sang compile-time (`VS04xx`), cập nhật đồng bộ **hai chỗ**: `crates/vis-vm/tests/vm_it/vs_interp.rs` và `crates/vis-bytecode/tests/bytecode_it/tin_tyck.rs`.
- **Trần dòng `SO-NO.md`**: `vis-docs-check` cấm mọi dòng > 2.000 ký tự trong `agent/SO-NO.md` và kiểm tra phép cộng ở §8.
- **Chuỗi nội suy ViScript**: viết trực tiếp `"{expr}"`, **không** có tiền tố `f"..."`.
