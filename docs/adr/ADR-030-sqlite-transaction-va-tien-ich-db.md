<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-030 — Bổ sung `sqlite.transaction`, `sqlite.as_bool` và `sqlite.row_map`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — được chốt bởi `VD-900` (Agent 0, 2026-12-15); thi công theo `ST-876` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-876`); hiện trạng `std/sqlite` (`VD-241`, `VD-583`, `VD-594`) |
| **Phạm vi** | **Bổ sung tương thích ngược (additive)**: `API-STD` **446 → 449** (thêm 3 hàm), số module giữ nguyên **28**; **0** mã `API-CODES` mới (tổng giữ **59**); **0** gói Cargo mới, **0** `unsafe`; giữ nguyên `VBC1 VERSION = 2`, `Value = 32 B` |

---

## Tóm tắt

Tài liệu này ghi nhận quyết định bổ sung ba hàm vào `std/sqlite`: `sqlite.transaction` để thực thi một khối công việc trong phạm vi giao dịch cơ sở dữ liệu, `sqlite.as_bool` để giải mã giá trị boolean từ `SqlValue` theo quy tắc nghiêm ngặt, và `sqlite.row_map` để truy xuất một hàng của `RowSet` dưới dạng ánh xạ cột–giá trị. Quyết định này mở rộng bề mặt API ở mức tối thiểu, không thay đổi mô hình thực thi, không thêm mã lỗi mới và không làm biến đổi các bất biến hiện có của hệ thống.

## Bối cảnh

Module `std/sqlite` đã có các thao tác cơ bản với handle, truy vấn và chuyển đổi kiểu giá trị (`as_int`, `as_str`, `as_float`, `row_maps`). Trong quá trình hoàn thiện pha 4B (`VD-892`, `ST-876`), nảy sinh nhu cầu chuẩn hóa ba thao tác thường gặp: (i) bao bọc chuỗi thao tác trong giao dịch với ngữ nghĩa lỗi và phục hồi rõ ràng; (ii) chuyển đổi `SqlValue` sang boolean theo quy ước nhất quán với các hàm `as_*` hiện có; (iii) truy xuất một hàng đơn lẻ từ `RowSet` mà không phải duyệt toàn bộ kết quả.

Các bổ sung này cần bảo toàn tính tương thích ngược, giữ nguyên đường đi thực thi hiện hữu (`DbHost::db_execute`, `DbGuard`, authorizer/timeout/cap), và không làm phát sinh rủi ro an toàn bộ nhớ hay phụ thuộc mới.

## Quyết định

### 1. `sqlite.transaction(str, fn() -> Result[T, Error]) -> Result[T, Error]`

- Hàm thực hiện `BEGIN` trên handle, sau đó gọi callback **không nhận đối số** (0 tham số), rồi xử lý kết quả như sau:
  - Nếu callback trả `Ok(v)` thì thực hiện `COMMIT` và trả nguyên `Ok(v)` (bảo toàn giá trị `T`, kể cả `()`).
  - Nếu callback trả `Err(e)` thì thực hiện `ROLLBACK` theo nỗ lực tốt nhất (best-effort), đồng thời trả nguyên `Err(e)` của callback.
  - Nếu callback kết thúc bằng trap/abort (`panic`, `VS05xx`, …) thì thực hiện `ROLLBACK` best-effort, sau đó phát lại đúng `Abort` ban đầu; trường hợp `proc.exit` thoát tiến trình ngay lập tức nên không thể rollback, và giới hạn này được ghi nhận rõ.
- **Không hỗ trợ giao dịch lồng**: nếu `db_in_transaction(h)` đang ở trạng thái `true`, hàm trả `Err(Error)` dữ liệu và **không** chạm vào giao dịch bên ngoài.
- Các lệnh `BEGIN`/`COMMIT`/`ROLLBACK` đều đi qua `DbHost::db_execute` sẵn có, qua đó giữ nguyên các cơ chế authorizer/timeout/cap/`DbGuard`.
- Nếu `COMMIT` lỗi, hệ thống thực hiện rollback best-effort rồi trả `Err(Error)`; nếu thao tác rollback bị lỗi, lỗi rollback **không** được che khuất lỗi gốc (lỗi trap hoặc `Err` của callback).
- Nếu callback sai dạng (không phải hàm, hoặc không trả `Result[T, Error]`) thì hệ thống rollback và phát trap `VS0501`.
- Hệ kiểu bổ sung hai dạng phục vụ biểu diễn chữ ký: `FnResult` (`fn() -> Result[T, Error]`, hạ xuống `Type::Error` như các callback khác) và `ResultVarErr` (`Result[T, Error]`, trong đó `T` được buộc từ kiểu `Ok` của callback trong pha kiểm tra kiểu).

### 2. `sqlite.as_bool(SqlValue) -> bool?`

- Hàm áp dụng quy tắc nghiêm ngặt, nhất quán với `as_int`/`as_str`/`as_float`:
  - chỉ `SqlValue.Integer(1)` cho kết quả `Some(true)`;
  - chỉ `SqlValue.Integer(0)` cho kết quả `Some(false)`;
  - mọi giá trị khác (`Integer` khác 0/1, `Null`, `Real`, `Text`, `Blob`) cho kết quả `None`.
- Không thực hiện ép kiểu theo ngữ nghĩa truthy.

### 3. `sqlite.row_map(RowSet, int) -> map[str, SqlValue]?`

- Hàm trả về hàng thứ `i` của `RowSet` dưới dạng `map[str, SqlValue]`, áp dụng cùng quy tắc với `row_maps`: hàng ngắn hơn số cột được đệm bằng `SqlValue.Null()`, cột trùng tên lấy giá trị cuối cùng (last-wins).
- Nếu `i < 0` hoặc `i >= rows.len()` thì trả `None` (không phát trap).
- Hàm dùng chung bộ phân tích `RowSet` với `row_maps` nhằm bảo đảm cùng thông điệp lỗi khi `RowSet` bị hỏng.

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Tính an toàn ngữ nghĩa giao dịch**: bọc `BEGIN`/`COMMIT`/`ROLLBACK` trong một API duy nhất giúp chuẩn hóa đường đi xử lý thành công, lỗi dữ liệu và trap, đồng thời giảm nguy cơ bỏ sót rollback.
2. **Bảo toàn bất biến hệ thống**: tái sử dụng `DbHost::db_execute` và `DbGuard` giữ nguyên các ràng buộc hiện hành (authorizer, timeout, capability), phù hợp với yêu cầu bổ sung additive và không mở rộng bề mặt rủi ro.
3. **Tính nhất quán của API chuyển đổi**: `as_bool` tuân theo cùng triết lý nghiêm ngặt với các hàm `as_*` hiện có, tránh suy diễn ngầm làm mất độ minh bạch.
4. **Tính dự đoán được khi truy xuất hàng**: `row_map` cung cấp truy cập trực tiếp theo chỉ số với hành vi biên rõ ràng (`None` khi ngoài phạm vi), đồng thời dùng chung logic phân tích `RowSet` để bảo toàn tính nhất quán chẩn đoán.

### Phương án thay thế đã cân nhắc

- **Cho phép giao dịch lồng hoặc mô phỏng bằng SAVEPOINT**: không được chọn trong quyết định này; thiết kế hiện hành từ chối tường minh khi đang ở trong giao dịch để tránh can thiệp vào transaction bên ngoài.
- **Ép kiểu truthy cho `as_bool`** (ví dụ mọi số khác 0 là `true`): không được chọn vì làm suy yếu tính nghiêm ngặt và tạo khác biệt ngữ nghĩa so với các hàm `as_*` hiện có.
- **Phát trap khi chỉ số hàng ngoài biên trong `row_map`**: không được chọn; quyết định hiện hành dùng `None` để biểu diễn vắng mặt theo cách không gây trap.
- **Nhân bản logic phân tích `RowSet` riêng cho `row_map`**: không được chọn; dùng chung bộ phân tích với `row_maps` để tránh phân kỳ hành vi và thông điệp lỗi.

## Hệ quả

### Tác động tích cực

- Cung cấp primitive giao dịch mức cao với ngữ nghĩa rõ ràng cho các trường hợp thành công, lỗi nghiệp vụ và lỗi trap.
- Bổ sung khả năng giải mã boolean và truy xuất hàng đơn lẻ mà không làm tăng độ phức tạp cho người dùng API.
- Giữ nguyên tương thích ngược: chỉ tăng số lượng hàm (`API-STD` 446 → 449), không đổi số module.

### Chi phí và ràng buộc

- Giao dịch lồng bị từ chối tường minh; người gọi phải thiết kế luồng điều khiển để tránh gọi `transaction` khi đã ở trong transaction.
- Trường hợp `proc.exit` không thể bảo đảm rollback do tiến trình thoát ngay; đây là giới hạn đã được xác nhận trong quyết định.
- `as_bool` cố ý từ chối các biểu diễn không chuẩn (như `2`, `Text`, `Null`), do đó bên gọi cần chuẩn hóa dữ liệu đầu vào nếu muốn chấp nhận miền giá trị rộng hơn.

### Tính bất biến được bảo toàn

- Không thêm mã `API-CODES` mới (giữ 59).
- Không thêm gói Cargo mới, không dùng `unsafe`.
- Giữ nguyên `VBC1 VERSION = 2` và kích thước `Value = 32 B`.

## Trạng thái

Quyết định này ở trạng thái **`ACCEPTED`**. Nội dung đã được Agent 0 chốt thông qua `VD-900` (2026-12-15) và được xác định phạm vi thi công bởi `ST-876`.

## Tham chiếu

- Quyết định/chỉ đạo: `VD-900`, `VD-892` §Pha 4B.
- Hạng mục thi công: `ST-876`.
- Nền tảng `std/sqlite` liên quan: `VD-241`, `VD-583`, `VD-594`.
- Các thực thể API được quyết định: `sqlite.transaction`, `sqlite.as_bool`, `sqlite.row_map`.
- Ghi chú kiểm chứng (theo tài liệu gốc): `crates/vis-cli/tests/stdlib_it/st876_sqlite.rs`; `host_parity/sqlite.rs`; `stdid_tests`/`stdlib_ty`; `[ST-00]` regen `agent/API-STD.txt` sau `VD-900`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`), clippy workspace, `vis-targets --wasm`.
