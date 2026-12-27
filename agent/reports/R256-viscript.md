<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R256: `v0.66.0` — kiến trúc & hiệu năng `.len()` chuỗi ASCII nhanh trong interpreter

- **Round:** R256 (nối R255)
- **Mốc mã**: `[ST-00]` `VD-1156`/`ADR-097`, `QUEUE ST-1631..ST-1633`; `6cceece3c` (code); `316940f3d`, `316940f3d` (tài liệu 5 ngữ + sửa static web bản dịch); `cb2ca71fb`, `05f80a28e`, `316940f3d1d33e6c41bd426d0a1a3cc8cc2c004d` (`ST-1633` chuẩn bị + chốt phát hành = tag `v0.66.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.66.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1156`/`VD-1157`): tag annotated `v0.66.0` object `7d669bf0781c431c7fd95147112e28d4d1388e43` trỏ `316940f3d1d33e6c41bd426d0a1a3cc8cc2c004d`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `71b953f428b845651b7804ba5b037cc8443da4ec6b6f785c4a59b426610aa84f`); tải lại verify 13/13 + E2E live PASS; deploy web `build-20261227123336` + live check PASS.

## 1. Bối cảnh & phạm vi

- `crates/vis-interp/src/interp/goi_ham.rs`: nhánh `Value::Str` của đường nhanh `.len()` dùng `is_ascii() ⇒ s.len()`, ngoài ASCII `chars().count()` — đồng bộ VM `try_fast_call_method`; test Unicode `héllo` + ASCII `abc`; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 3`, 21 cặp xen kẽ A=baseline `v0.65.0` vs B=refactor, log `ab-lenascii.log` `1fdf3717…`): `showbench46` `365 → 359 ms` (−1,64%, stdout `29888890`); `listbench47` `110 → 111 ms` (+0,91%, 1 ms, `731224000`); `mapbench` `19 → 19 ms` (0,00%, `15737616`); `opt-bench` `24 → 23 ms` (−4,17%, 1 ms, ngoài phạm vi nên chỉ nhiễu phân giải — báo cáo thật, `38995450`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1631** (`VD-1156`, `ADR-097`): code + test Unicode/ASCII + đo A/B; `vis-interp --lib` 13/13, clippy PASS.
- **ST-1632**: tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.65-len-0.66.md`, static web feature `v0.66.0`; sửa chữ `héllo` có dấu trong static web bản dịch (`316940f3d`) để web-build đa ngữ PASS.
- **ST-1633**: bump `0.66.0`, cache `0.66.0+v066-2026-12-26-0.66-len-ascii-fast-path` + khoá ghim `0a50f4da6fc92363161eeac72f1a0a699a7ee602d8f1c2e83df438c7aaab586f`, Pre-Freeze trên `316940f3d`, tag/push/Release/E2E, deploy web + live check.

## 3. Bằng chứng cổng & phát hành

- **Local `316940f3d`**: gate --fast PASS (`gate-tag.log` `d2d8b4a8…`); clippy PASS (`d7dae192…`); vis-diff 100k `lech=0` (`f13bf4f0…`); workspace PASS (`67012031…`); targets PASS (`a78c20d5…`); web-build PASS (`58f7c243…`: wasm 12328d64… 3.994.443 B, gzip-9 1.389.754 B, search-index 3.375.298 B 269 tài liệu sha d4ff6e87…); self-test PASS (`217f46c0…`).
- **3-OS full**: macOS `mps` PASS lần chạy lại 5947/5947 (3 skipped), 221,9 s (`gate-macos-full.log` `09a24a96…`; lần đầu 1 test `vis-up store::tests::st1113_copy_dir_recursive_chan_tran_tep_va_tong_byte` SIGKILL — log `gate-macos-fail1.log` `d755fe05…` giữ lại, isolated 3/3 PASS `flake-st1113-isolated.log` `91a2ecdd…` rồi chạy lại full PASS); Windows `psvn` PASS (`gate-windows-full.log` `4763ea5e…`); Linux local.
- **Soak 10/10** PASS 1008 s (`soak-10.log` `b190d486…`, `soak-10-stdout.log` `8721c076…`). **Minh bạch**: lần 1 dừng gate-1 do flake `http_shutdown::st1434_graceful_dong_keepalive_nhan_roi_nhanh` (`soak-10-fail1.log` `d3090d79…`, 239 passed/1 failed), chạy riêng 3/3 PASS (`flake-st1434-isolated.log` `b1c36129…`), chạy lại PASS 10/10. **Fuzz ngắn** parser 60 s 7.783.182 ca / 175.893.278 token, lex 30 s 3.129.600 ca / 56.340.073 token, HTTP 60 s 18.674.633 ca — 0 vi phạm. **Chưa chạy soak 24h/fuzz 8h.**
- **Asset & Release**: tag `v0.66.0` object `7d669bf0781c431c7fd95147112e28d4d1388e43` trỏ `316940f3d`; 14 asset ký Ed25519 (`release-assets.log` `35a8430f…`, `SHA256SUMS` `71b953f428b845651b7804ba5b037cc8443da4ec6b6f785c4a59b426610aa84f`, `channel-stable.json` `bb01cccc…`, `.sig` `cab22ab5…`); `sha256sum -c` PASS 13/13 (`release-check.log` `5ce48888…`). GitHub Release `Latest` 14 asset lúc `2026-12-27T03:33:13Z` (`gh-release-create.log` `73e6ea05…`), tải lại verify 13/13 (`dl-verify.log` `5ce48888…`), E2E live `visup/vis 0.66.0` + `showbench46.vis` → `29888890` (`live-release-e2e.log` `fb60f03c…`).
- **Web**: deploy `build-20261227123336` (`web-deploy.log` `47f5596c…`), live check PASS (`web-live-check-0660.log` `c3016c89…`): 5 ngữ home 200/23 chỗ `0.66.0`/0 chỗ `0.65.0`, reference 5 ngữ `ViScript 0.66.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `12328d64…`/search-index `3.375.298 B` sha `d4ff6e87…` khớp local, `/docs/nang-cap-0.65-len-0.66` 200, `/search` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu `.len()` có đối số hay ASCII trong VM (VM đã tối ưu); chưa cache literal; non-goal `v0.65.0` giữ nguyên; chưa chạy soak 24h/fuzz HTTP/2/TLS; ghim `rusqlite =0.37.0`; không `vis migrate`; không tag `1.0.0`.

## 5. Tệp thay đổi chính

`crates/vis-interp/src/interp/goi_ham.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `docs/adr/ADR-097-len-ascii-fast-path.md`; `docs/vi/nang-cap-0.65-len-0.66.md`; README/docs/SPEC/COMPATIBILITY/CHANGELOG/VISUP + static web 5 ngữ; `agent/{QUEUE,DECISIONS,DECISIONS-INDEX,ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH}.md`; `agent/JOURNAL/2026-12-26-v0.66.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố cổng chưa chạy.
