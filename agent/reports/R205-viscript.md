<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R205: `v0.15.0` — Hardening & production readiness, phát hành và các lát hướng `0.16.0` (`http.parse_multipart`, fold VM, hardening multipart)

- **Round:** R205 (nối R204)
- **Mốc mã:** `b17e4f37a` (`[ST-1446]`), `630257399` (`[ST-1447]` chốt tài liệu phát hành = tag `v0.15.0`), `793aa8949`/`6676e70e7` (`[ST-1449]`), `79237a307` (`[ST-1450]`), `a58ac5e77` (`[ST-1451]`), HEAD báo cáo `fe5ec94c5528b7c7074a877d871094132fd65c18`.
- **Ngày:** 2026-12-21
- **Trạng thái:** **`v0.15.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1040`/`VD-1041`): tag annotated `v0.15.0` object `73dae300fa4a24936292a51c42259a207d767a2e` trỏ `630257399c3dcc2f857f2ffe7ac1b14bf459391c`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.15.0 14 asset ký Ed25519 (`SHA256SUMS` `2931f1fa…`); tải lại verify 13/13 + E2E live PASS; web `build-20261221125458` healthy + live check 5 ngữ/reference 594/`std/time`/wasm `5f909ed6…`/`/healthz` PASS. Bản **hardening & production readiness** additive, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.15.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.14.0`. Sau phát hành: `ST-1449` thêm `http.parse_multipart` (`API-STD = 595/35`); `ST-1450` tối ưu `stream.fold` VM (~−28% `streambench`); `ST-1451` hardening multipart (64 tham số/header + 400 ca rác PRNG).

## 1. Bối cảnh & phạm vi

Theo `VD-1014`/`VD-1040`, `v0.15.0` là bản hardening & production readiness hướng `1.0.0` (additive): `select:`, `Error.kind`/`code`/context, `std/sync` 26 hàm, `defer` trap, Drop lặp/CycleTracker `ref`, stream `zip`/`try_*`/`flat_map`, SSRF guard, HTTP SSE/drain/poll thích nghi/tín hiệu/huỷ hợp tác, plugin ABI v3 fuel/memory + stress 100 plugin, tooling/REPL/wasm. Các non-goal giữ nguyên trong CHANGELOG/COMPATIBILITY/upgrade guide (`bounded blocking pool`, `Future` lười trong `select`, multipart nhị phân, attribute, labeled break, TLS/HTTP2 server, `Decimal`, plugin bytes streaming, DAP/coverage, ViShell job control; chưa chạy soak 24h/fuzz 8h).

## 2. Kết quả theo lát

- **ST-1446**: ổn định test `http_signal` macOS — đồng bộ dòng `SPIN` trên stderr trước khi gửi `SIGTERM` + `--unlimited-budget`; `http_signal` 4/4 PASS; 3-OS full PASS trên `b17e4f37a`.
- **ST-1447**: chốt tài liệu phát hành ngày 2026-12-21, trạng thái đã phát hành ở COMPATIBILITY/SPEC/upgrade guide/README 5 ngữ/static web; chuyển tag `630257399`.
- **ST-1448**: phát hành `v0.15.0`: build 4 host + VSIX `4efa1cf6…`, ký Ed25519 14 asset (`SHA256SUMS` `2931f1fa…`, `channel-stable.json` `f9dfffaf…`, `.sig` `a460ecdf…`), tag/push, Release `Latest` 14 asset, tải lại verify 13/13, E2E live (`visup/vis 0.15.0`, verify ok 3 tệp), deploy web `build-20261221125458` + live check PASS.
- **ST-1449** (`VD-1043`, `ADR-046`): thêm `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` parse `multipart/form-data` văn bản — mỗi phần `{name, filename, content_type, body}` (`str`), boundary RFC 2046, `Content-Disposition: form-data` (cần `name`), preamble/epilogue; lỗi data trả `Err` không trap; `API-STD = 595/35` (`595 = 260 Result + 64 Option + 271 không kênh`), reference 5 ngữ/SPEC/COMPATIBILITY/docs 5 ngữ/CHANGELOG/ADR-046 đồng bộ.
- **ST-1450** (`VD-1044`): `Host::call_2` + `TinyLambda::Add2/Sub2/Mul2` cho `stream.fold` VM (Int checked, fallback byte-exact cho tràn/float/closure khác mẫu); A/B `streambench` VM median `88 → 63 ms` (~−28%, 5 cặp xen kẽ `taskset -c 4`; interp không đổi ngoài nhiễu).
- **ST-1451** (tiếp `VD-1043`): giới hạn 64 tham số/header `Content-Type`/`Content-Disposition` chống quét bậc hai; test 400 ca rác PRNG tất định không panic; sửa `CHANGELOG` ghi đúng nhãn cache `v015-2026-12-20-…` (code không đổi).

## 3. Bằng chứng cổng & phát hành

- **Trên tag `630257399`**: `./vis-dev gate --fast` PASS (`release-015-gate-tag.log` `1d062a10…`); clippy workspace `-D warnings` PASS (`2f2235af…`); web-build `--apply` PASS (wasm `5f909ed6…`, gzip-9 `1.369.143 B`); 3-OS native full macOS `e7d5549e…` (274 s, WASI suite 30/30), Windows `0f061931…`, Linux local.
- **Bền/fuzz 0.15**: soak 10/10 vòng OK 965 s; parser 300 s 37.697.010 ca + lex 60 s 6.191.872 ca 0 vi phạm/0 hỏng; lex fuzz giờ cao điểm 30 phút (seed `20261221`): 127.768.576 ca / 2.300.195.149 token / 25/25 kind / 0 hỏng (`peak-015-fuzz-lex-30m.log` `a725c56c…`); parser fuzz 2h đang chạy khi lập báo cáo (kết quả ghi ở journal khi xong). **Chưa chạy soak 24h/fuzz 8h**.
- **ST-1449**: unit 3/3, CLI parity, `stdid_tests` 5/5, `stdlib_ty` 66/66, `host_parity` 15/15, `fmt_doc_v13` 23/23; gate `ad9f0f76…`; vis-diff `99cb2734…`; workspace test `dc422b08…`.
- **ST-1450**: gate `1d21e38b…`; vis-diff `30766747…`; workspace rerun2 `d5d40d65…`.
- **ST-1451**: unit 4/4; gate `14517f55…`; vis-diff `43293bbf…`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h/fuzz 8h. `http.parse_multipart` chỉ phần văn bản UTF-8 (chưa hỗ trợ nhị phân/`filename*`/obs-fold/streaming). Các non-goal khác của `v0.15.0` giữ nguyên; `v0.16.0` chưa chốt tag; `1.0.0` chưa xét. Flake cũ `cache_fastpath`/`http_server` dưới tải song song được ghi trung thực trong journal (chạy cô lập/rerun PASS, không che).

## 5. Tệp thay đổi chính

`crates/vis-runtime/src/stdlib/http_multipart.rs`; `crates/vis-hir/src/stdlib/{registry.rs,ty.rs}`; `crates/vis-runtime/src/builtin/{host.rs,method/stream.rs}`; `crates/vis-vm/src/vm/{fast_code.rs,host.rs}`; tests `http_multipart.rs`, `stream_adapters.rs`; `agent/API-STD.txt`; docs 5 ngữ/reference/SPEC/COMPATIBILITY/CHANGELOG/ADR-046; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journals `2026-12-21-v0.15.0-release.md`, `2026-12-21-016-trien-khai.md`.

## 6. Việc tiếp theo

Tiếp tục hướng `0.16.0` tới mốc dừng **10:00 JST thứ Ba 2026-12-22** (`VD-1042`): ưu tiên refactor/cần LLM vào giờ thấp điểm, chạy nặng 0-LLM (fuzz/soak/gate) giờ cao điểm; tiếp tục P1 (attribute/labeled break, blocking pool, plugin bytes streaming, named args, Decimal...), tích luỹ soak 24h/fuzz dài, không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
