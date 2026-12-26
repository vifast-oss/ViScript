<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R246: `v0.56.0` — kiến trúc & hiệu năng tách `charge` thành fast path inline + `charge_cham`

- **Round:** R246 (nối R245)
- **Mốc mã**: `[ST-00]` `VD-1136`/`ADR-087`, `QUEUE ST-1601..1603`; `a27a627ad` (code); `b656a6f5e` (tài liệu 5 ngữ, `docs/vi/nang-cap-0.55-len-0.56.md`, static web); `0d6dd73e8`, `6108e3c15`, `6108e3c15c1eff6b3f84d085df540bf39ac8cab9` (`ST-1603` chuẩn bị + chốt phát hành = tag `v0.56.0`).
- **Ngày:** 2026-12-26
- **Trạng thái:** **`v0.56.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1136`/`VD-1137`): tag annotated `v0.56.0` object `bcdad59ad6577538c2d35c6d94bf63570f4a4490` trỏ `6108e3c15c1eff6b3f84d085df540bf39ac8cab9`; GitHub Release `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `94af7cffcf98e83ba77da344c861b80e3e8a185b4a0b154c91f58a32bbb85dec`); tải lại verify 13/13 + E2E live PASS; web `build-20261227033303` healthy + live check PASS. Bản **kiến trúc & hiệu năng, không đổi API/ABI/format**, không `vis migrate`; chỉ tag `v0.56.0`, không tag `1.0.0`; không retag `v0.1.0..v0.55.0`.

## 1. Bối cảnh & phạm vi

- `Interp::charge` `#[inline]` chỉ kiểm `!budget_on && worker_budget.is_none()` → `None`; nhánh còn lại gọi `charge_cham` `#[inline(never)]` giữ nguyên worker lease/`fee::charge`/trap. Fast path đủ nhỏ để inline tại call-site, bỏ hẳn lời gọi hàm mỗi nút/stmt khi ngân sách tắt; VM không đổi.
- Bất biến `API-STD = 665/35`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, ghim `rusqlite =0.37.0`; 0 `unsafe`, 0 dependency mới.
- Đo A/B thật (binary release, `taskset -c 2`, 11 cặp xen kẽ A=baseline `v0.55.0` vs B=refactor, log `ab-chargesplit.log` `e6d4b0d0…`): `listbench47` `126 → 120 ms` (−4,76%, stdout `731224000`), `showbench46` `546 → 511 ms` (−6,41%, `29888890`), `opt-bench` `31 → 29 ms` (−6,45%, `38995450`), `mapbench` `27 → 25 ms` (−7,41%, `15737616`); stdout khớp mọi lượt.

## 2. Kết quả theo lát

- **ST-1601** (`VD-1136`, `ADR-087`): code + test + đo A/B; `vis-interp --lib` 10/10, clippy PASS, workspace/cli_it PASS.
- **ST-1602**: tài liệu kiến trúc & hiệu năng 5 ngữ + upgrade guide `docs/vi/nang-cap-0.55-len-0.56.md`, static web feature; `./vis-dev check` PASS.
- **ST-1603**: bump `0.56.0`, cache `0.56.0+v056-2026-12-26-0.56-charge-fastpath-inline-split` + khoá ghim `3c13a22ac1fec965bc89fda820157666a6b8acf2733280e80ae41720ee14ed84`, Pre-Freeze trên `6108e3c15`, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Local `6108e3c15`**: gate --fast PASS (`gate-tag.log` `93559fc5…`); clippy PASS (`0e42ffa5…`); vis-diff 100k `lech=0` (`8b672e74…`); workspace PASS (`a63a6300…`); targets PASS (`a78c20d5…`); web-build PASS (wasm `f20798fa1f015722e4bbd0202b3c7ff49aec844a93ab41a9de429c63ef539e71`, thô 4.721.650 B → strip 3.992.454 B, gzip-9 đóng gói 1.389.101 B, search-index `3.276.178 B` 249 tài liệu sha `32442105…`; `58600c87…`); self-test PASS. **Chưa chạy soak 24h**.
- **3-OS full**: macOS `mps` PASS ngay lần đầu 5943/5943 (3 skipped), 223,5 s (`gate-macos-full.log` `8a90f726…`); Windows `psvn` PASS ngay lần đầu 91 suite (`gate-windows-full.log` `759a6876…`); Linux local PASS.
- **Soak 10/10** PASS 1011 s (`soak-10.log` `e58fcbce…`, `soak-10-stdout.log` `31c7bd0f…`) ở lần 3. Lần 1 treo `http_signal::st1436_sigint_sigterm_drain_http_serve` (VM TERM) bị dừng thủ công (`soak-10-flake1.log`); lần 2 flake `st844b2_scope_huy_anh_em_khong_loi_final_join` in thêm `9` dưới tải (`soak-10-flake2.log`); chạy riêng 3/3 PASS (`flake-isolated56.log` `51b03e58…`, `flake-isolated56b.log` `d0961f8f…`). **Fuzz ngắn** parser 60 s 7.634.248 ca / 172.528.509 token, lex 30 s 3.134.208 ca / 56.422.676 token, HTTP 60 s 18.387.965 ca — 0 vi phạm.
- **Asset & Release**: tag `v0.56.0` object `bcdad59ad6577538c2d35c6d94bf63570f4a4490` trỏ `6108e3c15`; 14 asset ký Ed25519 (`release-assets.log` `c5d8d232…`, `SHA256SUMS` `94af7cffcf98e83ba77da344c861b80e3e8a185b4a0b154c91f58a32bbb85dec`, `channel-stable.json` `6c2331fe…`, `.sig` `76dc6844…`; archive Linux `8998a1ca…` 9,360,264 B, macOS arm `14b4bc0e…` 8,330,977 B, macOS x64 `0f8ff41d…` 8,985,507 B, Windows `ee4d37f7…` 9,009,982 B, VSIX `4f88499a…`); `sha256sum -c` 13/13 PASS; GitHub Release `Latest` 14 asset (`publishedAt 2026-12-26T18:32:14Z`); tải lại verify 13/13 + khớp local (`dl-verify.log` `f83c0aaa…`); E2E live PASS (`visup 0.56.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.56.0`, `listbench.vis` → `16242400`).
- **Web**: deploy `build-20261227033303` (`web-deploy.log` `bbf79bc0…`), live check PASS (`web-live-check-0560.log` `40bc2658…`): 5 ngữ home 200/23 chỗ `0.56.0`/0 chỗ `0.55.0`, reference 5 ngữ `ViScript 0.56.0 (phát hành 2026-12-26)`/665/`std/time`, `/healthz {"ok":true}`, wasm `f20798fa…`/search-index `3.276.178 B` sha `32442105…` khớp local, `/docs/nang-cap-0.55-len-0.56` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Không thêm API mới, không đổi semantics; chưa tối ưu nhánh ngân sách bật/worker; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; non-goal `v0.55.0` giữ nguyên; chưa chạy soak 24h, fuzz HTTP/2/TLS server; không tag `1.0.0` (`VD-1054`).

## 5. Tệp thay đổi chính

`crates/vis-interp/src/frame/core.rs`; `crates/vis-loader/src/cache.rs`; `crates/vis-cli/tests/cli_it/st289_version.rs`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `agent/API-STD.txt` (giữ 665/35); `docs/adr/ADR-087-charge-fastpath-inline-split.md`; docs 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.55-len-0.56.md`; `web/server/static/*/{index.html,guide/reference.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-26-v0.56.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): tiếp tục các vòng tập trung **kiến trúc & hiệu năng**, đo A/B thật, giữ bất biến API 665/35 và các cổng; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống.
