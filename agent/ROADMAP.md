> **Cập nhật cũ (2026-12-19, `VD-1000..1014`)**: `v0.14.0` ĐÃ PHÁT HÀNH (chi tiết lịch sử: `reports/R201..`); xem các mục dưới.

> **Cập nhật**: 2026-12-26 (`VD-1056`/`VD-1110`/`VD-1111`). **`v0.43.0` ĐÃ PHÁT HÀNH** (2026-12-26, `VD-1056`/`VD-1110`/`VD-1111`, chỉ tag `v0.43.0`, không `1.0.0`; tag object `c3b06cdd…` → `21b9a3ba1`, Release `Latest` 14 asset `SHA256SUMS 1fbdfe40…`, tải lại verify 13/13 + E2E live PASS, web `build-20261226133004`, live check PASS): additive (`API-STD = 665/35`) thêm 2 hàm `bytes.chunks_exact`/`bytes.rchunks` (`ADR-074`); tài liệu 5 ngữ/reference/upgrade guide. **Bản trước `v0.42.0`** (`7ba9c386…` → `d253447fe`, 663/35), `v0.41.0` (`b0f6d3ae…` → `3ad1db854`, 661/35), `v0.40.0` (`0d250043…` → `1c026ff8f`, 657/35) giữ lịch sử, không retag. **Tiếp theo (`VD-1056`)**: chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** thì dừng; các vòng tiếp theo tập trung **kiến trúc & hiệu năng**; không tag `1.0.0` (`VD-1054`). Chi tiết: ACTIVE, STATE, R233, journal 0.43. **Đang phát triển `v0.44.0`** (kiến trúc & hiệu năng, `VD-1112`/`ADR-075`, API giữ `665/35`; `ST-1565..ST-1567`).

## 1. Nguyên tắc & bất biến

- **Bất biến**: `main` (`v0.43.0`) có `API-STD = 665/35` (`665 = 273 Result + 70 Option + 322 không kênh`; `v0.42.0`: 663/35; `v0.41.0`: 661/35; `v0.40.0`: 657/35; `v0.39.0`: 654/35; `v0.38.0`: 648/35; `v0.37.0`: 643/35; `v0.36.0`: 642/35 `642 = 273 Result + 68 Option + 301 không kênh`; `v0.35.0`: 641/35 `641 = 273 Result + 68 Option + 300 không kênh`; `v0.34.0`: 640/35 `640 = 273 Result + 68 Option + 299 không kênh`; `v0.33.0`: 639/35 `639 = 273 Result + 68 Option + 298 không kênh`; `v0.32.0`: 637/35 `637 = 273 Result + 67 Option + 297 không kênh`; `v0.31.0`: 635/35 `635 = 273 Result + 67 Option + 295 không kênh`; `v0.30.0`: 632/35 `632 = 273 Result + 67 Option + 292 không kênh`; `v0.29.0`: 630/35 `630 = 273 Result + 67 Option + 290 không kênh`; `v0.28.0`: 627/35 `627 = 273 Result + 67 Option + 287 không kênh`; `v0.27.0`: 624/35 `624 = 273 Result + 67 Option + 284 không kênh`; `v0.26.0`: 621/35 `621 = 273 Result + 66 Option + 282 không kênh`; `v0.25.0`: 618/35 `618 = 273 Result + 66 Option + 279 không kênh`; `v0.24.0`: 615/35 `615 = 273 Result + 66 Option + 276 không kênh`; `v0.23.0`: 612/35 `612 = 273 Result + 64 Option + 275 không kênh`; `v0.22.0`: 610/35 `610 = 273 Result + 64 Option + 273 không kênh`; `v0.21.0`: 608/35 `608 = 272 Result + 64 Option + 272 không kênh`; `v0.20.0`: 605/35 `605 = 269 Result + 64 Option + 272 không kênh`; `v0.19.0`: 603/35 `603 = 267 Result + 64 Option + 272 không kênh`; `v0.18.0`: 601/35 `601 = 266 Result + 64 Option + 271 không kênh`; `v0.17.0`: 599/35 `599 = 264 Result + 64 Option + 271 không kênh`; `v0.16.0`: 597/35 `597 = 262 Result + 64 Option + 271 không kênh`; `v0.15.0`: 594/35 `594 = 259 Result + 64 Option + 271 không kênh`), `API-CODES = 59`, catalog `MsgId` 631 mẫu 5 ngữ, `VBC1 MAGIC=VBC1` + `VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V3 = 3` (nhận V1/V2/V3), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` theo `ADR-043`), `R8 ≤ 40` (hiện 37/40), R1 cứng 1500 dòng/tệp, **0 tệp >1.000** dòng trong `crates/*/src` (max 999 dòng `crates/vis-loader/src/cache.rs`; `repl.rs` 975 dòng), không `vis migrate`, không tag `1.0.0`.
- **Quy trình**: Agent 0 (Architect, chat-only handoff một tệp) + Agent 2 (Builder); Agent 1 đã nghỉ; `antigravity-planner`/`agy` không phải Agent 0, mặc định `gemini-helium-xhigh` (`VD-1002`), chỉ tham khảo. Commit tiếng Việt có dấu, tách `[ST-###]`/`[ST-00]`; nhánh `plan/<việc>`, merge `--ff-only`, xoá nhánh. Không sửa `agent/archive/**` (`VD-142`); không retag `v0.1.0..v0.14.0` (sau phát hành `v0.14.0`).
- **Phát hành**: Pre-Freeze (`gate --fast`, `vis-diff 100k lech=0`, clippy workspace `-D warnings`, `vis-targets`/`--wasm`, 3-OS native full `ps`/`mps`/`psvn`, web-build/docs/state/report/web-sync, soak 10 vòng, fuzz parser/lex ngắn, browser QA, staging/asset ký Ed25519). **Không tuyên bố soak 24h/fuzz 8h khi chưa thực sự chạy** — hai bộ dài này để dành cho mốc `1.0.0` (không dùng trong chuỗi `0.x`).

## 2. `v0.12.0` — ĐÃ PHÁT HÀNH (`VD-1000`, `VD-1005`)

- Đã hoàn tất `0.12-0..0.12-50` + sóng `0.12-4` (`ST-1361..1368`): kiểu `path`/`PathLike`, website render toàn bộ `docs/` + tìm kiếm 5 ngữ, mở rộng LSP/REPL/CLI, tối ưu hiệu năng có đo, vá TOCTOU fsio; tag annotated `v0.12.0` (`a6e361d5…` → `9079e4735`), push `main`+tag, GitHub Release `Latest` 14 asset ký Ed25519, tải lại verify 13/13 + E2E cài live PASS, deploy web `build-20261219110823` + live check PASS; `API-STD = 461/29`, `VIS_PLUGIN_ABI_V2 = 2`; giữ lịch sử, không retag. Bằng chứng: `reports/R202-viscript.md`, `JOURNAL/2026-12-19-v0.12.0-release.md`.

## 3. `v0.13.0` — ĐÃ PHÁT HÀNH (2026-12-19, `VD-1006`/`VD-1007`/`VD-1008`, chỉ tag `0.13.0`)

- **Đã triển khai (`ST-1369..ST-1391`)**: `ref[T]`/`weak[T]` thật bằng ô nhớ heap + borrow động (bỏ identity cũ — breaking); `defer` LIFO lexical; derives `Default`/`Ord`/`Hash`; stream adapter lười/tiêu thụ (12 phương thức mới, tổng 20, method lõi 97); `std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`, `std/time` RFC3339 + IANA/DST qua `zone_offset`/`format_rfc3339_zone`, `std/net` UDP/DNS, `std/crypto.blake3*`, `std/toml` offset date-time; `vis lint` L001..L005; `vis test` JUnit + snapshot `.snap`/`--update-snapshots`; `vis check --format text|json|sarif`; `vis run --profile <path>`; REPL sửa trạng thái/`:load`/không tự chạy `fn main`/top-level `await`; LSP tách `goi_y.rs` + auto-import `use std/<module>`; cưỡng chế `cap[Env]`/`cap[Term]`; plugin ABI v3 (thương lượng v1/v2/v3, `timeout_ms` thực thi, `memory_max` kiểm tĩnh, `fuel` parse/validate); tài liệu 5 ngữ/upgrade guide/web tĩnh; bump `0.13.0` + cache key `52e4fdc7…`.
- **Non-goal/giới hạn trung thực**: chưa có `Future[T]` lười/`Task[T]` redesign, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`/cú pháp `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`, TOML local date/time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; `ref` chưa tích hợp `CycleTracker`; `defer` chưa chạy trên trap/`pending`; `flat_map` chỉ nhận callback trả list; derives chưa `#[default]`; plugin ABI v3 chưa bytes streaming/fuel runtime. **Chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất đóng băng dài hạn. Chi tiết: `docs/SPEC.md` §12, `docs/COMPATIBILITY.md`, `docs/vi/nang-cap-0.12-len-0.13.md`, `CHANGELOG.md`.
- **Phát hành (xong `VD-1009`)**: tag annotated `v0.13.0` object `e5a06bb5…` trỏ `66a4dc9d3`, push thường `main`+tag; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `3bb340a7…`), tải lại verify 13/13 + E2E cài live PASS; deploy web `build-20261219165311` + live check 5 ngữ/reference 502/wasm `3f278042…`/`/healthz` PASS; chi tiết `reports/R203-viscript.md`, `JOURNAL/2026-12-19-v0.13.0-release.md`.
- **Cổng Pre-Freeze trên commit chốt `66a4dc9d3`**: local `gate --fast`/diff 100k/clippy/targets/--wasm/web-build/browser QA/soak 10/10 904s/fuzz ngắn PASS; 3-OS native full macOS `mps` (`gate-macos-full4.log` `3c43d57b…`), Windows `psvn` (`gate-windows-full3.log` `f9946ddf…`), Linux local PASS; ghi nhận sửa lỗi Pre-Freeze (`a80fdaa33`, `9fe0bef5b`, `a92ed0a1c`, `66a4dc9d3`, `fb598e630`).

## 3.1. `v0.14.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1393` DONE)**: 7 kiểu thời gian hạng nhất `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime` (`Value::Time(Rc<TimeValue>)`, `Value` vẫn 32B; mili-giây; năm `0000..=9999`; `==`/`!=`/`cmp`/`hash`/`show`/`str`; gửi worker `SendValue::Time`); 63 hàm `std/time` mới (tổng 85) + method sugar `time_method_alias` (tyck ≡ runtime); DST gap/fold `reject|earlier|later|compatible`; provider tzdb IANA (`/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR` tuyệt đối, TZif v1–v4) + fallback nhúng 33 múi giờ phổ biến trên target native (WASM không nhúng, giữ ngân sách gzip ≤ 2 MiB); `std/toml` local date/time/local date-time dạng chuỗi canonical. `API-STD = 565/34` (`248 Result + 64 Option + 253 không kênh`), `API-CODES = 59`, `VBC1 = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, catalog `MsgId` 631, 0 `unsafe`, 0 dep ngoài workspace mới. Cache key `60e2ec5e…` (`0.14.0+v014-2026-12-19-0.14-time-types-tz-dst-toml`).
- **Tài liệu 5 ngữ**: `docs/vi/nang-cap-0.13-len-0.14.md`, CHANGELOG/COMPATIBILITY/SPEC/README 5 ngữ, `docs/{vi,en,ja,zh,ko}/stdlib-overview.md`, `docs/vi/thu-vien-chuan.md`, `docs/vi/xu-ly-thoi-gian.md`, guide/reference tĩnh 5 ngữ (`565` hàm, `std/time` 85 hàm), web index 5 ngữ `v0.14.0`/565.
- **Cổng Pre-Freeze trên commit chốt `0e41f7486`** (`/home/ps/vislogs/release-v0.14.0/`): `gate --fast` PASS (`gate-rc2.log` `e2d8b0c9…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (95.7s seed `3523158054`); `cargo test --workspace --no-fail-fast` PASS; clippy workspace `-D warnings` PASS; `vis-targets`/`--wasm` PASS (sem 390/390, suite 30/30, conformance 404×2); `vis-web-build --apply` PASS (wasm `9df92b95…`, gzip-9 `2.055.526 B`); browser QA PASS (`browser-web-rc.log` `be0b642e…`); soak 10/10 vòng OK 906s (`soak-rc.log` `ef13daa3…`); fuzz parser 300s `37.065.081 ca` + lex 60s `5.860.864 ca` (0 vi phạm/0 hỏng); 3-OS native full PASS: macOS `gate-macos-full.log` `c6f13809…`, Windows `gate-windows-full.log` `86aa3028…`, Linux local.
- **Phát hành (xong `VD-1012`)**: tag annotated `v0.14.0` object `d93a2e5230cf5a0987342336d15277966181f980` trỏ `0e41f7486`, push thường `main`+tag; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `f78ba320…`, `channel-stable.json` `d9ad466d…`, `.sig` `b34c724a…`, archive Linux `115e4106…`/mac arm `54b8f5f3…`/mac x64 `dac6628d…`/win `afef1a21…`, VSIX `c19ae246…`), tải lại verify 13/13 + E2E cài live PASS; deploy web `build-20261219183136` + live check 5 ngữ/reference 565/`std/time` 85/wasm `9df92b95…`/`/healthz` PASS. Chi tiết `reports/R204-viscript.md`, `JOURNAL/2026-12-19-v0.14.0-release.md`.
- **Non-goal/giới hạn trung thực**: không phải toàn bộ Temporal (chỉ 7 kiểu, mili-giây, năm `0000..=9999`, chỉ lịch Gregorian, chưa format tuỳ biến); `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu `-00:00`; parser TZif subset; bảng nhúng 33 múi giờ native-only, WASM không nhúng; `sleep_ms` vẫn đồng bộ; các hạng mục hardening/đồng thời/HTTP/plugin runtime của `KE-HOACH-0.14.0.md` chuyển sang `v0.15.0`; chưa chạy soak 24h/fuzz 8h.

## 3.2. `v0.15.0` — ĐÃ PHÁT HÀNH

- **Đang triển khai** kế hoạch [`KE-HOACH-0.15.0.md`](KE-HOACH-0.15.0.md) (`VD-1013`/`VD-1014`, 2026-12-19; Agent 0/Agent 2 được quyền quyết định + refactor không cần tương thích cũ, ưu tiên hiệu năng/ổn định/công thái học/bảo mật): hardening & production readiness hướng `1.0.0` — `Error.kind/code/context`, iterative `Drop`/`defer` trap-pending, stream seam/`try_*`, `select`/`std/sync`/blocking pool/signal, `cap[Net]` fail-closed/TLS-SSRF, HTTP server sản xuất + graceful/SSE, plugin runtime fuel/memory, wasm ≤1,90 MiB, REPL/LSP/tooling, tài liệu 5 ngữ; phát hành `v0.15.0` khi đạt cổng (không tag `1.0.0`).
- **Đã làm `0.15` prep/lát đầu**: hardening & production readiness (Error kind/code, iterative Drop, `defer` trap LIFO, `std/sync` + `stream` adapter, ABI v3, SSRF guard, HTTP graceful/signal/SSE, wasm gzip-9 1.335.798 B, REPL history, `vis fmt --line-width`, bench mở rộng); soak 10/10 965 s + fuzz parser 300 s/lex 60 s 0 vi phạm. Chi tiết `reports/R205-viscript.md` và các báo cáo R192..R204.
- **Chuẩn bị `0.15-0c` (`ST-1397`)**: dọn thư mục tạm `h2_async_spike` (`feec63d67`), baseline `cargo test --workspace` 10/10 vòng rc=0 (log `/home/ps/vislogs/prep-015-workspace-10x-lan2.log`, `TMPDIR` ngoài tmpfs sau khi `/tmp` đầy cache cũ); còn helper retry dùng chung/drop test stack 1 MiB trước khi chốt `0.15`.
- **Lộ trình tiếp theo**: khung `v0.16.0` (API/Language Freeze + soak 24h/fuzz 8h) → `1.0.0` trong [`KE-HOACH-0.16.0-va-1.0.0.md`](KE-HOACH-0.16.0-va-1.0.0.md) (bản thảo đề xuất).
- **Phát hành (xong `VD-1041`)**: tag annotated `v0.15.0` object `73dae300fa4a24936292a51c42259a207d767a2e` trỏ `630257399`; build 4 host + VSIX `4efa1cf6…`; ký Ed25519 14 asset (`SHA256SUMS` `2931f1fa…`, `channel-stable.json` `f9dfffaf…`, `.sig` `a460ecdf…`); GitHub Release `Latest` 14 asset; tải lại verify 13/13 + E2E live PASS; deploy web `build-20261221125458` + live check PASS. Chi tiết `JOURNAL/2026-12-21-v0.15.0-release.md`. Sau `v0.15.0` là sóng `0.16` (`ST-1449..ST-1479`, `VD-1043..VD-1055`): `http.parse_multipart`/`get_bytes*`/`request_bytes*` dần, tối ưu stream/json/toml, fuzz decoder/runtime/HTTP/TZif, hardening; soak 10/10 + fuzz 8h seed `20261225` 0 vi phạm (xem `reports/R206-viscript.md`).
- **Giai đoạn tiếp theo (`VD-1042`, tới 10:00 JST thứ Ba 2026-12-22)**: tiếp tục cải tiến hướng `0.16.0`/`1.0.0` (ưu tiên giờ thấp điểm cần LLM, giờ cao điểm việc nặng 0-LLM); chưa chạy soak 24h/fuzz 8h — không tuyên bố hoàn tất đóng băng dài hạn.

## 3.3. `v0.16.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1449..ST-1479`)**: `http.parse_multipart` văn bản (`ADR-046`; `filename*` RFC 5987 + obs-fold + chặn CTL header), `http.get_bytes`/`http.get_bytes_timeout` (`ADR-047`; GET nhị phân, redirect ≤5, cookie jar, gzip, trần 8 MiB, async reactor `ThanBytes`, cap fail-closed), tối ưu `json.get_path*`, `toml.decode`, `toml.encode`, `stream.fold` VM, `vis lint --fix` L001/L003, fuzz tất định decoder/runtime/TZif/HTTP/misc, `vis-state-check` khoá hằng đóng băng, ổn định test đa nền. `API-STD = 597/35`.
- **Phát hành**: tag annotated `v0.16.0` object `751e366f7d2f991fb2cbbfcae5684b29938fe2ec` trỏ `e9cd19a348a0400b231e07637685ddba66ea9932`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS 29c0b78c…`); verify 13/13 + E2E live PASS; web `build-20261225095419` + live check PASS; Pre-Freeze 3-OS full + soak 10/10 + fuzz dài 0-LLM 0 vi phạm. Chi tiết `reports/R206-viscript.md`, `JOURNAL/2026-12-25-v0.16.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; chưa fuzz HTTP/2/TLS server; multipart nhị phân, `get_bytes*` status/headers, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named args std, plugin bytes, DAP/ViShell giữ non-goal. **Chuỗi `0.x` tiếp tục** với `v0.17.0` tới 10:00 JST thứ Hai 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.4. `v0.17.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1482..ST-1484`)**: `http.request_bytes`/`http.request_bytes_timeout` (`ADR-048`) — gửi thân nhị phân `bytes` trần 8 MiB, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã HTTP (3xx/4xx/5xx `Ok`, không tự redirect), validate method/header, cookie jar, gzip 2xx; sync H1 + H2 `NetHost::http2_request`, async reactor `HinhDang::DayDuBytes` cap fail-closed; E2E parity interp≡VM sync/async + cap audit; `API-STD = 599/35`. Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/upgrade guide `docs/vi/nang-cap-0.16-len-0.17.md`; cache `0.17.0+v017-2026-12-25-0.17-http-request-bytes` khoá ghim `19c2e029…`.
- **Phát hành**: tag annotated `v0.17.0` object `f5e98c2b98ad1415ff1e774d241d118038af7f8a` trỏ `4ed620b2f9c5de06afc1f29f526c035328003ab3`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS b1fc0a50…`); verify 13/13 + E2E live PASS; web `build-20261225110800` + live check PASS; Pre-Freeze 3-OS full (macOS 557,9 s, Windows PASS, Linux local) + soak 10/10 1008 s + fuzz ngắn parser/lex/HTTP 0 vi phạm. Chi tiết `reports/R207-viscript.md`, `JOURNAL/2026-12-25-v0.17.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; fuzz dài 2–8h tham chiếu trên mã 0.16 (R206), bản 0.17 mới fuzz ngắn; chưa fuzz HTTP/2/TLS server; `request_bytes*` chưa streaming/redirect; multipart nhị phân, `get_bytes*` status/headers, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named args std, plugin bytes, DAP/ViShell giữ non-goal. **Chuỗi `0.x` tiếp tục** với `v0.18.0` tới 10:00 JST thứ Hai 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.5. `v0.18.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1485..ST-1488`)**: `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (`ADR-049`) — GET nhị phân trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã HTTP (3xx/4xx/5xx `Ok`, không tự redirect), gzip 2xx, cookie jar; sync H1/H2 + async reactor `HinhDang::DayDuBytes` cap fail-closed; tối ưu giải mã `std/base64` bằng bảng tra 256 byte (giữ nguyên padding/bit đệm/lỗi; A/B 16 KB × 1000 interp 89→21 ms, VM 85→20 ms ~−76%); `API-STD = 601/35`. Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.17-len-0.18.md`; cache `0.18.0+v018-2026-12-25-0.18-http-get-resp-bytes-base64-lookup` khoá ghim `916870d5…`.
- **Phát hành**: tag annotated `v0.18.0` object `0d39318fec3c21ce7ca2c5e6c220a353e223c19b` trỏ `f970083b87eda7dd9118e8e3115441fa8208beb2`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS 0c26a169…`); verify 13/13 + E2E live PASS; web `build-20261225122254` + live check PASS; Pre-Freeze 3-OS full (macOS 575,9 s, Windows PASS, Linux local) + soak 10/10 1012 s + fuzz ngắn parser/lex/HTTP 0 vi phạm. Chi tiết `reports/R208-viscript.md`, `JOURNAL/2026-12-25-v0.18.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; fuzz dài 2–8h tham chiếu trên mã 0.16 (R206), bản 0.18 mới fuzz ngắn; chưa fuzz HTTP/2/TLS server; `get_resp_bytes*` chưa streaming/redirect; multipart nhị phân, `get_bytes*` chỉ GET, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named args std, plugin bytes, DAP/ViShell giữ non-goal; ghi nhận flake `st972…` một lần dưới tải (retry PASS). **Chuỗi `0.x` tiếp tục** với `v0.19.0` tới 10:00 JST thứ Hai 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.6. `v0.19.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1489..ST-1492`)**: `base64.encode_url_bytes`/`base64.decode_url_bytes` (`ADR-050`) — bảng URL-safe RFC 4648 §5 không padding cho `bytes`, `decode_url_bytes(str) -> Result[bytes, Error]` cùng lỗi `decode_url`; `API-STD = 603/35` (`603 = 267 Result + 64 Option + 272 không kênh`). Tối ưu mã hoá `base64.encode*` (Vec<u8>/from_utf8 khối 3 byte) + `hex_lower`/`hex_parse` bảng tra 256 byte, giữ nguyên output/lỗi/vị trí: A/B 12 KB × 1000 base64 encode interp 20→13 ms, VM 18→11 ms (~−35%/−39%); hex encode+decode interp 44→35 ms, VM 33→30 ms (~−20%/−9%). Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.18-len-0.19.md`; cache `0.19.0+v019-2026-12-25-0.19-base64-url-bytes-hex-perf` khoá ghim `1cd4a40a…`.
- **Phát hành**: tag annotated `v0.19.0` object `b995957102223aea3a695ab361228765c5e7ede2` trỏ `684438f4ec6d9db8146ba221e02747897b749f2d`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS 4f148302…`); verify 13/13 + E2E live PASS; web `build-20261225131919` + live check PASS; Pre-Freeze 3-OS full (macOS 574,2 s, Windows PASS, Linux local) + soak 10/10 1018 s + fuzz ngắn parser/lex/HTTP 0 vi phạm. Chi tiết `reports/R209-viscript.md`, `JOURNAL/2026-12-25-v0.19.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; fuzz dài 2–8h tham chiếu trên mã 0.16 (R206), bản 0.19 mới fuzz ngắn; chưa fuzz HTTP/2/TLS server; `base64` không thêm streaming; các non-goal của 0.18 giữ nguyên; ghi nhận lần đầu macOS gate đỏ do đầy đĩa `mps` (log fail lưu kèm, dọn target rồi chạy lại PASS trên đúng commit). **Chuỗi `0.x` tiếp tục** với `v0.20.0` tới 10:00 JST thứ Hai 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.7. `v0.20.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1493..ST-1495`)**: `compress.deflate_encode`/`deflate_decode` (`ADR-051`) — luồng DEFLATE thô RFC 1951 (không header zlib/gzip, không checksum) trên `bytes`, `flate2` `DeflateEncoder`/`DeflateDecoder` (`Compression::default`); giải nén khối 8 KiB, trần 64 MiB chống zip-bomb, dữ liệu hỏng/vượt trần ⇒ `Err(Error)` dữ liệu, không panic/trap; ba định dạng gzip/zlib/deflate phân biệt; thêm mẫu deflate vào fuzz decoder runtime. `API-STD = 605/35` (`605 = 269 Result + 64 Option + 272 không kênh`). Tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.19-len-0.20.md`; cache `0.20.0+v020-2026-12-25-0.20-compress-deflate` khoá ghim `02ce0aef…`.
- **Phát hành**: tag annotated `v0.20.0` object `1e44ef60d94a3ac4a25acf9e170195bff986bf44` trỏ `8924af15bd0b23314f629209e762dc69f0853763`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS a2d76588…`); verify 13/13 + E2E live PASS; web `build-20261225142125` + live check PASS; Pre-Freeze 3-OS full (macOS 561,2 s, Windows PASS, Linux local) + soak 10/10 1014 s + fuzz ngắn parser/lex/HTTP 0 vi phạm. Chi tiết `reports/R210-viscript.md`, `JOURNAL/2026-12-25-v0.20.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; fuzz dài tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server; `std/compress` không streaming/zip archive/mức ngoài 0..=9; non-goal 0.19 giữ nguyên; flake `st1434` dưới tải (log lưu, isolated 3/3, retry PASS). **Chuỗi `0.x` tiếp tục** với `v0.21.0` tới 10:00 JST thứ Hai 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.8. `v0.21.0` — ĐÃ PHÁT HÀNH

- **Đã triển khai (`ST-1496..ST-1498`)**: `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (`ADR-052`) — 3 hàm nén chọn mức `0..=9` (`flate2::Compression::new`; `0` stored, `9` tối đa, `6` khớp `*_encode` mặc định; ngoài `0..=9` ⇒ `Err(Error)` dữ liệu `"mức nén phải trong 0..=9"`, không panic/trap); decode/trần 64 MiB/chéo định dạng giữ nguyên. `API-STD = 608/35` (`608 = 272 Result + 64 Option + 272 không kênh`). Tài liệu 5 ngữ/reference/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.20-len-0.21.md`; cache `0.21.0+v021-2026-12-25-0.21-compress-encode-level` khoá `b8035850…`.
- **Phát hành**: tag annotated `v0.21.0` object `ad6c3dc71903b738f6c16b92bbe550bd862d7ff2` trỏ `22943785d17a515e7ea64f1b3403eb0324fef473`; Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS 5735d1b1…`); verify 13/13 + E2E live PASS; web `build-20261225152025` + live check PASS; Pre-Freeze 3-OS full (macOS 557,9 s, Windows PASS, Linux local) + soak 10/10 retry 1012 s + fuzz ngắn parser/lex/HTTP 0 vi phạm. Chi tiết `reports/R211-viscript.md`, `JOURNAL/2026-12-25-v0.21.0-release.md`.
- **Non-goal trung thực**: chưa chạy soak 24h; fuzz dài tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server; `std/compress` không streaming/zip archive/mức ngoài 0..=9; non-goal 0.20 giữ nguyên; flake st1296 một lần dưới tải (log fail lưu kèm, isolated 3/3 PASS, soak retry PASS). **Chuỗi `0.x` tiếp tục** với `v0.22.0` tới 10:00 JST 2026-12-28 (`VD-1056`); không tag `1.0.0` (`VD-1054`).

## 3.9. `v0.22.0` — ĐÃ PHÁT HÀNH

- `base64.encode_url_str`/`decode_url_str` (URL-safe không padding cho `str`, UTF-8 nghiêm ngặt), `API-STD = 610/35`; tag `c68d9776…` → `302e3e5b3`; Release 14 asset; web `build-20261225163229`. Chi tiết `reports/R212-viscript.md`.

## 3.10. `v0.23.0` — ĐÃ PHÁT HÀNH

- `bytes.split`/`bytes.replace` (nhị phân không chồng, giữ phần rỗng), `API-STD = 612/35`; tag `145954f4…` → `5b9b6c429`; Release 14 asset; web `build-20261225173949`. Chi tiết `reports/R213-viscript.md`.

## 3.11. `v0.24.0` — ĐÃ PHÁT HÀNH

- `bytes.join`/`split_once`/`rsplit_once` (nối list[bytes], tách một lần đầu/cuối), `API-STD = 615/35`; tag `112973a7…` → `352fd8f48`; Release 14 asset; web `build-20261225183746`. Chi tiết `reports/R214-viscript.md`.

## 3.12. `v0.25.0` — ĐÃ PHÁT HÀNH

- `bytes.rsplit`/`replace_first`/`replace_last` (`ADR-056`), `API-STD = 618/35`; tag `6226de8b…` → `d00b07c4f`; Release 14 asset; web `build-20261225194504`. Chi tiết `reports/R215-viscript.md`.

## 3.13. `v0.26.0` — ĐÃ PHÁT HÀNH

- `bytes.trim`/`trim_start`/`trim_end` (`ADR-057`), `API-STD = 621/35`; tag `6caa5f62…` → `0138af6b0`; Release 14 asset (`SHA256SUMS d874fabb…`); web `build-20261225204428`. Chi tiết `reports/R216-viscript.md`.

## 3.14. `v0.27.0` — ĐÃ PHÁT HÀNH

- `bytes.last_index_of`/`contains`/`count` (`ADR-058`), `API-STD = 624/35`; tag `370413bc…` → `82514f84e`; Release 14 asset (`SHA256SUMS df27974c…`); web `build-20261225213631`. Chi tiết `reports/R217-viscript.md`.

## 3.15. `v0.28.0` — ĐÃ PHÁT HÀNH

- `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` (`ADR-059`), `API-STD = 627/35`; tag `1e484712…` → `198f3603e`; Release 14 asset (`SHA256SUMS 7cbfdce3…`); web `build-20261225223206`. Chi tiết `reports/R218-viscript.md`.

## 3.16. `v0.29.0` — ĐÃ PHÁT HÀNH

- `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (`ADR-060`), `API-STD = 630/35`; tag `bb2bb96d…` → `b2d10d427`; Release 14 asset (`SHA256SUMS e63727df…`); web `build-20261225232123`. Chi tiết `reports/R219-viscript.md`.

## 3.17. `v0.30.0` — ĐÃ PHÁT HÀNH

- `bytes.splitn`/`bytes.replace_n` (`ADR-061`), `API-STD = 632/35`; tag `d24d9367…` → `6621cf2cd`; Release 14 asset (`SHA256SUMS 5098a42a…`); web `build-20261226001856`. Chi tiết `reports/R220-viscript.md`.

## 3.18. `v0.31.0` — ĐÃ PHÁT HÀNH

- `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (`ADR-062`), `API-STD = 635/35`; tag `33a7b745…` → `66885099f`; Release 14 asset (`SHA256SUMS 958f8711…`); web `build-20261226010835`. Chi tiết `reports/R221-viscript.md`.

## 3.19. `v0.32.0` — ĐÃ PHÁT HÀNH

- `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (`ADR-063`), `API-STD = 637/35`; tag `32a806f5…` → `b2cbda149`. Chi tiết `reports/R222-viscript.md`.

## 3.20. `v0.33.0` — ĐÃ PHÁT HÀNH

- `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` (`ADR-064`), `API-STD = 639/35`; tag `bfdedc69…` → `21fc3592e`. Chi tiết `reports/R223-viscript.md`.

## 3.21. `v0.34.0` — ĐÃ PHÁT HÀNH

- `bytes.count_ignore_ascii_case` (`ADR-065`), `API-STD = 640/35`; tag `acfb0ef9…` → `b8422e841`. Chi tiết `reports/R224-viscript.md`.

## 3.22. `v0.35.0` — ĐÃ PHÁT HÀNH

- `bytes.rsplitn` (`ADR-066`), `API-STD = 641/35`; tag `ee9630e3…` → `297065264`. Chi tiết `reports/R225-viscript.md`.

## 3.23. `v0.36.0` — ĐÃ PHÁT HÀNH

- `bytes.split_inclusive` (`ADR-067`), `API-STD = 642/35`; tag `63049d6c…` → `84b1be0a5`. Chi tiết `reports/R226-viscript.md`, `JOURNAL/2026-12-25-v0.36.0-release.md`.

## 3.24. `v0.37.0` — ĐÃ PHÁT HÀNH

- `bytes.split_terminator` (`ADR-068`), `API-STD = 643/35`; tag `0432814b…` → `b12bde440`. Chi tiết `reports/R227-viscript.md`, `JOURNAL/2026-12-25-v0.37.0-release.md`.

## 3.25. `v0.38.0` — ĐÃ PHÁT HÀNH

- `bytes.is_ascii*` (`ADR-069`), `API-STD = 648/35`; tag `977c5b4b…` → `27601903e`; Release 14 asset (`SHA256SUMS 83635d58…`); web `build-20261226073446`. Chi tiết `reports/R228-viscript.md`, `JOURNAL/2026-12-25-v0.38.0-release.md`.

## 3.26. `v0.39.0` — ĐÃ PHÁT HÀNH

- `bytes.is_ascii_*` lớp phân loại (`ADR-070`), `API-STD = 654/35`; tag `c4b4f2d0…` → `764b48e46`; Release 14 asset (`SHA256SUMS 1ce17194…`); web `build-20261226084218`; soak lần 1 flake giữ log + isolated 3/3 + rerun 10/10 1015 s. Chi tiết `reports/R229-viscript.md`, `JOURNAL/2026-12-25-v0.39.0-release.md`.

## 3.27. `v0.40.0` — ĐÃ PHÁT HÀNH

- `bytes.is_empty`/`repeat`/`reverse` (`ADR-071`), `API-STD = 657/35`; tag `0d250043…` → `1c026ff8f`; Release 14 asset (`SHA256SUMS 69098db8…`); web `build-20261226094803`. Chi tiết `reports/R230-viscript.md`, `JOURNAL/2026-12-26-v0.40.0-release.md`.

## 3.28. `v0.41.0` — ĐÃ PHÁT HÀNH

- `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` (`ADR-072`), `API-STD = 661/35`; tag `b0f6d3ae…` → `3ad1db854`; Release 14 asset (`SHA256SUMS 81143dcc…`); web `build-20261226104740`. Chi tiết `reports/R231-viscript.md`, `JOURNAL/2026-12-26-v0.41.0-release.md`.

## 3.29. `v0.42.0` — ĐÃ PHÁT HÀNH

- `bytes.chunks`/`bytes.windows` (`ADR-073`), `API-STD = 663/35`; tag `7ba9c386…` → `d253447fe`; Release 14 asset (`SHA256SUMS d6f64cd1…`); web `build-20261226115642`. Chi tiết `reports/R232-viscript.md`, `JOURNAL/2026-12-26-v0.42.0-release.md`.

## 3.30. `v0.43.0` — ĐÃ PHÁT HÀNH (2026-12-26, `VD-1056`/`VD-1110`/`VD-1111`, chỉ tag `0.43.0`)

- `bytes.chunks_exact`/`bytes.rchunks` (`ADR-074`), `API-STD = 665/35`; tag `c3b06cdd…` → `21b9a3ba1`; Release 14 asset (`SHA256SUMS 1fbdfe40…`); web `build-20261226133004`. Chi tiết `reports/R233-viscript.md`, `JOURNAL/2026-12-26-v0.43.0-release.md`.

## 3.31. `v0.44.0` — ĐANG PHÁT TRIỂN (2026-12-26, `VD-1056`/`VD-1112`, kiến trúc & hiệu năng)

- **Phạm vi (`ADR-075`)**: refactor `stream_pull` (bỏ `Buoc` + clone callback mỗi phần tử), **không đổi API** (`API-STD = 665/35`); A/B streambench VM −3,31%, interp −2,85%; `ST-1565` code/đo, `ST-1566` tài liệu, `ST-1567` phát hành.

## 4. `1.0.0` (không dùng — `VD-1054`)

- Chỉ xét sau chu kỳ dùng thử thực tế của `0.13.0`/`0.14.0`, hoàn tất/xử lý non-goal còn lại (async Iterator/`select`/`std/sync` nếu chưa xong, async I/O/HTTP sản xuất, named args std, `@cfg`, DAP/coverage, ViShell job control…) và chạy đủ soak 24h + fuzz 8h + 3-OS/WASI trên đúng commit phát hành.

- **Phiên bản (`VD-1054`, 2026-12-22)**: **không dùng `1.0.0`**; sau `v0.15.0` là `v0.16.0` khi đủ cổng, nếu cần thêm chu kỳ mới dùng `v0.17.0`.
