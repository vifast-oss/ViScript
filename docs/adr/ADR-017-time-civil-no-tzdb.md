<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-017 — Bổ sung năng lực thời gian dân dụng (không tzdb): `time.weekday`, `time.add_days`, `time.parts`

## Tóm tắt

Văn bản này ghi nhận quyết định bổ sung ba hàm thời gian dân dụng vào mô-đun `std/time` của ViScript: `time.weekday`, `time.add_days` và `time.parts`. Quyết định được chấp thuận theo phương án **PA-A** qua **`VD-765`** (2026-12-13) và đã được triển khai; `API-STD` đã được sinh lại kèm `VD-765`. Phạm vi thay đổi là **bổ sung tương thích ngược (additive)**: `API-STD` tăng từ `401` lên `404` mục; số mô-đun giữ nguyên ở mức **27**; không bổ sung phụ thuộc; không sử dụng `unsafe`; không làm thay đổi `VBC1`, `Value` hay `API-CODES`. Thay đổi kiểu tĩnh duy nhất là bổ sung một biến thể `Ty` mới (`ResultMapStrIntErr`) để biểu diễn chữ ký của `time.parts`. Quyết định này cố ý **không** đưa vào cơ sở dữ liệu múi giờ IANA (tzdb) và **không** bổ sung kiểu `datetime`.

## Bối cảnh

Trước quyết định này, `std/time` đã cung cấp `now_ms`, `format_utc`, `parse_utc`, `from_utc` và `format(ms, fmt)`. Tập hàm này đủ để in hoặc đọc chuỗi thời điểm, nhưng chưa đủ để trả lời các truy vấn lịch dân dụng cơ bản như: một ngày cho trước rơi vào thứ mấy trong tuần; cộng thêm một số ngày vào một mốc mili giây; hoặc tách một mốc mili giây thành các thành phần năm/tháng/ngày/giờ/phút/giây/mili giây. Trong thực tế, người dùng buộc phải tự cài đặt phép tính lịch (dễ sai ở năm nhuận và các mốc âm trước 1970) hoặc gọi tiến trình ngoài.

Bối cảnh quyết định được đặt trong `VD-764` §Pha B (mục B4: "thời gian dân dụng không tzdb"; **không** thêm kiểu `datetime`). Đồng thời, quyết định này phải nhất quán với `ADR-008`/`VD-462`, vốn đã cố định dải thời điểm UTC hợp lệ là các năm `0000..=9999`.

Về giới hạn phạm vi, cơ sở dữ liệu múi giờ IANA (tzdb) đòi hỏi dữ liệu ngoài và cần một ADR riêng; do đó `time.parts` chỉ trả về các thành phần theo **UTC**, không gắn ngữ nghĩa múi giờ địa phương.

## Quyết định

Quyết định được thông qua là chấp nhận **PA-A**: bổ sung đúng ba hàm theo hợp đồng chuẩn tắc dưới đây, đồng thời bổ sung một biến thể `Ty` phục vụ chữ ký của `time.parts`.

### Hợp đồng chuẩn tắc của các hàm

| `StdId` | Tên và chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `TimeWeekday` | `time.weekday(int) -> int` | Trả về thứ trong tuần theo **UTC**, quy ước `0 = Thứ Hai … 6 = Chủ Nhật` (ISO-8601). Giá trị được tính bằng `(days + 3).rem_euclid(7)` với `days = ms.div_euclid(86_400_000)` (mốc 1970-01-01 là Thứ Năm, tương ứng 3). Hàm nhận **mọi** giá trị `i64` và không phát sinh lỗi. |
| `TimeAddDays` | `time.add_days(int, int) -> Result[int, Error]` | Tính `ms + n * 86_400_000`, có kiểm tra tràn bằng `checked_mul`/`checked_add`; kết quả phải nằm trong dải UTC của `ADR-008` (`-62_167_219_200_000 ..= 253_402_300_799_999`, tương ứng các năm `0000..=9999`). Trường hợp nằm ngoài dải hoặc tràn số trả về `Err(Error)` (lỗi dữ liệu). Giá trị `n` âm là hợp lệ. |
| `TimeParts` | `time.parts(int) -> Result[map[str, int], Error]` | Tách mốc UTC thành một map có **đúng 8 khóa cố định**: `year`, `month` (1–12), `day` (1–31), `hour` (0–23), `minute` (0–59), `second` (0–59), `millisecond` (0–999), `weekday` (0–6, cùng quy ước với `time.weekday`). Mốc nằm ngoài dải UTC trả về `Err`. |

### Quy ước về biểu diễn kết quả của `time.parts`

Kiểu trả về `map[str, int]` được chọn vì phản ánh đúng bản chất "tập các thành phần thời gian", không đòi hỏi bổ sung kiểu `datetime`, cũng không đòi hỏi thêm `RecId` mới. Người dùng có thể đọc trực tiếp bằng cú pháp như `p["year"]`. Tập khóa được xem là **hợp đồng đóng băng**: việc bổ sung khóa mới trong tương lai là thay đổi additive nhưng phải được thông qua một ADR riêng.

### Thay đổi kiểu tĩnh (`Ty`)

Tại thời điểm quyết định, `Ty` đã có biến thể `ResultMapStrErr` (`map[str, str]`) nhưng chưa có biến thể biểu diễn `Result[map[str, int], Error]`. Vì vậy, PA-A bổ sung một biến thể mới `ResultMapStrIntErr` theo đúng mẫu của `ResultMapStrErr`:

- `crates/vis-hir/src/stdlib/ty.rs`: bổ sung biến thể enum, ánh xạ `sang_type` (`Type::Result(Map(Str, Int), Error)`) và `ten_bien`.
- `crates/vis-hir/src/stdlib/registry.rs`: sử dụng biến thể này cho chữ ký của `time.parts`.

Thay đổi này không làm biến đổi `Type`/`Value`; đây chỉ là biến thể chữ ký tĩnh.

## Lý do và phương án thay thế

### Lý do lựa chọn

PA-A được lựa chọn vì đáp ứng trọn vẹn nhu cầu thao tác lịch dân dụng cơ bản đã nêu trong bối cảnh, trong khi vẫn giữ bề mặt ngôn ngữ tối giản: không cần kiểu `datetime`, không cần phụ thuộc ngoài, và chỉ phát sinh một biến thể `Ty` đơn lẻ. Về mặt thực thi, các phép tính là toán thuần trên số nguyên, có thể tái sử dụng hàm `civil_from_days` hiện có ở `crates/vis-runtime/src/stdlib/dispatch/time_json.rs:27` (nâng phạm vi sử dụng/tái dùng, **không** sao chép thuật toán). Ước lượng thực hiện là **1 ngày**, với mức rủi ro thấp.

### Các phương án thay thế đã xem xét

**PA-B — `time.parts` trả về `Result[Json, Error]` (không thêm `Ty`).** Phương án này giảm chi phí thay đổi chữ ký, nhưng buộc người dùng phải truy xuất qua `json.get_path_int`, làm sai lệch bản chất "các thành phần thời gian" và dễ gây nhầm lẫn với giá trị JSON nói chung.

**PA-C — chỉ bổ sung `weekday` và `add_days` (`401 → 403`), hoãn `parts`.** Phương án này có chi phí thấp nhất nhưng không cung cấp khả năng tách thành phần thời điểm, nên không giải quyết đủ bài toán đã nêu.

**Kết luận lựa chọn:** chọn **PA-A** cho `v0.5.0` vì cân bằng tốt giữa tính đủ năng lực, tính rõ ràng của hợp đồng và chi phí/rủi ro triển khai.

## Hệ quả

### Ảnh hưởng đến bề mặt API và quy trình đóng băng

- `agent/API-STD.txt`: bổ sung 3 dòng mới (tổng số mục tăng từ `401` lên `404`); trường `MODULES` giữ nguyên 27.
- `stdid_tests.rs` và `stdlib_ty.rs` cần được cập nhật tương ứng; `API-CODES` **không thay đổi** (lỗi phát sinh là `Error` dữ liệu).
- Việc sinh lại `API-STD.txt` vẫn thuộc thẩm quyền Agent 0 theo `VD-129`.

### Yêu cầu kiểm chứng (kế hoạch kiểm thử)

1. **Mốc gốc**: `time.weekday(0) == 3` (Thứ Năm); `time.weekday(-1) == 2` (1969-12-31, Thứ Tư).
2. **Năm nhuận**: `time.parts(time.from_utc(2024,2,29,0,0,0,0))` cho `day=29`, `month=2`; `2023-02-29` phải cho `Err`.
3. **Biên dải UTC**: `parts(MIN_UTC_MS)` tương ứng `0000-01-01T00:00:00.000Z`; `parts(MAX_UTC_MS)` tương ứng `9999-12-31T23:59:59.999Z`; `parts(MIN-1)` và `parts(MAX+1)` phải cho `Err`.
4. **Cộng ngày**: `add_days(0, 0) == 0`; `add_days(0, 1) == 86_400_000`; `add_days(0, -1) == -86_400_000`; `add_days(MAX, 1)` cho `Err`; `add_days(i64::MAX, i64::MAX)` cho `Err` (tràn).
5. **Tính toàn vẹn khóa map**: kết quả có đúng tập 8 khóa, không thừa/thiếu; giá trị `weekday` trong map khớp với `time.weekday(ms)`.
6. **Tương đương interp ≡ VM**: chương trình in toàn bộ kết quả trên phải cho cùng `stdout` trên hai engine.
7. **Tài liệu và ví dụ**: cập nhật `docs/xu-ly-thoi-gian.md` (mục mới) và `docs/thu-vien-chuan.md`; bổ sung ví dụ `web/server/static/content/examples/thoi-gian.vis`; xác minh bằng `doc-examples`.

### Rủi ro và biện pháp giảm thiểu

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Quy ước thứ trong tuần (Mon=0 so với Sun=0) gây hiểu nhầm | Ghi rõ quy ước trong chữ ký và tài liệu; khóa bằng ca kiểm thử mốc gốc; không thay đổi sau khi phát hành. |
| `add_days` tràn `i64` | Dùng `checked_mul`/`checked_add` kết hợp ràng buộc dải UTC; bổ sung kiểm thử biên. |
| `civil_from_days` hiện là hàm private | Nâng phạm vi (`pub(super)`) hoặc tái dùng theo cấu trúc hiện có, **không** chép thuật toán. |
| Tập khóa của map bị trôi theo thời gian | Kiểm thử đúng tập 8 khóa; mọi khóa mới phải được thông qua ADR. |

### Công việc triển khai đã ghi nhận (theo bản ghi gốc)

1. `[ST-725a]` Bổ sung `Ty::ResultMapStrIntErr` + registry + dispatch `time_json.rs` + `stdid_tests` + 7 ca kiểm thử.
2. `[ST-725b]` Cập nhật tài liệu (`xu-ly-thoi-gian`, `thu-vien-chuan`) + `web/server/static/content/examples/thoi-gian.vis` + `doc-examples`.
3. `[ST-00]` Agent 0 sinh lại API-STD, cập nhật QUEUE/R151, chạy `gate --fast` + `vis-diff lech=0`.

## Trạng thái

**`ACCEPTED`** — Agent 0 đã duyệt **PA-A** qua **`VD-765`** (2026-12-13); quyết định đã được triển khai; `API-STD` đã được sinh lại kèm `VD-765`.

## Tham chiếu

- ADR-017 (tài liệu này), `docs/adr/ADR-017-time-civil-no-tzdb.md`.
- `VD-764` §Pha B (mục B4: "thời gian dân dụng không tzdb"; không thêm kiểu `datetime`).
- `VD-765` (chấp thuận PA-A và ghi nhận triển khai/API-STD regen).
- `ADR-008` / `VD-462` (dải UTC hợp lệ `0000..=9999`, tương ứng `-62_167_219_200_000 ..= 253_402_300_799_999`).
- `VD-129` (thẩm quyền sinh lại `API-STD.txt`).
- Mã nguồn liên quan được nêu trong bản ghi: `crates/vis-runtime/src/stdlib/dispatch/time_json.rs:27` (`civil_from_days`), `crates/vis-hir/src/stdlib/ty.rs`, `crates/vis-hir/src/stdlib/registry.rs`, `agent/API-STD.txt`.
- Tài liệu/ví dụ liên quan: `docs/xu-ly-thoi-gian.md`, `docs/thu-vien-chuan.md`, `web/server/static/content/examples/thoi-gian.vis`.
