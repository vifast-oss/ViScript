<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R140 — Báo cáo ViScript (Sóng ST-525 + ST-526a + ST-527a)

- **Round:** R140
- **HEAD:** `aa57d7b8` (tip ST-527a)
- **Ngày:** 2026-12-12
- **Phạm vi:** ba sóng nhỏ — thêm 3 hàm std, vá `?.` trên `Unknown`, dọn biểu diễn `Value::Dyn` chết.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 326`/26 module; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

- **ST-525a** (`8b5dff32`): thêm `math.signum`, `math.is_finite`, `bytes.from_hex`;
  API-STD `323 → 326`, vẫn 26 module. `signum` giữ `±0.0` (khác `f64::signum`),
  `from_hex` dùng chung parser với `crypto.hex_decode`, lỗi nêu **vị trí byte 0-based**.
- **ST-526a** (`65465cc1`): `?.` trên base `Unknown` trả `Opt[Unknown]` thay vì
  `VS0412`/`VS0403` oan; đóng phần `?.` của **#248**, phần leak Bin tách thành **#251**.
- **ST-527a** (`aa57d7b8`): xoá hẳn `Value::Dyn`/`VisDyn` (0 điểm tạo ngoài `cfg(test)`),
  8 nhánh đọc chết; thay 2 `gc_test` bằng chu trình `Value::Record` + ca chia sẻ Record/chan.
  **#241 đóng**; `Value` vẫn 32 B, ABI/cache không đổi.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `aa57d7b8`; smoke 126/126, 0 fail |
| `psvn` | **hoãn** theo `VD-618` (chỉ chạy ở Pha Phát hành; lát này không sửa mã đặc thù Windows) |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, lần cuối 68,6 s (đã chạy sau từng lát ST-525a/526a/527a) |
| `lang_it` | **609 passed** |
| `stdlib_it` | **347 passed** |
| `vis-core` lib | **102 passed** (gồm `size_of::<Value>() == 32`, gc_test Record mới) |
| `vis-runtime` lib | **363 passed** |
| `dyn_v20` | **30 passed** |
| API freeze | `api_std_khop_code` PASS với 326 hàm; `vis-docs-check` OK |

## 3. Việc đã xong

### ST-525a — thêm hàm thư viện
- `math.signum(float) -> float`: `NaN ⇒ NaN`, `±inf ⇒ ±1`, `x>0 ⇒ 1`, `x<0 ⇒ -1`,
  `±0.0` **trả lại chính `x`** (giữ dấu), không dùng trần `f64::signum`.
- `math.is_finite(float) -> bool`: bù `is_inf`/`is_nan`.
- `bytes.from_hex(str) -> Result[bytes, Error]`: nghịch đảo `bytes.hex`, nhận hoa/thường,
  độ dài chẵn, rỗng ⇒ bytes rỗng; lẻ/ký tự lạ ⇒ `Err` nêu vị trí byte.
- Tách `crypto::hex_parse` dùng chung; `test/std/bytes_from_hex.{vis,out}` (80 ca);
  docs/SPEC/CHEAT/COMPAT/README/CHANGELOG/thu-vien-chuan/web cập nhật 326.

### ST-526a — `Unknown` ≠ `{error}` ở `?.`
- `tyck/tuy_chon.rs`: base `Unknown` trả `Opt[Unknown]`; args vẫn được kiểm.
- `tyck/truong.rs`: guard `?.` tha `Unknown`, arm trả `Opt[Unknown]` khi optional.
- Test `unkoptsome`/`unkoptfield` xanh, `unkoptconcrete` vẫn `VS0412`.
- **Ghi sổ trung thực**: thử lan `Unknown` qua `toan_tu.rs` + bỏ cứu `kieu_nut(Bin)` làm đỏ
  4 ca `filter`/VD-205 (`(a) => a + 1` hết bị chối tĩnh) nên **đã revert**; phần leak Bin
  chuyển **#251** (cần contextual typing cho lambda/đối số generic).

### ST-527a — dọn `Value::Dyn` chết
- Xoá variant `Dyn(Rc<VisDyn>)` + struct `VisDyn`; xoá nhánh đọc ở show/eq, GC,
  VM dispatch, interp route, runtime method, worker proto, plugin-host.
- Thay `cycle_qua_dyn_duoc_thu` bằng `cycle_qua_record_duoc_thu`;
  `soundness_dyn_...` bằng `soundness_record_...` (Record giữ chan).
- Không bump `PHIEN_BAN`: bytecode không chứa `Value`, 0 điểm tạo.

## 4. Sổ nợ

- **251 = 8 mở / 238 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Đóng #241; #248 đóng phần `?.`; mở **#251** (leak Bin + contextual typing).
- Còn mở: **#225**, **#234**, **#235**, **#237**, **#245**, **#249**, **#250**, **#251**.
- Ưu tiên kế tiếp: #225/#235 (khoá dispatch `(trait, type, method)`) và #251/#237
  (contextual typing / xét-hết tại instantiation).

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=326/26; 1 dependency ngoài.
- Review cặp đôi `VD-511` cho ST-525 (Iceman + Muse) và ST-527 (Iceman + Muse);
  ST-526 có Iceman + Muse recon. Quyết định: `VD-619`, `VD-620`, `VD-621`.
- `gate --fast` + `vis-diff 100000 lech=0`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`);
  commit `[ST-00]` tách khỏi `[ST-###]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- **ST-528** (đã chốt từ cặp Iceman/Muse): thêm `math.atan`, `math.cbrt`, `math.tanh`,
  `json.encode_lines`, `str.is_alphabetic`; API-STD `326 → 331`.
- **Câu hỏi mã lỗi đa ngữ**: `docs/chan-doan-da-ngu.md` (`d3f80bd9`) đã chốt hướng —
  chưa mở `VIS_LANG` nửa vời; cần 3 pha cấu trúc hoá 6–10 ngày; hiện dùng
  `vis explain --lang vi|en|ja` cho 57 mã.
