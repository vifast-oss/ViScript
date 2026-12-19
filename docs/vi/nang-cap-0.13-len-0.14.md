<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.13` lên `v0.14.0` (phát hành 2026-12-19)

> **Trạng thái:** `v0.14.0` **đã phát hành ngày 2026-12-19** (dòng `0.x`, **chỉ tag `v0.14.0`, không tag `1.0.0`**; không `vis migrate`). Bản phát hành công khai hiện hành là `v0.14.0` (`VD-1010`); bản trước là `v0.13.0` (2026-12-19, `VD-1008`). Tài liệu này liệt kê toàn bộ thay đổi đã phát hành của `v0.14.0` (`ST-1393`) và giới hạn/non-goal còn lại.
>
> **Bất biến tại mốc phát hành `v0.14.0`:** `API-STD = 565` hàm / **34 module** (`565 = 248 Result + 64 Option/T? + 253 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới, `MsgId` catalog 631 mẫu 5 ngữ. Bản phát hành chỉ tag `v0.14.0`, không tag `1.0.0`.

## 1. Thay đổi trong `v0.14.0` — bộ kiểu thời gian hạng nhất + múi giờ/DST/TOML local date-time (`ST-1393`)

`v0.14.0` là bản **bổ sung** (additive) tập trung vào kiểu thời gian: giữ nguyên toàn bộ API cũ (`time.*` 22 hàm trước đây vẫn hoạt động, chữ ký không đổi), thêm **63 hàm** vào `std/time` và **7 kiểu dựng sẵn** mới. Không có thay đổi phá vỡ tương thích; `API-CODES` không đổi nên các lỗi dữ liệu mới trả `Result[_, Error]` (hoặc trap kiểu khi truyền sai loại giá trị như các kiểu lõi khác).

### 1.1 Bảy kiểu thời gian

| Kiểu | Nội dung | Định dạng in (`show`/`str`) | Phạm vi / độ chính xác |
|---|---|---|---|
| `Instant` | Một mốc tuyệt đối tính bằng mili-giây từ epoch Unix (UTC) | `YYYY-MM-DDTHH:MM:SS.mmmZ` | Năm `0000..=9999`, chính xác mili-giây |
| `DateTime` | `Instant` + offset cố định (phút, `±23:59`) | `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` | Không phân biệt `-00:00` và `+00:00` (đều offset `0`) |
| `TimeZone` | `Utc`, offset cố định `±HH:MM`, hoặc tên IANA (`Asia/Tokyo`…) | `UTC`, `+07:00`, hoặc tên IANA | Tên IANA phải tra được qua provider tzdb (xem §1.4) |
| `ZonedDateTime` | `Instant` + `TimeZone` + offset hiện tại | `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` | Giữ nguyên `TimeZone` để đổi vùng/DST về sau |
| `PlainDate` | Ngày lịch không múi giờ | `YYYY-MM-DD` | Lịch proleptic Gregorian, năm `0000..=9999`, kiểm năm nhuận |
| `PlainTime` | Giờ trong ngày không ngày/múi giờ | `HH:MM:SS.mmm` | `00:00:00.000..23:59:59.999` |
| `PlainDateTime` | `PlainDate` + `PlainTime` không múi giờ | `YYYY-MM-DDTHH:MM:SS.mmm` | `epoch_ms()`/`from_ms()` hiểu là **giờ dân sự giả định UTC** (không phải mốc thật) |

- Tất cả kiểu thời gian là **giá trị bất biến**, so sánh `==`/`!=` theo giá trị, hỗ trợ `cmp`/`hash` (như giá trị băm được) và in được bằng `print`/`str`. `TimeZone::Iana` so sánh theo tên đã giữ nguyên; `DateTime` so sánh theo `(ms, offset)` còn `ZonedDateTime` theo `(ms, zone, offset)`.
- Gán sai kiểu (ví dụ `let x: Instant = "abc"`) bị từ chối tĩnh bằng `VS0412`; truyền nhầm loại thời gian vào hàm `time.*` trả lỗi rõ hoặc `Err` dữ liệu tuỳ hàm.
- Các giá trị thời gian **gửi được sang worker** qua `SendValue::Time` (clone bất biến); không có ô nhớ/borrow.

### 1.2 63 hàm mới trong `std/time`

Nhóm hàm mới (đầy đủ chữ ký trong `agent/API-STD.txt` hoặc `vis doc --std --module time`):

- **`Instant` (6)**: `instant_now()`, `instant_from_ms(ms)`, `instant_ms(i)`, `instant_add_ms(i, delta)`, `instant_diff_ms(a, b)`, `instant_format_utc(i)`.
- **`DateTime` (10)**: `datetime_now()`, `datetime_from_ms(ms, offset_min)`, `datetime_parse(s)`, `datetime_format(d)`, `datetime_instant(d)`, `datetime_ms(d)`, `datetime_offset(d)`, `datetime_plain(d)`, `datetime_add_ms(d, delta)`, `datetime_weekday(d)`.
- **`TimeZone` / zone (6)**: `zone(s)` (parse `"UTC"`/`"+07:00"`/tên IANA), `zone_utc()`, `zone_fixed(offset_min)`, `zone_name(z)`, `zone_is_fixed(z)`, `zone_offset_at(z, i)`.
- **`ZonedDateTime` (13)**: `in_zone(i, z)`, `zoned_from_ms(ms, z)`, `zoned_from_plain(pdt, z, policy)`, `zoned_instant(z)`, `zoned_ms(z)`, `zoned_zone(z)`, `zoned_offset(z)`, `zoned_format(z)`, `zoned_plain(z)`, `zoned_datetime(z)`, `zoned_with_zone(z, tz)`, `zoned_add_ms(z, delta)`, `zoned_start_of_day(z)`.
- **`PlainDate` (9)**: `date(y, m, d)`, `date_parse(s)`, `date_year(d)`, `date_month(d)`, `date_day(d)`, `date_weekday(d)`, `date_format(d)`, `date_add_days(d, n)`, `date_diff_days(a, b)`.
- **`PlainTime` (8)**: `plain_time(h, m, s, ms)`, `plain_time_parse(s)`, `plain_time_hour(t)`, `plain_time_minute(t)`, `plain_time_second(t)`, `plain_time_ms(t)`, `plain_time_format(t)`, `plain_time_add_ms(t, delta)`.
- **`PlainDateTime` (11)**: `plain_datetime(date, time)`, `plain_datetime_parts(y, m, d, h, mi, s, ms)`, `plain_datetime_parse(s)`, `plain_datetime_date(pdt)`, `plain_datetime_time(pdt)`, `plain_datetime_weekday(pdt)`, `plain_datetime_format(pdt)`, `plain_datetime_add_ms(pdt, delta)`, `plain_datetime_at_offset(pdt, offset_min)`, `plain_datetime_ms(pdt)`, `plain_datetime_from_ms(ms)`.

**Lưu ý ngữ nghĩa:**

- `parse`/`format` dùng lịch proleptic Gregorian năm `0000..=9999`, phân số giây 1–9 chữ số được cắt lấy 3 chữ số đầu (mili-giây, không làm tròn). `DateTime` yêu cầu offset bắt buộc (`Z`/`z` hoặc `±HH:MM` tới `±23:59`); `PlainDateTime`/`PlainDate`/`PlainTime` từ chối offset. `PlainDateTime` nhận dấu `T`/`t`; dạng TOML có dấu cách được chuẩn hoá thành `T`.
- `weekday`: `0 = thứ Hai` … `6 = Chủ nhật`.
- `plain_time_add_ms` và `plain_datetime_add_ms` cộng mili-giây **cuộn vòng/trôi ngày** theo lịch dân sự (ví dụ `23:59:59.900 + 200ms ⇒ 00:00:00.100`, `2024-02-28T23:30 + 1h ⇒ 2024-02-29T00:30`); `zoned_add_ms` cộng mốc thật và tính lại offset theo múi giờ; `zoned_start_of_day` dùng policy `compatible` (xem §1.3).
- `zoned_with_zone` giữ nguyên mốc UTC, tính lại offset theo múi giờ mới; `instant_diff_ms(a, b)` trả `a.ms - b.ms` (bão hoà); tràn `i64`/ra ngoài dải năm đều trả `Err(Error)`.
- `zoned_from_plain(pdt, zone, policy)` là phép đổi giờ địa phương → mốc UTC có chính sách DST tường minh; `plain_datetime_at_offset(pdt, offset_min)` là đổi dân sự → `DateTime` với offset cố định (không đọc tzdb).

### 1.3 Chính sách DST gap/fold (`reject` | `earlier` | `later` | `compatible`)

Khi đổi `PlainDateTime` sang `ZonedDateTime` qua `zoned_from_plain(pdt, tz, policy)` (hoặc `pdt.in_zone(tz, policy)`):

- **Giờ bình thường** (một mốc UTC khớp): mọi policy cho cùng kết quả.
- **Gap** — giờ địa phương không tồn tại (mùa xuân nhảy giờ, ví dụ `2026-03-08T02:30` ở `America/New_York`):
  - `reject` ⇒ `Err(Error)` nêu rõ gap;
  - `earlier` ⇒ mốc **sớm nhất** (offset trước khi nhảy, `01:30-05:00`);
  - `later` ⇒ mốc **muộn nhất** (offset sau khi nhảy, `03:30-04:00`);
  - `compatible` ⇒ giống `later` (mốc muộn nhất).
- **Fold** — giờ địa phương lặp (mùa thu lùi giờ, ví dụ `2026-11-01T01:30` ở `America/New_York`):
  - `reject` ⇒ `Err(Error)` nêu rõ fold;
  - `earlier` ⇒ mốc **sớm nhất** (offset mùa hè, `-04:00`);
  - `later` ⇒ mốc **muộn nhất** (offset mùa đông, `-05:00`);
  - `compatible` ⇒ giống `earlier` (mốc sớm nhất).
- Policy khác 4 chuỗi trên bị từ chối; policy là chuỗi tường minh (không có mặc định ngầm) khi gọi `zoned_from_plain`; `zoned_start_of_day` dùng `compatible`.
- Thuật toán dò các offset lân cận trong ±48 giờ quanh mốc địa phương để tìm mọi ứng viên UTC hợp lệ; hoạt động cho mọi múi giờ TZif kể cả offset lịch sử/lệch 30/45 phút.

### 1.4 Provider múi giờ IANA

- **Ưu tiên tzdb hệ thống**: `/usr/share/zoneinfo`, override bằng `VIS_TZDIR` rồi `TZDIR` (phải là đường dẫn **tuyệt đối**; không thì `Err`). Đọc TZif v1–v4 như `zone_offset` trước đây: kiểm tên `[A-Za-z0-9_+-]` ngăn bởi `/`, chặn traversal/symlink/tệp >1 MiB, cache theo luồng tối đa 32 mục.
- **Fallback nhúng (chỉ target native — không phình wasm)**: khi provider hệ thống lỗi/thiếu (ví dụ Windows hoặc máy không có tzdb), 33 múi giờ IANA phổ biến được nhúng sẵn dạng TZif nén base64 trong crate `vis-core` (gồm `Asia/Ho_Chi_Minh`, `Asia/Tokyo`, `Asia/Seoul`, `Asia/Shanghai`, `Asia/Singapore`, `Asia/Hong_Kong`, `Asia/Taipei`, `Asia/Bangkok`, `Asia/Jakarta`, `Asia/Kolkata`, `Asia/Dubai`, `Asia/Karachi`, `Asia/Dhaka`, `Europe/London`, `Europe/Paris`, `Europe/Berlin`, `Europe/Madrid`, `Europe/Rome`, `Europe/Moscow`, `America/New_York`, `America/Chicago`, `America/Denver`, `America/Los_Angeles`, `America/Anchorage`, `America/Toronto`, `America/Sao_Paulo`, `America/Mexico_City`, `Australia/Sydney`, `Australia/Perth`, `Pacific/Auckland`, `Pacific/Honolulu`, `Africa/Cairo`, `Africa/Johannesburg`).
- **WASM (`wasm32-wasip1`)**: không nhúng bảng tzdb (giữ ngân sách gzip ≤ 2 MiB); dùng `Utc`, offset cố định (`time.zone("+07:00")`, `zone_fixed`), hoặc đặt `VIS_TZDIR`/`TZDIR` tới thư mục zoneinfo nếu môi trường WASI preopen cho phép. Thiếu tzdb IANA ⇒ `Err` dữ liệu có gợi ý.
- Tên IANA trong `zone(name)` được kiểm tra ngay tại thời điểm parse (tra offset tại mốc 0) để `TimeZone` chỉ chứa tên dùng được; lỗi trả `Err(Error)`.

### 1.5 TOML local date/time/local date-time (`std/toml`)

- `toml.decode`/`toml.encode` (và `decode_lines`/`encode_lines`) nhận thêm **local date-time** (`1979-05-27T07:32:00`, dấu cách cũng được chuẩn hoá thành `T`), **local date** (`1979-05-27`), **local time** (`07:32:00`) bên cạnh offset date-time RFC 3339 đã có từ `v0.13.0`.
- Biểu diễn trong ViScript vẫn là **chuỗi canonical trong `Json.Str`**:
  - offset date-time chuẩn hoá RFC 3339 (ví dụ `...Z`/`±HH:MM`);
  - local date-time `YYYY-MM-DDTHH:MM:SS[.f]` giữ nguyên số chữ số phân số gốc (tối đa 9);
  - local date `YYYY-MM-DD`; local time `HH:MM:SS[.f]`.
- `toml.encode` in chuỗi ngày/giờ hợp lệ **không quote**; chuỗi thường hoặc chuỗi trông như ngày/giờ nhưng sai (ví dụ `1979-02-29`) được quote như chuỗi thường. Không thêm kiểu TOML date/time riêng ngoài các kiểu thời gian hạng nhất ở §1.1.

### 1.6 Method sugar trên giá trị thời gian

Ngoài cách gọi đầy đủ `time.*`, có thể gọi tên ngắn trên receiver (tyck và runtime khớp nhau; aliases nằm trong `time_method_alias`):

| Receiver | Alias ngắn → hàm đầy đủ |
|---|---|
| `Instant` | `epoch_ms`→`instant_ms`, `add_ms`→`instant_add_ms`, `diff_ms`→`instant_diff_ms`, `format_utc`→`instant_format_utc` |
| `DateTime` | `format`, `instant`, `epoch_ms`, `offset`, `plain`, `add_ms`, `weekday`→`datetime_*` |
| `TimeZone` | `name`, `is_fixed`, `offset_at`→`zone_*` |
| `ZonedDateTime` | `instant`, `epoch_ms`, `zone`, `offset`, `format`, `plain`, `to_datetime`, `with_zone`, `add_ms`, `start_of_day`→`zoned_*` |
| `PlainDate` | `year`, `month`, `day`, `weekday`, `format`, `add_days`, `diff_days`→`date_*` |
| `PlainTime` | `hour`, `minute`, `second`, `millisecond`, `format`, `add_ms`→`plain_time_*` |
| `PlainDateTime` | `date`, `time`, `weekday`, `format`, `add_ms`, `at_offset`, `epoch_ms`, `in_zone`→`plain_datetime_*`/`zoned_from_plain` |

### 1.7 Ví dụ nhanh

```python
use std/time
use std/toml

fn chay() -> Result[(), Error]:
    let d: DateTime = time.datetime_parse("2026-12-19T14:54:00.123+07:00")?
    print(d.format()?)                     # 2026-12-19T14:54:00.123+07:00
    let i: Instant = d.instant()
    print(i.format_utc()?)                 # 2026-12-19T07:54:00.123Z
    let z: TimeZone = time.zone("+07:00")?
    let zdt: ZonedDateTime = time.in_zone(i, z)?
    print(zdt.format()?)                   # 2026-12-19T14:54:00.123+07:00
    let pd: PlainDateTime = d.plain()?
    print(pd.format())                     # 2026-12-19T14:54:00.123
    match toml.decode("d = 1979-05-27\nt = 07:32:00\ndt = 1979-05-27 07:32:00.123\n"):
        Ok(v):
            match toml.encode(v):
                Ok(out): print(out)
                Err(e): print(e.message)
        Err(e): print(e.message)
    Ok(())

fn main():
    match chay():
        Ok(_): print("ok")
        Err(e): print("loi: {e}")
```

### 1.8 Giới hạn / non-goal trung thực của `v0.14.0`

- **Không phải toàn bộ Temporal/ISO-8601**: chỉ 7 kiểu trên, độ chính xác mili-giây (không nanosecond), năm `0000..=9999`, chưa có kiểu `Duration` riêng cho đại số thời gian (literal `Duration` hiện có vẫn độc lập), chưa có calendar/religion khác (chỉ proleptic Gregorian), chưa có API format tuỳ biến (`format("%Y...")`) cho 7 kiểu mới, chưa có `ZonedDateTime` round-trip với tên vùng không có tzdb.
- **`PlainDateTime.epoch_ms()` là giờ dân sự giả định UTC** — không phải mốc thật; đừng dùng trực tiếp để tính độ trôi UTC khi có DST, hãy chuyển qua `ZonedDateTime`/`DateTime`.
- **`DateTime` không lưu dấu `-00:00`** (chuẩn hoá offset 0 về `+00:00` khi format); offset cố định không gắn luật DST.
- **Provider tzdb**: vẫn là parser TZif subset (footer POSIX TZ cơ bản; trước transition đầu dùng type 0; footer lạ fallback offset transition cuối/type 0; giây lẻ LMT cắt về phút). Bảng nhúng chỉ 33 múi giờ phổ biến (native); tên IANA khác cần tzdb hệ thống hoặc `VIS_TZDIR`/`TZDIR`. WASM không có tzdb nhúng; thiếu tzdb ⇒ `Err`.
- **`sleep_ms` vẫn là hàm đồng bộ** như `v0.13.0` (chưa chuyển thành API async mới); `time.now_ms`/khoảng thời gian `int` cũ giữ nguyên, không bị loại bỏ.
- **Non-goal khác của kế hoạch `0.14.0` chưa làm trong bản này**: các hạng mục hardening/đồng thời/HTTP/plugin runtime trong `KE-HOACH-0.14.0.md` (soak 24h, fuzz 8h, `select`, `std/sync`, HTTP server sản xuất, cưỡng chế `fuel`/`memory_max`, `Error.kind`, v.v.) **không** thuộc `v0.14.0`; `v0.14.0` chỉ phát hành bộ kiểu thời gian theo ưu tiên chủ dự án (`VD-1010`). Không tuyên bố đóng băng dài hạn hay tag `1.0.0`.

## 2. Việc cần làm khi nâng cấp

1. Không bắt buộc sửa mã: toàn bộ hàm `time.*` cũ và kiểu dữ liệu cũ giữ nguyên; cache biên dịch cũ tự vô hiệu do nhãn `0.14.0+v014-2026-12-19-0.14-time-types-tz-dst-toml` (không có `vis migrate`).
2. Có thể chuyển dần mã dùng epoch `int` UTC sang `Instant`/`DateTime`/`ZonedDateTime` khi cần an toàn múi giờ; giữ `time.*` cũ khi chỉ cần số mili-giây.
3. Kiểm tra cài đặt: `vis --version` in `vis 0.14.0`; `visup --version` in `visup 0.14.0`.
4. TOML có local date/time giờ decode/encode thành chuỗi canonical thay vì trả `Err` như `0.13.0` — kiểm lại mã từng dựa vào việc từ chối các giá trị này.
