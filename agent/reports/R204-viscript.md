<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R204: Sóng 0.14-1 — Bộ kiểu thời gian hạng nhất + múi giờ IANA/DST + TOML local date-time (`v0.14.0`)

- **Round:** R204 (nối R203)
- **Mốc mã:** `ST-1393` (code/test kiểu thời gian hạng nhất + 63 hàm `std/time` + DST + tzdb fallback + TOML local), `ST-1394` (tài liệu 5 ngữ + bump `0.14.0` + cache key), `ST-1395` (phát hành `v0.14.0`).
- **Ngày:** 2026-12-19
- **Trạng thái:** code + tài liệu `v0.14.0` hoàn tất; đang chạy cổng đầy đủ/soak/3-OS rồi tag/push/Release/deploy (bổ sung bằng chứng sau khi hoàn tất). Bản **bổ sung** (`VD-1010`/`VD-1011`), không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.14.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.13.0`. Bất biến: `API-STD = 565/34` (`565 = 248 Result + 64 Option + 253 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, catalog `MsgId` 631, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới.

## 1. Bối cảnh & phạm vi

Theo `VD-1010`, ưu tiên P0 của `v0.14.0` là **đủ cả bộ kiểu thời gian hạng nhất + múi giờ/DST** rồi phát hành, sau đó lập kế hoạch các bản tiếp theo tới mốc dừng 10:00 JST thứ Hai 2026-12-21. `VD-1011` chốt phát hành `v0.14.0` là bản bổ sung tập trung đúng phạm vi này (các hạng mục hardening/đồng thời/HTTP/plugin runtime rộng hơn trong `KE-HOACH-0.14.0.md` không nằm trong bản này, ghi rõ non-goal).

## 2. Kết quả tính năng (`ST-1393`)

- **7 kiểu thời gian hạng nhất** (`Value::Time(Rc<TimeValue>)`, `Value` vẫn 32B): `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`; mili-giây, lịch proleptic Gregorian năm `0000..=9999`, offset cố định `±23:59`; `==`/`!=`, `cmp`/`hash`, `show`/`str` canonical, worker `SendValue::Time`, gán sai kiểu `VS0412`.
- **`std/time` thêm 63 hàm** (22 → 85) + method sugar `time_method_alias` khớp tyck ≡ runtime; nhóm `Instant` 6, `DateTime` 10, `TimeZone`/zone 6, `ZonedDateTime` 13, `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11.
- **DST gap/fold tường minh**: `zoned_from_plain(pdt, zone, policy)` / `pdt.in_zone(zone, policy)` với `reject|earlier|later|compatible`; gap `earlier` sớm nhất, `later`/`compatible` muộn nhất; fold `earlier`/`compatible` sớm nhất, `later` muộn nhất; `reject` ⇒ `Err`; `zoned_start_of_day` dùng `compatible`.
- **Provider tzdb IANA**: ưu tiên `/usr/share/zoneinfo`, override `VIS_TZDIR` rồi `TZDIR` (tuyệt đối), TZif v1–v4; fallback nhúng **33 múi giờ phổ biến** cho target native khi provider hệ thống lỗi/thiếu; WASM không nhúng bảng tzdb (giữ ngân sách gzip ≤ 2 MiB), dùng UTC/offset cố định/`VIS_TZDIR`.
- **TOML local date/time/local date-time**: `std/toml` decode/encode local date-time (dấu cách ⇒ `T`), local date, local time dạng chuỗi canonical trong `Json.Str`, giữ tới 9 chữ số phân số; encode hợp lệ không quote.
- **API-STD**: 565 hàm/34 module (`248 Result + 64 Option + 253 không kênh`), `API-STD.txt` regenerate; reference 5 ngữ `std/time` 85 hàm; cache key `0.14.0+v014-2026-12-19-0.14-time-types-tz-dst-toml` ghim `60e2ec5e…`.

## 3. Bằng chứng cổng

- **Đã chạy trước cổng đầy đủ**: `vis-core timeval` 4/4, `tzif` 10/10, `toml` 15/15; `vis-runtime stdid_tests` 6/6; CLI `st1393_time_types` 3/3 (parity interp≡VM, DST gap/fold + TOML local, chặn kiểu); `host_parity` 15/15 (191 hàm host, gồm `SRC_TIME_TYPES`); `vis-conformance lib_api_it` 455 pass; clippy libs `-D warnings` PASS; `vis-state-check`/`vis-docs-check`/`web-sync-check`/`report-check` PASS.
- **Cổng phát hành đầy đủ**: sẽ điền kết quả `gate --fast`, `vis-diff 100k`, `cargo test --workspace`, clippy all-targets, `vis-targets`/`--wasm`, `vis-web-build --apply`, browser QA, soak 10 vòng, 3-OS native full, build asset 4 host + VSIX, ký Ed25519 14 asset, tag/push/Release/E2E/deploy web sau khi chạy xong.

## 4. Non-goal & giới hạn trung thực

Không phải toàn bộ Temporal: chỉ 7 kiểu trên, mili-giây (không nano), năm `0000..=9999`, chỉ lịch Gregorian, chưa có format tuỳ biến/calendar khác; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu `-00:00`; parser TZif subset (footer POSIX TZ cơ bản); bảng nhúng 33 múi giờ native-only, tên IANA khác cần tzdb hệ thống/`VIS_TZDIR`, WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ. Các hạng mục hardening/đồng thời/HTTP/plugin runtime trong `KE-HOACH-0.14.0.md` rộng hơn chưa làm trong bản này; **chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất đóng băng dài hạn; chỉ tag `v0.14.0`, không `1.0.0`.

## 5. Tệp thay đổi chính

- Mã/test: `crates/vis-core/src/{timeval.rs,tzdata_nhung.rs,tzif.rs,rfc3339.rs,toml/{parse,encode}.rs,value/{mod,send,show_eq}.rs}`, `crates/vis-hir/src/stdlib/{registry.rs,ty.rs,api.rs}`, `crates/vis-types/src/tyck/**`, `crates/vis-runtime/src/stdlib/{dispatch/time_types.rs,dispatch/mod.rs,stdlib.rs,stdid_tests.rs}`, `crates/vis-interp/src/host.rs`, `crates/vis-vm/src/vm/host.rs`, `crates/vis-runtime/src/{builtin/method.rs,worker/proto.rs}`, `crates/vis-lsp/src/protocol/phuong_loi.rs`, `crates/vis-loader/src/cache.rs`, `crates/vis-cli/tests/stdlib_it/st1393_time_types.rs`, `crates/vis-conformance/tests/**`, `agent/API-STD.txt`, bump `Cargo.toml`/`Cargo.lock`/`vis-host-wasm`/`editors/vscode/package.json`/`web/server/vis.toml`.
- Tài liệu/sổ: `CHANGELOG.md`, `docs/vi/nang-cap-0.13-len-0.14.md`, `docs/COMPATIBILITY.md`, `docs/SPEC.md`, `README*.md`, `docs/README.md`, `docs/{en,ja,zh,ko}/README.md`, `docs/{vi,en,ja,zh,ko}/stdlib-overview.md`, `docs/vi/thu-vien-chuan.md`, `docs/vi/xu-ly-thoi-gian.md`, docs hướng dẫn/guide 5 ngữ, `web/server/static/**` index/reference 5 ngữ, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md`, `AGENTS.md`, `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/QUEUE.md`, `agent/DECISIONS.md`/`DECISIONS-INDEX.md`, `agent/reports/R204-viscript.{md,json}`, `agent/JOURNAL/2026-12-19-v0.14.0-release.md`.

## 6. Việc tiếp theo

1. Hoàn tất phát hành `v0.14.0` (cổng đầy đủ, soak, 3-OS, asset ký, tag annotated `v0.14.0`, push thường, GitHub Release `Latest`, E2E live, deploy web + live check, cập nhật `VD-1012`).
2. Lập kế hoạch `v0.15.0`/các bản tiếp theo và tiếp tục công việc tới mốc dừng **10:00 JST thứ Hai 2026-12-21**, tổng kết trung thực phần làm được/chưa làm.
