<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-037 — Mô hình thời gian, múi giờ, DST và TOML date-time

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **Bốn nhóm kiểu**: `Instant` (đơn điệu, chỉ đo elapsed, không serialize lịch); `Timestamp`/`UtcTime` (wall-clock UTC); `PlainDate`/`PlainTime`/`PlainDateTime` (lịch dân sự không TZ); `ZonedDateTime` (gắn IANA TZ + offset). `duration` giữ nghĩa khoảng thời gian.
2. **Chính sách DST**: khi chuyển local→UTC trong gap/fold phải khai báo rõ một chính sách (`reject`/`earlier`/`later`/`compatible`), mặc định `compatible` cho parse người dùng, `reject` cho dữ liệu chuẩn tắc nếu ADR con yêu cầu.
3. **Nguồn tzdb**: core UTC + fixed offset + lịch proleptic Gregorian thuần Rust; IANA tzdb dùng **provider rõ ràng**: native OS khi có, snapshot tzdb ghim phiên bản/tùy chọn build cho WASI/tất định. Không phụ thuộc ngầm vào dữ liệu hệ thống.
4. **`std/time`**: `now`/`monotonic`/`format`/`parse` RFC3339+ISO-8601/`add`/`sub`/`compare`/`weekday`/`start_of`/timezone conversion/`sleep` async-aware. `std/toml` hỗ trợ offset/local date-time/date/time đúng TOML; JSON/log có chính sách format rõ.
5. **Tương tác**: `datetime` so sánh/format tất định; không dùng epoch `int` ms làm API công khai mới thay cho kiểu; giữ breaking có kiểm soát.

## Hệ quả & kiểm chứng

- Test lịch nhuận, năm 0000..9999, DST gap/fold, timezone UTC/IANA/offset, parse/format round-trip, TOML, WASI/host thiếu, parity interp/VM.
- Dependency mới cho tzdb/Unicode chỉ được thêm qua `ADR-039`.
