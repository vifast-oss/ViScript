<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý thời gian trong ViScript

## Mục tiêu

Tài liệu này trình bày mô hình biểu diễn thời gian của `std/time` trong ViScript v0.12.0 và các bổ sung đã hợp nhất trên `main` cho `0.13.0` chưa phát hành (RFC 3339 và IANA timezone/DST), cùng các thao tác cơ bản gồm dựng mốc thời gian, định dạng, phân tích chuỗi, chuyển đổi khoảng thời gian, đo thời gian thực thi và tạm dừng. Mục tiêu là giúp người đọc sử dụng đúng ngữ nghĩa API, nhận biết rõ các ràng buộc đầu vào và xử lý an toàn các trường hợp biên.

## Phạm vi

Nội dung tập trung vào mô-đun `std/time` của thư viện chuẩn ViScript v0.12.0, bao gồm:

- biểu diễn mốc thời gian theo epoch Unix (mili-giây, UTC);
- dựng mốc từ thành phần lịch (`from_utc`) và trích xuất thành phần (`parts`, `weekday`, `add_days`);
- định dạng và phân tích chuỗi thời gian (`format_utc`, `format`, `parse_with`, `parse_utc`);
- biểu diễn và chuyển đổi khoảng thời gian (`parse_duration`, `format_duration`) cùng literal `Duration`;
- đo thời gian và tạm dừng (`now_ms`, `monotonic_ms`, `sleep_ms`);
- trên `main` (`0.13.0` chưa phát hành): RFC 3339 (`parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`,
  `add_ms`, `start_of_day`, `now_rfc3339`) và IANA timezone/DST qua `time.zone_offset(ms, tz)` /
  `time.format_rfc3339_zone(ms, tz)`.

Tài liệu **không** bao gồm kiểu hạng nhất cho ngày-giờ có múi giờ (`instant`/`datetime`/`timezone`/
`PlainDate`/`ZonedDateTime` vẫn chưa hợp nhất) hay TOML local date/time/local date-time. Các hàm IANA/DST
đọc tzdb TZif (subset) và trả `Err` khi thiếu tzdb/Windows/WASI; offset cố định ±23:59 ở
`format_rfc3339_offset`/`parse_rfc3339` vẫn là offset RFC 3339 thuần. Các tác vụ lập lịch định kỳ
(fixed-rate, khoá chống chồng, timer/cron) được trình bày riêng tại
[huong-dan-chay-dinh-ky.md](huong-dan-chay-dinh-ky.md).

## Mô hình thời gian UTC và epoch

`std/time` biểu diễn một thời điểm bằng số nguyên (`int`) là số mili-giây tính từ epoch Unix. Giá trị có thể âm để biểu diễn các mốc trước năm 1970. Mô hình lõi vẫn dùng UTC; ngôn ngữ **chưa có** kiểu hạng nhất `datetime`/`instant`/`timezone`/`PlainDate`/`ZonedDateTime` và không gắn múi giờ vào giá trị epoch. Trên `main` (`0.13.0` chưa phát hành), hai hàm `time.zone_offset`/`time.format_rfc3339_zone` đọc tzdb IANA để diễn giải múi giờ/DST tại một mốc UTC (xem mục riêng dưới).

### Dựng mốc từ thành phần lịch

Hàm `time.from_utc(năm, tháng, ngày, giờ, phút, giây, ms)` kiểm tra từng thành phần và trả về `Result[int, Error]`:

- Năm trong khoảng `0..=9999`; tháng `1..=12`; ngày hợp lệ theo tháng (bao gồm ngày 29/2 của năm nhuận).
- Giờ `0..=23`; phút/giây `0..=59`; mili-giây `0..=999`.
- Thành phần ngoài biên cho kết quả `Err` (lỗi dữ liệu), không gây trap.
- Mốc trước 1970 được biểu diễn bằng số âm; `format_utc` vẫn định dạng đúng các mốc này.

```python
use std/time

fn main():
    let ms = match time.from_utc(2024, 2, 29, 23, 59, 59, 999):
        Ok(n): n
        Err(e): panic(e.message)
    print(ms)
    match time.format_utc(ms):
        Ok(s): print(s)
        Err(e): print(e.message)
    match time.from_utc(2023, 2, 29, 0, 0, 0, 0):
        Ok(n): print(n)
        Err(e): print("ngày sai: " + e.message)
```

### Thành phần lịch và biến đổi theo ngày

Ba hàm sau hoạt động thuần trên UTC, không phụ thuộc cơ sở dữ liệu múi giờ, và áp dụng dải năm `0000..=9999`:

- `time.weekday(ms)` trả về `int` trong khoảng `0..=6`, với quy ước **0 = thứ Hai**, ..., `6 = Chủ nhật`. Quy ước này áp dụng cả với mốc âm (ví dụ `-1` ms thuộc ngày 1969-12-31 và cho kết quả `2`, tức thứ Tư).
- `time.add_days(ms, n)` trả về `Result[int, Error]`: cộng `n` ngày (giá trị âm để lùi). Nếu tràn `i64` hoặc kết quả nằm ngoài dải năm biểu diễn được thì trả `Err`, không gây trap.
- `time.parts(ms)` trả về `Result[map[str, int], Error]` với 8 khoá: `year`, `month` (1..12), `day` (1..31), `hour`, `minute`, `second`, `millisecond`, `weekday`.

```python
use std/time

fn main():
    print(time.weekday(0))            # 3 — 1970-01-01 là thứ Năm
    print(time.weekday(-1))           # 2 — mốc -1 ms thuộc 1969-12-31 (thứ Tư)
    match time.add_days(0, 30):
        Ok(ms): print(ms)             # 2592000000
        Err(e): print(e.message)
    match time.parts(0):
        Ok(m):
            let y = m["year"]
            let mo = m["month"]
            let d = m["day"]
            let wd = m["weekday"]
            print("{y}-{mo}-{d} wd={wd}")   # 1970-1-1 wd=3
        Err(e): print(e.message)
```

`parts` và các hàm `format_utc`/`parse_utc` luôn diễn giải theo UTC; với mốc có múi giờ IANA, dùng
`time.zone_offset`/`time.format_rfc3339_zone` (mục dưới) thay vì tự cộng trừ mili-giây. Khi chỉ cần giờ
Việt Nam cố định (UTC+7), vẫn có thể dùng `format_rfc3339_offset(ms, 420)`; các hàm chuẩn đã xử lý năm
nhuận và mốc âm, vì vậy không nên tự sao chép công thức lịch vào từng dự án.

## Định dạng/parse/biến đổi

### Định dạng mốc thời gian

- `time.format_utc(ms)` in chuỗi ISO-8601 cố định dạng `YYYY-MM-DDTHH:MM:SS.mmmZ`.
- `time.format(ms, fmt)` định dạng tuỳ biến theo đúng các chỉ thị (specifier): `%Y` năm, `%m` tháng, `%d` ngày, `%H` giờ, `%M` phút, `%S` giây, `%f` mili-giây (3 chữ số), `%%` ký tự `%`. Các ký tự khác được giữ nguyên.
- Chỉ thị không nhận biết, ký tự `%` ở cuối chuỗi định dạng, hoặc `ms` nằm ngoài dải năm `0000..=9999` đều cho kết quả `Err`.

```python
use std/time

fn main():
    let ms = match time.from_utc(2026, 12, 12, 9, 30, 0, 0):
        Ok(n): n
        Err(e): panic(e.message)
    match time.format(ms, "%d/%m/%Y %H:%M:%S.%f"):
        Ok(s): print(s)
        Err(e): print(e.message)
    match time.format(ms, "%q"):
        Ok(s): print(s)
        Err(e): print("định dạng sai: " + e.message)
```

### Phân tích chuỗi theo định dạng

`time.parse_with(s, fmt)` là phép nghịch đảo của `format`: mỗi chỉ thị đọc đúng số chữ số mà `format` sinh ra (`%Y` 4; `%m/%d/%H/%M/%S` 2; `%f` 3). Các ký tự khác trong `fmt` phải khớp từng ký tự với chuỗi đầu vào và toàn bộ chuỗi phải được tiêu thụ hết. Trường hợp thiếu, thừa hoặc thành phần ngoài biên cho kết quả `Err`. Hàm này không xử lý múi giờ; mốc trả về được hiểu là UTC.

```python
use std/time

fn main():
    let ms = match time.from_utc(2026, 12, 12, 9, 30, 0, 0):
        Ok(n): n
        Err(e): panic(e.message)
    match time.parse_with("12/12/2026 09:30:00.000", "%d/%m/%Y %H:%M:%S.%f"):
        Ok(lai): print(lai == ms)
        Err(e): print("đọc sai: " + e.message)
```

### Phân tích chuỗi ISO-8601

`time.parse_utc(s)` nhận chuỗi dạng `YYYY-MM-DDTHH:MM:SS`, có thể bổ sung:

- Phần thập phân `.fraction` gồm 1–9 chữ số; chỉ **3 chữ số đầu** được dùng làm mili-giây (phần còn lại bị cắt bỏ, không làm tròn).
- Múi giờ `Z`/`z` hoặc offset `±HH:MM`; offset được quy đổi về UTC.
- Ký tự `T`/`t` là bắt buộc. Thiếu múi giờ, có ký tự thừa hoặc thành phần ngoài biên đều cho kết quả `Err`.

```python
use std/time

fn main():
    match time.parse_utc("2026-12-12T09:30:00Z"):
        Ok(n): print(n)
        Err(e): print(e.message)
    match time.parse_utc("2026-12-12T09:30:00+07:00"):
        Ok(n):
            match time.format_utc(n):
                Ok(s): print(s)
                Err(e): print(e.message)
        Err(e): print(e.message)
    match time.parse_utc("2026-12-12T09:30:00"):
        Ok(n): print(n)
        Err(e): print("thiếu múi giờ: " + e.message)
```

### RFC 3339, cộng mili-giây và đầu ngày

Từ `0.13-4` (`ST-1375`), `std/time` bổ sung:

- `time.parse_rfc3339(s)`: đọc RFC 3339/ISO-8601 có offset bắt buộc (`Z`/`z` hoặc `±HH:MM` tới `±23:59`), phân số giây 1–9 chữ số (lấy 3 chữ số đầu làm mili-giây, cắt không làm tròn), kiểm năm nhuận và dải năm `0000..=9999`; thiếu múi giờ/ngày giờ sai ⇒ `Err`.
- `time.format_rfc3339(ms)` in `YYYY-MM-DDTHH:MM:SS.mmmZ`; `time.format_rfc3339_offset(ms, offset_minutes)` in cùng dạng với hậu tố `+HH:MM`/`-HH:MM` (offset `0` in `+00:00`, biên hợp lệ `±23:59`; ngày/giờ địa phương phải còn trong dải `0000..=9999`).
- `time.add_ms(ms, delta_ms)` cộng/trừ mili-giây có kiểm tràn `i64` và dải `0000..=9999`.
- `time.start_of_day(ms)` trả mốc `00:00:00.000` UTC của ngày chứa `ms` (dùng chia Euclid cho mốc âm).
- `time.now_rfc3339()` trả thời điểm hiện tại dạng `format_rfc3339(time.now_ms())`.

### Múi giờ IANA và DST trên `main` (`ST-1385`, `0.13.0` chưa phát hành)

`std/time` bổ sung 2 hàm đọc tzdb TZif (RFC 8536) thuần Rust:

- `time.zone_offset(ms: int, tz: str) -> Result[int, Error]`: trả offset tại mốc UTC `ms` theo múi giờ IANA
  `tz`, đơn vị **phút**, dương = đông UTC. Ví dụ `Asia/Tokyo` = `540`; `America/New_York` = `-300` vào
  mùa đông (EST) và `-240` vào mùa hè (EDT/DST); `"UTC"`/`"utc"` luôn trả `0` trên mọi nền.
- `time.format_rfc3339_zone(ms: int, tz: str) -> Result[str, Error]`: in
  `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` theo múi giờ `tz`. `UTC`/`utc` in hậu tố `+00:00` (**không** in `Z`);
  đổi ngày/năm nhuận đúng; nếu giờ địa phương vượt dải năm `0000..=9999` ⇒ `Err`.

**Provider TZif:**

- Đọc `/usr/share/zoneinfo` (Unix); có thể override bằng `VIS_TZDIR` rồi `TZDIR` — biến phải là **đường dẫn
  tuyệt đối**, nếu không ⇒ `Err`. Hỗ trợ TZif v1/v2/v3/v4, ưu tiên khối 64-bit, `ttinfo`
  (`utoff`/`isdst`/`abbrind`) và footer POSIX TZ cơ bản.
- Tên múi giờ tương đối gồm các thành phần `[A-Za-z0-9_+-]` ngăn bởi `/` (tối đa 255 byte/16 thành phần);
  canonicalize và từ chối `..`, đường dẫn tuyệt đối, `\`, symlink hoặc đường dẫn thoát khỏi gốc tzdb; chỉ
  đọc tệp thường ≤ **1 MiB**; cache theo luồng tối đa 32 mục.
- **Giới hạn parser (không phải tzcode đầy đủ):** trước transition đầu dùng `type 0`; sau transition cuối
  (hoặc tệp không có transition) dùng footer POSIX TZ nếu parse được, footer lạ/không hỗ trợ fallback
  offset transition cuối (hoặc `type 0`); giây lẻ (chủ yếu LMT trước thế kỷ 20) bị cắt về phút.
- Không có tzdb (WASI/Windows/thiếu thư mục) ⇒ `Err` dữ liệu; `UTC`/`utc` luôn chạy. `--interp` ≡ VM.

```python
use std/time

fn main():
    match time.zone_offset(0, "UTC"):
        Ok(v): print(v)                         # 0
        Err(e): print(e.message)
    match time.format_rfc3339_zone(0, "UTC"):
        Ok(s): print(s)                         # 1970-01-01T00:00:00.000+00:00
        Err(e): print(e.message)
    match time.zone_offset(0, "../etc/passwd"):
        Ok(_): print("không được")
        Err(_): print("từ chối hợp lệ")
```

Với máy có tzdb, `time.format_rfc3339_zone(0, "Asia/Tokyo")` cho `1970-01-01T09:00:00.000+09:00`; mốc
trước/sau chuyển DST của `America/New_York` cho offset `-300`/`-240`. **Chưa có** kiểu hạng nhất
`instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` và TOML local date/time/local date-time.

### Khoảng thời gian và literal `Duration`

`time.parse_duration` và `time.format_duration` xử lý khoảng thời gian biểu diễn bằng mili-giây (`int`):

- `parse_duration("1h 30m")` cộng các cụm gồm **số nguyên không âm** và đơn vị `d`/`h`/`m`/`s`/`ms` (cho phép khoảng trắng giữa số và đơn vị). Chuỗi rỗng, số thập phân, số âm hoặc đơn vị không nhận biết cho kết quả `Err`.
- `format_duration(ms)` in dạng gọn `1d1h1m1s1ms`, bỏ các đơn vị 0 ở giữa; giá trị `0` cho `0ms`; thời lượng âm cho kết quả `Err`.

```python
use std/time

fn main():
    for s in ["1h 30m", "90061001ms", "1.5s", "-5m"]:
        match time.parse_duration(s):
            Ok(n): print("{s} = {n}")
            Err(e): print("{s}: " + e.message)
    match time.format_duration(90061001):
        Ok(s): print(s)
        Err(e): print(e.message)
```

Ngoài biểu diễn bằng `int` mili-giây, ViScript cung cấp literal kiểu `Duration` viết liền dạng số + đơn vị (`ms`, `s`, `m`, `h`, `d`) và có thể ghép (ví dụ `2h30m`). Giá trị `Duration` khi in giữ nguyên dạng người dùng viết và có thể so sánh với nhau.

`Duration` là một kiểu riêng, không tự động chuyển đổi sang `int`: truyền `Duration` vào các hàm `time.*` nhận `int` sẽ gây lỗi kiểu (`VS0412`), còn phép cộng giữa `Duration` và `int` gây lỗi kiểu (`VS0414`). Khi cần giá trị mili-giây ở dạng `int`, nên dùng `parse_duration`/`format_duration` hoặc giữ biểu diễn `int` ngay từ đầu.

```python
fn main():
    let a = 100ms
    let b = 2h30m
    let c = 45m
    print(a)
    print(b)
    print(c)
    print(c < b)
```

## Đo thời gian và sleep

`std/time` cung cấp hai đồng hồ với ngữ nghĩa khác nhau:

- `time.now_ms()` trả về đồng hồ tường (wall clock). Giá trị này có thể nhảy tiến hoặc lùi khi hệ thống hiệu chỉnh giờ, do đó phù hợp cho nhu cầu "thời điểm hiện tại" nhưng không phù hợp để đo khoảng thời gian.
- `time.monotonic_ms()` trả về đồng hồ đơn điệu chỉ tăng, phù hợp để đo khoảng thời gian hoặc thời gian chạy.

Hàm `time.sleep_ms(n)` nhận số mili giây `n` (âm hoặc vượt quá 24 giờ cho `Err`). Ở ngữ cảnh đồng bộ, hàm tạm dừng luồng hiện tại; trong khung thực thi bất đồng bộ, hàm nhường thời gian chờ cho bộ lập lịch (sleep hợp tác) thay vì chặn worker.

Khi cần chia mốc theo ngày UTC, nên dùng phép chia nguyên `//` (không dùng `/`, vì `/` trả về `float`). Ví dụ xác định đầu ngày UTC:

`let dau_ngay = ms // 86_400_000 * 86_400_000`.

```python
use std/time

fn main():
    let t0 = time.monotonic_ms()
    let t1 = time.monotonic_ms()
    print(t1 >= t0)
    match time.sleep_ms(0):
        Ok(_): print("sleep ok")
        Err(e): print(e.message)
    let ms = match time.from_utc(2026, 12, 12, 9, 30, 0, 0):
        Ok(n): n
        Err(e): panic(e.message)
    let dau_ngay = ms // 86_400_000 * 86_400_000
    match time.format_utc(dau_ngay):
        Ok(s): print(s)
        Err(e): print(e.message)
```

## Trường hợp biên và giới hạn

Các điểm cần lưu ý khi sử dụng `std/time` trong v0.12.0 và các bổ sung trên `main` (`0.13.0` chưa phát hành):

- **UTC + offset cố định + IANA/DST qua hàm (chưa có kiểu hạng nhất)**: `std/time` vẫn lấy mốc epoch
  `int` ms UTC; `parse_rfc3339`/`format_rfc3339_offset` nhận offset cố định ±23:59, còn
  `zone_offset`/`format_rfc3339_zone` đọc tzdb IANA (TZif subset). Không có kiểu `datetime`/`instant`/
  `timezone`/`PlainDate`/`ZonedDateTime`, không có TOML local date/time. Trên Windows/WASI hoặc thiếu
  tzdb, hàm IANA/DST trả `Err`; `UTC`/`utc` luôn `Ok` (0 / `+00:00`). Khi chỉ cần UTC+7 cố định (không
  DST), `format_rfc3339_offset(ms, 420)` vẫn đủ và không phụ thuộc tzdb.
- **Giới hạn parser TZif**: footer POSIX TZ chỉ cơ bản; trước transition đầu dùng `type 0`; footer lạ
  fallback offset transition cuối/type 0; giây lẻ LMT cắt về phút; `VIS_TZDIR`/`TZDIR` phải tuyệt đối;
  tên múi giờ chỉ gồm `[A-Za-z0-9_+-]` ngăn bởi `/`, chặn traversal/symlink/>1 MiB.
- **Phép chia `/` trả `float`**: các phép chia ngày/tháng theo số mili-giây phải dùng `//`. Nếu dùng `/`, kết quả là `float` và có thể gây lỗi kiểu khi truyền vào hàm nhận `int`.
- **Dải năm `0000..=9999`**: mốc nằm ngoài dải này bị từ chối bởi `from_utc`, các hàm định dạng/phân tích tương ứng và `add_days` (khi kết quả vượt dải).
- **Yêu cầu của `parse_utc`/`parse_rfc3339`**: chuỗi phải có ký tự `T`/`t` ngăn cách ngày-giờ và phải có múi giờ/offset (`Z`/`z` hoặc `±HH:MM`; `parse_rfc3339` giới hạn offset ±23:59). Chuỗi thiếu các thành phần này bị từ chối; `format_rfc3339_offset` in `+00:00` khi offset 0 (khác `format_rfc3339` in `Z`).
- **Phần thập phân bị cắt, không làm tròn**: ví dụ `.9999` chỉ lấy `999` mili-giây.
- **Ràng buộc của khoảng thời gian**: `parse_duration` không nhận số âm hoặc số thập phân; `format_duration` từ chối thời lượng âm.
- **`sleep_ms` trong ngữ cảnh bất đồng bộ**: hàm ngủ hợp tác (nhường bộ lập lịch) thay vì chặn worker; vẫn cần tôn trọng giới hạn tham số (không âm, không vượt 24 giờ).
- **`Duration` không phải `int`**: không trộn literal `Duration` với `int` trong cùng biểu thức hay cùng biến khi ngữ cảnh yêu cầu `int` (ví dụ `100ms + 1` gây `VS0414`, truyền `Duration` vào `time.format_utc` gây `VS0412`).

## Tham chiếu

Bảng tra nhanh lựa chọn API:

| Nhu cầu | API |
|---|---|
| Dựng mốc từ thành phần UTC | `time.from_utc(...)` |
| In ISO-8601 | `time.format_utc(ms)` |
| Định dạng tuỳ biến | `time.format(ms, "%d/%m/%Y %H:%M")` |
| Phân tích chuỗi theo định dạng (nghịch đảo `format`) | `time.parse_with(s, fmt)` |
| Đọc chuỗi ISO-8601 có offset | `time.parse_utc(s)` hoặc `time.parse_rfc3339(s)` |
| In RFC 3339 UTC / theo offset cố định | `time.format_rfc3339(ms)` / `time.format_rfc3339_offset(ms, phút)` |
| Offset IANA tại mốc UTC (phút) | `time.zone_offset(ms, tz)` |
| In RFC 3339 theo múi giờ IANA (có DST) | `time.format_rfc3339_zone(ms, tz)` |
| Đầu ngày UTC | `time.start_of_day(ms)` |
| Cộng/trừ mili-giây an toàn | `time.add_ms(ms, delta)` |
| Khoảng thời gian dạng người đọc | `time.parse_duration` / `time.format_duration` |
| Đo thời gian chạy | `time.monotonic_ms()` |
| Lấy thời điểm hiện tại | `time.now_ms()` |
| Thứ trong tuần (0 = thứ Hai) | `time.weekday(ms)` |
| Cộng/lùi theo ngày | `time.add_days(ms, n)` |
| Tách thành phần năm/tháng/ngày/giờ | `time.parts(ms)` |

Tài liệu liên quan trong cùng bộ tài liệu:

- [huong-dan-chay-dinh-ky.md](huong-dan-chay-dinh-ky.md) — chạy tác vụ định kỳ (fixed-rate, khoá chống chồng, timer/cron).
- [thu-vien-chuan.md](thu-vien-chuan.md) — danh sách chữ ký đầy đủ của thư viện chuẩn.
