<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->
# R137 — Báo cáo ViScript (Sóng ST-522: fast-path ASCII cho `str.slice`/`str.char_at`)

- **Round:** R137
- **HEAD:** `29f14ba0` (tip sóng ST-522, mở ở `d789f017`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-522a — fast-path ASCII cho `str.slice` và `str.char_at`; không đổi API/ABI.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 323`; 1 dependency ngoài; tag/release **PAUSED** (`v0.4.0` vẫn Latest).

## 1. Tóm tắt

Hai hàm chuỗi có thêm đường nhanh cho **tiền tố ASCII**:

- `str.slice(s, start, end)`: sau early-return `start >= end`, nếu toàn bộ byte
  `[0, end.min(len))` là ASCII thì chỉ số scalar = chỉ số byte, cắt `&str` một lần rồi
  `to_string()`; có byte `>= 0x80` thì rơi về vòng `chars()` cũ.
- `str.char_at(s, i)`: `i >= s.len()` ⇒ `None` O(1) (tránh cả `i+1` tràn); nếu tiền tố
  `0..=i` toàn ASCII thì trả byte thứ `i` thành `char`; ngược lại `chars().nth(i)`.

Đo thật (2000 vòng, chuỗi 1M `'a'`, binary release): hậu tố `(999990,1000000)`
**1490 → 93 ms (~16×)**; tiền tố `(0,10)` 68 → 66 ms; chuỗi Việt hậu tố 746 → 772 ms
(**+3,5%**); worst (ASCII dài + `đ` ở cuối) 1493 → 1562 ms (**+4,6%**, trong ngưỡng ≤10%).
Debug: hậu tố **19,0 → 1,82 s (~10,6×)**; worst debug +28% (chỉ ảnh hưởng binary debug).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `29f14ba0` (fmt, clippy, R1..R10, docs, L0, smoke 126/126) |
| `gate --fast` trên `psvn` | **PASS** tại `29f14ba0`; `git pull --ff-only` sạch; smoke 126/126, 0 fail |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 68,0 s |
| `test/std` / `stdlib_it` | **79 ca**; `stdlib_it` **345 passed**; `str_slice` thêm 11 ca ASCII/hỗn hợp |
| Unit test `char_at` | thêm ca tiền tố ASCII rồi Unicode (`"abcđ"`, `"đabc"`, `"a😀b"`) |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-STD 323; R1/R8 giữ |

## 3. Việc đã xong

- `dispatch/str.rs::StrSlice`: fast-path sau early-return; `end_b = end.min(s.len())`;
  `s.as_bytes().get(..end_b).is_some_and(|b| b.is_ascii())`; `start_b = start.min(s.len())`;
  trả `s.get(start_b..end_b).unwrap_or("").to_string()`; ngược lại giữ vòng `chars()` + capacity.
- `str/scan.rs::char_at`: guard `i >= s.len()` trước khi `+1`; kiểm prefix `0..=i` ASCII rồi
  `char::from(byte)`; fallback `chars().nth(i)`.
- Test `test/std/str_slice.vis`: ASCII `(0,3)/(3,6)/(0,MAX)/(20,30)/(MAX,MAX)/(2,2)`,
  hỗn hợp `"abcđx"` `(0,3)/(0,4)/(3,4)`, `"đ😀x"` `(0,2)/(2,3)`; 14 ca cũ giữ nguyên stdout.
- Review cặp đôi `VD-511`: **Iceman** + **Muse Ember 1.1** (lần này chạy được qua
  `opencode/muse-ember-1.1-free`; `opencode-go/muse-ember-1.1-free` vẫn rate-limit) đều
  kết luận SỬA rồi GIỮ, yêu cầu đúng ba guard đã áp.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Không đóng/mở nợ nào; đây là tối ưu nội bộ hai hàm chuỗi.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=323; 1 dependency ngoài.
- `gate --fast` + `vis-diff 100000 lech=0`; cổng `ps` + `psvn`; commit `[ST-00]` tách khỏi
  `[ST-522a]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo gợi ý: đo tiếp các điểm nóng chuỗi còn lại (`str.find`/`split` trên ASCII dài) hoặc
  quay lại nợ hẹp #245/#248/#249/#250.
