<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-014 — Ngôn ngữ, hệ kiểu, bảo mật mặc định, hạ tầng trình biên dịch và công cụ di trú `vis migrate` (`v2.0.0` / VS4 · `#33`, `#109a`, `#113`, `#116`, `#143`, `#155`)

> **Tài liệu dẫn chiếu đã gộp/gỡ**: xem [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md).

## Tóm tắt

Bản ghi quyết định kiến trúc này xác lập định hướng phát triển cho track `v2.0.0` (VS4) trên nhánh cách ly `track/v2.0`, nhằm đồng thời xử lý các khoản nợ hạ tầng/bảo mật còn lại và mở rộng năng lực ngôn ngữ, hệ kiểu, ABI plugin cùng công cụ di trú. Quyết định bao gồm ba pha: (i) khép bốn mục hạ tầng và bảo mật mặc định (`#33`, `#109a`/`#116`, `#113`, `#143`) và ghi nhận `#155` đã được đóng trước đó; (ii) tiến hóa hệ kiểu và biểu diễn chẩn đoán với `Error.span: Span?` có cấu trúc, tách `set[T]` khỏi `list[T]`, và nâng định dạng bytecode `VBC1` từ phiên bản 2 lên 3; (iii) bổ sung `dyn Trait`, `stream[T]` lười, `VIS_PLUGIN_ABI_V2`, và công cụ `vis migrate` cùng tài liệu `docs/MIGRATION-v1-to-v2.md`. Toàn bộ quyết định chịu ràng buộc bởi các bất biến: `#![forbid(unsafe_code)]`, 0 phụ thuộc Cargo bên thứ ba mới, `R8 ≤ 40`, và `VIS_DIFF_N=100000 lech=0`.

## Bối cảnh

### 1. Hiện trạng mã nguồn tại `v1.4.1`

Khảo sát mã nguồn `v1.4.1` cho thấy sáu nhóm vấn đề/khoản nợ kỹ thuật có vị trí đích danh trong cây mã, liên quan trực tiếp đến mục tiêu VS4:

1. **`#33` (mặc định `--strict-caps`)**: tại [`crates/vis-cli/src/cli/run_cmd/mod.rs:336`](../../crates/vis-cli/src/cli/run_cmd/mod.rs), biểu thức `let siet = strict_caps || (co_pkg && !no_strict_caps);` khiến tập lệnh đơn (không dùng gói) vẫn được cấp quyền ngầm định, trừ khi người dùng truyền `--strict-caps` một cách tường minh.

2. **`#143` (`NamePolicy::Strict` nhất quán)**: tại [`crates/vis-loader/src/modules/nap.rs:330-335`](../../crates/vis-loader/src/modules/nap.rs), `NamePolicy::Strict` chỉ được bật khi `trong_module = !con.is_empty() || self.mod_cua_rel.len() > 1`; tệp đơn rơi về `NamePolicy::Permissive`, làm nảy sinh sự không nhất quán giữa các ngữ cảnh nạp mô-đun.

3. **`#109a` / `#116` (độ phủ `next_block()` đối với khối `07xx`)**: tại [`crates/vis-diag/src/tra_cuu.rs:31-37`](../../crates/vis-diag/src/tra_cuu.rs), hàm luôn tính `max(issued, reserved) + 1` và trả `801` ngay cả khi khối `07xx` mới dùng đến `VS0708`. Hệ quả là việc cấp mã mới trong các khối `01xx`..`07xx` phải dò tìm thủ công.

4. **`#113` (ràng buộc `TEN_THE` tại thời điểm biên dịch)**: tại [`crates/vis-bytecode/src/format.rs:386`](../../crates/vis-bytecode/src/format.rs), `pub const TEN_THE: [&str; 55]` được định nghĩa tách rời khỏi định nghĩa `Instr`. Cấu trúc này cho phép sai lệch lặng lẽ khi thêm biến thể `Instr` mới nhưng chưa cập nhật `TEN_THE`, và chỉ có thể bị phát hiện ở pha kiểm thử.

5. **`#155` (chú thích tham số lambda — hiệu đính `VD-477`)**: kiểm toán mã nguồn xác nhận `#155` đã được đóng ở `ST-301` ([`crates/vis-syntax/src/parse/expr.rs:48-140`](../../crates/vis-syntax/src/parse/expr.rs), 22 ca trong `vd283_lambda_annot.rs`) với cú pháp chuẩn ViScript `(x: int, y: str) -> int => ...` và `fn(x: int) -> int: ...` (không dùng cú pháp `|x|` của Rust). Do đó, khoản mục này không cần triển khai lại trong Sóng 101.

6. **`Error.span`, `set[T]`, `VIS_PLUGIN_ABI_V1`, `v2-compat`**:
   - Tại [`crates/vis-types/src/lower/co_so.rs:438`](../../crates/vis-types/src/lower/co_so.rs), bản ghi dựng sẵn `Error` đang khai báo `span: str?`.
   - `set{...}` hiện có kiểu `list[T]` (được giữ suốt dòng `1.x` theo `ADR-003` mục C). `Instr::MakeSet(u16)` đã tồn tại ở thẻ 19 ([`vis-bytecode/src/format.rs:190`](../../crates/vis-bytecode/src/format.rs)); định dạng bytecode hiện tại là `MAGIC = "VBC1"`, `VERSION = 2` ([`format.rs:45`](../../crates/vis-bytecode/src/format.rs)).
   - Tại [`crates/vis-plugin-abi/src/lib.rs:23`](../../crates/vis-plugin-abi/src/lib.rs), `pub const VIS_PLUGIN_ABI_V1: u32 = 1;`.
   - `crates/vis-cli/src/cli/v2_compat.rs` (đã gỡ ở Sóng 107) trước đó đã có bộ quét token bốn quy tắc `V2-CAPS`, `V2-CHAN0`, `V2-ERRSPAN`, `V2-SET`.

### 2. Vấn đề cần giải quyết

Từ hiện trạng trên, cần một quyết định thống nhất để: (a) đưa các cơ chế bảo mật/chính sách tên về trạng thái mặc định an toàn và nhất quán; (b) loại bỏ các điểm mơ hồ trong quy trình cấp mã chẩn đoán và đồng bộ opcode/tên thể hiện; (c) tiến hóa mô hình kiểu và định dạng bytecode theo hướng có cấu trúc, có khả năng di trú; và (d) cung cấp công cụ di trú tự động nhằm giảm chi phí chuyển đổi từ `v1.x` sang `v2.0.0`.

## Quyết định

### 2.1. Pha 1 (Sóng 100 — `ST-409b`/`ST-409e`): Khép bốn khoản nợ hạ tầng và bảo mật mặc định (`#33`, `#109a`/`#116`, `#113`, `#143`)

1. **`#109a`/`#116` (`crates/vis-diag/src/tra_cuu.rs`)**:
   - Giữ `next_block() -> u16` cho mục đích mở khối mới (`08xx` = `801`).
   - Bổ sung hàm công khai `next_code_in_block(block: u16) -> Option<u16>` để trả về mã kế tiếp còn trống trong khối `block` (ví dụ `next_code_in_block(7) == Some(709)`); hàm trả `None` nếu khối đã đầy đến `block*100 + 99`.
   - Bổ sung kiểm thử đơn vị phủ đủ các khối `1..=7`.

2. **`#113` (`crates/vis-bytecode/src/format.rs`)**:
   - Ràng buộc `TEN_THE` với enum `Instr` tại thời điểm biên dịch bằng phương thức `Instr::ten_the(&self) -> &'static str` sử dụng `match self` toàn diện, không có nhánh wildcard `_`.
   - Bổ sung hằng `const SO_THE: usize = ...` và kiểm tra biên dịch `const _: () = assert!(TEN_THE.len() == SO_THE);`.
   - Bổ sung kiểm thử đơn vị đối chiếu tương ứng 1–1 giữa `Instr::tag()` và `TEN_THE[tag]`. Theo thiết kế này, việc thêm opcode mới mà quên cập nhật `TEN_THE` sẽ gây lỗi biên dịch ngay lập tức.

3. **`#143` (`crates/vis-loader/src/modules/nap.rs`)**:
   - Trên `track/v2.0`, đổi chính sách tên mặc định thành `NamePolicy::Strict` đồng nhất cho mọi tệp nguồn, bao gồm cả tệp đơn và tệp trong cây mô-đun.
   - Loại bỏ ngoại lệ `Permissive` ngầm; tên biến/hàm không tồn tại phải bị chặn tĩnh bằng `VS0301` ngay tại pha `check`/`compile`, thay vì lọt xuống lỗi thời gian chạy `VS0501`.

4. **`#33` (`crates/vis-cli/src/cli/run_cmd.rs` và `run.rs`)**:
   - Lật mặc định của `vis run` thành `let siet = !no_strict_caps;` (tức bật `--strict-caps` theo mặc định toàn cục).
   - Giữ cờ thoát hiểm tường minh `--no-strict-caps` trong giai đoạn `2.0.0-alpha` (kèm cảnh báo ra stderr khi `co_pkg`).
   - `vis test` bật mặc định `strict = true` và hỗ trợ `--no-strict-caps` cùng `--cap <spec>` để chuyển tiếp xuống tiến trình con.

### 2.2. Pha 2 (Sóng 101 — `ST-410b`/`ST-410c`): Tiến hóa ngôn ngữ và hệ kiểu (`Error.span`, `set[T]`, `VBC1 v3`)

1. **`Error.span: Span?` có cấu trúc**:
   - Đổi trường `span` của bản ghi dựng sẵn `Error` từ `str?` sang bản ghi chuẩn `Span = { file: str, line: int, col: int, end_line: int, end_col: int }` (`RecId(2)`, `Error.span: Span?`).
   - Bổ sung phương thức tiện ích `Span.to_str() -> str` (định dạng `"file:line:col"`) nhằm hỗ trợ chuyển tiếp tương thích trong giai đoạn di trú.

2. **Tách biệt kiểu `set[T]` khỏi `list[T]`**:
   - Biểu thức `set{1, 2, 3}` có kiểu riêng `set[int]` (`Type::Set(Box<Type>)`), với ràng buộc phần tử `T` phải so sánh bằng được (`int`, `str`, `bool`, `char`, `bytes`, `path`).
   - Giá trị thời gian chạy sử dụng `Value::Set(Rc<Vec<Value>>)` và phải giữ bất biến `size_of::<Value>() == 32`.
   - Tập hợp hỗ trợ các thao tác `has`, `add`, `remove`, `len`, `union`, `intersect`, `diff`, `to_list()` (thứ tự tất định) và phép lặp `for x in s:`.
   - Đổi ngữ nghĩa `Instr::MakeSet(u16)` sang tạo `Value::Set`; do đó tăng `vis_bytecode::format::VERSION` từ `2` lên `3` (giữ `MAGIC = b"VBC1"`) và re-pin `cache::PHIEN_BAN` theo `VD-129` để bytecode `v2` cũ bị từ chối sạch.

### 2.3. Pha 3 (Sóng 103): `dyn Trait`, `stream` lười, `VIS_PLUGIN_ABI_V2` và công cụ `vis migrate`

1. **`dyn Trait` và `stream[T]` lười**:
   - `dyn Trait`: hỗ trợ đa hình động bằng cơ chế phân phối theo tên kiểu thời gian chạy và tên phương thức (0 `unsafe`; không dùng bảng vtable), ưu tiên các trait tiêu chuẩn (`Show`/`Display`, `Eq`, `Iter`).
   - `stream[T]`: iterator kéo lười (`map`/`filter`/`take`/`collect`) kết hợp tự nhiên với pipeline `|>` và `cmd` trả luồng dữ liệu lớn, nhằm tránh ép tải toàn bộ dữ liệu vào RAM.

2. **`VIS_PLUGIN_ABI_V2 = 2`**:
   - Nâng cấp `crates/vis-plugin-abi` để hỗ trợ `PluginValue::Set`, `Span` có cấu trúc trong `vis_plugin_abi::Error`, và capability streaming.
   - Host `vis-plugin-host` cung cấp lớp chuyển đổi rõ ràng hoặc từ chối ABI v1 với thông điệp nâng cấp minh bạch.

3. **Công cụ di trú tự động `vis migrate` và `docs/MIGRATION-v1-to-v2.md`**:
   - Mở rộng từ bốn quy tắc của `vis check --v2-compat` (`V2-CAPS`, `V2-CHAN0`, `V2-ERRSPAN`, `V2-SET`) thành lệnh `vis migrate [--dry-run] [--write] <path>` với các hành vi sau:
     - Gợi ý/chèn khai báo `cap[...]` cho `main` dựa trên phân tích tĩnh `--audit-caps`/`--dry`.
     - Chuyển `e.span` sang `e.span?.to_str()` ở ngữ cảnh kỳ vọng `str`.
     - Gắn chú thích/cảnh báo rõ tại các vị trí dùng `set{...}` truyền vào tham số `list[T]` (gợi ý `.to_list()`) hoặc `chan(0)` cũ kỳ vọng `VS0505`.
     - Gọi `vis pkg migrate` để nâng `vis.lock` v2 → `vis.toml` + `vis.lock` v3.
   - Bắt buộc hoàn tất `docs/MIGRATION-v1-to-v2.md` trước khi cắt `v2.0.0-beta.1`.

## Lý do và phương án thay thế

### 1. Bật `--strict-caps` theo mặc định (`#33`)
- **Lý do**: cấu hình mặc định hiện hành cho phép tập lệnh đơn nhận quyền ngầm định, làm suy yếu nguyên tắc tối thiểu đặc quyền. Việc lật mặc định giúp trạng thái an toàn trở thành trạng thái mặc định.
- **Phương án thay thế được cân nhắc**: giữ nguyên hành vi cũ và chỉ yêu cầu người dùng tự bật `--strict-caps`. Phương án này bị loại vì không khép được `#33` và để lại rủi ro cấu hình ngầm. Quyết định hiện hành vẫn giữ `--no-strict-caps` như cơ chế thoát hiểm tường minh trong giai đoạn `2.0.0-alpha` để kiểm soát chi phí di trú.

### 2. Thống nhất `NamePolicy::Strict` cho mọi tệp nguồn (`#143`)
- **Lý do**: sự khác biệt giữa tệp đơn (`Permissive`) và tệp trong cây mô-đun (`Strict`) tạo hành vi không nhất quán và trì hoãn phát hiện lỗi tên đến thời gian chạy (`VS0501`).
- **Phương án thay thế được cân nhắc**: duy trì ngoại lệ `Permissive` cho tệp đơn để giảm ma sát ban đầu. Phương án này bị loại vì làm suy yếu tính dự đoán của pha kiểm tra tĩnh và không phù hợp với mục tiêu nhất quán ngữ nghĩa của VS4.

### 3. Bổ sung `next_code_in_block()` bên cạnh `next_block()` (`#109a`/`#116`)
- **Lý do**: `next_block()` chỉ đáp ứng nhu cầu mở khối mới, không hỗ trợ cấp mã kế tiếp trong khối đang có khoảng trống. API bổ sung cho phép cấp mã tất định, giảm thao tác dò tay.
- **Phương án thay thế được cân nhắc**: tiếp tục dò thủ công hoặc chỉ dựa vào `next_block()`. Phương án này bị loại vì không giải quyết được tình trạng bỏ trống trong các khối `01xx`..`07xx`.

### 4. Ràng buộc `TEN_THE` với `Instr` tại thời điểm biên dịch (`#113`)
- **Lý do**: đồng bộ thủ công giữa enum opcode và bảng tên là nguồn lỗi lặng lẽ. Cơ chế `match` toàn diện và kiểm tra hằng số chuyển lỗi đồng bộ sang thời điểm biên dịch.
- **Phương án thay thế được cân nhắc**: duy trì hằng mảng tách rời và dựa vào kiểm thử. Phương án này bị loại vì phát hiện muộn hơn và phụ thuộc vào độ phủ kiểm thử.

### 5. `Error.span` có cấu trúc và `set[T]` tách biệt
- **Lý do**: `span: str?` làm hạn chế khả năng xử lý máy-móc của thông tin vị trí lỗi; kiểu `set{...}` bị ép về `list[T]` làm mơ hồ ngữ nghĩa tập hợp. Việc chuyển sang `Span` có cấu trúc và `set[T]` riêng giúp mô hình hóa dữ liệu rõ ràng hơn, đồng thời cho phép tối ưu/hành vi tập hợp đúng ngữ nghĩa.
- **Phương án thay thế được cân nhắc**: giữ nguyên `str?` và tiếp tục biểu diễn tập hợp bằng `list[T]`. Phương án này bị loại vì tích lũy nợ ngữ nghĩa và làm công cụ di trú/phân tích kém chính xác. Để kiểm soát chi phí chuyển đổi, quyết định bổ sung `Span.to_str()` và quy tắc di trú tương ứng.

### 6. Nâng `VBC1` lên phiên bản 3 và re-pin cache
- **Lý do**: thay đổi ngữ nghĩa `Instr::MakeSet(u16)` (tạo `Value::Set`) làm thay đổi hợp đồng bytecode; do đó cần tăng phiên bản định dạng để từ chối bytecode cũ một cách sạch.
- **Phương án thay thế được cân nhắc**: giữ phiên bản 2 và cố gắng tương thích ngầm. Phương án này bị loại vì tạo nguy cơ diễn giải sai bytecode cũ. Quyết định đi kèm re-pin `cache::PHIEN_BAN` theo `VD-129`.

### 7. `dyn Trait`, `stream[T]` lười, ABI v2 và `vis migrate`
- **Lý do**: các nhu cầu đa hình động, xử lý luồng dữ liệu lớn, và tương thích plugin/di trú vượt quá khả năng của các cơ chế hiện hành. Thiết kế được chọn ưu tiên an toàn (0 `unsafe`, không vtable), hiệu quả bộ nhớ (`stream[T]` lười), và khả năng di trú có kiểm soát (`vis migrate`, tài liệu di trú).
- **Phương án thay thế được cân nhắc**: trì hoãn các năng lực này hoặc chỉ cung cấp hướng dẫn thủ công. Phương án này bị loại vì không khép các mục tiêu VS4 đã nêu và làm tăng chi phí nâng cấp thủ công, dễ sai sót.

## Hệ quả

### Tác động tích cực
- Tăng cường bảo mật mặc định cho lệnh chạy và kiểm thử bằng chính sách capability nghiêm ngặt theo mặc định.
- Đồng nhất hành vi kiểm tra tên giữa tệp đơn và mô-đun, giúp phát hiện lỗi sớm hơn ở pha `check`/`compile`.
- Giảm rủi ro sai lệch giữa opcode và tên thể hiện nhờ ràng buộc tại thời điểm biên dịch.
- Cải thiện tính máy-móc hóa của thông tin chẩn đoán (`Error.span` có cấu trúc) và độ rõ ràng của hệ kiểu (`set[T]` tách biệt).
- Chuẩn bị đường nâng cấp có kiểm soát cho hệ sinh thái (ABI v2, công cụ di trú, tài liệu di trú).

### Chi phí và tác động phát sinh
- **Thay đổi phá vỡ có chủ đích**: hành vi mặc định về capability và chính sách tên sẽ nghiêm ngặt hơn; mã nguồn phụ thuộc hành vi ngầm có thể cần điều chỉnh.
- **Di trú dữ liệu/bytecode**: việc nâng `VBC1` lên phiên bản 3 và re-pin cache làm bytecode v2 cũ bị từ chối; cần biên dịch lại.
- **Chi phí triển khai công cụ**: `vis migrate` và `docs/MIGRATION-v1-to-v2.md` đòi hỏi bảo trì quy tắc chuyển đổi tương ứng với các thay đổi ngôn ngữ/CLI/lock.
- **Nghiệm thu tương thích**: các thay đổi ở pha 2/3 yêu cầu bảo toàn các bất biến đã nêu, đặc biệt là parity interp ↔ VM (`VIS_DIFF_N=100000 lech=0`) và giới hạn `R8 ≤ 40`.

### Rủi ro và biện pháp giảm thiểu
- **Rủi ro gián đoạn do bật strict caps mặc định**: giảm thiểu bằng cờ `--no-strict-caps` trong giai đoạn `2.0.0-alpha` và cảnh báo khi có gói.
- **Rủi ro sai lệch khi nâng định dạng bytecode/kiểu runtime**: giảm thiểu bằng tăng phiên bản `VBC1` (`2 → 3`), re-pin cache, và kiểm thử hồi quy/parity.
- **Rủi ro di trú thủ công sai**: giảm thiểu bằng `vis check --v2-compat` (đã có quy tắc nền) và `vis migrate` với các biến đổi/gợi ý tường minh.
- **Rủi ro tăng độ phức tạp triển khai**: giảm thiểu bằng phân pha (Sóng 100/101/103), giữ bất biến `0 unsafe` và không thêm phụ thuộc bên thứ ba.

## Trạng thái

| Trường | Giá trị |
|---|---|
| **Mã quyết định** | ADR-014 |
| **Trạng thái** | **`ACCEPTED`** (`VD-475`, Agent 0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-06) |
| **Đích phát hành** | **Track `v2.0.0` (VS4)** — nhánh cách ly **`track/v2.0`** (không trộn vào `main` `1.4.x`) |
| **Mục nợ được khép** | `#33` (`--strict-caps` mặc định), `#109a`/`#116` (`next_block` phủ `07xx`), `#113` (`TEN_THE` compile-time), `#143` (`NamePolicy::Strict` nhất quán), `#155` (lambda param annotation; đã đóng ở `ST-301`, ghi nhận theo hiệu đính `VD-477`) |
| **Hạng mục mở rộng VS4** | `set[T]` tách biệt, `Error.span: Span` có cấu trúc, `dyn Trait`, `stream` lười, `VIS_PLUGIN_ABI_V2`, công cụ `vis migrate` + `docs/MIGRATION-v1-to-v2.md` |
| **Bất biến áp dụng** | `#![forbid(unsafe_code)]`, **0 phụ thuộc Cargo bên thứ ba mới**, `R8 ≤ 40`, `VIS_DIFF_N=100000 lech=0` |

### Lộ trình thực thi đã ghi nhận trên `track/v2.0`

- **Pha 1 (`ST-409b`/`ST-409e`, Sóng 100 — `DONE`)**: khép trọn bốn mục nền `#109a`/`#116`, `#113`, `#143`, `#33`; bổ sung kiểm thử hồi quy; đạt trạng thái xanh cổng trên `track/v2.0` (đồng thời ghi nhận `#155` đã đóng từ `ST-301`).
- **Pha 2 (Sóng 101 — `ST-410b`/`ST-410c`)**: triển khai `Error.span: Span?` + `Span.to_str()` + `set[T]` tách biệt (`Value::Set` 32B, `VBC1 v3`, re-pin cache) + parity `vis-diff 100k lech=0`.
- **Pha 3 (Sóng 103)**: triển khai `dyn Trait` + `stream[T]` + `VIS_PLUGIN_ABI_V2` + `vis migrate` + `docs/MIGRATION-v1-to-v2.md` (Sóng 102 chuyên biệt cho `ADR-012` M:N Work-Stealing & `CycleTracker` `#12`).

## Tham chiếu

- Tài liệu chỉ mục/quy chiếu: [`agent/DOC-QUY-CHIEU.md`](../../agent/DOC-QUY-CHIEU.md)
- Các điểm neo mã nguồn được nêu trong quyết định:
  - [`crates/vis-cli/src/cli/run_cmd/mod.rs`](../../crates/vis-cli/src/cli/run_cmd/mod.rs)
  - [`crates/vis-loader/src/modules/nap.rs`](../../crates/vis-loader/src/modules/nap.rs)
  - [`crates/vis-diag/src/tra_cuu.rs`](../../crates/vis-diag/src/tra_cuu.rs)
  - [`crates/vis-bytecode/src/format.rs`](../../crates/vis-bytecode/src/format.rs)
  - [`crates/vis-syntax/src/parse/expr.rs`](../../crates/vis-syntax/src/parse/expr.rs)
  - [`crates/vis-types/src/lower/co_so.rs`](../../crates/vis-types/src/lower/co_so.rs)
  - [`crates/vis-plugin-abi/src/lib.rs`](../../crates/vis-plugin-abi/src/lib.rs)
- Liên kết/quyết định liên quan được nhắc trong văn bản gốc: `ADR-003`, `ADR-012`, `VD-129`, `VD-475`, `VD-477`, `ST-301`, `ST-409b`, `ST-409e`, `ST-410b`, `ST-410c`, `#12`, `#33`, `#109a`, `#113`, `#116`, `#143`, `#155`.
