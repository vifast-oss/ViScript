<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-032 — Bổ sung cơ chế kiểm thử `assert_eq`/`assert_ne`/`assert_err`, cú pháp `bench fn`/lệnh `vis bench` và hàm `time.monotonic_ns`

## Tóm tắt

Tài liệu này ghi nhận quyết định thiết kế nhằm mở rộng năng lực kiểm thử và đo đạc hiệu năng của ViScript theo hướng bổ sung tương thích ngược (*additive*). Quyết định bao gồm ba thành phần liên kết: (i) ba builtin kiểm thử `assert_eq`, `assert_ne`, `assert_err`; (ii) cú pháp khai báo `bench fn` cùng lệnh `vis bench`; và (iii) hàm `time.monotonic_ns()` trong mô-đun `std/time`. Phạm vi thay đổi không làm tăng `API-CODES` (giữ 59), không thêm gói Cargo mới, không dùng `unsafe`, đồng thời giữ nguyên `VBC1 VERSION = 2` và bố cục `Value = 32 B`.

## Bối cảnh

Trước quyết định này, nhu cầu kỹ thuật được đặt ra gồm hai trục. Thứ nhất, hệ thống kiểm thử cần cơ chế khẳng định (*assertion*) có khả năng so sánh ngữ nghĩa và cung cấp chẩn đoán sai khác có cấu trúc, để việc định vị lỗi trong dữ liệu lồng nhau (danh sách, ánh xạ, bản ghi, enum, bytes) được thực hiện trực tiếp và có thể tái lập. Thứ hai, hệ thống cần một lộ trình đo vi chuẩn (*micro-benchmark*) có tính tất định tương đối, tách được chi phí nạp/khởi động khỏi phép đo thân hàm, và có độ phân giải thời gian finer hơn mili-giây.

Quyết định này được đặt trong bối cảnh pha 5 của `VD-892` (nhiệm vụ `ST-878`), với các ràng buộc tương thích API theo `VD-129` và các quy ước đặc tả tại `SPEC.md` §3.1/§3.2/§9. Bản tinh chỉnh thi công được ghi nhận theo `VD-902`; quyết định được chốt bởi `VD-904` (Agent 0, 2026-12-15).

## Quyết định

### 1. Các builtin kiểm thử `assert_eq`, `assert_ne`, `assert_err`

1. `assert_eq(a, b[, msg])` thực hiện so sánh bằng theo đúng ngữ nghĩa `Value::eq_value` (tương đương toán tử `==`). Khi hai giá trị khác nhau, hệ thống phát trap `VS0501` (mã thoát `101`). `assert_ne(a, b[, msg])` phát trap khi vế trái bằng vế phải, kèm thông tin `trái == phải = …`.
2. Khi `assert_eq` thất bại, hệ thống sinh báo cáo sai khác cấu trúc theo cách đệ quy, tối đa **8** mục; nếu còn sai khác, kết quả có hậu tố `… (còn khác biệt khác)`. Quy ước biểu diễn sai khác gồm:
   - gốc: `$`;
   - danh sách: `$[i]`, kèm dòng `độ dài trái n ≠ phải m` khi độ dài lệch;
   - ánh xạ: `$["k"]` (khóa được sắp theo biểu diễn `show` theo thứ tự tất định; ghi nhận khóa thiếu ở phía phải/trái);
   - bản ghi: `$.field` (sắp theo trường; ghi nhận trường thiếu ở phía phải/trái);
   - enum cùng tên/biến thể: `$::Variant.i`; nếu lệch biến thể/tên thì in `trái = …, phải = …`;
   - `bytes`: nêu vị trí byte đầu tiên khác nhau; nếu khác kiểu thì in `trái = <show>, phải = <show>`.
3. `assert_err(result[, msg])` chỉ chấp nhận giá trị thuộc dạng `Result.Err`. Trường hợp nhận `Ok(v)` gây trap với thông điệp `assert_err thất bại… nhận Ok(v)`; trường hợp giá trị không phải `Result` gây trap `assert_err cần Result, được …`.
4. Tham số thông điệp tùy chọn `msg: str` được kiểm tra kiểu (`VS0412`/`VS0401`) và được chèn sau tên assert trong thông điệp lỗi.
5. Ba tên `assert_eq`, `assert_ne`, `assert_err` là builtin **chỉ có thể gọi** (`BUILTIN_GOI_DUOC`, có chữ ký `SIGS` min/max), không phải từ khóa; không mang thuộc tính `must_use`. Hành vi ở trình thông dịch (interp) và máy ảo (VM) phải tương đương nhau, cùng cơ chế trap `VS0501`.

### 2. Cú pháp `bench fn` và lệnh `vis bench`

1. Cú pháp khai báo: `bench fn <tên>():` Trong đó `bench` là từ khóa mềm, chỉ được nhận diện khi đứng đầu mục khai báo và token kế tiếp là `fn` (tương tự quy ước của `test fn`). Biểu diễn cú pháp gồm `CST BenchDecl` và `HIR FnKind::Bench`. Khai báo bench không có tham số, không khai báo kiểu trả về, và thân hàm thuộc dạng `suite`.
2. Hàm bench không được thực thi bởi `vis run` hay `vis test`. Hàm bench vẫn được nhìn thấy với mức `pub(pkg)` trong cùng gói (`use ./`, `../`) ở mọi tệp cùng gói (kể cả tệp bench), nhưng truy cập xuyên `pkg.*`/gói khác vẫn bị từ chối bởi `VS0301` (thay cho `pub(test)` đã bị bỏ ở `v0.7.0` theo `ADR-033`).
3. Giao diện lệnh:
   `vis bench [--vm|--interp] [--strict-caps|--no-strict-caps] [--cap <spec>] [--filter <substr>] [--list] [--json] [--json-out <path>] [--warmup <N>] [--iters <N>] [--samples <N>] [thư mục|tệp]`.
   Mặc định chạy trên VM, quét đệ quy các tệp `.vis`, bỏ qua `.git`/`target`/`node_modules`/`.vis`/`vendor`.
4. Phương pháp đo được thiết kế theo hướng tất định:
   - Mỗi mẫu là một tiến trình con chạy `vis run --no-cache --bench-entry <tên> --bench-warmup <W> --bench-iters <I> <tệp>` (giữ nguyên đường dẫn tệp gốc).
   - Bộ biến đổi trong bộ đệm đổi tên `bench fn` được chọn thành `__vis_bench_than`, đổi tên `fn main` sẵn có (nếu có), và sinh `fn main` thực hiện `W` vòng khởi động cộng `I` vòng đo bằng `time.monotonic_ns()` **bên trong tiến trình**, sau đó in `__VIS_BENCH_NS__=<ns>`.
   - Phép đo không tính thời gian nạp/khởi động; đầu ra `print` do chính bench sinh ra không lọt ra stdout của lệnh bench.
5. Tham số mặc định: `--warmup 2`, `--samples 5`. Khi không chỉ định `--iters`, hệ thống hiệu chỉnh một lần (1 vòng) để đạt xấp xỉ ~50 ms cho mỗi mẫu (trần 50 triệu vòng); khi có `--iters`, số vòng được cố định cho mọi mẫu.
6. Kết quả mỗi bench gồm `min`/`median`/`p95` (theo thứ hạng gần nhất trên tập mẫu đã sắp xếp)/`max`/`mean` tính theo ns/vòng. Thứ tự báo cáo là theo tệp (đã sắp xếp) rồi theo thứ tự khai báo trong tệp. Tùy chọn `--filter` lọc theo tên bench hoặc đường dẫn hiển thị.
7. Định dạng đầu ra:
   - Dạng bảng: `bench <tên> (<tệp>): iters=<n> samples=<s> min=<ns>ns median=<ns>ns p95=<ns>ns max=<ns>ns mean=<ns>ns`.
   - Dạng JSON (`--json`/`--json-out`): `{"total","ok","failed","benchmarks":[{"name","file","ok","iters","samples","min_ns","median_ns","p95_ns","max_ns","mean_ns","message"}]}`.
   - Dạng liệt kê (`--list`): in tên; khi kết hợp `--json` cho cấu trúc `{"benchmarks":[…]}`.
8. Mã thoát: `0` khi thành công, `1` khi có bench trap/lỗi, `2` khi lỗi sử dụng hoặc không tìm thấy đường dẫn. Nếu tệp có `fn main`, hàm này được giữ (đổi tên khi chạy bench) nhưng không được thực thi trong chế độ bench.

### 3. Hàm `time.monotonic_ns() -> int`

Bổ sung hàm `time.monotonic_ns()` vào mô-đun `std/time` (tăng 1 hàm, tổng 14 hàm trong mô-đun; số mô-đun vẫn là **29**). Hàm sử dụng cùng nguồn mốc đơn điệu `Instant` với `time.monotonic_ms()`, nhưng trả về đơn vị nano-giây dưới dạng `int` (bão hòa theo `as_nanos() as i64`). Hàm phục vụ đo lường có độ phân giải dưới mili-giây và vi chuẩn; không liên quan đến giờ tường.

## Lý do và phương án thay thế

1. **Builtin chỉ-gọi thay vì từ khóa ngôn ngữ cho assertion.** Phương án được chọn giữ `assert_eq`/`assert_ne`/`assert_err` là builtin có thể gọi (`BUILTIN_GOI_DUOC`, có `SIGS` min/max), không phải từ khóa và không phải `must_use`. Cách tiếp cận này tránh mở rộng cú pháp từ khóa, hạn chế xung đột không gian định danh, nhưng vẫn bảo đảm kiểm tra đối số (bao gồm kiểu `msg: str`) và hành vi trap thống nhất (`VS0501`) giữa interp và VM. Phương án thay thế (biến assertion thành từ khóa hoặc cú pháp chuyên biệt) bị loại vì làm tăng độ phức tạp ngữ pháp và bề mặt tương thích ngôn ngữ.
2. **Báo cáo sai khác có cấu trúc và bị chặn kích thước.** Phương án được chọn sinh diff đệ quy có định vị đường dẫn (`$`, `$[i]`, `$["k"]`, `$.field`, `$::Variant.i`) và giới hạn tối đa 8 mục. Thiết kế này cân bằng giữa khả năng chẩn đoán và tính kiểm soát của đầu ra lỗi. Phương án thay thế như chỉ in hai giá trị `trái/phải` hoặc in toàn bộ cây sai khác đều kém phù hợp hơn: phương án thứ nhất thiếu thông tin định vị, phương án thứ hai có nguy cơ tạo đầu ra quá lớn và kém ổn định khi đọc.
3. **Đo benchmark theo tiến trình con và mốc đơn điệu nội tiến trình.** Phương án được chọn tách mỗi mẫu thành một tiến trình con `vis run --no-cache --bench-entry ...`, thực hiện warmup/iters và đo bằng `time.monotonic_ns()` bên trong tiến trình, chỉ thu về giá trị `__VIS_BENCH_NS__=<ns>`. Cách làm này loại trừ chi phí nạp/khởi động khỏi số đo và giảm nhiễu từ trạng thái tiến trình mẹ. Phương án thay thế đo trực tiếp trong cùng tiến trình với phần nạp/chạy sẽ làm trộn chi phí khởi động vào kết quả, làm giảm tính diễn giải của số đo.
4. **Hiệu chỉnh tự động nhưng cho phép cố định `--iters`.** Khi không có `--iters`, hệ thống hiệu chỉnh một lần tới ~50 ms/mẫu (trần 50 triệu vòng); khi có `--iters`, số vòng cố định cho mọi mẫu. Thiết kế này cho phép dùng thuận tiện ở chế độ mặc định, đồng thời vẫn hỗ trợ khả năng lặp lại có kiểm soát khi người dùng cần so sánh cấu hình cố định.
5. **`time.monotonic_ns()` dựa trên cùng nguồn `Instant`.** Việc dùng cùng nguồn mốc với `time.monotonic_ms()` bảo toàn tính đơn điệu và ngữ nghĩa mốc thời gian nội bộ, chỉ mở rộng độ phân giải. Phương án thay thế dùng giờ tường bị loại vì không phù hợp cho đo khoảng thời gian và dễ bị ảnh hưởng bởi điều chỉnh đồng hồ.
6. **Không mở rộng `API-CODES`, không thay đổi định dạng lõi.** Quyết định giữ `API-CODES` ở mức 59, giữ `VBC1 VERSION = 2`, `Value = 32 B`, không thêm gói Cargo mới và không dùng `unsafe`, nhằm giảm rủi ro tương thích và chi phí nghiệm thu.

## Hệ quả

### Tác động tích cực
- Nâng chất lượng chẩn đoán kiểm thử nhờ assertion có diff cấu trúc, có giới hạn và có thông điệp ngữ cảnh tùy chọn.
- Cung cấp đường đo vi chuẩn có quy trình rõ ràng (warmup, hiệu chỉnh/fixed iters, samples, thống kê min/median/p95/max/mean) và đầu ra máy đọc được (`--json`/`--json-out`).
- Bổ sung độ phân giải thời gian nano-giây cho các phép đo ngắn mà `time.monotonic_ms()` không đủ độ mịn.
- Bảo toàn tương thích bề mặt ở mức additive: `API-STD` tăng 456 → 457 nhưng số mô-đun giữ nguyên 29; không thêm mã lỗi mới.

### Chi phí và ràng buộc
- Bề mặt API chuẩn tăng thêm một hàm (`time.monotonic_ns`), do đó cần đồng bộ dữ liệu chuẩn (`API-STD.txt`) và các phép kiểm đối chiếu liên quan.
- Lệnh `vis bench` có thêm quy ước vận hành (tiến trình con, biến đổi tên hàm nội bộ, thông điệp `__VIS_BENCH_NS__`) cần được giữ ổn định để bảo đảm khả năng diễn giải kết quả.
- Các builtin assertion mới tạo thêm hành vi trap `VS0501` trong ngữ cảnh kiểm thử; người dùng cần phân biệt lỗi assertion với các lỗi dùng lệnh/đường dẫn của `vis bench` (mã thoát `2`).

### Khả năng kiểm chứng
Quyết định được kiểm chứng bởi các bằng chứng được nêu trong tài liệu gốc:
- `crates/vis-cli/tests/stdlib_it/st878_assert_bench.rs` gồm 2 ca: (a) kiểm tra tương đương interp ≡ VM cho `assert_eq/ne/err` (danh sách lồng, map, record, enum, bytes/độ dài, thông điệp tùy chọn, lỗi kiểu/argc); (b) kiểm tra `vis bench` (interp + VM, `--list`, `--filter`, `--json`/`--json-out`, tự hiệu chỉnh iters, `vis test` không chạy bench, `vis fmt` giữ `bench fn`, bench lỗi ⇒ exit 1).
- `host_parity` gọi `time.monotonic_ns` (`HOST_69` 113→114); `stdid_tests` khóa `457/29`.
- `[ST-00]` regen `API-STD.txt` sau `VD-904`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.

## Trạng thái

**ACCEPTED** — quyết định đã được chốt bởi `VD-904` (Agent 0, 2026-12-15); thi công tương ứng thuộc `ST-878` (có tinh chỉnh theo `VD-902`).

## Tham chiếu

- Tài liệu quyết định nguồn: `docs/adr/ADR-032-assert-bench-time-ns.md`.
- Cơ sở quyết định: `VD-892` §Pha 5 (`ST-878`), `VD-902`, `VD-904`, `VD-129`.
- Đặc tả liên quan: `SPEC.md` §3.1/§3.2/§9.
- Quyết định liên quan: `ADR-033` (bối cảnh loại bỏ `pub(test)` ở `v0.7.0`, được nhắc trong phần khả kiến của bench).
- Định danh kỹ thuật trong tài liệu: `VS0501`, `VS0412`, `VS0401`, `VS0301`, `VBC1 VERSION = 2`, `Value = 32 B`, `API-STD` 456 → 457, số mô-đun 29, `API-CODES` 59.
- Kiểm chứng nêu trong tài liệu gốc: `crates/vis-cli/tests/stdlib_it/st878_assert_bench.rs`, `host_parity` (`HOST_69` 113→114), `stdid_tests` (khóa `457/29`), `[ST-00]` regen `API-STD.txt`.
- Dấu vết cổng nghiệm thu được nêu: `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.
