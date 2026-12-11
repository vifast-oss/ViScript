<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-014 — Ngôn ngữ, Hệ kiểu, Bảo mật Mặc định, Hạ tầng Compiler & Công cụ Di trú `vis migrate` (`v2.0.0` / VS4 · `#33`, `#109a`, `#113`, `#116`, `#143`, `#155`)

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06)** |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (KHÔNG trộn vào `main` `1.4.x`) |
| **Mục sổ nợ khép** | `#33` (`--strict-caps` mặc định), `#109a`/`#116` (`next_block` phủ `07xx`), `#113` (`TEN_THE` compile-time), `#143` (`NamePolicy::Strict` nhất quán), `#155` (lambda param annotation) |
| **Hạng mục mở rộng VS4** | `set[T]` tách biệt, `Error.span: Span` có cấu trúc, `dyn Trait`, `stream` lười, `VIS_PLUGIN_ABI_V2`, công cụ **`vis migrate`** + `docs/MIGRATION-v1-to-v2.md` |
| **Bất biến tuyệt đối** | `#![forbid(unsafe_code)]`, **0 phụ thuộc Cargo bên thứ ba mới**, `R8 ≤ 40`, `VIS_DIFF_N=100000 lech=0` |

---

## 1. Bối cảnh & Hiện trạng Mã Nguồn Thực tế (`v1.4.1`)

Toàn bộ 6 mục kỹ thuật còn lại trong sổ nợ `agent/SO-NO.md` (ngoài nhóm đồng thời `ADR-012` và gói `ADR-013`) cùng các hạn chế đã công bố ở `docs/SPEC.md` §12 đều có vị trí đích danh trong mã nguồn `v1.4.1`:

1. **`#33` (`--strict-caps` mặc định)**: [`crates/vis-cli/src/cli/run_cmd.rs:336`](../../crates/vis-cli/src/cli/run_cmd.rs) đang viết `let siet = strict_caps || (co_pkg && !no_strict_caps);` — tức script đơn không dùng gói vẫn được cấp quyền ngầm trừ khi truyền `--strict-caps`.
2. **`#143` (`NamePolicy::Strict` nhất quán)**: [`crates/vis-loader/src/modules/nap.rs:330-335`](../../crates/vis-loader/src/modules/nap.rs) bật `NamePolicy::Strict` chỉ khi `trong_module = !con.is_empty() || self.mod_cua_rel.len() > 1`, còn tệp đơn rơi về `NamePolicy::Permissive`.
3. **`#109a` / `#116` (`next_block()` phủ `07xx`)**: [`crates/vis-diag/src/tra_cuu.rs:31-37`](../../crates/vis-diag/src/tra_cuu.rs) luôn tính `max(issued, reserved) + 1` → trả `801` ngay cả khi khối `07xx` mới dùng đến `VS0708`, khiến việc cấp mã mới trong khối `01xx`..`07xx` phải dò tay.
4. **`#113` (`TEN_THE` compile-time)**: [`crates/vis-bytecode/src/format.rs:386`](../../crates/vis-bytecode/src/format.rs) định nghĩa `pub const TEN_THE: [&str; 55]` tách rời khỏi định nghĩa `Instr` — nếu thêm biến thể `Instr` mới có thể quên cập nhật `TEN_THE` tới lúc chạy test.
5. **`#155` (lambda param annotation — hiệu đính `VD-477`)**: kiểm toán mã nguồn thực tế xác nhận `#155` **đã được đóng ở `ST-301`** (`crates/vis-syntax/src/parse/expr.rs:48-140`, 22 ca `vd283_lambda_annot.rs`) với cú pháp chuẩn ViScript `(x: int, y: str) -> int => ...` và `fn(x: int) -> int: ...` (không dùng cú pháp `|x|` của Rust). Không cần triển khai lại ở Sóng 101.
6. **`Error.span`, `set[T]`, `VIS_PLUGIN_ABI_V1`, `v2-compat`**:
   - [`crates/vis-types/src/lower/co_so.rs:438`](../../crates/vis-types/src/lower/co_so.rs): bản ghi dựng sẵn `Error` đang khai `span: str?`.
   - `set{...}` hiện có kiểu `list[T]` (giữ suốt `1.x` theo `ADR-003` C); `Instr::MakeSet(u16)` đã có tại thẻ 19 (`vis-bytecode/src/format.rs:190`), định dạng bytecode hiện là `MAGIC = "VBC1"`, `VERSION = 2` (`format.rs:45`).
   - [`crates/vis-plugin-abi/src/lib.rs:23`](../../crates/vis-plugin-abi/src/lib.rs): `pub const VIS_PLUGIN_ABI_V1: u32 = 1;`.
   - `crates/vis-cli/src/cli/v2_compat.rs` (đã gỡ ở Sóng 107): đã có sẵn bộ quét token 4 quy tắc `V2-CAPS`, `V2-CHAN0`, `V2-ERRSPAN`, `V2-SET`.

---

## 2. Quyết định Kiến trúc

### 2.1 Pha 1 (Sóng 100 — `ST-409b`/`ST-409e`): Khép Trọn 4 Nợ Hạ tầng & Bảo mật Mặc định (`#33`, `#109a`/`#116`, `#113`, `#143`)

1. **`#109a`/`#116` (`crates/vis-diag/src/tra_cuu.rs`)**:
   - Giữ `next_block() -> u16` cho việc mở khối mới (`08xx` = `801`), đồng thời bổ sung hàm công khai **`next_code_in_block(block: u16) -> Option<u16>`** trả mã kế tiếp còn trống trong khối `block` (ví dụ `next_code_in_block(7) == Some(709)` — không còn phải dò tay, trả `None` nếu khối đã đầy `block*100 + 99`), kèm unit test phủ đủ `1..=7`.
2. **`#113` (`crates/vis-bytecode/src/format.rs`)**:
   - Ràng buộc `TEN_THE` với enum `Instr` ngay tại **thời điểm biên dịch**: thêm phương thức `Instr::ten_the(&self) -> &'static str` dùng `match self` **toàn diện không wildcard `_`** + hằng `const SO_THE: usize = ...` và `const _: () = assert!(TEN_THE.len() == SO_THE);` + unit test đối chiếu 1–1 `Instr::tag()` ↔ `TEN_THE[tag]`. Thêm bất kỳ opcode nào mà quên cập nhật `TEN_THE` sẽ **lỗi biên dịch ngay lập tức**.
3. **`#143` (`crates/vis-loader/src/modules/nap.rs`)**:
   - Đổi chính sách tên mặc định trên `track/v2.0` thành **`NamePolicy::Strict` đồng nhất cho mọi tệp nguồn** (cả tệp đơn lẫn tệp trong cây module), xoá ngoại lệ `Permissive` ngầm; tên biến/hàm không tồn tại luôn bị chặn tĩnh bằng `VS0301` ngay tại pha `check`/`compile` thay vì lọt xuống runtime `VS0501`.
4. **`#33` (`crates/vis-cli/src/cli/run_cmd.rs` & `run.rs`)**:
   - Lật mặc định `vis run`: `let siet = !no_strict_caps;` (**`--strict-caps` bật mặc định toàn cục**).
   - Giữ cờ thoát hiểm tường minh **`--no-strict-caps`** trong giai đoạn `2.0.0-alpha` (cảnh báo stderr khi `co_pkg`); `vis test` bật mặc định `strict = true` kèm `--no-strict-caps` & `--cap <spec>` chuyển tiếp xuống tiến trình con.

### 2.2 Pha 2 (Sóng 101): Tiến hoá Ngôn ngữ & Hệ kiểu (`Error.span`, `set[T]`, `VBC1 v3`)

1. **`Error.span: Span?` có cấu trúc**:
   - Đổi trường `span` của bản ghi dựng sẵn `Error` từ `str?` sang bản ghi chuẩn `Span = { file: str, line: int, col: int, end_line: int, end_col: int }` (`RecId(2)`, `Error.span: Span?`), đồng thời bổ sung phương thức tiện ích `Span.to_str() -> str` (định dạng `"file:line:col"`) để chuyển tiếp êm ái.
2. **Kiểu `set[T]` tách biệt khỏi `list[T]`**:
   - `set{1, 2, 3}` có kiểu riêng **`set[int]`** (`Type::Set(Box<Type>)`, yêu cầu `T` so sánh bằng được — `int`, `str`, `bool`, `char`, `bytes`, `path`), giá trị runtime **`Value::Set(Rc<Vec<Value>>)`** giữ bất biến `size_of::<Value>() == 32`, hỗ trợ `has`, `add`, `remove`, `len`, `union`, `intersect`, `diff`, `to_list()` (thứ tự tất định) và lặp `for x in s:`.
   - Đổi ngữ nghĩa `Instr::MakeSet(u16)` sang tạo `Value::Set` ⇒ tăng **`vis_bytecode::format::VERSION = 2 → 3`** (giữ `MAGIC = b"VBC1"`) và re-pin `cache::PHIEN_BAN` theo `VD-129` để bytecode `v2` cũ bị từ chối sạch.

### 2.3 Pha 3 (Sóng 103): `dyn Trait`, `stream` Lười, `VIS_PLUGIN_ABI_V2` & Công cụ **`vis migrate`**

1. **`dyn Trait` & `stream[T]` lười**:
   - `dyn Trait`: hỗ trợ đa hình động bằng dispatch tra theo tên kiểu runtime + tên method (0 `unsafe`; không dùng bảng vtable), ưu tiên các trait tiêu chuẩn (`Show`/`Display`, `Eq`, `Iter`).
   - `stream[T]`: iterator kéo lười (`map`/`filter`/`take`/`collect`) kết hợp tự nhiên với pipeline `|>` và `cmd` trả luồng dữ liệu lớn không ép tải hết vào RAM.
2. **`VIS_PLUGIN_ABI_V2 = 2`**:
   - Nâng cấp `crates/vis-plugin-abi` thêm hỗ trợ `PluginValue::Set`, `Span` có cấu trúc trong `vis_plugin_abi::Error`, và capability streaming; host `vis-plugin-host` cung cấp lớp chuyển đổi rõ ràng (hoặc từ chối ABI v1 với thông điệp nâng cấp minh bạch).
3. **Công cụ di trú tự động **`vis migrate`** & `docs/MIGRATION-v1-to-v2.md`**:
   - Mở rộng từ 4 quy tắc của `vis check --v2-compat` (`V2-CAPS`, `V2-CHAN0`, `V2-ERRSPAN`, `V2-SET`) thành lệnh **`vis migrate [--dry-run] [--write] <path>`**:
     - Tự gợi ý/chèn khai báo `cap[...]` cho `main` dựa trên phân tích tĩnh `--audit-caps`/`--dry`.
     - Chuyển `e.span` sang `e.span?.to_str()` ở ngữ cảnh kỳ vọng `str`.
     - Gắn chú thích cảnh báo rõ ở các vị trí dùng `set{...}` truyền vào tham số `list[T]` (gợi ý `.to_list()`) hoặc `chan(0)` cũ kỳ vọng `VS0505`.
     - Gọi `vis pkg migrate` nâng `vis.lock` v2 → `vis.toml` + `vis.lock` v3.
   - Bắt buộc hoàn tất `docs/MIGRATION-v1-to-v2.md` trước khi cắt `v2.0.0-beta.1`.

---

## 3. Lộ trình Thực thi trên `track/v2.0`

- **Pha 1 (`ST-409b`/`ST-409e`, Sóng 100 — `DONE`)**: khép trọn 4 mục nền `#109a`/`#116`, `#113`, `#143`, `#33` + kiểm thử hồi quy + xanh cổng trên `track/v2.0` (`#155` đã đóng từ `ST-301`).
- **Pha 2 (Sóng 101 — `ST-410b`/`ST-410c`)**: `Error.span: Span?` + `Span.to_str()` + `set[T]` tách biệt (`Value::Set` 32B, `VBC1 v3`, re-pin cache) + parity `vis-diff 100k lech=0`.
- **Pha 3 (Sóng 103)**: `dyn Trait` + `stream[T]` + `VIS_PLUGIN_ABI_V2` + `vis migrate` + `docs/MIGRATION-v1-to-v2.md` (Sóng 102 chuyên biệt cho `ADR-012` M:N Work-Stealing & `CycleTracker` `#12`).
