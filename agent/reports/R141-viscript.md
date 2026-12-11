<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R141 — Báo cáo ViScript (Sóng ST-528: 5 hàm thư viện chuẩn)

- **Round:** R141
- **HEAD:** `529ed61e` (tip ST-528a; sóng mở ở `c61a5805`)
- **Ngày:** 2026-12-12
- **Phạm vi:** thêm `math.atan`, `math.cbrt`, `math.tanh`, `json.encode_lines`,
  `str.is_alphabetic`; API-STD `326 → 331`, vẫn 26 module.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

Năm hàm được chọn từ cặp review `VD-511` (Iceman + Muse), đều là khoảng trống thật:

- `math.atan(float) -> float`: bù `asin`/`acos`/`atan2`; `f64::atan`.
- `math.cbrt(float) -> float`: căn bậc ba đúng cho số âm (`cbrt(-8) = -2`).
- `math.tanh(float) -> float`: hoàn thiện hyperbolic/sigmoid; `±inf ⇒ ±1`.
- `json.encode_lines(list[Json]) -> Result[str, Error]`: chiều ghi NDJSON đối xứng
  `decode_lines`; compact từng dòng, nối `\n`, không newline cuối; `[] ⇒ Ok("")`;
  lỗi một phần tử ⇒ `Err` toàn bộ nêu chỉ số.
- `str.is_alphabetic(str) -> bool`: Unicode `char::is_alphabetic`; `"Nguyễn" ⇒ true`,
  `"abc123"/" " ⇒ false`, `"" ⇒ false` (cùng họ vị từ ASCII).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `529ed61e`; smoke 126/126, 0 fail |
| `psvn` | **hoãn** theo `VD-618` (chỉ chạy ở Pha Phát hành) |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 67,7 s |
| `stdlib_it` | **350 passed** (thêm `math_atan_cbrt_tanh`, `unicode_alphabetic_tieng_viet`, `json_encode_lines_ndjson`) |
| API freeze | `api_std_khop_code` PASS với **331** hàm |
| `stdlib_ty` / `stdid_tests` | **62 passed** / **1 passed** ở mốc 331 |
| `vis-docs-check` | **OK** (215 liên kết / 58 tệp) |

## 3. Việc đã xong

- Registry: 5 hàng **cuối bảng** (giữ nguyên `index()` cũ); `JsonEncodeLines` dùng
  `Ty::List(&Ty::Json)`, không thêm biến thể `Ty`.
- Route `stdlib.rs`: math/json/str; dispatch `math.rs`, `time_json.rs`, `str.rs`;
  `str/scan.rs` thêm `Nhom::UnicodeAlphabetic`.
- Sugar `s.is_alphabetic()` tự có qua `FUNCS`; METHODS giữ 57.
- Test: unit `json.encode_lines` all-or-nothing (NaN ⇒ `Err` chỉ số 1); parity interp≡VM
  cho cả 3 nhóm; `test/std` giữ 80 ca.
- Docs/web/API/CHANGELOG/README/CHEAT/COMPAT đã lên **331**; SPEC §8.3 thêm tên hàm.

## 4. Sổ nợ

- **251 = 8 mở / 238 đóng / 0 VS3 / 4 không làm / 1 điều hướng** — không mở nợ mới.
- Còn mở: **#225**, **#234**, **#235**, **#237**, **#245**, **#249**, **#250**, **#251**.
- Ưu tiên kế tiếp: **#225/#235** (khoá dispatch `(trait, type, method)`) và
  **#251/#237** (contextual typing / xét-hết tại instantiation).

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=331/26; 1 dependency ngoài.
- Quyết định `VD-622`; cặp review `VD-511` (Iceman + Muse) chốt 5 hàm.
- `gate --fast` + `vis-diff 100000 lech=0`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`);
  commit `[ST-00]` tách khỏi `[ST-528a]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo: sóng nợ P1 **#225/#235** (dyn dispatch thiếu chiều trait) hoặc
  **#251/#237** (lambda/contextual typing); sau đó cân nhắc thêm hàm
  `math.sinh/cosh` nếu cần trọn họ hyperbolic.
- Câu hỏi mã lỗi đa ngữ: giữ kết luận tại `docs/chan-doan-da-ngu.md` — chưa mở `VIS_LANG`
  nửa vời; dùng `vis explain --lang vi|en|ja` cho 57 mã.
