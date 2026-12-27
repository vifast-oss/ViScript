<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R266: `v0.76.0` — kiến trúc & hiệu năng đường nhanh `str.is_ascii()` không đối số

- **Round:** R266 (nối R265)
- **Mốc mã**: `[ST-00]` `VD-1176`/`ADR-107`, `QUEUE ST-1661..ST-1663`; `72f180280` (code); `19bf421db` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.75-isascii-0.76.md`, static web); `dabdad838`, `7323e55da`, `7323e55da27df80305ff96833d80609886dec1b9` (`ST-1663` chuẩn bị + chốt phát hành = tag `v0.76.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.76.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1176`/`VD-1177`): tag annotated `v0.76.0` object `049b7e9fea8f99f6c6d6e5386ffda2f5b540c16d` trỏ `7323e55da27df80305ff96833d80609886dec1b9`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `4d0175e34b84c2aab443451427930119b83db239a8ab77269be73c812ecdbf8d`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227214303` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: nhánh nhanh trong `eval_call` cho `str.is_ascii()` không đối số → `Bool(s.is_ascii())`, bỏ hai `format!` R5c + `Vec` args + dispatch; test mới `st1661_str_is_ascii_nhanh`; VM không đổi; 0 `unsafe`, 0 dependency mới.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.75.0` vs B=refactor, log `ab-isascii.log` `35e7796c…`): `strascii` `97 → 45 ms` (−53,61%, `300000`); `strstarts` `54 → 54 ms` (0,00%); `strends` `54 → 54 ms` (0,00%); `strcontains` `92 → 91 ms` (−1,09%, 1 ms); `listbench47` `110 → 111 ms` (+0,91%, 1 ms); `showbench46` `363 → 368 ms` (+1,38%, 5 ms layout — báo cáo thật); `pushbench` `76 → 76 ms` (0,00%); `setaddbench` `38 → 37 ms` (−2,63%, 1 ms); `mapinsbench` `71 → 71 ms` (0,00%); `opt-bench` `25 → 25 ms` (0,00%); `mapbench` `21 → 21 ms` (0,00%); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1661** (`VD-1176`, `ADR-107`): nhánh nhanh + test; `vis-interp --lib` 22/22, clippy PASS.
- **ST-1662**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.75-isascii-0.76.md`, static web feature `v0.76.0`; API giữ 665/35.
- **ST-1663**: bump `0.76.0`, cache `0.76.0+v076-2026-12-26-0.76-str-is-ascii-fast-path` + khoá ghim `ebac02375ba8907828496142c99616d5b55554ec6283868d9bc7c662bfa2f68b`, Pre-Freeze trên `7323e55da`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `7323e55da`**: gate --fast PASS (`gate-tag.log` `95563501…`); clippy PASS (`1b2fc793…`); vis-diff 100k `lech=0` (`db531e63…`); workspace PASS (`2c002594…`); targets PASS (`a78c20d5…`); web-build PASS (`5b08d6ca…`: wasm 50b7149f… thô 4.730.791 B → strip 4.000.625 B, gzip-9 1.392.489 B, search-index 3.494.046 B 289 tài liệu sha fc5da066…); self-test PASS (`f8ce849e…`).
- **3-OS full**: macOS `mps` PASS 5957/5957 (3 skipped), 219,5 s (`gate-macos-full.log` `984a541d…`); Windows `psvn` PASS (`gate-windows-full.log` `45718c7e…`); Linux local.
- **Soak 10/10** PASS (`soak-10.log` `449d9026…`, `soak-10-stdout.log` `89dbb607…`). **Fuzz ngắn** parser 60 s 7.658.458 ca / 173.076.285 token, lex 30 s 3.110.912 ca / 56.003.756 token, HTTP 60 s 18.298.466 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.76.0` object `049b7e9fea8f99f6c6d6e5386ffda2f5b540c16d` trỏ `7323e55da`; 14 asset ký Ed25519 (`release-assets.log` `b70a9581…`, `SHA256SUMS` `4d0175e34b84c2aab443451427930119b83db239a8ab77269be73c812ecdbf8d`, `channel-stable.json` `2d67b31a…`, `.sig` `4612bbca…`); `sha256sum -c` PASS 13/13 (`release-check.log` `a691d540…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T12:42:40Z` (`gh-release-create.log` `a82b9e2f…`), tải lại verify 13/13 (`dl-verify.log` `a691d540…`), E2E live `visup/vis 0.76.0` + `strascii` → `300000` (`live-release-e2e.log` `20c711e6…`).
- **Web**: deploy `build-20261227214303` (`web-deploy.log` `1912e284…`), live check PASS (`web-live-check-0760.log` `a1feecf1…`): 5 ngữ home 200/23 chỗ `0.76.0`/0 chỗ `0.75.0`, reference 5 ngữ `ViScript 0.76.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `50b7149f…`/search-index `3.494.046 B` sha `fc5da066…` khớp local, `/docs/nang-cap-0.75-isascii-0.76` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu các std method khác (`str.trim`, `bytes.is_ascii`, …) hay args/named khác; `showbench46` +1,38% (5 ms layout), `listbench47` +0,91% (1 ms), `strcontains` −1,09% (1 ms), `setaddbench` −2,63% (1 ms) báo cáo thật; non-goal `v0.75.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-107-str-is-ascii-fast-path.md`; `docs/vi/nang-cap-0.75-isascii-0.76.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.76.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
