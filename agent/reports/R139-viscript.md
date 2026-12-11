<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R139 — Báo cáo ViScript (Sóng ST-524: vá #239/#240 literal `int` cho `float`/`float?`)

- **Round:** R139
- **HEAD:** `09d84f78` (tip sóng ST-524, mở ở `a10cd9e7`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-524a — đóng #239 (`let x: float = -1`) và #240 (`let x: float? = 1`).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 323`/26 module; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

Hai nợ hẹp của type checker/lowering được đóng, **không đổi API**:

- **#239**: `is_int_lit` nhận `HExpr::Un { Neg, Lit(Int) }` (đệ quy chỉ qua `Neg`) ⇒ `-1`/`--1`
  được nới như literal `int` trần; `lower` truyền `expect` xuống con của `Neg` nên hạ thành
  `Float` thật (không lưu `Int` trá hình).
- **#240**: `coerce_e_g` nhận literal `int` khi đích là `Opt(Float)` **đúng một lớp**;
  `lower/expr/chuoi.rs` phát `Float` khi `expect` là `Float` hoặc `Opt(Float)`; auto-lift
  `T → T?` sẵn có bọc `Some(Float)` ở `let`/gán/return. `float?? = 1`, biến `int`,
  `int? → float?` vẫn chối `VS0412`.
- **SO-NO**: #239/#240 `mở → đóng`; **250 = 9 mở / 236 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `09d84f78` |
| `psvn` | **hoãn** theo `VD-618` (chỉ chạy ở Pha Phát hành; lát này không sửa mã đặc thù Windows) |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 67,9 s |
| `lang_it` | **609 passed** (thêm `intfloat_neg_literal`; lật `intfloat-plain-opt` sang pass) |
| Runtime | `json.encode(float=-1)` = `Ok(-1.0)`; `float?=1` = `Ok(1.0)`; `float?=-1` = `Ok(-1.0)`; `[1.0,-1]` = `Ok([1.0,-1.0])` — cả interp và VM |
| Ca chối giữ | biến `int` → `float`, `int? → float?`, `float?? = 1` đều `VS0412` |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-STD 323; R1/R8 giữ |

## 3. Việc đã xong

- `tyck/vd238.rs::is_int_lit`: nhận `Un { op: Neg, expr }` đệ quy trên literal `int`.
- `tyck/hop.rs::coerce_e_g`: nhánh literal `int` → `Opt(Float)` một lớp (sau nhánh trực tiếp
  `Int → Float`); không nới `Opt(Opt(Float))`.
- `lower/expr/chuoi.rs`: `muon_float` nhận `Float` hoặc `Opt(Float)` một lớp.
- `lower/expr.rs` nhánh `UnOp`: truyền `expect` xuống con của `Neg` để `-1`/`--1` thành
  `Un(Neg, Float)`; giữ nguyên gập `-9223372036854775808`.
- Test `lang_it/vd266_intlit.rs`: lật `intfloat-plain-opt` sang `chay_sach`; thêm negative
  literal qua `let`/`--1`/return/đối số/container; giữ ba ca chối.
- `docs/SPEC.md` §4.4 mô tả ngoại lệ literal âm + `float?` một lớp; `agent/SO-NO.md` đóng
  #239/#240 và cập nhật §8/§9.

## 4. Sổ nợ

- **250 = 9 mở / 236 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Đóng **#239/#240** (literal `int` cho `float`/`float?`).
- Còn mở: #225, #234, #235, #237, #241, #245, #248, #249, #250.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=323; 1 dependency ngoài.
- Review cặp đôi `VD-511`: Iceman + Muse Ember 1.1 (`opencode/muse-ember-1.1-free`) đều
  **SỬA có điều kiện**, cảnh báo Int trá hình nếu chỉ vá tyck; lowering đã vá đồng bộ.
- `gate --fast` + `vis-diff 100000 lech=0` trên `ps`; `psvn`/3-OS hoãn tới Pha Phát hành
  (`VD-618`); commit `[ST-00]` tách khỏi `[ST-524a]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo: còn 9 nợ hẹp; ứng viên rẻ tiếp theo là **#245** (phần sót #242 ngoài lõi) hoặc
  #241 (dọn `Value::Dyn` chết, ưu tiên thấp). Các nợ `dyn`/`Unknown` (#225/#248/#249/#250)
  cần thiết kế cẩn thận hơn.
