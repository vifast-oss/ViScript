<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.15.0` lên `v0.16.0` (bản chuẩn bị phát hành 2026-12-25)

> **Trạng thái:** **bản chuẩn bị phát hành `v0.16.0`** (2026-12-25; dòng `0.x`, **chỉ tag `v0.16.0`**, không tag `1.0.0`, không `vis migrate`). Bản phát hành công khai trước là `v0.15.0` (2026-12-21, `VD-1040`/`VD-1041`). Tài liệu này tổng hợp các thay đổi `ST-1449`..`ST-1479` (mã chốt cuối `2fee2f7de`, `VD-1043`..`VD-1055`) và **non-goal trung thực** còn lại.
>
> **Phiên bản (`VD-1054`, 2026-12-22):** không dùng `1.0.0`; nếu cần thêm chu kỳ mới dùng `0.17.0`.
>
> **Bất biến `v0.16.0`:** `API-STD = 597` hàm / **35 module** (`597 = 262 Result + 64 Option/T? + 271 không kênh`; `v0.15.0`: `594/35`), `API-CODES = 59`, catalog `MsgId` **631** mẫu 5 ngữ, `VBC1 MAGIC = VBC1` + `VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (nhận V1/V2/V3), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới ngoài ngoại lệ lịch sử (`regex-lite`; `signal-hook-registry` bắc cầu bởi `tokio/signal` theo `ADR-043`/`VD-1032`). Không có `vis migrate`.
>
> Từ `ST-1466`/`VD-1053`, `bin/vis-state-check` khoá máy các hằng đóng băng trên (`VBC1`, plugin ABI v3, lock v4): trôi im lặng ⇒ checker đỏ; đổi có chủ đích phải có `VD`/ADR riêng.

## 1. Tóm tắt thay đổi từ `v0.15.0`

Các lát `ST-1449`..`ST-1479` (bản `v0.16.0`) là **additive** trong phạm vi API đã có, cộng hardening/fuzz/ổn định test; không có thay đổi phá vỡ bắt buộc phải migrate mã người dùng; `API-STD` tăng 594/35 → **597/35** (+`http.parse_multipart`, +`http.get_bytes`/`get_bytes_timeout`).

### 1.1. HTTP & multipart

- **`http.get_bytes` / `http.get_bytes_timeout`** (`ST-1452`/`ST-1453`, `VD-1045`/`VD-1046`, `ADR-047`): `Result[bytes, Error]` GET nhị phân giữ nguyên byte (không lossy UTF-8), theo redirect tối đa 5, cookie jar, giải nén gzip, trần 8 MiB; chỉ 2xx ⇒ `Ok(bytes)`, lỗi HTTP/mạng/cap là `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`. Chạy cả ngoài frame (blocking host) lẫn **trong frame async** qua cùng state machine reactor (`HinhDang::ThanBytes`, kiểm `cap[Net]` fail-closed, không fallback blocking). `ST-1456` đồng bộ thông điệp lỗi sync ≡ async ≡ `http.get`.
- **`http.parse_multipart(content_type, body)`** (`ST-1449`/`ST-1451`/`ST-1461`/`ST-1468`, `VD-1043`, `ADR-046`): parse `multipart/form-data` văn bản UTF-8 trả `Result[list[map[str, str]], Error]` với mỗi phần `{name, filename, content_type, body}`; boundary RFC 2046; bỏ preamble/epilogue; trần 8 MiB body, 64 KiB/100 header mỗi phần, 1024 phần, 64 tham số mỗi header.
  - `ST-1461`: hỗ trợ `filename*` RFC 5987 **charset UTF-8** (percent-decode attr-char, ưu tiên hơn `filename`; charset khác/percent hỏng/UTF-8 hỏng/NUL-CR-LF sau giải mã ⇒ `Err`) và **obs-fold** (dòng gấp SP/HTAB nối vào giá trị trước bằng một khoảng trắng).
  - `ST-1468`: header phần chứa ký tự điều khiển (C0 khác HTAB, DEL) bị từ chối; thân phần vẫn giữ nguyên UTF-8 tự do.
  - Non-goal còn lại: phần nhị phân không phải UTF-8, nhiều delimiter lồng, streaming multipart.

### 1.2. Thư viện chuẩn & hiệu năng

- **`ST-1454`** (`VD-1047`): `json.get_path*` mượn node con (`&Value`, `VisMap::get_str`) — bỏ clone trung gian/cấp chuỗi khoá mỗi đoạn; A/B `jsonbench` VM 12→11 ms (~−8%).
- **`ST-1458`** (`VD-1050`): `toml.decode` tiêu thụ `Node` theo giá trị + nội bộ hoá tên `Json` (`TenJson` thread-local); A/B `tombbench` interp 18→17 ms, VM 12→12 ms (chưa rõ). **`ST-1479`** (`VD-1055`): `toml.encode` ghi trực tiếp chuỗi đích (không chuỗi trung gian/không clone khoá) — A/B encode-only 20k vòng VM 51→38 ms (~−25%), interp 89→76 ms (~−15%); `tombbench` tổng 11/17→11/17 ms (decode chiếm chính).
- **`ST-1450`** (`VD-1044`): `stream.fold` VM dùng `Host::call_2` + `TinyLambda` 2 tham số cho `(a, x) => a ± x / a * x` (Int checked; tràn/float/closure khác mẫu fallback byte-exact); `streambench` VM ~−28%; so với `v0.15.0` trên `main` (`9a5d2f5fa`): `streambench` VM −30,7%, interp −28,7%; không bài nào chậm >10% trong lần đo ghim core.
- **`std/ini`** (`ST-1459`): `ini.parse` từ chối NUL kèm số dòng; `ini.encode` quote đôi giá trị mở đầu bằng `'` (2 lỗi do fuzz decoder phát hiện, đảm bảo roundtrip parse↔encode).
- **`ST-1466`** (`VD-1053`): `vis-state-check` thêm kiểm hằng đóng băng `VBC1`/`API v3`/`LOCK_PHIEN_BAN`.

### 1.3. Công cụ, ổn định & bằng chứng

- **`vis lint --fix`** (`ST-1455`, `VD-1048`): tự xoá dòng `L003 unused-import` khi câu `use`/`from ... use` chỉ có đúng một mục không dùng và chiếm trọn một dòng; nhiều mục/dùng chung dòng/chú thích cùng dòng giữ nguyên.
- **Ổn định test dưới tải**: `ST-1457` (`cache_fastpath` thử lại 3 lượt lấy min, `repl_term` chịu `BrokenPipe`), `ST-1462` (`http_signal` chờ marker `SLOW` thay ngủ), `ST-1467` (`st844c3` bỏ print race trong task bị scope huỷ), `ST-1469` (`http_server::dung` chờ child 20 s thay 5 s), `ST-1470` (`http_bytes` server loopback `shutdown(Write)` + drain trước drop, hết RST 10053 trên Windows), `ST-1471` (stress 100 plugin nới timeout plugin phình 500→9000 ms trên macOS tải), `ST-1472`/`ST-1473`/`ST-1474` (retry/biên hạn cho 2 test `http_server` dưới tải), `ST-1475` (`vs3_registry_https::tmp_dir` thêm timestamp nanos tránh PID reuse macOS), `ST-1476` (`http_bytes` test drain 5 s thay 200 ms), `ST-1477` (bỏ `shutdown(Write)`, chờ client đóng), `ST-1478` (ép blocking sau accept trên Windows, hết RST 10053).
- **Fuzz dài 0-LLM** (log ngoài repo `/home/ps/vislogs/peak-016-fuzz-*.log`, tất cả 0 vi phạm): parser 8h seed `20261222` `2,301.640.705 ca / 52.008.450.289 token` + 8h seed `20261224` `2.268.394.294 ca / 51.258.303.218 token` (tổng ~4,57 tỷ ca / ~103,27 tỷ token); lex 2h `508M ca` + 4h `733,8M ca` phủ 10 mã lỗi + 25/25 kind; JSON/TOML/INI decoder 2h `260,8M ca` + 4h `617,8M ca` + 4h seed mới `620,7M ca` (tổng ~1,50 tỷ ca); runtime compress/shell/multipart 2h `132,6M ca` + 4h `200,9M ca` + 4h `215,2M ca` (tổng ~548,7M ca, shell roundtrip 100%); TZif+POSIX footer 2h `2,46 tỷ ca`; HTTP parser 2h seed `20261222` `225,9M ca` + 2h seed `20261223` `320,0M ca` (tổng ~545,9M ca); base64/url/csv/semver/text/hex 2h seed `20261222` `253,8M ca / 2,54 tỷ lời gọi` + 2h seed `20261223` `287,8M ca / 2,88 tỷ lời gọi` (tổng ~541,6M ca / ~5,42 tỷ lời gọi); fuzz 8h seed `20261225`: parser `1.794.015.999 ca / 40,54 tỷ token`, lex `1.459.260.672 ca / 26,27 tỷ token`, decoder JSON/TOML/INI `1.222.082.354 ca`, runtime compress/shell/multipart `395.932.394 ca`; fuzz 4h seed `20261226`: parser `878.286.894 ca`, lex `707.230.720 ca`, decoder `616.735.256 ca`, runtime `195.370.140 ca`; VBC1 decoder/verifier 2M ca + VM đột biến 10 phút 1,61M ca.
- **Đa nền tảng trên mã chốt cuối `2fee2f7de` (gồm `ST-1479`)**: Linux `gate --fast` PASS (`gate-st1478.log` `2b60bbeb…`) + `vis-diff 100k lech=0` + `cargo test --workspace` PASS (`workspace-test-final.log` `7c6f2ac2…`) + clippy workspace `-D warnings` PASS + `vis-targets --wasm` PASS; macOS `bin/vis-gate-macos --full` final8 PASS 560,4 s (gồm wasm-suite 30/30; log `remote-gate-macos-016-final8.log`, sha256 `b3996f1c…`); Windows `bin/vis-gate-windows --full` final8 PASS (clippy + workspace + host conformance + targets core 49/49, sqlite 48+1 EXPECTED_RED; log `remote-gate-windows-016-final8.log`, sha256 `5136a501…`); `http_bytes` lặp 10/10 PASS trên `psvn`. Các lần đỏ flake trước đó (`st1113` SIGKILL macOS, plugin stress 500 ms, `http_bytes` RST 10053 Windows, `pkg` tmp PID reuse, `http_server` timing) đã được sửa/ghi log trung thực (`ST-1469`..`ST-1478`) hoặc ghi rõ trong journal.

## 2. Hướng dẫn nâng cấp

1. **Không cần `vis migrate`**, không đổi `Cargo`/lock/ABI/VBC1/`Value` 32B. Dự án dùng `v0.15.0` có thể nâng binary `vis` lên bản `0.16.0` mà không sửa mã nguồn.
2. Nếu đang tự parse `multipart/form-data` thủ công: chuyển sang `http.parse_multipart` (lưu ý trả `Err(Error)` dữ liệu, không trap; `filename*`/obs-fold đã hỗ trợ; header CTL bị từ chối).
3. Nếu cần tải nhị phân (ảnh/wasm/tar.gz/chữ ký): dùng `http.get_bytes*` thay vì `http.get`; trong frame async dùng bình thường (không còn lỗi "chưa có reactor bytes").
4. Nếu dùng `ini.parse`/`ini.encode`: file INI chứa NUL nay bị từ chối rõ; giá trị bắt đầu bằng `'` được quote đôi khi encode để roundtrip đúng.
5. Chạy `vis lint --fix` để tự dọn `L003` đơn dòng an toàn; kiểm lại diff trước khi commit.
6. Nếu dùng `vis-state-check` trong CI nội bộ: checker mới sẽ đỏ nếu ai đó đổi `VBC1 VERSION`/plugin ABI/lock mà không cập nhật checker + `VD`/ADR.

## 3. Non-goal/giới hạn còn lại (chưa tuyên bố `1.0.0`)

- Chưa chạy **soak 24h**; fuzz parser/lex/decoder/runtime/TZif/HTTP đã chạy dài (2–8h mỗi loại) nhưng **chưa** fuzz HTTP/2 server, TLS server, VBC1 8h, hay fuzz toàn bộ decoder theo lịch đầy đủ 0.16-4. Soak 10 vòng trên bản `0.16` dev: sau khi sửa các flake `http_server` (`ST-1472`..`ST-1474`), lần 5 đạt **10/10 vòng OK 1008 s** trên `2e11e5dd8` và lần 6 đạt **10/10 OK 1059 s** trên `2fee2f7de` (log `st1479-soak-lan6.log`, sha256 `4f3a60cb…`); 4 lần trước đỏ flake được lưu log trung thực trong journal. **Chưa chạy soak 24h**.
- Chưa chốt các hạng mục ngôn ngữ 0.16-1: `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`for await`, `Decimal`, attribute `@cfg`/`@json`, labeled break/continue, named/default args std, coherence/orphan/object-safety, plugin bytes streaming, debugger DAP/coverage, ViShell job control.
- `http.parse_multipart` chưa nhận phần nhị phân (chỉ `str` UTF-8); `http.get_bytes*` chỉ GET, chưa trả `status`/`headers` kèm bytes; TLS/HTTP2 server chưa có.
- `v0.16.0` **chuẩn bị phát hành** (nhánh `plan/phat-hanh-0x-20261225`, `VD-1056`): sẽ chốt tag `v0.16.0` sau khi đủ cổng Pre-Freeze trên đúng commit phát hành (3-OS native full, clippy workspace, `vis-diff 100k`, WASI, `web-build --apply`, soak 10 vòng, tải lại verify + E2E live, deploy web/live check); không tag `1.0.0`, không retag `v0.1.0..v0.15.0`. Sau `v0.16.0`, chuỗi `0.x` tiếp tục với `v0.17.0` nếu còn thời gian tới 10:00 JST 2026-12-28 (`VD-1054`/`VD-1056`).
