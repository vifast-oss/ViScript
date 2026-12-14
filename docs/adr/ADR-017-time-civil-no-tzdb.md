<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-017 — Thời gian dân dụng không tzdb: `time.weekday`, `time.add_days`, `time.parts`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — Agent 0 duyệt **PA-A** qua **`VD-765`** (2026-12-13); đã triển khai, `API-STD` sinh lại kèm `VD-765` |
| **Căn cứ** | `VD-764` §Pha B (B4: "thời gian dân dụng không tzdb"; **không** thêm kiểu `datetime`); `ADR-008`/`VD-462` (dải UTC `0000..=9999`) |
| **Phạm vi** | **Additive**: `API-STD` `401 → 404`; module giữ **27**; **0** dep; **0** `unsafe`; **0** đổi `VBC1`/`Value`/`API-CODES`; thêm **1** biến thể `Ty` (`ResultMapStrIntErr`) |

---

## 1. Vấn đề

`std.time` hiện có `now_ms`, `format_utc`, `parse_utc`, `from_utc`, `format(ms, fmt)` — đủ để in/đọc
chuỗi, **không** đủ để hỏi "ngày này là thứ mấy?", "cộng 30 ngày", "tách năm/tháng/ngày/giờ". Người
dùng phải tự viết lịch (dễ sai năm nhuận, mốc âm trước 1970) hoặc gọi tiến trình ngoài.

Không làm tzdb/`datetime`: múi giờ IANA cần dữ liệu ngoài, cần ADR riêng; `time.parts` trả **UTC**.

## 2. Hợp đồng đề xuất

| `StdId` | Tên & chữ ký | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `TimeWeekday` | `time.weekday(int) -> int` | Thứ trong tuần **UTC**, `0 = Thứ Hai … 6 = Chủ Nhật` (ISO-8601). Tính `(days + 3).rem_euclid(7)` với `days = ms.div_euclid(86_400_000)` (1970-01-01 là Thứ Năm ⇒ 3). Nhận **mọi** `i64`; không lỗi. |
| `TimeAddDays` | `time.add_days(int, int) -> Result[int, Error]` | `ms + n * 86_400_000`, kiểm tràn bằng `checked_mul`/`checked_add`; kết quả phải nằm trong dải UTC của `ADR-008` (`-62_167_219_200_000 ..= 253_402_300_799_999`, tức năm `0000..=9999`); ngoài dải/tràn ⇒ `Err(Error)` **dữ liệu**. `n` âm hợp lệ. |
| `TimeParts` | `time.parts(int) -> Result[map[str, int], Error]` | Tách UTC thành map **đúng 8 khoá cố định**: `year`, `month` (1–12), `day` (1–31), `hour` (0–23), `minute` (0–59), `second` (0–59), `millisecond` (0–999), `weekday` (0–6, cùng quy ước `time.weekday`). Ngoài dải UTC ⇒ `Err`. |

**Vì sao `map[str, int]`**: đúng bản chất "các thành phần", không cần kiểu `datetime`, không cần
`RecId` mới; người dùng đọc bằng `p["year"]` hoặc `json`-style không cần. **Khoá là hợp đồng
đóng băng** — thêm khoá mới sau này là additive nhưng phải qua ADR.

## 3. Thay đổi `Ty` (1 biến thể)

`Ty` hiện có `ResultMapStrErr` (`map[str, str]`) nhưng **không** có `Result[map[str, int], Error]`.
Đề xuất thêm biến thể `ResultMapStrIntErr` (đúng mẫu `ResultMapStrErr`):

- `crates/vis-hir/src/stdlib/ty.rs`: enum + `sang_type` (`Type::Result(Map(Str, Int), Error)`) + `ten_bien`.
- `crates/vis-hir/src/stdlib/registry.rs`: dùng cho `time.parts`.
- Không đổi `Type`/`Value`; chỉ là biến thể chữ ký tĩnh.

## 4. Ảnh hưởng API freeze

- `agent/API-STD.txt`: +3 dòng (`401 → 404`); `MODULES` giữ 27.
- `stdid_tests.rs`/`stdlib_ty.rs` cập nhật; `API-CODES` **không đổi** (lỗi là `Error` dữ liệu).
- Sinh lại `API-STD.txt` vẫn **chỉ Agent 0** (`VD-129`).

## 5. Kế hoạch test (đỏ-trước)

1. **Mốc gốc**: `time.weekday(0) == 3` (Thứ Năm); `time.weekday(-1) == 2` (1969-12-31, Thứ Tư).
2. **Năm nhuận**: `time.parts(time.from_utc(2024,2,29,0,0,0,0))` → `day=29`, `month=2`; `2023-02-29` ⇒ `Err`.
3. **Biên**: `parts(MIN_UTC_MS)` = `0000-01-01T00:00:00.000Z`; `parts(MAX_UTC_MS)` = `9999-12-31T23:59:59.999Z`; `parts(MIN-1)`/`parts(MAX+1)` ⇒ `Err`.
4. **Cộng ngày**: `add_days(0, 0) == 0`; `add_days(0, 1) == 86_400_000`; `add_days(0, -1) == -86_400_000`; `add_days(MAX, 1) ⇒ Err`; `add_days(i64::MAX, i64::MAX) ⇒ Err` (tràn).
5. **Khoá map**: đúng tập 8 khoá, không thừa/thiếu; `weekday` khớp `time.weekday(ms)`.
6. **Parity interp ≡ VM**: chương trình in toàn bộ kết quả trên; cùng stdout hai engine.
7. **Docs**: `docs/xu-ly-thoi-gian.md` mục mới + `docs/thu-vien-chuan.md`; ví dụ `web/server/static/content/examples/thoi-gian.vis`.

## 6. Phương án và khuyến nghị

- **PA-A (khuyến nghị)**: đúng hợp đồng §2, thêm 1 biến thể `Ty`; ước lượng **1 ngày**; rủi ro thấp
  (toán thuần, tái dùng `civil_from_days` ở `crates/vis-runtime/src/stdlib/dispatch/time_json.rs:27`).
- **PA-B**: `time.parts` trả `Result[Json, Error]` (không thêm `Ty`) — nhanh hơn nhưng buộc người
  dùng qua `json.get_path_int`, sai bản chất và dễ nhầm với JSON.
- **PA-C**: chỉ `weekday` + `add_days` (`401 → 403`), hoãn `parts`. Rẻ nhưng thiếu thành phần.

**Đề xuất**: **PA-A** cho `v0.5.0`.

## 7. Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Quy ước thứ (Mon=0 vs Sun=0) gây hiểu nhầm | ghi rõ trong chữ ký/tài liệu + test mốc gốc; không đổi sau khi phát hành |
| `add_days` tràn `i64` | `checked_mul`/`checked_add` + dải UTC; test biên |
| `civil_from_days` là hàm private | nâng `pub(super)`/dùng lại, **không** chép thuật toán |
| Khoá map trôi | test đúng tập 8 khoá; thêm khoá phải qua ADR |

## 8. Việc Agent 2 làm ngay sau khi A0 duyệt

1. `[ST-725a]` `Ty::ResultMapStrIntErr` + registry + dispatch `time_json.rs` + `stdid_tests` + 7 ca.
2. `[ST-725b]` docs (`xu-ly-thoi-gian`, `thu-vien-chuan`) + `web/server/static/content/examples/thoi-gian.vis` + `doc-examples`.
3. `[ST-00]` API-STD regen (A0), QUEUE/R151, `gate --fast` + `vis-diff lech=0`.
