<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R265: `v0.75.0` — kiến trúc & hiệu năng đường nhanh `str.starts_with`/`str.ends_with` một đối số

- **Round:** R265 (nối R264)
- **Mốc mã**: `[ST-00]` `VD-1174`/`ADR-106`, `QUEUE ST-1658..ST-1660`; `19910382f` (code); `0b0e112e2` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.74-prefix-0.75.md`, static web); `37a37213c`, `fb4bde0fd`, `fb4bde0fd99e36a81799dc35088de10b95327545` (`ST-1660` chuẩn bị + chốt phát hành = tag `v0.75.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.75.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1174`/`VD-1175`): tag annotated `v0.75.0` object `76e30798f66f2d0f71668e9cfdadef35a827c3fd` trỏ `fb4bde0fd99e36a81799dc35088de10b95327545`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `9539192cd37f14cb23f5cd48690350d46065d74c864cfb3dbd270dbfceac6213`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227204236` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: mở rộng helper `str_contains_nhanh` nhận `name` (`contains`/`starts_with`/`ends_with`) — eval arg một lần, `Bool`, sai kiểu rơi `builtin::method` giữ trap, bỏ hai `format!` R5c + `Vec` args; test mới `st1658_str_starts_ends_nhanh`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.74.0` vs B=refactor, log `ab-strstarts.log` `afdc1af1…`): `strstarts` `112 → 56 ms` (−50,00%, `300000`); `strends` `110 → 54 ms` (−50,91%, `300000`); `strcontains` `93 → 93 ms` (0,00%, `500000`); `listbench47` `107 → 107 ms` (0,00%, `731224000`); `showbench46` `355 → 360 ms` (+1,41%, 5 ms layout — báo cáo thật, `29888890`); `pushbench` `75 → 76 ms` (+1,33%, 1 ms, `500000`); `setaddbench` `38 → 38 ms` (0,00%, `200000`); `mapinsbench` `66 → 66 ms` (0,00%, `200000`); `opt-bench` `24 → 24 ms` (0,00%, `38995450`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1658** (`VD-1174`, `ADR-106`): mở rộng helper + test; `vis-interp --lib` 21/21, clippy PASS.
- **ST-1659**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.74-prefix-0.75.md`, static web feature `v0.75.0`; API giữ 665/35.
- **ST-1660**: bump `0.75.0`, cache `0.75.0+v075-2026-12-26-0.75-str-prefix-suffix-fast-path` + khoá ghim `fba2c1e812cdf6207593bfe757be70c4a71b3aed97e83f2ad3bb62886927dbc2`, Pre-Freeze trên `fb4bde0fd`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `fb4bde0fd`**: gate --fast PASS (`gate-tag.log` `f25de70b…`); clippy PASS (`662ab2b0…`); vis-diff 100k `lech=0` (`571267fd…`); workspace PASS (`73e1fb3b…`); targets PASS (`a78c20d5…`); web-build PASS (`63cc47de…`: wasm 5371ba28… thô 4.730.146 B → strip 4.000.267 B, gzip-9 1.392.283 B, search-index 3.482.964 B 287 tài liệu sha c19cd75e…); self-test PASS (`8b391c64…`).
- **3-OS full**: macOS `mps` PASS 5956/5956 (3 skipped), 220,8 s (`gate-macos-full.log` `68d2ec4f…`); Windows `psvn` PASS (`gate-windows-full.log` `a4e39add…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `67551d47…`, `soak-10-stdout.log` `1eb6dc07…`). **Fuzz ngắn** parser 60 s 7.628.816 ca / 172.406.844 token, lex 30 s 3.099.136 ca / 55.792.738 token, HTTP 60 s 18.330.715 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.75.0` object `76e30798f66f2d0f71668e9cfdadef35a827c3fd` trỏ `fb4bde0fd`; 14 asset ký Ed25519 (`release-assets.log` `60591b00…`, `SHA256SUMS` `9539192cd37f14cb23f5cd48690350d46065d74c864cfb3dbd270dbfceac6213`, `channel-stable.json` `a7ba2f3c…`, `.sig` `b5a51fe4…`); `sha256sum -c` PASS 13/13 (`release-check.log` `a76314b4…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T11:42:18Z` (`gh-release-create.log` `226e1509…`), tải lại verify 13/13 (`dl-verify.log` `a76314b4…`), E2E live `visup/vis 0.75.0` + `strstarts` → `300000` (`live-release-e2e.log` `a919cba7…`).
- **Web**: deploy `build-20261227204236` (`web-deploy.log` `bdb14e8a…`), live check PASS (`web-live-check-0750.log` `37c00a04…`): 5 ngữ home 200/23 chỗ `0.75.0`/0 chỗ `0.74.0`, reference 5 ngữ `ViScript 0.75.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `5371ba28…`/search-index `3.482.964 B` sha `c19cd75e…` khớp local, `/docs/nang-cap-0.74-prefix-0.75` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.split`, `bytes.starts_with`, …) hay arity/named khác; `showbench46` +1,41% (5 ms layout) và `pushbench` +1,33% (1 ms) báo cáo thật; non-goal `v0.74.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-106-str-prefix-suffix-fast-path.md`; `docs/vi/nang-cap-0.74-prefix-0.75.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.75.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
