<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Sóng 101 — `ADR-013` Pha 2 (MVS + `vis pkg lock`) & `ADR-014` Pha 2 (`Error.span: Span?`, `set[T]`, `VBC1 v3`) trên `track/v2.0` (`ST-410a..c`, `VD-477`)

> **Bối cảnh kiểm toán Sóng 100B (`VD-477`, 2026-12-07)**:
> - Agent 0 đã kiểm toán trực tiếp và xác minh độc lập `origin/track/v2.0` tại **`b8b01fd3`** (`ST-409e` `3dcb378a` + `ST-409f` `b8b01fd3`):
>   - **0 dep Cargo ngoài mới** · **0 `unsafe`** · **R8 = `40/40`** · **`vis-dag-check`: 24 crate / 5 tầng** · **`vis-vscode-check`: OK (`v2.0.0-alpha.1`)** · **`./vis-dev rules`: OK**.
>   - Kiểm thử độc lập PASS: `vis-diag`/`vis-bytecode`/`vis-loader`/`vis-pkg` (29/29), `vis-types` 100%, `async_it` **108/108** (gồm 16/16 `kenh_cap0`), `net_pkg_it::pkg_v20_migrate` **4/4**, `cli_it` **574/575** (1 ca Landlock do VM devbox không bật LSM; toàn bộ 9 ca `vd270_*timeout/jobs*` + `strict_caps_v12` PASS).
> - **Cột mốc Sóng 100**: **8/9 mục nợ `chuyển VS3` đã đóng trên `track/v2.0`** (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72` — chỉ còn duy nhất `#12` cho Sóng 102!).
> - **Hiệu đính `ADR-014` (`VD-477`)**: `#155` (lambda param annotation) **đã đóng từ `ST-301`** (`vd283_lambda_annot.rs`, 22 ca, cú pháp chuẩn ViScript `(x: T) -> U => ...`), không làm lại; `vis-bytecode` hiện đã ở `VERSION = 2` (`format.rs:45`), nên đổi `MakeSet` sang `Value::Set` sẽ nâng **`VERSION = 2 → 3`** (`VBC1 v3`).

---

## 0. Luật Cứng Nhánh `track/v2.0`

- **CHỈ làm việc và push lên `origin/track/v2.0`** — **CẤM TUYỆT ĐỐI** merge/push bất kỳ commit `2.0` nào vào `origin/main` (`main` giữ ổn định `1.4.x`).
- **0 phụ thuộc Cargo bên thứ ba mới** · **0 `unsafe`** (`#![forbid(unsafe_code)]`) · **`size_of::<Value>() == 32`** (khoá compile-time) · **R8 giữ ĐÚNG `40/40`** (**CẤM** tạo tệp `.rs` cấp 1 mới trong `tests/`) · **`BLOCK_COUNT = 31`** (0 thêm khối ` ```vis ` mới vào tài liệu).
- **Commit tiếng Việt có dấu UTF-8 đầy đủ** (`VD-453`), không sửa `agent/QUEUE.md`/`DECISIONS.md`/`ACTIVE.md` trong commit mã, giữ nguyên tag `v1.0.0`–`v1.4.1` và `origin/plan/st309-qa@623f3ba5`.

---

## 1. Commit 1 — `ST-410a` (`ADR-013` Pha 2 + 1 nhỏ `ho_tro.rs`): Bộ giải MVS, `vis pkg lock` & Kiểm tra `manifest_hash`

### 1.1 Gia cố nhỏ `hir_can_frame` (hậu kiểm `ST-409f`)
- Tại `crates/vis-cli/src/cli/run_cmd/ho_tro.rs` (hàm `can_frame_expr`):
  - Đổi nhánh `HExpr::Spawn { .. } | HExpr::Await { .. } => true` (trả `true` trực tiếp thay vì chỉ đệ quy vào đối số, bảo đảm không bao giờ bỏ sót `spawn`/`await` dù gọi qua closure/biến hàm từ module khác). Giữ nguyên tối ưu `HExpr::ChanNew { cap, .. } => !la_cap_duong(cap)`.

### 1.2 Chuyển `crates/vis-pkg/src/pkg/resolver.rs` sang MVS (`Minimal Version Selection`)
Theo [`docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md`](../../docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md) §2.3:
1. Đổi chiến lược chọn ứng viên tại `crates/vis-pkg/src/pkg/resolver.rs` (hiện đang `ds.sort_by_key(|m| std::cmp::Reverse(m.version))` ở dòng 187):
   - Với mỗi gói, thử ứng viên theo thứ tự **phiên bản tăng dần** (nhỏ nhất không bị `yanked` thoả đồng thời mọi ràng buộc hiện tại).
   - Vẫn giữ ưu tiên `soft_pin` (`uu_tien`) khi phiên bản ghim thoả toàn bộ ràng buộc, giữ quay lui tất định khi nhánh nhỏ nhất dẫn tới ngõ cụt, và giữ nguyên `LoiXungDot` (`VS0704`) chỉ rõ 2 nhánh xung đột & danh sách bản sẵn có.
   - Đảm bảo **tất định 100%** (duyệt `BTreeMap`/`BTreeSet`, cùng registry + cùng ràng buộc ⇒ cùng lời giải byte-y-hệt).
2. Cập nhật các unit test cũ trong `resolver.rs` từng giả định "chọn cao nhất" sang kiểm **MVS chọn nhỏ nhất**, và thêm các ca MVS cốt lõi:
   - Registry có `1.0.0`, `1.2.0`, `1.9.0`; gốc đòi `^1.0.0` ⇒ chọn **`1.0.0`** (không tự nhảy lên `1.9.0`).
   - Nhánh A đòi `foo >=1.0.0`, nhánh B đòi `foo >=1.2.0` ⇒ MVS chọn **`1.2.0`** (nhỏ nhất thoả đồng thời cả hai).
   - `1.0.0` bị `yanked = true`, có `1.1.0` & `1.9.0` ⇒ MVS bỏ qua `1.0.0` yanked và chọn **`1.1.0`**.
   - Quay lui MVS: `1.0.0` có dep xung đột ngõ cụt ⇒ quay lui chọn `1.1.0` thoả.
   - Xung đột không thoả mãn (`=1.0.0` vs `>=2.0.0`) ⇒ `VS0704` chỉ rõ 2 nguồn xung đột.

### 1.3 Thêm lệnh `vis pkg lock` & Kiểm chứng `manifest_hash`
1. Trong `crates/vis-pkg/src/pkg/vis_toml.rs` + `khoa.rs` + `lenh.rs`:
   - Thêm hàm `bam_vis_toml(src: &str) -> String`: chuẩn hoá `\r\n → \n` (như `manifest.rs`) và trả SHA-256 hex 64 ký tự (tái dùng `sha2` đã có, 0 dep mới).
   - Thêm lệnh con **`vis pkg lock`** trong `crates/vis-pkg/src/pkg/lenh.rs` (cạnh `"add"`, `"install"`, `"migrate"`, `"tree"`, `"verify"`):
     - Đọc `vis.toml` tại thư mục hiện tại (báo lỗi rõ nếu chưa có `vis.toml`).
     - Giải toàn bộ `[dependencies]` qua bộ giải **MVS** (hỗ trợ `--registry <dir>` như `vis pkg add` cho test ngoại tuyến).
     - Ghi `vis.lock` v3 (`LOCK_PHIEN_BAN = 3`) kèm trường cấp đỉnh `"manifest_hash": "<sha256 của vis.toml>"` (ghi atomic qua `ghi_atomic`).
   - Trong `vis pkg install` (khi có `--locked`, hoặc mặc định khi có cả `vis.toml` + `vis.lock` v3 mang `manifest_hash`) và `vis pkg verify`:
     - Nếu `vis.toml` tồn tại và `vis.lock` có `manifest_hash` khác với `bam_vis_toml(vis.toml)` ⇒ báo lỗi rõ ràng `"vis.toml đã thay đổi so với vis.lock (manifest_hash lệch) — chạy \`vis pkg lock\` để cập nhật"`.
2. Bổ sung ≥ 4 test tích hợp trong `crates/vis-cli/tests/net_pkg_it/pkg_v20_migrate.rs` (**R8 giữ `40/40`**):
   - `vis pkg lock` từ `vis.toml` + registry cục bộ sinh `vis.lock` v3 có `manifest_hash` và chọn đúng bản nhỏ nhất MVS;
   - Sửa `vis.toml` rồi chạy `vis pkg verify` / `vis pkg install` ⇒ bị chặn do lệch `manifest_hash`;
   - Chạy lại `vis pkg lock` ⇒ khớp lại và `vis pkg verify` PASS;
   - Xung đột 2 nhánh trong `vis.toml` ⇒ báo `VS0704` nêu rõ 2 nhánh.

- **Commit 1**: `[ST-410a] triển khai ADR-013 Pha 2 trên track/v2.0: bộ giải MVS, lệnh vis pkg lock, kiểm tra manifest_hash và gia cố hir_can_frame (VD-477)`

---

## 2. Commit 2 — `ST-410b` (`ADR-014` Pha 2A): `Error.span: Span?` có cấu trúc & `Span.to_str() -> str`

Theo [`docs/adr/ADR-014-vs4-language-security-migrate.md`](../../docs/adr/ADR-014-vs4-language-security-migrate.md) §2.2 (1):

### 2.1 Bản ghi dựng sẵn `Span` & Đổi `Error.span` sang `Span?`
1. **`crates/vis-types/src/lower/co_so.rs`**:
   - Mở rộng `BUILTIN_RECS` (dòng 341): `const BUILTIN_RECS: [&str; 3] = ["Error", "RowSet", "Span"];` (đăng ký `Span` có Id ổn định **`RecId(2)`** trong cùng lượt với `Error = RecId(0)` và `RowSet = RecId(1)`).
   - Định nghĩa đúng 5 trường cho bản ghi dựng sẵn **`Span`**:
     - `file: str`
     - `line: int`
     - `col: int`
     - `end_line: int`
     - `end_col: int`
   - Đổi trường `span` của bản ghi `Error` (`co_so.rs:456`) và phương thức `span(self)` của trait `Error` (`co_so.rs:318`) từ `Type::Opt(Box::new(Type::Str))` sang **`Type::Opt(Box::new(Type::Record(span_id)))`**.
   - Thêm `"Span"` vào `la_ten_kieu_dung_san` (`co_so.rs:699`) và danh sách tên dự trữ toàn cục (`co_so.rs:584`) để `Span(file: ..., ...)` hoạt động sạch dưới `NamePolicy::Strict`.
2. **Kiểm kiểu phương thức `Span.to_str() -> str`** (`crates/vis-types/src/tyck/`):
   - Khi receiver có kiểu là bản ghi dựng sẵn `Span` (`RecId(2)` / tên `"Span"`) và gọi `.to_str()`: đòi đúng 0 đối số (sai arity ⇒ `VS0401`) và trả `Type::Str`.

### 2.2 Giá trị Runtime, Phương thức `Span.to_str()` & JSON
1. **`crates/vis-core/src/value/mod.rs`**:
   - Thêm constructor chuẩn:
     ```text
     pub fn ban_ghi_span(file: impl Into<String>, line: i64, col: i64, end_line: i64, end_col: i64) -> Value
     ```
     tạo `Value::record("Span", vec![("file", ...), ("line", ...), ("col", ...), ("end_line", ...), ("end_col", ...)])`.
   - Đổi chữ ký `Value::ban_ghi_error(message: impl Into<String>, span: Option<Value>) -> Value` (trường `"span"` nhận `Value::opt(span)` — nơi `Some(v)` là bản ghi `Span`). Cập nhật mọi caller hiện truyền `None` (không lỗi biên dịch; khi có nguồn span thật sẽ truyền `Some(Value::ban_ghi_span(...))`).
2. **`crates/vis-runtime/src/builtin/method.rs`** (dùng chung cho **cả `vis-interp` và `vis-vm`**):
   - Xử lý phương thức `.to_str()` trên `Value::Record(r)` khi `r.name == "Span"`:
     - Trích trường `file`, `line`, `col` ⇒ trả `Value::Str(format!("{file}:{line}:{col}"))` (đòi 0 đối số).
3. **`crates/vis-core/src/json/mod.rs:517`**:
   - Kiểm tra đường `json.encode` cho `Value::Record(r) if r.name == "Error"`: đảm bảo trường `"span"` khi `Some(Span{...})` encode thành object JSON `{ "file": ..., "line": ..., "col": ..., "end_line": ..., "end_col": ... }`, khi `None` encode thành `null`.
4. **Kiểm thử (parity interp ≡ VM, R8 giữ `40/40`)**:
   - Cập nhật mọi test cũ trong workspace đang tạo `Error(message: ..., span: Some("a:1:1"))` sang `Span(file: "a", line: 1, col: 1, end_line: 1, end_col: 1)`.
   - Thêm ≥ 5 ca E2E mới (interp ≡ VM) trong `crates/vis-cli/tests/lang_it/` (vào module con sẵn có như `vd_205.rs` hoặc `vd267_panic.rs`):
     - Tạo `Span` & `Error` với `span: Some(Span(...))`, đọc `e.span?.file`, `e.span?.line`, `e.span?.to_str()` == `"app.vis:10:4"`;
     - `Error` với `span: None` ⇒ `e.span?.to_str()` == `None`;
     - Gán `span: Some("chuỗi cũ")` vào `Error` ⇒ tyck từ chối tĩnh **`VS0412`**;
     - `json.encode(err)` xuất đúng object `span` cấu trúc (hoặc `null`);
     - `impl Error` cho kiểu người dùng với `fn span(self) -> Span?` biên dịch & chạy đúng cả 2 đường.

- **Commit 2**: `[ST-410b] triển khai ADR-014 Pha 2A trên track/v2.0: bản ghi dựng sẵn Span, Error.span: Span? và Span.to_str() trên interp và VM (VD-477)`

---

## 3. Commit 3 — `ST-410c` (`ADR-014` Pha 2B): Kiểu `set[T]` tách biệt, `Value::Set` (32 B), `VBC1 v3` & Trọn 7 Cổng Sóng 101

Theo [`docs/adr/ADR-014-vs4-language-security-migrate.md`](../../docs/adr/ADR-014-vs4-language-security-migrate.md) §2.2 (2):

### 3.1 Hệ kiểu `Type::Set(Box<Type>)` (`vis-hir`, `vis-types`)
1. **`crates/vis-hir/src/ty.rs`**:
   - Thêm biến thể **`Type::Set(Box<Type>)`**; hiển thị `set[T]` (trong `name()` và `show()`).
2. **`crates/vis-types/src/lower/` & `crates/vis-types/src/tyck/`**:
   - Hỗ trợ cú pháp kiểu **`set[T]`** trong chú thích kiểu (như `let s: set[int] = set{}`, `fn f(xs: set[str]) -> set[str]: ...`).
   - Biểu thức `set{e1, e2, ...}` (`HExpr::Set`) có kiểu **`Type::Set(Box<Type>)`** (tách biệt hoàn toàn khỏi `Type::List`!).
   - Ràng buộc phần tử `T` phải là kiểu so sánh bằng được / băm hợp lệ (cho phép: `int`, `str`, `bool`, `char`, `bytes`, `path`, `size`, `duration` — từ chối tĩnh `VS0412` nếu `T` là `fn`, `Task`, `Chan`, `Cap`, `list`, `map`, `set`, `float` với thông điệp rõ ràng).
   - Truyền `set[T]` vào vị trí đòi `list[T]` (hoặc ngược lại) ⇒ lỗi tĩnh **`VS0412`** (nêu gợi ý dùng `.to_list()`).
   - Hỗ trợ đầy đủ 8 phương thức của `set[T]` trong tyck:
     - `s.has(x: T) -> bool`
     - `s.add(x: T) -> set[T]` (bất biến/CoW, trả tập mới)
     - `s.remove(x: T) -> set[T]` (bất biến/CoW, trả tập mới)
     - `s.len() -> int` (và `len(s)` builtin trả `int`)
     - `s.union(other: set[T]) -> set[T]`
     - `s.intersect(other: set[T]) -> set[T]`
     - `s.diff(other: set[T]) -> set[T]`
     - `s.to_list() -> list[T]` (thứ tự chèn tất định)
   - Hỗ trợ `for x in s:` (biến lặp `x` mang kiểu `T`), toán tử `==` / `!=` giữa hai `set[T]`.

### 3.2 Giá trị `Value::Set` (Giữ cứng 32 Byte) & Runtime Chung (`vis-core`, `vis-runtime`, `vis-interp`, `vis-vm`)
1. **`crates/vis-core/src/value/mod.rs`**:
   - Thêm biến thể **`Value::Set(Rc<Vec<Value>>)`** (cùng kích thước con trỏ 8 byte như `Value::List` ⇒ **BẮT BUỘC giữ nguyên `const _: () = assert!(std::mem::size_of::<Value>() == 32);`**!).
   - Thêm helper `Value::set(items: Vec<Value>) -> Value` tự khử trùng theo `eq_value` và giữ nguyên thứ tự chèn đầu tiên (tất định 100%).
2. **`crates/vis-core/src/value/show_eq.rs`**:
   - `Show`: `set{1, 2, 3}` (rỗng: `set{}`).
   - `eq_value`: hai `Value::Set` bằng nhau khi và chỉ khi cùng độ dài và mọi phần tử của `a` đều tồn tại trong `b` (không phụ thuộc thứ tự: `set{1, 2} == set{2, 1}` là `true`!).
   - `Value::Set` **không** bằng `Value::List` (`set{1, 2} != [1, 2]`).
3. **Runtime chung (`vis-runtime`, `vis-interp`, `vis-vm`)**:
   - `HExpr::Set` trong `vis-interp` (cả đường thường & frame) và `Instr::MakeSet(u16)` trong `vis-vm` (cả đường thường & frame) dựng `Value::set(items)`.
   - Triển khai 8 phương thức `has`, `add`, `remove`, `len`, `union`, `intersect`, `diff`, `to_list` + `len(s)` + iterator `for x in s:` dùng chung trong `vis-runtime` để interp và VM **byte-y-hệt**!
   - `vis-core/src/json/mod.rs`: encode `Value::Set` thành JSON array (thứ tự chèn tất định).

### 3.3 Nâng `VBC1` `VERSION = 2 → 3` & Re-pin Cache (`VD-129`)
1. **`crates/vis-bytecode/src/format.rs:45`**:
   - Tăng **`pub const VERSION: u16 = 3;`** (giữ `MAGIC = *b"VBC1"`, ghi chú lý do: `MakeSet` sinh `Value::Set` thay vì `Value::List`, bài học `ST-246/VD-244`). Cập nhật các test header `VERSION` trong `vis-bytecode`.
2. **`crates/vis-loader/src/cache.rs`**:
   - Nối `+v200-alpha1-vbc3-set-2026-12-07` vào `PHIEN_BAN`, re-pin `khoa_cache_ghim` sang hash mới, và thêm **`assert_ne!`** khoá cũ Sóng 100 (`ca0787af87355bb2385b87ee729272a827280e3ec65ec181916bd864684ca19a`).
3. **Kiểm thử & Cập nhật `vis-diff`**:
   - Cập nhật các test `v1.x` cũ vốn dựa vào `set{...}` là `list[T]` (và kiểm tra xem `test/sem` / `test/conformance` nào dùng `set{...}` như `list` thì cập nhật sạch trên `track/v2.0`).
   - Thêm ≥ 8 ca E2E `set[T]` parity interp ≡ VM (khử trùng, `Show`, `==` không phụ thuộc thứ tự, `has`/`add`/`remove`/`len`/`union`/`intersect`/`diff`/`to_list()`, `for x in s:`, từ chối `set[int]` gán `list[int]` ⇒ `VS0412`, từ chối `set{1.5}` hoặc `set{[1]}` ⇒ `VS0412`) vào aggregator `crates/vis-cli/tests/lang_it/` (**R8 giữ `40/40`**!).

### 3.4 Chạy Trọn 7/7 Cổng Sóng 101 trên `track/v2.0`
1. `./vis-dev gate --fast` (`ps`)
2. `cargo clippy --workspace --all-targets -- -D warnings` (`ps`)
3. `./bin/vis-dag-check` (`24 crate / 5 tầng`) & `./vis-dev rules` (`0 unsafe`, `R8 = 40/40`, `BLOCK_COUNT = 31`)
4. `./bin/vis-targets --wasm` (`24×2` + WASI `390/390` + `400×2`)
5. `VIS_DIFF_N=100000 ./bin/vis-diff` (**`lech = 0`**)
6. Sync `track/v2.0` sang `psvn` Windows → `./vis-dev gate --fast` exit 0, rồi dọn `target` + restore `psvn` về `main` sạch (`DIRTY=0`, `C:` ≥ 20G trống).
7. Push **CHỈ `origin/track/v2.0`** (xác nhận `origin/main` nguyên vẹn, 0 commit `2.0` lọt vào `main`!).

- **Commit 3**: `[ST-410c] triển khai ADR-014 Pha 2B trên track/v2.0: kiểu set[T] tách biệt (Value::Set 32B), nâng VBC1 VERSION=3 và re-pin cache (VD-477)`

---

## 4. Điểm Dừng Cứng Trình Agent 0

Hoàn tất `ST-410a..c` trên `origin/track/v2.0` và xanh đủ **7/7 cổng**, gửi 1 báo cáo gồm:
- 3 SHA commit `[ST-410a]`, `[ST-410b]`, `[ST-410c]` trên `origin/track/v2.0`;
- Bảng bằng chứng đủ 7 cổng (`ps` `gate --fast`, `clippy`, `vis-dag-check`, `vis-dev rules`, `vis-targets --wasm`, `vis-diff 100k lech=0`, `psvn` Windows `gate --fast` exit 0 + log/sha256);
- `df -h /` (`ps`) & `df -h /c` (`psvn`), xác nhận `size_of::<Value>() == 32` và `origin/main` nguyên vẹn.

**DỪNG CỨNG** — chờ Agent 0 kiểm toán Sóng 101 và mở **Sóng 102** (`ADR-012` Pha 2 + Pha 3: `SendValue` + M:N Work-Stealing + `CycleTracker` trial-deletion khép nốt nợ `#12` cuối cùng!).
