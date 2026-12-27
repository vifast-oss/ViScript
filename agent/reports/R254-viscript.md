<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R254: `v0.64.0` — kiến trúc & hiệu năng đường nhanh `.len()` không đối số

- **Round:** R254 (nối R253)
- **Mốc mã**: `[ST-00]` `VD-1152`/`ADR-095`, `QUEUE ST-1625..ST-1627`; `0390dd3fb` (code); `0859d1516` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.63-len-0.64.md`, static web); `92197062e`, `67dac2ce4`, `67dac2ce407c450fe15860fee6e771df617f1394` (`ST-1627` chuẩn bị + chốt phát hành = tag `v0.64.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.64.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1152`/`VD-1153`): tag annotated `v0.64.0` object `63859872c3d43f6546cf45eefae8e96eae52b390` trỏ `67dac2ce407c450fe15860fee6e771df617f1394`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `bbfd4e0451b10d2639efe5b99532e45371e5da89eb46e9f7029ffc1241016b41`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227104201` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: trong `eval_call`, sau eval receiver, `.len()` không đối số trên `str` (`chars().count()`), `bytes`/`list`/`map`/`set` (`len()`) trả trực tiếp `Int`; bỏ dispatch `builtin::method` + `Vec` đối số; kiểu khác/đối số khác rơi đường cũ; VM không đổi; test mới Unicode/bytes/list/map.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.63.0` vs B=refactor, log `ab-lenfast.log` `e2459d77…`): `showbench46` `403 → 369 ms` (−8,44%, stdout `29888890`); `listbench47` `108 → 108 ms` (0,00%, `731224000`); `opt-bench` `23 → 23 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1625** (`VD-1152`, `ADR-095`): code + test Unicode/bytes/list/map + đo A/B; `vis-interp --lib` 12/12, clippy PASS.
- **ST-1626**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.63-len-0.64.md`, static web feature `v0.64.0`; API giữ 665/35.
- **ST-1627**: bump `0.64.0`, cache `0.64.0+v064-2026-12-26-0.64-len-method-fast-path` + khoá ghim `06af7d60a68ef3a07e8b335069060d133d4283144569418230a1ea6fdbe9dfc4`, Pre-Freeze trên `67dac2ce4`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `67dac2ce4`**: gate --fast PASS (`gate-tag.log` `ca5c0f6f…`); clippy PASS (`da0b57af…`); vis-diff 100k `lech=0` (`1b5a96b6…`); workspace PASS (`8de75e92…`); targets PASS (`a78c20d5…`); web-build PASS (`32fa1412…`: wasm 6b856916… thô 4.720.599 B → strip 3.995.392 B, gzip-9 1.390.582 B, search-index 3.353.778 B 265 tài liệu sha 54eb9694…); self-test PASS (`b2ad51bd…`).
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5946/5946 (3 skipped), 223,4 s (`gate-macos-full.log` `fcdbaf79…`); Windows `psvn` PASS ngay lần đầu (`gate-windows-full.log` `319afd2b…`); Linux local.
- **Soak 10/10** PASS 1003 s (`soak-10.log` `d8b003cc…`, `soak-10-stdout.log` `e6aecf97…`), không flake. **Fuzz ngắn** parser 60 s 7.725.249 ca / 174.585.217 token, lex 30 s 3.161.344 ca / 56.915.490 token, HTTP 60 s 18.479.280 ca — 0 vi phạm (`fuzz-parse-60s.log` `7619aa8e…`, `fuzz-lex-30s.log` `bebdc50f…`, `fuzz-http-60s.log` `679b4137…`). **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.64.0` object `63859872c3d43f6546cf45eefae8e96eae52b390` trỏ `67dac2ce4`; 14 asset ký Ed25519 (`release-assets.log` `44892d66…`, `SHA256SUMS` `bbfd4e0451b10d2639efe5b99532e45371e5da89eb46e9f7029ffc1241016b41`, `channel-stable.json` `e1b3e13c…`, `.sig` `76aeaa94…`; archive Linux `be28405b…` 9,360,512 B, macOS arm `6450624f…` 8,331,732 B, macOS x64 `2f89644d…` 8,981,844 B, Windows `56ea8f88…` 9,008,999 B, VSIX `33fc7e1e…` 479,856 B); `sha256sum -c` PASS 13/13 (`release-check.log` `2cdc49f1…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T01:41:37Z` (`gh-release-create.log` `208d1a20…`), tải lại verify 13/13 (`dl-verify.log` `2cdc49f1…`), E2E live `visup/vis 0.64.0` + `showbench46.vis` → `29888890` (`live-release-e2e.log` `0a7c8ffb…`).
- **Web**: deploy `build-20261227104201` (`web-deploy.log` `c049183c…`), live check PASS (`web-live-check-0640.log` `2ad72771…`): 5 ngữ home 200/23 chỗ `0.64.0`/0 chỗ `0.63.0`, reference 5 ngữ `ViScript 0.64.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `6b856916…`/search-index `3.353.778 B` sha `54eb9694…` khớp local, `/docs/nang-cap-0.63-len-0.64` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `.len()` có đối số hay phương thức khác; chưa cache literal; non-goal `v0.63.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-095-len-method-fast-path.md`; `docs/vi/nang-cap-0.63-len-0.64.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.64.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
