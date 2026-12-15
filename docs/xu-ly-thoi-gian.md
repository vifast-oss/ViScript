<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý thời gian thực hành

`std.time` biểu diễn thời điểm bằng **mili-giây từ epoch Unix** (`int`, có thể âm trước 1970)
và **chỉ dùng UTC** — chưa có kiểu `datetime`, múi giờ địa phương hay DST. Trang này gom cách
dựng mốc, định dạng, đọc lại, đo khoảng và các bẫy thường gặp.

Chạy việc định kỳ (fixed-rate, khoá chống chồng, timer/cron):
[`huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md).

## 1. Dựng mốc với `from_utc`

`time.from_utc(năm, tháng, ngày, giờ, phút, giây, ms)` kiểm từng thành phần và trả
`Result[int, Error]`:

- Năm `0..=9999`; tháng `1..=12`; ngày theo đúng số ngày của tháng (năm nhuận 29/2);
  giờ `0..=23`; phút/giây `0..=59`; ms `0..=999`.
- Sai biên ⇒ `Err` dữ liệu, không trap.
- Mốc trước 1970 là số âm; `format_utc` vẫn in đúng.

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

## 2. Định dạng: `format_utc` và `format`

- `time.format_utc(ms)` in ISO-8601 cố định `YYYY-MM-DDTHH:MM:SS.mmmZ`.
- `time.format(ms, fmt)` in tuỳ biến với đúng các specifier:
  `%Y` năm, `%m` tháng, `%d` ngày, `%H` giờ, `%M` phút, `%S` giây, `%f` mili-giây (3 chữ số),
  `%%` dấu `%`. Ký tự khác giữ nguyên.
- Specifier lạ, `%` ở cuối, hoặc ms ngoài dải `0000..=9999` ⇒ `Err`.
- `time.parse_with(s, fmt)` là **nghịch đảo** của `format`: mỗi specifier đọc **đúng** số chữ số
  mà `format` in ra (`%Y` 4; `%m/%d/%H/%M/%S` 2; `%f` 3), ký tự khác phải khớp từng ký tự và
  phải dùng hết chuỗi; thiếu/thừa/ngoài biên ⇒ `Err`. Không có múi giờ — mốc trả về là UTC.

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
    match time.parse_with("12/12/2026 09:30:00.000", "%d/%m/%Y %H:%M:%S.%f"):
        Ok(lai): print(lai == ms)
        Err(e): print("đọc sai: " + e.message)
```

## 3. Đọc lại với `parse_utc`

`time.parse_utc(s)` nhận `YYYY-MM-DDTHH:MM:SS`, có thể thêm:

- Phần thập phân `.fraction` 1–9 chữ số; chỉ **3 chữ số đầu** được dùng làm ms (phần dư bị bỏ,
  không làm tròn).
- Múi giờ `Z`/`z` hoặc offset `±HH:MM`; offset được quy về UTC.
- Chữ `T`/`t` bắt buộc; thiếu múi giờ, ký tự thừa, thành phần ngoài biên ⇒ `Err`.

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

## 4. Khoảng thời gian: `parse_duration` / `format_duration`

- `parse_duration("1h 30m")` cộng các cụm **số nguyên không âm** + đơn vị `d/h/m/s/ms`
  (cho phép khoảng trắng giữa số và đơn vị); chuỗi rỗng, số thập phân, số âm, đơn vị lạ ⇒ `Err`.
- `format_duration(ms)` in dạng gọn `1d1h1m1s1ms`, bỏ đơn vị 0 ở giữa; `0` ⇒ `0ms`;
  thời lượng âm ⇒ `Err`.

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

## 5. Đo thời gian và chia ngày UTC

- `time.now_ms()` là đồng hồ tường (có thể nhảy khi hệ thống chỉnh giờ) — dùng cho “bây giờ”.
- `time.monotonic_ms()` chỉ tăng — dùng đo khoảng/thời gian chạy.
- `time.sleep_ms(n)` chỉ chạy đồng bộ; `n` âm hoặc vượt 24 h ⇒ `Err`; trong frame async trả `Err` thay vì chặn scheduler.
- Chia ngày UTC dùng **`//`** (chia nguyên), không dùng `/` (ra `float`):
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

## 6. Literal `Duration`: `100ms`, `2h30m`

Ngoài `int` mili-giây, ViScript có literal **`Duration`** viết liền số + đơn vị
(`ms/s/m/h/d`), ghép được (`2h30m`). In ra giữ dạng người viết; so sánh được với nhau.

`Duration` là **kiểu riêng**, không tự đổi sang `int`: truyền vào `std.time.*(int)` là
`VS0412`, cộng với `int` là `VS0414`. Cần mili-giây thì dùng `parse_duration`/`format_duration`
hoặc giữ `int` từ đầu.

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

## 7. Thứ, cộng ngày, thành phần lịch (UTC)

Ba hàm thuần UTC, **không** tzdb, dải năm `0000..=9999` (ADR-017, `VD-765`):

- `time.weekday(ms)` → `int` `0..=6`, **0 = thứ Hai** … `6` = Chủ nhật; mốc âm vẫn đúng
  (`-1` = Chủ nhật).
- `time.add_days(ms, n)` → `Result[int, Error]`: cộng `n` ngày (âm để lùi); tràn `i64` hoặc
  kết quả ra ngoài dải năm ⇒ `Err`, không trap.
- `time.parts(ms)` → `Result[map[str, int], Error]` với 8 khoá: `year`, `month` (1..12),
  `day` (1..31), `hour`, `minute`, `second`, `millisecond`, `weekday`.

```python
use std/time

fn main():
    print(time.weekday(0))            # 3 — 1970-01-01 là thứ Năm
    print(time.weekday(-1))           # 2 — lùi một ngày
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

> Không có múi giờ/DST: `parts` là **UTC**. Muốn giờ Việt Nam, cộng `7 * 3_600_000` trước khi
> gọi (và trừ lại khi ghép mốc); đừng chép công thức lịch vào từng dự án — hàm chuẩn đã xử lý
> năm nhuận và mốc âm.

## 8. Chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Mốc từ thành phần UTC | `time.from_utc(...)` |
| In ISO-8601 | `time.format_utc(ms)` |
| Định dạng tuỳ biến | `time.format(ms, "%d/%m/%Y %H:%M")` |
| Chuỗi tuỳ biến → mốc | `time.parse_with(s, fmt)` (nghịch đảo `format`) |
| Đọc chuỗi ISO/offset | `time.parse_utc(s)` |
| Khoảng người đọc được | `time.parse_duration` / `time.format_duration` |
| Đo thời gian chạy | `time.monotonic_ms()` |
| “Bây giờ” | `time.now_ms()` |
| Thứ trong tuần (0 = T2) | `time.weekday(ms)` |
| Cộng/lùi ngày | `time.add_days(ms, n)` |
| Tách năm/tháng/ngày/giờ | `time.parts(ms)` |

Bẫy thường gặp:

- **Chỉ UTC**: không có múi giờ địa phương/DST; đổi giờ Việt Nam bằng `+7 * 3_600_000` khi in.
- **`/` trả `float`**: chia ngày/tháng phải dùng `//`, nếu không sẽ bị `VS0412` khi truyền vào hàm
  nhận `int`.
- **Dải năm `0000..=9999`**: mốc ngoài dải ⇒ `Err` ở `from_utc`/`format*`/`parse_utc`.
- **`parse_utc` cần múi giờ** (`Z` hoặc `±HH:MM`) và chữ `T`; chuỗi chỉ có ngày/giờ thiếu `T` bị từ chối.
- **Phần thập phân bị cắt**, không làm tròn: `.9999` thành `999 ms`.
- **`parse_duration` không nhận số âm/thập phân**; `format_duration` từ chối số âm.
- **`sleep_ms` trong async** trả `Err`; không dùng để chờ dài trong worker.
- **Literal `Duration` không phải `int`** (`100ms + 1` là `VS0414`, truyền vào
  `time.format_utc` là `VS0412`); đừng trộn hai biểu diễn trong một biến.
