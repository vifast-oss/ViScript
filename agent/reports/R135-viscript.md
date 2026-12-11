<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R135 — Báo cáo ViScript (Sóng ST-520: tối ưu `str.slice` một lượt)

- **Round:** R135
- **HEAD:** `615bdc37` (tip sóng ST-520, mở ở `617c7771`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-520a — tối ưu `std.str.slice` cho chỉ số không âm; không đổi API/ABI.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 322`; tag/release **PAUSED** (`v0.4.0` vẫn Latest).

## 1. Tóm tắt

`str.slice` (thêm ở ST-518a) bản đầu đếm `s.chars().count()` rồi `skip/take`, tức **hai lượt**
cho mọi chỉ số không âm. Sóng này thay bằng **một lượt `chars()` tới `end`** khi `start` và
`end` đều không âm; nhánh âm/hỗn hợp vẫn `count()` + `chuan_hoa_chi_so` để giữ đúng ngữ
nghĩa. Không đổi chữ ký, API, bytecode hay `Value`.

A/B debug (2000 lần, chuỗi 1M `'a'`):

- tiền tố `(0,10)`: **137–141 ms → 71–72 ms** (~2×);
- hậu tố `(999990,1000000)`: **23,1–23,4 s → 19,2 s** (~18%).

SubQ đo độc lập (100 lần): tiền tố 0,04 ms → ~0,00 ms; hậu tố 10,86 → 6,18 ms (~43%).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `615bdc37` trên cây sạch (fmt, clippy, R1..R10, docs, L0, smoke 126/126) |
| `gate --fast` trên `psvn` | **PASS** tại `615bdc37`; `git pull --ff-only` sạch; smoke 126/126, 0 fail |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 130,3 s (trên cây có bản vá) |
| `test/std` / `stdlib_it` | **78 ca**; `stdlib_it` **345 passed**; fixture `str_slice` thêm 5 ca biên |
| Ma trận ngữ nghĩa | 225 cặp `(-7..=7)²` trên `"a😀bếc"` khớp **byte-for-byte** kỳ vọng Python; SubQ độc lập 203.528 ca khớp baseline |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-STD 322; R1/R8 giữ |

## 3. Việc đã xong

- `dispatch/str.rs::StrSlice`: lấy `raw_start/raw_end`; nếu cả hai không âm dùng trực tiếp,
  ngược lại `count()` + `chuan_hoa_chi_so`; `start >= end` ⇒ `""`; vòng `chars().enumerate()`
  dừng ở `end`, chỉ `push` từ `start`; capacity `min(s.len()-start, end-start)`.
- Đã loại bằng đo thực tế: `char_indices` + `enumerate` (hậu tố 32–36 s) và `skip/take`
  không `count` (hậu tố ~24 s); chọn `chars().enumerate()` + `push` (hậu tố ~19,2 s).
- Test `test/std/str_slice.vis` thêm `(0,i64::MAX)`, `(2,i64::MAX)`,
  `(i64::MAX,i64::MAX)`, `(2,2)`, Unicode `(3,99)`; `.out` cập nhật.
- Review cặp đôi `VD-511`: Iceman (`opencode-go/iceman-contributor-free`) kết luận GIỮ;
  Muse Ember 1.1 bị rate-limit, thay bằng SubQ Savant 1.4 Free cùng prompt — cũng GIỮ.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Không đóng/mở nợ nào; đây là tối ưu nội bộ hàm mới của ST-518a.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD 322; 1 dependency ngoài.
- Review cặp đôi: Iceman GIỮ; Muse rate-limit, SubQ thay vai GIỮ (203.528 ca khớp).
  Phiên chính đo A/B và chọn phương án nhanh nhất; khác Iceman ở `char_indices` có lý do đo.
- Cổng: `gate --fast` `ps` + `psvn`; `vis-diff` 100000 `lech=0`; commit `[ST-00]` tách
  khỏi `[ST-520a]`.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo: nếu còn thời gian, có thể thêm fast-path ASCII bằng `is_ascii()` (SubQ gợi ý,
  cần đo vì tốn một lượt quét) hoặc quay lại nợ hẹp #245/#248/#249/#250.
