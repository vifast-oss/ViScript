<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-028 — I/O dạng dòng chảy với mức sử dụng RAM O(1): `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`

## Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc bổ sung ba hàm thư viện chuẩn phục vụ đọc dữ liệu theo dòng chảy (streaming) với mức sử dụng RAM hằng số theo kích thước đầu vào. Quyết định thuộc Pha 4B (`ST-874`, căn cứ `VD-892`) và được chấp thuận bởi `VD-898` (Agent 0, 2026-12-15). Phạm vi thay đổi là **bổ sung tương thích ngược**: `API-STD` tăng từ **424 lên 427** (thêm 3 hàm), số module giữ nguyên **27**; không thêm mã lỗi `API-CODES` mới (giữ **59**), không thêm gói Cargo mới, không dùng `unsafe`, đồng thời giữ nguyên `VBC1 VERSION = 2` và bố cục `Value = 32 B`.

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — được chốt bởi `VD-898` (Agent 0, 2026-12-15); thi công theo `ST-874` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-874`); [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) (`use std/...`); `VD-897`/`ADR-027` (nền tảng streaming phía host) |
| **Phạm vi** | Bổ sung tương thích ngược: `API-STD` **424 → 427** (thêm 3 hàm), module giữ **27**; **0** `API-CODES` mới (`59`); **0** gói Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

## Bối cảnh

Trước quyết định này, các hàm đọc tệp hiện hữu trong thư viện chuẩn chủ yếu nạp hoặc xử lý dữ liệu theo hướng toàn phần, do đó chi phí bộ nhớ tỷ lệ thuận với kích thước đầu vào. Nhu cầu đặt ra ở Pha 4B (`VD-892`, `ST-874`) là cung cấp đường dẫn đọc lười (lazy) cho các nguồn dữ liệu dạng dòng và dạng bản ghi, nhằm giữ mức sử dụng RAM ở mức hằng số đối với tệp lớn, đồng thời bảo toàn các ràng buộc bảo mật và ngữ nghĩa đã có của hệ thống.

Quyết định này kế thừa nền tảng streaming phía host đã được xác lập bởi `VD-897`/`ADR-027`, và tuân thủ quy ước định danh/gom nhóm mô-đun theo `ADR-024` (`use std/...`). Các ràng buộc bất biến cần duy trì gồm: không mở rộng mã lỗi `API-CODES`, không thay đổi phiên bản `VBC1`, không làm thay đổi kích thước biểu diễn `Value` (32 B), và không đưa thêm phụ thuộc/gói Cargo hay mã `unsafe`.

## Quyết định

### 1. Bổ sung ba API thư viện chuẩn

| `StdId` | Tên và chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `FsReadLinesStream` | `fs.read_lines_stream(str) -> Result[stream[str], Error]` | Mở tệp qua host **một lần** (cùng `FsGuard`/openat2/`O_NOFOLLOW`/cap như `fs.read_lines`), trả về một stream lười sinh từng dòng. Khi sinh dòng, bỏ ký tự `\r` ở cuối dòng; không sinh dòng rỗng cuối; ngữ nghĩa tách dòng tương thích với `chia_dong`/`fs.read_lines`. Trường hợp thiếu tệp hoặc lỗi mở tệp trả về `Err(Error)`; vi phạm cap/symlink/thoát gốc gây trap `VS0604`; lỗi đọc hoặc lỗi UTF-8 **phát sinh giữa luồng** gây trap `VS0501` tại lần kéo tương ứng. |
| `CsvStream` | `csv.stream(str) -> Result[stream[list[str]], Error]` | Mở tệp CSV qua host theo cùng cơ chế bảo mật như trên, sau đó giải mã lười từng bản ghi theo RFC 4180 (hỗ trợ quote kép, `""`, CRLF/LF, BOM đầu tệp, và trường chứa dấu phẩy/xuống dòng nhiều dòng). Mỗi phần tử của stream là một bản ghi `list[str]`. Lỗi mở tệp trả về `Err`; lỗi cú pháp CSV hoặc quote chưa đóng **phát sinh giữa luồng** gây trap `VS0501` (các bản ghi trước điểm lỗi đã được phát vẫn được giữ lại — khác với `csv.parse` theo mô hình toàn phần/all-or-nothing). |
| `JsonDecodeLinesStream` | `json.decode_lines_stream(str) -> Result[stream[Json], Error]` | Mở tệp NDJSON qua host, sau đó giải mã lười từng dòng theo chế độ strict (`decode_strict_boc`); bỏ qua dòng trắng hoặc dòng chỉ gồm khoảng trắng; lỗi được báo kèm **số dòng vật lý 1-based** (`dòng N`) và gây trap `VS0501` giữa luồng; các dòng trước điểm lỗi đã được phát vẫn được giữ lại. |

### 2. Phương án thi công

- Tại `vis-core::host::FsHost`, bổ sung `open_lines(&mut self, p) -> Result<Box<dyn LineReader>, String>`: host trả về một reader sở hữu descriptor tệp đã mở. Trên `vis-host-native::Runner`, hiện thực dùng `BufReader<File>` (RAM hằng số theo bộ đệm của `BufReader`, không nạp toàn bộ tệp). `FsGuard` ưu tiên `quyen_mo::mo_doc_dong` (openat2 với `RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS` / `O_NOFOLLOW` theo từng thành phần đường dẫn); nhánh fallback cap/mock giữ cơ chế `kiem_fs_canon` + `HostFs` (`VecLines`). `WasiFs`/`FsMock` phục vụ qua `VecLines` (WASI giữ preopen; mock bảo đảm tính tất định).
- Tại `vis-core::value::stream::StreamSrc`, bổ sung các biến thể `Lines { reader }`, `JsonLines { inner, line_no, done }`, `CsvRows { inner, state, done }`; biểu diễn `Value` vẫn giữ 32 B (`Stream(Rc<RefCell<VisStream>>)`).
- Tại `vis-runtime::builtin::stream_pull` (tách tệp riêng theo quy tắc R1-mềm), hàm nhận `host`/`span` và chuyển lỗi phát sinh giữa luồng thành trap `VS0501`, đồng thời đánh dấu `done`; hành vi của các stream `List/Set/Range` không thay đổi.
- Máy trạng thái CSV lười được đặt trong `stream_pull.rs` và tuân thủ cùng quy tắc với `csv.parse_with`; đường dẫn NDJSON lười trong `stream_pull.rs` dùng `vis_core::json::decode_strict_boc`.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Giới hạn bộ nhớ có thể dự đoán**: mô hình đọc lười theo dòng/bản ghi cho phép giữ RAM hằng số (O(1) theo kích thước tệp), phù hợp với tệp lớn và các kịch bản xử lý tuần tự.
2. **Tương thích ngữ nghĩa và bảo mật**: các API mới tái sử dụng ràng buộc mở tệp/capability đã có (`FsGuard`, openat2 `RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS`, `O_NOFOLLOW`, kiểm tra thoát gốc/cap) và giữ ngữ nghĩa tách dòng/giải mã nhất quán với các hàm hiện hữu (`fs.read_lines`, `chia_dong`, `csv.parse_with`, `decode_strict_boc`).
3. **Tính bổ sung, không phá vỡ**: quyết định chỉ mở rộng bề mặt API (424 → 427) mà không thêm mã lỗi, không đổi phiên bản `VBC1`, không đổi kích thước `Value`, không thêm phụ thuộc hay `unsafe`, qua đó giảm rủi ro tương thích.

### Phương án thay thế đã cân nhắc

- **Tiếp tục dùng mô hình nạp toàn phần (eager)**: đơn giản về hiện thực nhưng không đáp ứng mục tiêu RAM O(1) cho tệp lớn; vì vậy bị loại.
- **Định nghĩa mã lỗi mới cho lỗi giữa luồng**: làm tăng bề mặt `API-CODES` và chi phí tương thích; quyết định hiện hành ánh xạ lỗi đọc/UTF-8/cú pháp phát sinh giữa luồng về trap `VS0501` hiện có, trong khi lỗi mở tệp/cap/symlink giữ cách phân loại đã có (`Err(Error)` hoặc `VS0604`).
- **Thay đổi bố cục `Value` hoặc phiên bản `VBC1` để chứa trạng thái stream lớn hơn**: không cần thiết vì trạng thái reader được giữ sau con trỏ `Stream(Rc<RefCell<VisStream>>)` và `Value` vẫn 32 B; phương án này bị loại để bảo toàn bất biến runtime.

## Hệ quả

### Tác động tích cực

- Cung cấp đường dẫn xử lý tệp văn bản, CSV và NDJSON theo dòng chảy với mức tiêu thụ RAM hằng số.
- Mở rộng khả năng thư viện chuẩn theo hướng tương thích ngược, không làm thay đổi hành vi của các stream hiện có (`List/Set/Range`).
- Duy trì nhất quán về kiểm soát truy cập tệp và mô hình bẫy/lỗi với các API liên quan.

### Đánh đổi và ràng buộc

- Ngữ nghĩa lỗi có sự phân tách theo pha: lỗi mở tệp có thể trả `Err(Error)` (hoặc trap `VS0604` đối với vi phạm cap/symlink/thoát gốc), trong khi lỗi phát sinh trong quá trình kéo phần tử giữa luồng được biểu diễn bằng trap (`VS0501`). Điều này khác với các API toàn phần vốn có thể thất bại trước khi phát bất kỳ phần tử nào.
- Đối với `csv.stream` và `json.decode_lines_stream`, các phần tử hợp lệ trước điểm lỗi đã có thể được phát ra trước khi trap xảy ra; người dùng cần thiết kế luồng tiêu thụ với giả định này.
- Các hiện thực host có đặc thù khác nhau: `vis-host-native::Runner` dùng reader thật theo `BufReader<File>`; `WasiFs`/`FsMock` phục vụ qua `VecLines` (WASI giữ preopen, mock tất định), do đó đặc tính cấp phát thực tế phụ thuộc host nhưng ngữ nghĩa quan sát được phải nhất quán.

## Trạng thái

Quyết định được **chấp thuận** (`ACCEPTED`) và đã được chốt bởi `VD-898` (Agent 0, 2026-12-15). Hạng mục thi công tương ứng là `ST-874` (theo `VD-892` §Pha 4B). Kết quả kiểm chứng ghi nhận trong tài liệu gốc gồm:

- `crates/vis-cli/tests/stdlib_it/st874_stream_io.rs` (4 ca, parity interp ≡ VM): bao phủ trường hợp dòng CRLF/rỗng/không có newline cuối/tệp rỗng/tệp thiếu; `take(3)` và `count()` trên 20.000 dòng; CSV có quote nhiều dòng và `""`; NDJSON bỏ dòng trắng và lỗi ở dòng 2; vi phạm cap/symlink cho kết quả `VS0604`.
- Cập nhật `[ST-00]` cho `agent/API-STD.txt` (427/27) sau `VD-898`; cổng kiểm chứng được ghi nhận gồm `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.

## Tham chiếu

- `VD-898` — quyết định chấp thuận ADR-028 / chốt phạm vi `ST-874` (2026-12-15).
- `VD-892` §Pha 4B — hạng mục `ST-874` (Streaming I/O).
- `VD-897` / [`ADR-027`](ADR-027-fs-raw-procout-csprng-windows.md) — nền tảng streaming phía host.
- [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) — quy ước `use std/...` và tổ chức mô-đun liên quan.
- `agent/API-STD.txt` — danh mục API chuẩn (cập nhật 427/27 sau `VD-898`).
- `crates/vis-cli/tests/stdlib_it/st874_stream_io.rs` — kiểm chứng tích hợp cho `ST-874`.
- Mã/điểm hiện thực nêu trong quyết định: `vis-core::host::FsHost::open_lines`, `vis-host-native::Runner`, `vis-core::value::stream::StreamSrc`, `vis-runtime::builtin::stream_pull`, `vis_core::json::decode_strict_boc`.