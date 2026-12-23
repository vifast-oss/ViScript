<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc repo). Nó tự chứa: bối cảnh, trạng thái, bất biến, quyết định đã chốt và bằng chứng. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-22 (~06:05 JST) (`VD-945..VD-1053`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** bản công khai hiện hành vẫn là **`v0.15.0`** (2026-12-21, `VD-1040`/`VD-1041`; tag annotated `73dae300…` → `630257399`; Release Latest 14 asset ký Ed25519; web `build-20261221125458`; không tag `1.0.0`, không retag tag cũ). Trên `main` đang phát triển hướng **`v0.16.0`** tới mốc dừng **10:00 JST thứ Ba 2026-12-22** (`VD-1042`): **mã chốt runtime `0aebc67bb`** (sau đó chỉ sửa test/sổ/tài liệu tới `2c77a782c`); **chưa phát hành `v0.16.0`, chưa tag**; theo **`VD-1054`** (2026-12-22): **không dùng phiên bản `1.0.0`**, nếu cần thêm chu kỳ mới dùng **`0.17.0`**.
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0.

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript. Workspace 24 crate / 5 tầng DAG; 0 `unsafe`.
- **Bản công khai hiện hành**: **`v0.15.0`** (2026-12-21, additive, không `vis migrate`): `select:` kênh/task/timer/else/guard, `Error.kind`/`code`/context, `std/sync` 26 hàm, `defer` trap, Drop lặp + `CycleTracker` `ref`, stream `zip`/`try_*`/`flat_map`, `VIS_SSRF_GUARD`, HTTP SSE/graceful drain/tín hiệu OS, plugin ABI v3 cưỡng chế fuel/memory, tooling/REPL/wasm; `API-STD = 594/35`.
- **Phát triển `0.16.0` trên `main` (`ST-1449`..`ST-1471`, `VD-1043`..`VD-1053`)**:
  - `http.parse_multipart(content_type, body) -> Result[list[map[str,str]], Error]` (`ST-1449`/`1451`/`1461`/`1468`, `ADR-046`): multipart/form-data văn bản UTF-8, boundary RFC 2046, mỗi phần `{name, filename, content_type, body}`, chống zip/param/header cap; hỗ trợ `filename*` RFC 5987 UTF-8 (ưu tiên hơn `filename`) + obs-fold gấp dòng; từ chối ký tự điều khiển trong header (C0 khác HTAB/DEL), thân phần vẫn giữ UTF-8 tự do; phần nhị phân vẫn non-goal.
  - `http.get_bytes(url)`/`http.get_bytes_timeout(url, ms) -> Result[bytes, Error]` (`ST-1452`/`1453`/`1456`, `VD-1045`/`1046`, `ADR-047`): GET nhị phân giữ nguyên byte, redirect ≤5, cookie jar, gzip, trần 8 MiB, chỉ 2xx `Ok`; lỗi HTTP/mạng/cap là `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`; chạy cả blocking lẫn **frame async** qua reactor (`ThanBytes`, cap fail-closed, không fallback blocking); sync ≡ async thông điệp lỗi; `API-STD = 597/35`.
  - Hiệu năng: `json.get_path*` mượn node con (`ST-1454`, `jsonbench` VM 12→11 ms ~−8%); `toml.decode` tiêu thụ `Node` + `TenJson` (`ST-1458`, interp `tombbench` 18→17 ms); `stream.fold` VM `Host::call_2` + `TinyLambda` 2 tham số (`ST-1450`, `streambench` VM ~−28%; so v0.15.0 trên main: `streambench` VM −30,7%/interp −28,7%, `tombbench` VM −10,5%, không bài nào chậm >10% trong lần đo ghim core; cảnh báo duy nhất `trim-matches` VM +5,3% ms thô).
  - Sửa lỗi: `std/ini` `parse` từ chối NUL kèm dòng + `encode` quote đôi giá trị mở đầu `'` (`ST-1459`, do fuzz phát hiện); `vis lint --fix` xoá `L003 unused-import` đơn dòng an toàn (`ST-1455`).
  - Công cụ/ổn định: `vis-state-check` khoá máy hằng đóng băng `VBC1 MAGIC=VBC1`/`VERSION=2`, `VIS_PLUGIN_ABI_V3=3`, `LOCK_PHIEN_BAN=4` (`ST-1466`, `VD-1053`); ổn định test dưới tải: `cache_fastpath`/`repl_term` (`ST-1457`), `http_signal` marker `SLOW` (`ST-1462`), `st844c3` bỏ print race (`ST-1467`), `http_server::dung` 20 s (`ST-1469`), `http_bytes` Windows shutdown+drain (`ST-1470`), plugin stress timeout 9 s (`ST-1471`), biên 100 ms hạn 5 s test chunked chậm (`ST-1472`), retry biên 5 s test client chậm (`ST-1473`), retry nhiều lượt A mới cho 2 test http_server (`ST-1474`), tmp_dir pkg thêm nanos tránh PID reuse (`ST-1475`), `http_bytes` drain 5 s Windows (`ST-1476`), bỏ half-close chờ client đóng (`ST-1477`), ép blocking sau accept Windows (`ST-1478`).
  - Bản nháp hướng dẫn nâng cấp `docs/vi/nang-cap-0.15-len-0.16.md` (chưa phát hành) + link `docs/README.md`.
- **Bất biến `main`**: `API-STD = 597` hàm / 35 module (`262 Result + 64 Option + 271 không kênh`; `v0.15.0`: 594/35), `API-CODES = 59`, catalog `MsgId` **631** mẫu 5 ngữ, `VBC1 MAGIC=VBC1` + `VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (nhận V1/V2/V3), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới ngoài ngoại lệ lịch sử (`regex-lite`; `signal-hook-registry` bắc cầu bởi `tokio/signal` theo `ADR-043`/`VD-1032`), `R8 = 37/40`, max `src/` 975 dòng, 0 tệp >1.000 dòng, không `vis migrate`.
- **Cuốn sổ**: `agent/QUEUE.md` **1877** hàng (cuối `ST-1479`), `agent/DECISIONS.md` tới `VD-1055` (`DECISIONS-INDEX` 1044 mục), báo cáo mới nhất `reports/R205-viscript.md` (v0.15.0), nhật ký `JOURNAL/2026-12-21-016-trien-khai.md` (ST-1449..1471 + bằng chứng), kế hoạch `0.16→1.0` `KE-HOACH-0.16.0-va-1.0.0.md`.

## 1. Bằng chứng đã đo (0-LLM, log ngoài repo `/home/ps/vislogs/`)

- **3-OS native full trên mã chốt cuối `2fee2f7de` (sau `ST-1479`; runtime code trước `ST-1479` là `0aebc67bb`)**:
  - Linux: `gate --fast` PASS (`gate-st1471.log` `fd2eaae1…`), `vis-diff 100k lech=0` (`st1468-visdiff-100k.log` `2dfa9e56…`), `cargo test --workspace --no-fail-fast` PASS (`workspace-test-st1468.log` `e2005701…`), clippy workspace `-D warnings` PASS (`clippy-main-final-20261222.log` `395b06e7…`), `vis-targets --wasm` PASS (sem 390/390, suite 30/30, conformance 404×2; `targets-wasm-final-20261222.log` `d9a13080…`).
  - macOS `vis-gate-macos --full` final8 PASS 560,4 s trên `2fee2f7de` (`remote-gate-macos-016-final8.log` `b3996f1c…`, wasm-suite 30/30); Windows `vis-gate-windows --full` final8 PASS trên `2fee2f7de` (`remote-gate-windows-016-final8.log` `5136a501…`, core 49/49 + sqlite 48+1 EXPECTED_RED). Linux final trên `2fee2f7de`: gate --fast PASS (`gate-st1479.log` `28cd3409…`), workspace PASS (`workspace-test-st1479.log` `3f5a5340…`), vis-diff 100k `lech=0` (`st1479-visdiff-100k.log` `0037f924…`); soak 10/10 OK 1059 s (`st1479-soak-lan6.log` `4f3a60cb…`).
  - Ghi trung thực: các lần chạy trước trên cùng chuỗi mã có flake đã sửa/ghi log (`st1113` SIGKILL trên macOS — cô lập 3/3 PASS; plugin stress quá hạn 500 ms → `ST-1471`; `http_bytes` RST 10053 Windows → `ST-1470`; `http_server::dung` kill 5 s → `ST-1469`; `http_signal` ConnectionReset → `ST-1462`; `st844c3` stdout race → `ST-1467`).
- **Fuzz dài 0-LLM (tất cả 0 vi phạm, `rc=0`)**:
  - Parser 8h seed `20261222`: **2.301.640.705 ca / 52.008.450.289 token** (`peak-016-fuzz-parse-8h.log` `9c35546e…`); seed `20261224`: **2.268.394.294 ca / 51.258.303.218 token** (`peak-016-fuzz-parse-8h-seed24.log` `ecec1090…`); tổng ~4,57 tỷ ca / ~103,27 tỷ token, 0 vi phạm.
  - Lex 2h: 508.001.280 ca / 9,15B token (`90a3a7f2…`); 4h: 733.768.192 ca / 13,21B token (`b79addba…`); 8h seed `20261225`: **1.459.260.672 ca / 26,27B token** (`peak-016-fuzz-lex-8h-seed25.log` `a24e3e65…`); 4h seed `20261226`: **707.230.720 ca / 12,73B token** (`peak-016-fuzz-lex-4h-seed26.log` `095f2a37…`), phủ 10 mã lỗi + 25/25 kind.
  - Decoder JSON/TOML/INI: 2h 260.800.978 ca (`c3b33fcd…`) + 4h 617.790.676 ca (`37751106…`) + 4h 620.721.509 ca (`54ed39da…`) + 8h seed `20261225` **1.222.082.354 ca** (`peak-016-fuzz-decoder-8h-seed25.log` `18d369e2…`) + 4h seed `20261226` **616.735.256 ca** (`peak-016-fuzz-decoder-4h-seed26.log` `b243b667…`) = **~3,34 tỷ ca**.
  - Runtime compress/shell/multipart: 2h 132.571.725 ca (`1ab6d10b…`) + 4h 200.911.167 ca (`1925dba9…`) + 4h 215.186.695 ca (`bda46cc9…`) + 8h seed `20261225` **395.932.394 ca** (`peak-016-fuzz-runtime-8h-seed25.log` `56e09e0d…`) + 4h seed `20261226` **195.370.140 ca** (`peak-016-fuzz-runtime-4h-seed26.log` `5954c163…`) = **~1,14 tỷ ca**, shell roundtrip 100%.
  - TZif + POSIX footer 2h: **2.456.815.474 ca** (`9f763b0e…`, 75,4M tzif_ok, 193,6M footer_ok).
  - HTTP parser 2h: seed `20261222` 225.923.681 ca (`dd5eeaee…`) + seed `20261223` 319.960.779 ca (`e4adb48c…`) = ~545,9M ca; misc base64/url/csv/semver/text/hex 2h: seed `20261222` 253.773.125 ca (`fbd3617d…`) + seed `20261223` 287.803.732 ca (`c77e3938…`) = ~541,6M ca / ~5,42 tỷ lời gọi.
  - VBC1 decoder/verifier 2.000.000 ca (`7a8c6e59…`) + VM đột biến 10 phút 1.610.547 ca (`d4f244b2…`) 0 vi phạm.
- **Chưa chạy**: soak 24h; fuzz HTTP/2 server/TLS; chưa chốt Pre-Freeze 3-OS + wasm + ký phát hành trên commit phát hành (vì `v0.16.0` chưa phát hành). **Soak 10 vòng bản `0.16` dev đã đạt 10/10 OK 1008 s** trên `2e11e5dd8` (log `st1479-soak-016-lan5.log` sha256 `3151c9b3…`; 4 lần đỏ flake trước được lưu trong journal).

## 2. Quyết định mới (`VD-1042..VD-1053`)

- `VD-1042`: mục tiêu tới 10:00 JST 2026-12-22, ưu tiên refactor/LLM giờ thấp điểm, 0-LLM giờ cao điểm.
- `VD-1043`/`ADR-046`: `http.parse_multipart` (+ `1461` `filename*`/obs-fold, `1468` chặn CTL header).
- `VD-1044`: `stream.fold` VM `call_2` + `TinyLambda` 2 tham số. `VD-1047`: `json.get_path*` mượn node. `VD-1050`: `toml.decode` tiêu thụ `Node` + `TenJson`.
- `VD-1045`/`1046`/`1049`/`ADR-047`: `http.get_bytes*` + async reactor `ThanBytes` + đồng bộ thông điệp lỗi sync↔async.
- `VD-1048`: `vis lint --fix` sửa `L003` đơn dòng.
- `VD-1051`: fuzz decoder JSON/TOML/INI + sửa 2 lỗi INI. `VD-1052`: `filename*` RFC 5987 + obs-fold. `VD-1053`: `vis-state-check` khoá hằng đóng băng.
- Chưa có `VD` phát hành `v0.16.0`/`1.0.0`; không tag `1.0.0`, không retag `v0.1.0..v0.15.0`.

## 3. Non-goal/giới hạn còn lại (trung thực)

- Ngôn ngữ 0.16-1 chưa chốt: `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`for await`, `Decimal`, attribute `@cfg`/`@json`, labeled break/continue/`break value`, named/default args std, coherence/orphan/object-safety, plugin bytes streaming, debugger DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool.
- `http.parse_multipart` chưa nhận phần nhị phân (chỉ `str` UTF-8); `http.get_bytes*` chỉ GET, chưa trả `status`/`headers` kèm bytes.
- Chưa chạy soak 24h; `v0.16.0` chưa phát hành; `1.0.0` chưa xét (cần đủ cổng §5 `KE-HOACH-0.16.0-va-1.0.0.md` + `VD` riêng).
- Flake hiếm `vis-up store::tests::st1113…` bị SIGKILL trong nextest đông trên macOS: cô lập PASS 3/3, full final4 PASS; đã ghi log trung thực, chưa có bản sửa gốc.

## 4. Việc tiếp theo

1. Chốt kết quả fuzz seed thứ hai (parser 8h ~06:59; HTTP/misc 2h ~08:00–08:03), ghi journal và cập nhật bản nháp upgrade guide; chạy kiểm tra trạng thái/docs/report cuối trước 10:00 JST 2026-12-22.
2. Sau mốc: xử lý các hạng mục ngôn ngữ 0.16-1 cần ADR (`Future`/`Iterator`/coherence…), quyết định phạm vi freeze; chỉ phát hành `v0.16.0` sau Pre-Freeze trên đúng commit phát hành + soak 24h/fuzz đủ theo kế hoạch; `1.0.0` chỉ sau `VD` riêng.
