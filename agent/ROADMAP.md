<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP bàn giao — dòng ViScript

> **TRẠNG THÁI HIỆN HÀNH — 2026-12-17 (`VD-929`)**: **`v0.8.0` ĐÃ PHÁT HÀNH** (tag `v0.8.0` @ `ffe0a462`, 2026-12-17; `CHANGELOG.md`/`docs/COMPATIBILITY.md` là nguồn phát hành). `main` HEAD `f7af3710` hậu v0.8.0: `0.9-0` DONE, `0.9-A` DONE toàn bộ (`ST-1233`..`ST-1238`; `ST-1239` CLI/up/pkg/host; `ST-1240` frontend/runtime; `ST-1241` lõi nóng VM/interp + A/B ≤2% + vis-targets/WASI/R186); `0.9-B` DONE toàn bộ: B1 `ST-1242` DONE (catalog 625 mẫu 5 ngữ Tier-1 + audit raw-string = 0), B2 `ST-1243` DONE (tag `[proc.spawn.*]`, `/bin/kill` trực tiếp không shell, test HTTPS sparse Ed25519 + xoay khoá), B3 `ST-1244` DONE (`completion powershell`, xác nhận REPL/dry-run/LSP parity), B4 `ST-1245` DONE (kiểm toán error model 181 Result/64 Option/216 plain + 20 hàm Result Err dữ liệu; `vis doc --std --lang` 5 ngữ; web-sync 461/461; chốt Sóng `R187`). **Đích kế tiếp: `v0.9.0`** (0.9-C Pre-Freeze + phát hành; `v0.8.1` chỉ cho hotfix lỗi sản phẩm). Đọc [`ACTIVE.md`](ACTIVE.md), [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) (§4c), [`DECISIONS.md`](DECISIONS.md) (`VD-927..929`).

> **KẾ HOẠCH BÀN GIAO AGENT 2 (`VD-892..927`, cập nhật 2026-12-16)**: `v0.6.0` đã phát hành (`ST-862`) → **Pha 4A + `ST-872b` + Pha 4B (`R176`) + Pha 5 Hệ sinh thái sạch (`ST-878..880c`, `R177..R180`, `ADR-026`) + `ST-880d` (`15f08a52`, `R181`/`VD-910`) + `ST-881` (`311a18e9`, `R182`/`VD-911`: Pre-Freeze `v0.7.0`) + `ST-882` (`568efd4b`, `R183`/`VD-912`: phát hành `v0.7.0`) ĐÃ XONG**. Sóng cứng hoá hậu phát hành ST-993..1166 ĐÃ ĐÓNG (`R185`/`VD-926..927`); `VD-927` chốt kế hoạch `v0.8.0` (mở khoá ST-950b/972, phá vỡ tương thích 0.7 được phép); không nhảy v1.0.0 khi chưa duyệt. Lộ trình Chặng 0–4 ở §2 giữ lịch sử.

## 1. Mốc hiện hành

- **`main`**: **`R185` — Sóng cứng hoá hậu `v0.7.0` (`ST-993..1166` DONE; `VD-926..927`): 185 commit vá/cứng hoá/HTTP/TOML/LSP/gói/công cụ + kế hoạch `v0.8.0`; trước đó **`R184` (`ST-883..984` DONE; `VD-913..925`): 70 commit**; trước đó **`R183` — Phát hành `v0.7.0` (`ST-882` DONE; `VD-912`)**: build 4 host + VSIX, 13 asset `visup-channel2` SHA256 12/12, tag annotated `v0.7.0` + GitHub Release Latest, smoke 3 máy Linux/macOS arm64+Rosetta/Windows PASS, web `build-20261215185757` 5 ngữ `v0.7.0`; trước đó **`R182` — Pre-Freeze `v0.7.0` (`ST-881` DONE; `VD-911`)**: bump `0.7.0`, `PHIEN_BAN` mới, `COMPATIBILITY`/`CHANGELOG`, tài liệu/web 5 ngữ, rà soát Module v2.1 23 tệp/42 dòng, vá cổng 3-OS/WASI; 3-OS gates PASS, soak 10/10 vòng PASS, fuzz parser 300s+60s 0 vi phạm, `vis-diff 100k lech=0`; `ST-882` READY phát hành `v0.7.0`. **`v0.6.0` phát hành 2026-12-14** (`VD-887`, `ST-862`, tag annotated tại `6bd68c8e`; Release Latest 13 asset; smoke Linux + macOS arm64/Rosetta + Windows; web deploy `build-20261215022302`; `1420` hàng QUEUE cuối `ST-882` BLOCKED, hoàn tất gần nhất `ST-878` DONE; `API-STD = 457/29`; `PHIEN_BAN = 0.6.0+v060-2026-12-14-asyncv2-perf-pha7-st861`). **R175** — Pha 4A Ngôn ngữ & DX đóng (`ST-868..872` DONE; `VD-895`): Module v2 lõi + công cụ/di chuyển sạch, `vis test`/`pub(test)`, Warning `VS0417`/`0418` + `MsgId` 100% + `long_help` `zh`/`ko` (`API-CODES 59`), Generic derives/`Node[T]?`/`from_json[T]`, upcast `T→dyn Trait` & tầm nhìn `const`/alias/newtype/enum; **ST-872b** (`081f63bd`, `VD-896`) Module v2.1 `/` thống nhất + `pub use`/`pub from` facade + migrate sạch; **ST-873** (`b153395b`, `VD-897`/`ADR-027`) CSPRNG Windows `ring`, `fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out` + `ProcOut`; **ST-874** (`af2c5ab5`, `VD-898`/`ADR-028`) `fs.read_lines_stream`/`csv.stream`/`json.decode_lines_stream`; **ST-875** (`7887144a`, `VD-899`/`ADR-029`) `std/bit` 7 phép bit + 12 hàm `bytes` endian; **ST-876** (`133c4a53`, `VD-900`/`ADR-030`) `sqlite.transaction`/`as_bool`/`row_map`; **ST-877** (`dd8f66d0`, `VD-901`/`ADR-031`) `fs.temp_dir`/`temp_file`, `proc.spawn`, `std/term`; **ST-878** (`85d8cf87`, `VD-904`/`ADR-032`) `assert_eq`/`assert_ne`/`assert_err` diff cấu trúc, `bench fn`/`vis bench` (min/median/p95/max/mean), `time.monotonic_ns` (`API-STD 457/29`); gate --fast/clippy/vis-diff 100k/WASI 390+30+404×2 xanh; **R174** — Pha 7 bổ sung (`ST-866..867` DONE; `VD-890`/`VD-891`): `set_ops` **−18,8%** (1,49× Python), `fib_rec` **−11,1%** (0,90× Python); 9/12 bài thắng Python; **R173** — Pha 7 bổ sung (`ST-863..865` DONE; `VD-888`/`VD-889`): `str_transform` **−72,8%** (0,48× Python), `json_roundtrip` −7,8%; 8/12 bài thắng Python; **R172** — Pha 7 hiệu năng đóng (`ST-857..861` DONE; `VD-883..886`, R1-mềm 0 mục, 7/12 bài thắng Python); trước đó **R171** — Pha 7 hiệu năng (`ST-857..860` DONE; `VD-883..884`, 6/12 bài thắng Python); **R170** — Async v2 C3 (`ST-844c3` DONE; `VD-882`); **R169** — phase B2/C2 (`ST-844`/`ST-844b2`/`ST-844c2` DONE; `VD-880`); trước đó **R168** — phase B/C (`ST-843b`/`844b`/`844c`/`845b`, `VD-878`), **R167** — phase A (`ST-842/843/845`, `ST-844` khi đó REVIEW; `VD-876`), **R166** — phát hành `v0.5.1` (2026-12-14, `VD-874`): web 5 ngữ/URL sạch/admin + Sóng B (`ST-835`, `ST-839`, `ST-840`, `ST-841`, `ST-841b`, `ST-841c`, `ST-841d`) DONE; `1389` hàng QUEUE (cuối `ST-845` DONE); API-STD 420/27; `v0.5.1` Latest 2026-12-14. Mốc R147 trước đó: **`fs.remove_dir`/`fs.remove_all`** (API-STD 340→342, ST-557, openat + symlink test); **năm FastOp RAM (F3–F7)**: trim bitmap (22→8 ms, F3), `?? const` (opt-bench −15%, F4), gộp 10 lệnh mapbench (16→5 ms, F5), gộp 18 lệnh map_lookup (21→12 ms, F6), gộp 13 lệnh opt-bench (17→9 ms, F7); parity `first/last/get` + docs 342.
- **Sóng 113 (`ST-425..427`)**: mặc định `vis run`/`vis test` dùng VM (+cache); `--interp` escape hatch; `vis run -e`; tự định tuyến tệp; shebang; phát hành `v0.1.1`.
- **Sóng 114 (`VD-509`, `plan/perf-v5`)**: `str.replace` scalar, `json` bọc tại chỗ, `sort_by` `KhoaVec`; geomean 4 bài −4,1%.
- **Sóng 115 (`VD-510`, `plan/perf-v6`)**: `sieve` −33,9%, `set_ops` −13,1%, `json` −0,8…−2,4%, `str` không vá; 10 bài geomean −6,2%; `gate --fast` PASS + `vis-diff 100k lech=0`.
- **Sóng 116 (`VD-513`, `plan/perf-v7`) — DONE**: `str_concat` 129,0→1,485 ms (−98,8%), `set_ops` −7,9%, `json` −2,3%, `map_lookup` không vá; 8/8 cổng `ps`+`psvn`, stdout sha 11/11 không đổi.
- **Sóng 117 (`VD-514`, `plan/std-math`) — DONE**: `std.math` 26 hàm + `std.base64` 6 hàm; API-STD 176→208; unit/CLI parity + `api_dong_bang` PASS; 8/8 cổng.
- **Sóng 118 (`VD-515`, `plan/std-sys-a`) — DONE**: `EnvHost`/`IoHost` + `std.env` 7 hàm + `std.io` 3 hàm; API-STD 208→218; parity interp≡VM; 8/8 cổng.
- **Sóng 119 (`VD-516`, `plan/std-http-v2`) — DONE**: `std.http` v2 9 hàm + `HttpResp`; API-STD 218→227; 7 ca E2E mock TCP; 8/8 cổng.
- **Sóng 120 (`VD-517`, `plan/std-rand`) — DONE**: `RandHost` + `std.rand` 8 hàm; API-STD 227→235; parity cùng seed; 8/8 cổng.
- **Sóng 121 (`VD-518`, `plan/std-time-io`) — DONE**: `time.sleep_ms` sync-only + `io.read_stdin`; API-STD 235→237; parity cùng stdin; 8/8 cổng.
- **Sóng 122 (`VD-519`, `plan/std-url`) — DONE**: `std.url` 4 hàm; API-STD 237→241; parity từng byte; 8/8 cổng.
- **Sóng 123 (`VD-520`, `plan/std-csv`) — DONE**: `std.csv` 2 hàm RFC 4180; API-STD 241→243; parity từng byte; 8/8 cổng.
- **Sóng 124 (`VD-521`, `plan/std-regex`) — DONE**: `std.regex` 7 hàm + ADR `regex-lite`; API-STD 243→250; parity từng byte; 8/8 cổng.
- **Sóng 125 (`VD-522`, `plan/std-url2`) — DONE**: `url.parse` + `url.join` RFC 3986; API-STD 250→252; 23 ca RFC; 8/8 cổng.
- **Sóng 126 (`VD-523`, `plan/std-proc`) — DONE**: `std.proc.run`; API-STD 253; audit vá guard frame; 8/8 cổng.
- **Sóng 127 (`VD-524`, `plan/qa-debt`) — DONE**: QA debt + `time` duration; API-STD 255; host_parity 81; 8/8 cổng.
- **Sóng 128 (`VD-525`, `plan/std-crypto512`) — DONE**: SHA-512/HMAC; API-STD 258; 8/8 cổng.
- **Sóng 129 (`VD-526`, `plan/release-v020`) — DONE**: bump `0.1.1 → 0.2.0`; cache `v020`; CHANGELOG/SPEC/COMPAT/README/VISUP/VSIX; 8/8 cổng.
- **Sóng 130 (`VD-527`, `plan/release-v020-tag`) — DONE**: tag + Release `v0.2.0` 9 asset; E2E `ps`+`psvn`; `visup --features net-sig`.
- **Sóng 131 (`VD-528`, `plan/std-bytes`) — DONE**: `std.bytes` 10 hàm trên `bytes` thật; API-STD 268/21; 8/8 cổng.
- **Sóng 132 (`VD-529`, `plan/std-json-helpers`) — DONE**: 8 helper `std.json`; API-STD 276/21; 8/8 cổng.
- **Sóng 133 (`VD-530`, `plan/std-toml`) — DONE**: `std.toml` decode/encode; API-STD 278/22; 8/8 cổng; hotfix flake budget (`VD-531`).
- **Sóng 134 (`VD-532`, `plan/std-args`) — DONE**: `std.args` parse/help; API-STD 280/23; 8/8 cổng.
- **Sóng 135 (`VD-533`, `plan/std-log`) — DONE**: `std.log` 5 hàm; API-STD 285/24; 8/8 cổng.
- **Sóng 136 (`VD-534`, `plan/std-json-patch`) — DONE**: `json.pointer`/`merge_patch`; API-STD 287/24; 8/8 cổng.
- **Sóng 137 (`VD-535`, `plan/std-csv-delim`) — DONE**: `csv.parse_with`/`encode_with`; API-STD 289/24; 8/8 cổng.
- **Sóng 138 (`VD-536`, `plan/vi-du-moi`) — DONE**: 3 ví dụ `vi-du/` + smoke 16/16; API giữ 289/24.
- **Sóng 139 (`VD-537`, `plan/std-regex-captures`) — DONE**: `regex.captures`/`captures_all`; API-STD 291/24; 8/8 cổng.
- **Sóng 140 (`VD-538`, `plan/std-env-utils`) — DONE**: env utils; API-STD 294/24; cổng PASS.
- **Sóng 141 (`VD-539`, `plan/std-ini2`) — DONE**: `std.ini`; API-STD 296/25; cổng PASS.
- **Sóng 142 (`VD-540`, `plan/vi-du-etl`) — DONE**: 2 ví dụ ETL/log, smoke 24/24; không đổi API.
- **Sóng 143 (`VD-541`, `plan/std-proc-with`) — DONE**: `proc.run_with`; API-STD 297/25; cổng PASS.
- **Sóng 144 (`VD-542`, `plan/std-list-analytics`) — DONE**: list analytics; API-STD 300/25; cổng PASS.
- **Sóng 145 (`VD-543`, `plan/std-str-parse`) — DONE**: parse_bool/to_fixed; API-STD 302/25; cổng PASS.
- **Sóng 146 (`VD-544`, `plan/std-semver`) — DONE**: std.semver; API-STD 304/26; cổng PASS.
- **Sóng 147 (`VD-545`, `plan/std-math-int`) — DONE**: math int; API-STD 307/26; cổng PASS.
- **Sóng 148 (`VD-546`, `plan/vi-du-version-math`) — DONE**: 2 ví dụ, smoke 36/36; API giữ 307/26.
- **Sóng 149 (`VD-547`, `plan/std-list-sort-desc`) — DONE**: sort_desc/sort_by_desc; API-STD 309/26; cổng PASS.
- **Sóng 150 (`VD-548`, `plan/std-fs-json`) — DONE**: fs JSON; API-STD 311/26; cổng PASS.
- **Sóng 151 (`VD-549`, `plan/std-str-chars`) — DONE**: str chars; API-STD 313/26; cổng PASS.
- **Sóng 152 (`VD-550`, `plan/vi-du-json-unicode`) — DONE**: 2 ví dụ, smoke 44/44; API giữ 313/26.
- **Sóng 153 (`VD-551`, `plan/std-map-invert`) — DONE**: map.invert; API-STD 314/26; cổng PASS.
- **Sóng 154 (`VD-552`, `plan/std-list-reduce`) — DONE**: list.reduce; API-STD 315/26; cổng PASS.
- **Sóng 155 (`VD-553`, `plan/vi-du-tong-hop`) — DONE**: ví dụ tổng hợp, smoke 48/48; API giữ 315/26.
- **Sóng 156 (`VD-554`, `plan/std-map-filter`) — DONE**: map.filter; API-STD 316/26; cổng PASS.
- **Sóng 157 (`VD-555`, `plan/std-hardening`) — DONE**: hardening P1 reduce tyck + invert O(n); API giữ 316/26; cổng PASS.
- **Sóng 158 (`VD-556`, `plan/std-map-insert`) — DONE**: map.insert; API-STD 317/26; cổng PASS.
- **Sóng 159 (`VD-557`, `plan/std-security-walk`) — DONE**: fs.walk + async_net + forbid unsafe; API giữ 317/26; cổng PASS.
- **Sóng 160 (`VD-558`, `plan/std-map-insert-polish`) — DONE**: map.insert Var order/shape/test/docs; 317/26; cổng PASS.
- **Sóng 161 (`VD-559`, `plan/std-async-safety`) — DONE**: AsyncNet try_new + VS0415 + recovery test; 317/26; cổng PASS.
- **Sóng 162 (`VD-560`, `plan/std-list-group-perf`) — DONE**: list group O(n); 20k 1,25→0,08 s; 317/26; cổng PASS.
- **Sóng 163 (`VD-561`, `plan/std-map-insert-fastpath`) — DONE**: fast path map.insert; 8k 1,05→0,06 s interp, 1,26→0,02 s VM; 317/26; cổng PASS.
- **Sóng 164 (`VD-562`, `plan/std-field-of`) — DONE**: field_of một nguồn; async_it 108; 317/26; cổng PASS.
- **Sóng 165 (`VD-563`, `plan/std-explain-vs0204`) — DONE**: explain VS0204 + API-CODES regen; 317/26; cổng PASS.
- **Sóng 166 (`VD-564`, `plan/std-dead-code`) — DONE**: xoá 5 hàm chết; 0 warning; 317/26; cổng PASS.
- **Sóng 167 (`VD-565`, `plan/std-dead-code-2`) — DONE**: xoá dead-code worker part 2; 0 warning; 317/26; cổng PASS.
- **Sóng 168 (`VD-566`, `plan/std-allow-cleanup`) — DONE**: gỡ allow thừa + 3 item chết; 0 warning; 317/26; cổng PASS.
- **Sóng 169 (`VD-567`, `plan/std-async-place`) — DONE**: VS0415 cho async use/impl/extern; 317/26; cổng PASS.
- **Sóng 170 (`VD-568`, `plan/std-list-entries`) — DONE**: list_entries openat; symlink không bị đọc; 317/26; cổng PASS.
- **Sóng 171 (`VD-569`, `plan/std-worker-dedup`) — DONE**: same_top_val + worker_tick một nguồn; 317/26; cổng PASS.
- **Sóng 172 (`VD-570`, `plan/std-hash-index`) — DONE**: HashIndex chung Map/Set; 317/26; cổng PASS.
- **Sóng 173 (`VD-571`, `plan/std-bind-pat`) — DONE**: một nguồn khớp pattern; 317/26; cổng PASS.
- **Sóng 174 (`VD-572`, `plan/std-docs-freeze`) — DONE**: vá tài liệu đóng băng; 317/26; cổng PASS.
- **Sóng 175 (`VD-573`, `plan/std-smoke-vidu`) — DONE**: smoke 78 ca; 317/26; cổng PASS.
- **Sóng 176 (`VD-574`, `plan/std-map-filter`) — DONE**: map.filter callback trap; 317/26; cổng PASS.
- **Sóng 177 (`VD-575`, `plan/std-fmt-path`) — DONE**: fmt --check trỏ hướng dẫn người dùng; 317/26; cổng PASS.
- **S179 (`VD-576`, `plan/std-help-install`) — DONE**: installer stable hết 404 + `--help` stdout exit 0; 317/26; cổng PASS.
- **S180 (`VD-577`, `plan/std-getting-started`) — DONE**: getting-started + smoke trong `gate --fast`; 317/26; cổng PASS.
- **S181 (`VD-578`, `plan/std-diag-honest`) — DONE**: `chan[T]()` VS0401 + guard spawn VS0508; 317/26; cổng PASS.
- **S182 (`VD-579`, `plan/std-remove-index`) — DONE**: `HashIndex::xoa` + gom `index_of`; A/B 55s→17s; cổng PASS.
- **S183 (`VD-580`, `plan/std-tempdir`) — DONE**: thư mục tạm độc quyền 0700+entropy (plugin-host/vis-pkg/vistest); cổng PASS.
- **Sóng toolchain (`VD-581`, `plan/std-toolchain-1101`) — DONE**: nâng ghim 1.100.1 đồng bộ hai máy; cổng PASS.
- **S185 (`VD-582`, `plan/std-error-policy`) — DONE**: kênh Result cho base64/json.encode (sugar `$json:encode` giữ trap), VS0507 overflow, take/drop âm trap, parse_query thứ tự chèn + bump khóa cache; cổng PASS hai máy, conformance 575/575.
- **Lát G2 (`VD-583`, `plan/phase2-g2-leftover`) — DONE**: sửa chữ `VS0501`→`VS0507` ở SPEC/CHEAT + corpus biên NaN; 0 dòng logic; cổng PASS hai máy, conformance 577/577.
- **S186 (`VD-584`, `plan/std-parser-recovery`) — DONE**: parser thu hồi theo câu lệnh ở `file()`+`suite()` (thay VD-35 nửa (ii), Command giữ gate 1-lỗi); cổng PASS hai máy, vis-diff lech=0.
- **Legacy P2+P3 (`VD-585`, `plan/legacy-purge`) — DONE**: xoá `AsyncNet::new`; huỷ VS0111/VS0205 thêm VS0511/VS0512 (regen bằng máy, giữ 57); cổng PASS hai máy. P1 `--vm` lát riêng chờ A0.
- **Bin-hardening đợt 1 (`VD-586`, `plan/bin-hardening`) — DONE**: A1+1b vá điểm lặng từng script cổng (giữ `set -u`); cổng PASS hai máy.
- **Bin-hardening đợt 2 (`VD-587`, `plan/bin-hardening`) — DONE**: A3 `pipefail` từng script + kiểm-mã process-sub bằng tệp-tạm ở `vis-dev`/`vis-targets`; cổng PASS hai máy.
- **Bin-hardening đợt 3 (`plan/bin-hardening`, `ST-879`/`VD-905`) — DONE**: B bật `set -e` an toàn 14 script cổng (`vis`, `vis-dag-check`, `vis-dev`, `vis-gate-windows`, `vis-gc-targets`, `vis-host-suite`, `vis-jobs`, `vis-linux`, `vis-lock`, `vis-release`, `vis-remote`, `vis-soak`, `vis-status`, `vis-targets`) + guard điểm rc≠0 hợp lệ + fail-injection fixtures 47..57; `vis-targets` chốt cuối; gate PASS.

- **Pha 5 (`ST-878`..`ST-882` DONE `R177`..`R183`, `VD-904..VD-912`)**: đại tu gói/lock/`$VIS_HOME`/`visup` v2 sạch 0-legacy + `pub(pkg)`/`ADR-033` hoàn tất; **`ST-881` Pre-Freeze `v0.7.0` DONE** (`311a18e9`/`R182`/`VD-911`); **`ST-882` DONE phát hành `v0.7.0` Latest** (`568efd4b`/`R183`/`VD-912`).
- **Sóng cứng hoá hậu v0.7.0 (ST-993..1166 DONE, R185, VD-926..927)**: 185 commit vá đúng đắn/bảo mật/HTTP/TOML/LSP/history/gói/CTL; `v0.8.0` đã phát hành tại `ffe0a462` (2026-12-17) với `ST-950b`/`ST-972`/`vis pkg` shim/cache v3/Ed25519 đã land; `VD-929` chốt kế hoạch `v0.9.0` (xem `ACTIVE.md`).
- **Web W1 lát repo (`VD-588`, `plan/web-w1-playground`) — DONE**: chép pack vào `web/` (nguồn, wasm build lúc đóng gói) + `bin/vis-web-build` sums nguyên tử + ca suite mới; E2 dist 24/24×2; cổng PASS hai máy; đã deploy `jp` (kiểm chứng trực tiếp đạt).
- **Web redesign (`VD-589`, `plan/web-redesign`) — DONE**: giao diện đồng bộ theme ViFast (kem ấm/đỏ), editor tô cú pháp + gutter, sidebar bài học, mặc định VM, playground nhúng tour/guide; đã deploy lại `jp` và nghiệm thu bằng agent-browser trực tiếp đạt.
- **ST-514 (`VD-590..598`, `plan/st514-dyn-trait-dispatch`) — DONE**: 15 lát `ST-514a..o` về dyn ↔ trait dispatch (khoá dispatch theo trait, trait mặc định, `Show` nhất quán theo B′ `VD-241`, int trá hình trong ô `float` ở runtime + cầu expect qua dyn), cổng kiểu-cuối chặn phần tử `{error}` không nguồn generic tới kiểu cuối (đóng nợ #223; lát l/m/n vá tiền-hợp-nhất: phantom đệ quy qua container/branch/trường + khử trùng `VS0302`; lát o khoá test hiện trạng #242/#243 theo luật dừng); API-STD 317→318/26; `PHIEN_BAN` lên bản `0.4.0+v040-…-intfloat-unk1-2026-12-11` (ghim `6ff4ad08…`); nhánh đã ghép `--ff-only` về `main` và xoá sau hợp nhất.
- **Chốt ST-514 (`VD-599`)**: đóng sóng ST-514 và **đảo Q2**; chi tiết trong [`DECISIONS.md`](DECISIONS.md) (`VD-599`) và [`reports/R131-viscript.md`](reports/R131-viscript.md).
- **Mốc tiêu biểu (`VD-763`)**: `vis bundle --verify`/`--list`; trước đó VD-762 `vis bundle` + `.visb` (VISB v1), VD-761 `vis repl :doc`; trước đó VD-741 audit check-vs-trap, VD-740 trang C/C++, VD-739 gợi ý `//`/`%` float; trước đó VD-737 gợi ý `list[int]`/`float`, VD-736 bảng phương thức, VD-735 trang Go; trước đó VD-733 trang Java, VD-732 `sum_by`/`group_by` chối khoá sai, VD-731 sửa lambda frame, VD-730 `VIS_LANG` cho `explain`; trước đó VD-728 `min_by`/`max_by` khoá float; trước đó VD-727 tra lỗi theo mã + cookbook; trước đó VD-726 lộ trình học + dự án mẫu; trước đó VD-725 chuyển từ JavaScript + Rust; trước đó VD-724 chuyển từ Python + cheat sheet; trước đó VD-723 method chuỗi Python; trước đó VD-722 trang bảo mật + dữ liệu lớn; trước đó VD-721 gợi ý get 2 đối số; trước đó VD-720 trang bytes/mã hoá + generic; trước đó VD-719 trang map/set + biến đổi dãy; trước đó VD-718 gợi ý in/is; trước đó VD-717 trang vòng lặp; trước đó VD-716 gợi ý thuộc tính JS/Java; trước đó VD-715 trang Unicode + literal Duration; trước đó VD-713 gợi ý method chuỗi; trước đó VD-712 trang hàm/closure; trước đó VD-711 gợi ý method Python/JS; trước đó VD-710 trang hiệu năng + kiểm thử; trước đó VD-709 gợi ý tên container; trước đó VD-708 trang cấu hình + URL/TCP; trước đó VD-707 gợi ý từ khoá ngôn ngữ khác; trước đó VD-706 trang trait + async; trước đó VD-705 gợi ý hàm Python; trước đó VD-704 trang kiểu/match + dự án; trước đó VD-703 gợi ý tên kiểu viết hoa; trước đó VD-702 trang danh sách + số/tiền; trước đó VD-701 gợi ý `x++`/`x--`; trước đó VD-700 trang rand/băm + CLI/môi trường; trước đó VD-699 trang regex + gợi ý tyck; trước đó VD-698 gợi ý C/JS/Python; trước đó VD-697 `explain --lang all`; trước đó VD-696 gợi ý cú pháp Python; trước đó VD-695 gợi ý println/null/range; trước đó VD-694 trang HTTP client + trang SQLite; trước đó VD-692 gợi ý `!x`→`not`, `else if`→`elif`; trước đó VD-691 toán tử cùng kiểu không hỗ trợ báo rõ kiểu; trước đó VD-690 range không int báo VS0416; trước đó VD-689 assert sai kiểu bị từ chối tĩnh; trước đó VD-688 sửa gợi ý s[i] trỏ method không tồn tại; trước đó VD-687 trang xu-ly-tep + VD-686 trang xử lý lỗi; trước đó VD-685 trang xu-ly-chuoi + VD-684 trang thời gian; trước đó VD-683 trang xu-ly-csv + VD-682 for báo tĩnh; trước đó VD-681 banner SQLite đúng flag + VD-680 nối chuỗi biến; trước đó VD-679 gợi ý str+int; trước đó VD-678 sửa khoá `derives Json`; trước đó VD-677 csv.encode_records + sửa sổ tay phương thức; trước đó VD-675 csv.records + http.get_json_timeout; trước đó VD-674 F13 HOF call_1 (map -50%, filter -42%); trước đó VD-672 trang hướng dẫn JSON + vi-du; trước đó VD-671 pointer set/remove + gợi ý chẩn đoán; trước đó VD-669 http.get_json composition + ví dụ/recipe; trước đó VD-667 json.remove_path (strict) + VD-666 method generic; trước đó VD-665 hoãn http.get_json, NO-GO io.prompt/sort_by_float; trước đó VD-664 json.set_path; API vòng 8 (391 hàm) + VD-662 đọc trường generic; trước đó VD-661 thêm trang "Hạn chế ngôn ngữ & cách xử lý" + sửa cheat-sheet/SPEC; trước đó VD-660 chẩn đoán UX (path/JSON) + VD-659 annot `T` trong generic; trước đó VD-658 vá phòng thủ #235 (tra sym theo chiều trait); trước đó VD-657 gợi ý "không có kiểu hợp" cho `A | B` (VS0201); trước đó VD-656 API vòng 7 (list.drop_last/split_at/repeat + sqlite.as_str/as_float, API 386); trước đó VD-655 thử F12 borrow trim rồi hoàn nguyên (wall −3,3%, fib_iter +3,2%), VD-654 API vòng 6 (381 hàm), VD-653 F11 scratch (mapbench −5,2% wall); trước đó VD-649 vá review API/FastOp; trước đó VD-641..644 thêm 9 hàm list/map/str/time/fs; tag/release giữ **PAUSED** (Release `v0.4.0` Latest giữ nguyên); cổng hiện hành theo `VD-289` — phát triển kiến trúc (`gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` khi chạm compiler/runtime/VM), không soak dài/fuzz dài.
- **Fuzz mutate 120m — EXIT=0**: 39.137.052 ca, vi phạm 0, `sha256` `19b458e0…` (log tại `/home/ps/vislogs/highpeak-20261210/`); cùng đợt 5×`vis-diff` 100k + WASI sem 373 ca thời điểm đó (nay 390/390) + fuzz verify 5M đều EXIT=0.
- **Bất biến**: 0 `unsafe`, 0 dep Cargo mới (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`, Sóng 124), `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `R8 ≤ 40` (hiện 37/40), tệp `src/` ≤ 1.500 dòng (R1 cứng; 0 tệp >1.000 đang theo dõi, allowlist R1-mềm rỗng; max 995 dòng `crates/vis-runtime/src/rt/chan.rs`), `API-CODES = 59` (mã mới phải đồng bộ vi/en/ja + `vis explain`), `API-STD = 461/29`, `PHIEN_BAN = 0.8.0+v080-2026-12-17-0.8-hardening-signing-f3f4f5-st888stdvalue-st1214pathabs-stdslash` (cache v3), journal ST-309 giữ trên `main` (nhánh `plan/st309-qa` đã xoá theo chỉ đạo chủ dự án 2026-12-11).

## 2. Lộ trình Thực dụng `v0.1.1 → v0.5.0` (điều chỉnh số sóng theo thực tế)

> **Vì sao lệch số sóng**: lộ trình gốc đặt Sóng 114–116 cho stdlib, nhưng thực tế Sóng 114–115 đã dành cho tối ưu hiệu năng (`VD-509`/`VD-510`) và Sóng 116 tiếp tục `perf-v7`. Nội dung 5 Chặng **không đổi**; các sóng stdlib được dời sang **Sóng 117+**. Mỗi sóng vẫn đi trọn chu trình: `[ST-00]` mở sóng → nhánh `plan/<ten>` → mã + test + docs → 8/8 cổng `ps` + `psvn` → `[ST-00]` chốt `VD`/QUEUE/ACTIVE/ROADMAP/STATE/DECISIONS → `--ff-only` vào `main` → xoá nhánh.

### Chặng 0 — Củng cố VM, CLI DX & `v0.1.1` (Sóng 112–113) — **DONE**

Đã hoàn tất: `Frame`/`FrameExtras`, `eval_vm_func_1_fast`, FastOp mở rộng, benchmark chính thức S112, `vis run -e`/tự định tuyến/shebang, phát hành `v0.1.1`.

### Chặng 1 — Bộ Thư viện “Sống còn” → `v0.2.0` (Sóng 116–119)

| Sóng | Nhánh | Nội dung | Phát hành |
|---|---|---|---|
| **116** | `plan/perf-v7` | **DONE**: string builder/concat (−98,8%), `set_ops` (−7,9%), `json` (−2,3%), `map_lookup` không vá | — |
| **117** | `plan/std-math` | **DONE**: `std.math` 26 hàm + `std.base64` 6 hàm; API-STD 208 | — |
| **118** | `plan/std-sys-a` | **DONE**: `std.env` 7 hàm + `std.io` 3 hàm qua `EnvHost`/`IoHost`; API-STD 218 | — |
| **118b** | `plan/std-sys-b` | `std.io.read_stdin/read_line`, `std.proc` (pid/exit/run/run_with + `ProcOut`), `time.sleep_ms` — cần thiết kế timeout/cancel/frame trước | — |
| **119** | `plan/std-http-v2` | **DONE**: `HttpResp` + 9 hàm `std.http` v2; E2E mock TCP; API-STD 227 | — |
| **119b** | `plan/std-rand` | `std.rand` (SplitMix64/Xoshiro256**, seed từ host/time; int/float/bool/bytes/uuid/choice/shuffle/seeded) — CSPRNG cần quyết định dep/host riêng | — |

**Quy tắc Chặng 1**: mọi API chạm OS đi qua trait `Host` (`EnvHost`/`ProcHost`/`IoHost`), thiếu host/WASI trả `VS0604` rõ; `std.proc.exit` trả đúng mã thoát, không in trap giả; `time.sleep_ms` tôn trọng cancel/deadline.

### Chặng 2 — Dữ liệu & Văn bản → `v0.3.0` (Sóng 120–122)

| Sóng | Nhánh | Nội dung | Phát hành |
|---|---|---|---|
| **120** | `plan/std-regex` | ADR duyệt `regex-lite` (0 dep bắc cầu, 0 `unsafe`, tuyến tính chống ReDoS) **hoặc** NFA thuần Rust; `is_valid/is_match/find/find_all/captures/replace/replace_all/split`; cache mẫu nhỏ | — |
| **121** | `plan/std-formats` | `std.csv` (RFC 4180), `std.toml` (decode/encode), `std.base64` (std/url/str), `std.url` (parse/encode/decode/query) | — |
| **122** | `plan/std-bytes-json` | `std.bytes` (len/slice/concat/from_str/to_str/hex/list/starts_with/ends_with/index_of), helper `std.json` (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null`) | **`v0.3.0`** |
| **131** | `plan/std-bytes` | **DONE**: `std.bytes` 10 hàm trên kiểu `bytes` thật; API-STD 268/21 | — |
| **129** | `plan/release-v020` | **DONE**: bump `v0.2.0` + CHANGELOG thư viện thực dụng; tag/Release ở Sóng 130 | **`v0.2.0`** |

### Chặng 3 — CLI & Dịch vụ nhẹ → `v0.4.0` (Sóng 123–124)

| Sóng | Nhánh | Nội dung | Phát hành |
|---|---|---|---|
| **123** | `plan/std-args-log` | `std.args` (`parse/help`, `--flag/-f/--key=val/--key val/--`, vị trí, lỗi rõ), `std.log` (`debug/info/warn/error/with_fields`, `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`) | — |
| **124** | `plan/std-http-serve` | HTTP/1.1 server trên `std.net.listen/accept` + `cap[Net]`: `serve_once`, `serve`, `HttpReq/HttpResp`, giới hạn kết nối + timeout chống Slowloris, xử lý đồng thời qua `StealPool` | **`v0.4.0`** |

### Chặng 4 — Hệ sinh thái Dev & Kho ví dụ → `v0.5.0` (Sóng 125–126)

| Sóng | Nhánh | Nội dung | Phát hành |
|---|---|---|---|
| **125** | `plan/dx-watch-bundle-lsp` | `vis watch` **DONE** (ST-704/708, polling metadata + debounce); `vis bundle` **phase 1 DONE** — `.visb` container `VISB` v1 kind=1 (nguồn + `vis.lock/.vis/pkg`), `--verify/--list` (ST-711/712); **phase 2 (VBC1 module-level) CHƯA làm** — đo 2026-12-13: cache bytecode theo nội dung nên chạy `.visb` lần 2 đã nhanh bằng nguồn, phase 2 chỉ cứu lần đầu vài ms ⇒ chờ nhu cầu giấu nguồn; LSP quick-fix `use std.<mod>`/`cap[...]` DONE từ `ST-399c`/`ST-728a`; inlay kiểu lambda và goto-def xuyên gói **DONE ở `ST-826`** (2026-12-14); quick-fix `VS0402` (dò chuỗi thuần) **đã TẮT ở `v0.5.0`** theo chốt A0 2026-12-14 — bản CST dời `v0.5.1` (`ST-829`, `VD-859`), xem `R160` §5 | — |
| **126** | `plan/examples-v050` | `examples/` chạy thật (CLI args+env, REST client json+http, ETL csv→sqlite, log analyzer regex, microservice http.serve+log), `docs/COOKBOOK.md`, test tự động | **`v0.5.0`** |

## 3. Cổng nghiệm thu bắt buộc mỗi sóng

1. `./vis-dev gate --fast` (`ps`, gồm `doc-examples` + L0).
2. `cargo clippy --workspace --all-targets -- -D warnings`.
3. `cargo test --workspace` + `./vis-dev rules` + `./bin/vis-dag-check` + `./bin/vis-vscode-check` + xác nhận `R8 ≤ 40` và 0 tệp `src/` > 1.000 dòng.
4. `./bin/vis-targets --wasm` (WASI sem 390/390 sau ST-828; suite 30/30, conformance 404×2 = 0 hỏng; `rc=0`).
5. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`, khi chạm compiler/runtime/VM).
6. `cargo test -p vis-vm --test fuzz_mutate` + `cargo test -p vis-conformance --test worker_leak_it -- stress_dai_5x10k_cancel_budget_print_cross` (khi chạm VM/runtime/GC/async).
7. Kiểm thử đặc thù sóng (benchmark chính thức `ps` cho sóng perf; E2E thật cho stdlib/CLI; `readme-examples` + `check_report.py --all`).
8. `psvn` Windows `bin/vis-remote psvn` chạy `./vis-dev gate --fast` @ SHA cuối (`vis-remote-exit=0`, `DIRTY=0`, `/c ≥ 20G`).

## 4. Nhịp báo cáo & tự chủ

- Sau mỗi sóng ghép `main`: in báo cáo ngắn (SHA, hạng mục xong, 8/8 cổng, số đo mới, đĩa `ps`/`psvn`) rồi **chủ động sang sóng kế tiếp**.
- Chạm cao điểm `VD-287` hoặc cổng đỏ: commit checkpoint trên `plan/*`, không ghép `main`, báo rõ trạng thái; tuyệt đối không polling LLM.
- Ngoại lệ dependency: **chỉ** `regex-lite` ở Sóng 120 sau ADR; mọi thư viện khác phải thuần Rust/0 dep mới.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/proposals/ROADMAP-lich-su-2026-12-09.md`](archive/proposals/ROADMAP-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
