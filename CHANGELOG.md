<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký các đợt (CHANGELOG)

Tóm tắt theo từng đợt phát triển. Chi tiết đầy đủ ở [`agent/reports/`](agent/reports/) (mỗi đợt một cặp `.json` + `.md`).

## v2.0.0 — 2026-12-08 (**PHÁT HÀNH CHÍNH THỨC GA** · Sóng 100–106 · `VD-475`–`VD-490` · `ADR-012`/`ADR-013`/`ADR-014`)

> **Phát hành chính thức `v2.0.0` (SemVer `2.0` Major, GA)** trên nhánh `track/v2.0` (nền beta `v2.0.0-beta.1` `061f37a9`, giữ nhánh bảo trì `1.x`/`v1.4.1`). Hoàn tất trọn vẹn 3 Major ADR (`ADR-012`/`ADR-013`/`ADR-014`) và đóng sạch `9/9` mục nợ `chuyển VS3` (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72`, `#12`). Bảo toàn 0 `unsafe`, 0 dep Cargo ngoài mới, DAG 24 crate / 5 tầng, `size_of::<Value>() == 32`, `VBC1 VERSION = 2`. Hướng dẫn nâng cấp: [`docs/MIGRATION-v1-to-v2.md`](docs/MIGRATION-v1-to-v2.md); công cụ di trú tự động: `vis migrate [--dry-run|--write] [--json] <path>`.

- **Sóng 100–104 (nền `v2.0.0-beta.1`, `VD-475`–`VD-487`)**: `vis.toml` thuần Rust + SemVer chặt 3 thành phần (`#115`) + `LOCK_PHIEN_BAN = 3` + `vis pkg migrate` v2→v3; strict-caps mặc định (`#33`) + `NamePolicy::Strict` (`#143`) + `next_code_in_block` (`#109a/#116`) + `Instr::ten_the()` 0 wildcard (`#113`); `chan(0)` rendezvous + wait-set drain interp ≡ VM (`#71/#72`); MVS + `vis pkg lock` + `manifest_hash`; `Span`/`Error.span: Span?`/`Span.to_str()`; `set[T]` (8 phương thức) + `stream[T]` kéo lười (9 phương thức lõi) + `dyn Trait` 0-unsafe; `SendValue`/`SharedChan` + M:N `StealPool` (`VIS_WORKERS`) + `CycleTracker` 0-unsafe (`#12`); Ed25519 fail-closed + SumDB (`VS0708`, `#118`) + `VIS_PLUGIN_ABI_V2=2`; `vis migrate` 5 luật (`V2-ERRSPAN/V2-CAPS/V2-SET/V2-CHAN0/V2-LOCK`).
- **Sóng 105 (`ST-414a..d`, `VD-488`–`VD-489`)**: hoàn thiện `vis-lsp` (`set`/`stream`/`dyn` inlay+dot-completion+type_definition, 184/184) + VS Code grammar; bộ E2E `v20_e2e` 5/5 (migrate idempotent, interp≡VM đa tính năng, fmt/doc, pkg lock/verify v3 fail-closed); vá dứt P0 deadlock `interp + VIS_WORKERS>=2 + SharedChan` bằng `Host::flush_pending_workers()` (flush job chờ lô trước khóa kênh) + hồi quy `VIS_WORKERS=4` interp & VM; đính chính docs v2.0 (`API-STD=176` 167+9 v1.3.0, `API-CODES=57` có `VS0708`, 5 luật migrate, ST/VD chính xác); atomic `mau.wasm` Windows (race rename); fuzz parser 2 phút `15.315.291 ca / 0 vi phạm`.
- **Sóng 106 (`ST-415a`, `VD-490`)**: đóng băng `H_code v2.0.0` GA (bump đồng bộ phiên bản/lockfile/VSCode, re-pin cache `+v200-ga-2026-12-08`, 8/8 cổng Pre-Freeze GA xanh).

## v2.0.0-beta.1 — 2026-12-08 (**ĐÃ TAG `v2.0.0-beta.1`** · Pre-Release trên `track/v2.0` · Sóng 100–104 · `VD-475`–`VD-487` · `ADR-012`/`ADR-013`/`ADR-014`)

> **Bản tiền phát hành beta `v2.0.0-beta.1` (SemVer `2.0` Major Pre-Release)** trên nhánh cách ly `track/v2.0` (không merge `main`; dòng ổn định `v1.4.1` giữ nguyên làm `Latest`). Hoàn tất trọn vẹn 3 Major ADR (`ADR-012`, `ADR-013`, `ADR-014`) và đóng sạch `9/9` mục nợ `chuyển VS3` (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72`, `#12`). Bảo toàn 0 `unsafe`, 0 dep Cargo ngoài mới, DAG 24 crate / 5 tầng, `size_of::<Value>() == 32`, `VBC1 VERSION = 2`. Hướng dẫn nâng cấp: [`docs/MIGRATION-v1-to-v2.md`](docs/MIGRATION-v1-to-v2.md); công cụ di trú tự động: `vis migrate [--dry-run|--write] [--json] <path>`.

- **Sóng 100 (`ST-409a..f`, `VD-475`–`VD-477` · Pha 1 `ADR-012`/`013`/`014`, đóng `8/9` nợ `chuyển VS3`)**: mở nhánh `track/v2.0` ở `2.0.0-alpha.1`; parser `vis.toml` thuần Rust (`vis_toml.rs`, 0 dep mới), SemVer chặt 3 thành phần có prerelease (`#115`), `LOCK_PHIEN_BAN = 3` và `vis pkg migrate` v2→v3; bật `--strict-caps` mặc định cho cả `vis run` & `vis test` (`#33`); `NamePolicy::Strict` đồng nhất (`#143`), `next_code_in_block` (`#109a`/`#116`), `Instr::ten_the()` 0 wildcard (`#113`); `chan(0)` rendezvous thật qua định tuyến `hir_can_frame` + wait-set drain nhất quán interp ≡ VM (`#71`/`#72`, deadlock `VS0505`).
- **Sóng 101 (`ST-410a..d`, `VD-477`–`VD-479` · Pha 2 `ADR-013`/`014`)**: bộ giải phụ thuộc MVS thật + lệnh `vis pkg lock` + kiểm tra `manifest_hash` (SHA-256 trên `vis.lock` v3); bản ghi `Span`, `Error.span: Span?` và `Span.to_str()` nhất quán interp ≡ VM; kiểu `set[T]` tách biệt (`Value::Set` 32B) với 8 phương thức built-in (`len`/`has`/`add`/`remove`/`union`/`intersect`/`diff`/`to_list`).
- **Sóng 102 (`ST-411a..e`, `VD-479`–`VD-482` · Pha 2–3 `ADR-012`, đóng mục nợ cuối `9/9` `#12`)**: `SendValue` zero-copy (`Arc<str>`/`Arc<[u8]>`, chặn `Fn`/`Rc`/`Dyn` qua ranh giới tác vụ bằng `VS0508`) và kênh xuyên luồng `SharedChan` (`std::sync::{Arc, Mutex}`, 0 `unsafe`); bộ lập lịch đa luồng M:N Work-Stealing (`StealPool` thuần `std`, biến `VIS_WORKERS`, KPI thực đo `6,60×` ≥ `1,6×`); bộ thu gom chu trình `CycleTracker` 0 `unsafe` (Bacon-Rajan cho `List`/`Map`/`Record`/`Enum`/`Fn`/`Stream`/`Dyn`, đổi `Scheduler.kenh` sang `Weak`).
- **Sóng 103 (`ST-412a..f`, `VD-481`–`VD-486` · Pha 3 `ADR-013`/`014`)**: chữ ký Ed25519 fail-closed cho HTTPS/`--require-sig`, chống hạ cấp `https→http` và giao thức Checksum DB (`sumdb.rs`, `VIS_SUMDB_URL`, `--offline`, `#118`); `VIS_PLUGIN_ABI_V2 = 2` (`PluginValue::Set`, `PluginSpan`/`Error.with_span`, tương thích ngược WASI v1); `stream[T]` kéo lười (`Value::Stream` 32B, vòng lặp `for` lười & parity interp ≡ VM); đa hình động `dyn Trait` 0 `unsafe` (`Value::Dyn` 32B, `Host::call_dyn_method`, nhất quán interp ≡ VM & GC duyệt cạnh `Dyn.inner`); lệnh `vis migrate` (token-stream, idempotent, 5 luật `V2-ERRSPAN`/`V2-CAPS`/`V2-SET`/`V2-CHAN0`/`V2-LOCK`) và tài liệu `docs/MIGRATION-v1-to-v2.md`.
- **Sóng 104 (`ST-413a` + hiệu đính A0 `VD-487`, `VD-486`–`VD-487`)**: đóng băng `H_code v2.0.0-beta.1` (`c7739c0d`: đồng bộ `Cargo.toml`, cả 2 `Cargo.lock` gốc + `vis-host-wasm/Cargo.lock`, `editors/vscode/package.json`, re-pin `cache::PHIEN_BAN` `+v200-beta1-2026-12-08`, gia cố ngưỡng `cache_fastpath` Windows `#[cfg(windows)] 1.5`), xác minh xanh 7/7 cổng (Linux `ps`, WASI `400×2`, `vis-diff 100k lech=0`, staging `vis-release`/`vis-vscode-pack --verify`, Windows `psvn` EXIT 0); A0 ký GO tại `VD-487` và cắt tag annotated **`v2.0.0-beta.1`** trên `origin/track/v2.0` (0 byte mã đổi từ `H_code`).

## v1.4.1 — 2026-12-06 (**ĐÃ TAG `v1.4.1`** · Sóng 98 · `VD-472`–`VD-474` · Bản vá đồng bộ hậu `VD-471`)

> **Bản vá đồng bộ `v1.4.1` (SemVer `1.x` Patch, không đổi hợp đồng §1)**: khắc phục trôi phiên bản/cache/packaging
> còn sót sau khi cắt tag `v1.1.0`–`v1.4.0` (các tag cũ giữ nguyên bất biến, không rewrite/re-tag). A0 ký GO có phạm vi Q1–Q6 tại `VD-474` và cắt tag annotated **`v1.4.1`** (0 byte mã đổi từ `H_code 1.4.1`).

- **`ST-407a`**: bump workspace `1.1.0 → 1.4.1` (`Cargo.toml`), đồng bộ đủ cả 2 `Cargo.lock` (gốc + `vis-host-wasm/Cargo.lock`, 0 crate nội bộ sót `1.1.0`), `editors/vscode/package.json`; re-pin `cache::PHIEN_BAN` (`+v141-2026-12-06`) + `assert_ne!` khoá `1.1.0` (`f9a2b2b2…`); cập nhật `st289_version.rs`/`version_workspace.rs`; `vis --version == vis 1.4.1`, `visup --version == visup 1.4.1`, `bin/vis-release` nhận `1.4.1`.
- **`ST-407b`**: gia cố phòng thủ chiều sâu `D1` (`VD-470`) cho `install.sh`/`install.ps1` — lọc chặt `VER` chỉ gồm `[0-9A-Za-z._-]` (cấm `/`, `\`, `..`), tải về tên tệp tạm cố định (`visup.dl`/`visup.dl.exe`), thay thế nguyên tử `mv -f` trên Unix; bổ sung 11 kiểm tra hồi quy trong `test/visup/install_test.sh`.
- **`ST-407c` + hiệu đính A0 (`VD-473`)**: đồng bộ chính xác `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md` cho chuỗi `v1.1.0`–`v1.4.1` (giữ `BLOCK_COUNT = 31`).
- **`ST-407d` & `ST-407e` (`VD-474`)**: `ps` Linux PASS trọn bộ (gồm staging `bin/vis-release` `1.4.1`, WASI `400×2`, `vis-diff 100k lech=0`), `psvn` Windows gỡ chặn đĩa (`64G` trống) + `vis-up --features net-sig` PASS 43/43 + PowerShell `install.ps1` thực chiến PASS 3/3 (`visup 1.4.1`, chặn `../../evil`), dọn sạch 3 nhánh `origin/track/v1.{2,3,4}` (giữ `origin/plan/st309-qa`), nộp `R44` (`42/727`) + `tag-v141.md` (ghi minh bạch 2 caveat: flake timing `http148` đo bọc ngoài `CreateProcess` trên `psvn` & `mps` bận thừa kế `v1.4.0@517b2fde`).

## v1.4.0 — 2026-12-03 (**ĐÃ TAG `v1.4.0` @517b2fde** · Sóng 94–97, `VD-465`..`VD-471`)

> **Bản phát hành additive `v1.4.0` (SemVer `1.x` Additive-Only, `ADR-011`)**: giới thiệu **`visup`** (crate `crates/vis-up`,
> Tầng 4 DAG) — trình quản lý đa phiên bản kiểu `rustup` với multi-call proxy 5 bậc.
> Bảo toàn 100% hợp đồng §1 (`API-STD 176`, `API-CODES 56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1 = 1`,
> `LOCK_PHIEN_BAN = 2`). **Minh bạch (`VD-472`):** bản tag `v1.4.0` còn mang metadata `1.1.0`;
> đã khắc phục đồng bộ tại `v1.4.1` (không rewrite/re-tag).

- **Sóng 94 (`ST-403a..d`, `VD-465`–`VD-467`, `ADR-011` Pha 1)**: crate `crates/vis-up` (**23 → 24 crate / 5 tầng DAG**, `#![forbid(unsafe_code)]`, 0 dep mới — chỉ `std` + `sha2`, `R8 = 40/40`), `$VISUP_HOME`, cài `--from-dir` xác thực `SHA256SUMS` + swap rollback `.old`, multi-call proxy 5 bậc (`+spec`, `VIS_TOOLCHAIN`, `override`, `vis-toolchain.toml`/`.vis-version` parent-walk có biên, `default`), bộ lệnh CLI ngoại tuyến (`install`/`uninstall`/`list`/`default`/`override`/`show`/`which`/`run`/`verify`/`shim sync`) + 6 điểm gia cố `A1..A6`.
- **Sóng 95 (`ST-404a..d`, `VD-466`–`VD-468`, `ADR-011` Pha 2)**: `bin/vis-release` xuất archive tái lập `.tar.gz`/`.zip` (`--pack-dir`) + chỉ mục `channel-<name>.json` (`visup-channel1`); giải nén an toàn chống zip-bomb/PAX-DoS/path-traversal (`flate2` `rust_backend`), xác thực chữ ký Ed25519 đa khoá (`visup-sig1`, `ring`) & tải HTTP/HTTPS (`rustls` + `webpki-roots`, feature `net-sig` fail-closed, 0 dep mới); lệnh `visup update`, `self update`, `self uninstall --yes`, `cache clean` + vá trọn 7 lỗi bảo mật `S1..S7`.
- **Sóng 96 (`ST-405a..c`, `VD-467`–`VD-468`, `ADR-011` Pha 3)**: trình cài đặt 1 dòng `install.sh` (POSIX sh) & `install.ps1` (Windows) + `test/visup/install_test.sh`; tích hợp `editors/vscode/extension.js` ưu tiên shim `visup` theo workspace (`resolveVisCommand` trong `ST-405b`); quản lý thành phần `visup component list|add|remove` (`wasm-runtime`, `vscode-ext`), tài liệu `docs/VISUP.md`.
- **Sóng 97 (`ST-406a..c`, `VD-469`–`VD-470`)**: hoàn thiện chế độ tải mạng kèm xác thực SHA-256 bắt buộc cho `install.sh`/`install.ps1` + mock HTTP `34/34`, triệt tiêu 100% race `ETXTBSY` trong `visup_it` (`EXEC_COPY_LOCK`), bổ sung `VISUP_CA_CERT` + 2 ca HTTPS TLS `rustls` thật cục bộ, opt-in `visup show --json` & `visup list --json`, kiểm chứng thực chiến PowerShell `install.ps1` trên Windows `psvn`. Phòng thủ `D1` (lọc `VER`, tải tạm cố định, `mv -f` nguyên tử) được khép tại `v1.4.1` (`ST-407b`).

## v1.3.0 — 2026-12-03 (**ĐÃ TAG `v1.3.0` @2602cfb5** · Sóng 89–92, `VD-461`..`VD-465`)

> **Bản phát hành additive `v1.3.0` (SemVer `1.x` Additive-Only, `ADR-007`..`ADR-010`)**. Bảo toàn 100% hợp đồng §1;
> **mở rộng thuần cộng có VD đích danh (`VD-462`)**: `API-STD 167 → 176` (+9 hàm, `MODULES 10 → 11`), `exit 0/1/2/101/130` giữ nguyên.

- **Sóng 89 (`ST-399a..d`, `VD-461`/`VD-462`/`VD-464`, `ADR-007`)**: LSP v2 trên `AnalysisHost` sẵn có (0 dep mới, 0 `unsafe`) — `references` tôn trọng phạm vi hàm & xuyên workspace, `rename` tôn trọng phạm vi hàm & đổi tên đa tệp, `codeAction` `quickfix` gợi ý `use std.*`, và script kiểm định ngoại tuyến `bin/vis-vscode-check`.
- **Sóng 90 (`ST-400a..d`, `VD-462`–`VD-464`, `ADR-008`)**: mở rộng `std.time` (+3 hàm thuần UTC: `format_utc`, `parse_utc`, `from_utc` bên cạnh `now_ms`/`monotonic_ms`) và thêm module `std.crypto` (+6 hàm: `sha256`, `sha256_bytes`, `hmac_sha256`, `ct_eq`, `hex_encode`, `hex_decode`) — **`API-STD 167 → 176`**, `HOST_69`, WASI parity, 0 dep mới, 0 `unsafe`.
- **Sóng 91 (`ST-401a..d`, `VD-463`–`VD-465`, `ADR-009`)**: `vis fmt --normalize-space` (opt-in, chuẩn hoá khoảng trắng biểu thức an toàn, lossless token & idempotent, 0 đổi mặc định); `vis doc <path> [--format md|json] [--public-only]` hỗ trợ thư mục đa module, trích chú thích `##` & chữ ký `cmd` theo CST `Suite`, liên kết chéo `use ./`.
- **Sóng 92 (`ST-402a..d`, `VD-464`/`VD-465`, `ADR-010`)**: `vis check --v2-compat` (4 quy tắc tư vấn di trú `V2-CAPS`/`V2-CHAN0`/`V2-ERRSPAN`/`V2-SET`, 0 đổi exit mặc định), đóng gói `.vsix` ngoại tuyến tái lập SHA-256 (`bin/vis-vscode-pack --verify`), dogfooding dự án đa module `v13_e2e`, tài liệu `docs/MIGRATION-v1-to-v13.md`.

## v1.2.0 — 2026-12-03 (**ĐÃ TAG `v1.2.0` @0f920703`** · Sóng 84–87, `VD-457`..`VD-461`)

> **Bản phát hành additive `v1.2.0` (SemVer `1.x` Additive-Only, `ADR-004`..`ADR-006`)**. Bảo toàn 100% hợp đồng §1
> (`API-STD 167`, `API-CODES 56`, `VBC1 53+2`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, exit `0/1/2/101/130`).

- **Sóng 84 (`ST-395a..d`, `VD-457`–`VD-459`, `ADR-005` + `ADR-004 #127`)**: `#43`/`#120` bổ sung `--strict-caps`/`--no-strict-caps` cho `--sandbox-check`/`--dry` & `vis test`, `#33` pha 1 thêm cờ opt-in `vis run --audit-caps` ghi cảnh báo `[audit-caps] thiếu cap[...]` ra stderr mà không chặn thực thi; `#127` Landlock đàm phán mềm `[ABI::V5, ABI::V3]` (`IOCTL_DEV` + `Truncate`/`Refer`) báo `ABI=V<n>` ở `--sandbox-check` (`landlock` 21/21 PASS).
- **Sóng 85 (`ST-396a..c`, `VD-458`/`VD-459`, `ADR-006`)**: `#114` đối chiếu `source_hash` VBC1 khi nạp cache `.visc` (lệch ⇒ tự biên dịch lại); `#118` pha 1 trường `"yanked": bool` trong manifest/resolver và lệnh ngoại tuyến `vis pkg tree [--json]` & `vis pkg verify` kiểm toàn vẹn 3 phía (giữ `LOCK_PHIEN_BAN = 2`).
- **Sóng 86 (`ST-397a..d`, `VD-459`–`VD-461`, `ADR-004 #83` + `ADR-002`)**: `#83` giải nén `Content-Encoding: gzip` có trần chống zip-bomb `8 MiB` trên sync H1 + async H1 + H2 (`flate2` `rust_backend`) và HTTP/1.1 keep-alive pool theo phiên trên cả sync & async (tự đóng sạch, retry stale 1 lần); tách `worker/pool.rs ≤ 700` dòng.
- **Sóng 87 (`ST-398a..b`, `VD-460`/`VD-461`)**: E2E liên chuỗi `v12_e2e` 3/3 + WASI `400×2` + `csv-join-smoke 22/22` + `psvn` Windows PASS; đồng bộ `docs/SPEC.md` & **đóng 6 mục VS3 (`#43`, `#83`, `#114`, `#118`, `#120`, `#127`)** trong `agent/SO-NO.md` ⇒ `0 mở / 202 đóng / 9 VS3 / 3 không làm / 1 điều hướng = 215`.

## v1.1.0 — 2026-12-01 (**ĐÃ TAG `v1.1.0` @176926ba`** · Sóng 80–83, `VD-447`..`VD-457`/`VD-471`)

> **Bản phát hành additive `v1.1.0` (SemVer `1.x` Additive-Only)**: bảo toàn **100%** hợp đồng ổn định
> [`docs/COMPATIBILITY-v1.md`](docs/COMPATIBILITY-v1.md) §1 (**0 đổi** `API-STD` 167 hàm, `API-CODES` 56 mã,
> `API-VBC1` 53+2 + `Span.file_id`, `VIS_PLUGIN_ABI_V1 = 1`, `LOCK_PHIEN_BAN = 2`, exit `0/1/2/101/130`,
> `cap[*]`). Mọi thay đổi đều qua cổng ADR (`ADR-001`..`ADR-003`). Sổ nợ đóng thêm `#119` ⇒
> **`0 mở / 196 đóng / 15 VS3 / 3 không làm / 1 điều hướng = 215`**.

- **Sóng 80 (`ST-391a..d`, `VD-447`/`VD-448`)**:
  - `ST-391a`: mở nhánh `1.1.0-dev` + vô hiệu hoá cache `1.0.0`.
  - `ST-391b`: triển khai **`#31` `vis.lock` parent-walk an toàn** theo [`ADR-001`](docs/adr/ADR-001-lock-parent-walk.md) (4 điều kiện dừng + kiểm biên symlink, +12 test trong `net_pkg_it/lock_parent_walk.rs`, 0 `unsafe`).
  - `ST-391c`/`ST-391d`: profile yên tĩnh worker `P2b-4b` & soạn [`ADR-002`](docs/adr/ADR-002-worker-p2b-4b.md), [`ADR-003`](docs/adr/ADR-003-cmd-help-and-v11-scope.md).
- **Sóng 81–82b (`ST-392a..d`, `ST-393a..g`, `VD-449`..`VD-452`)**:
  - **`cmd` tự sinh `--help` / `-h`** (`ST-392b`, `ST-393b`, vá assertion `17181b74`, [`ADR-003`](docs/adr/ADR-003-cmd-help-and-v11-scope.md)): dùng `vis_hir::cmdsig::help_text` qua seam `lower/cmd/stage.rs::ha_stage` + `hop.rs` ưu tiên `Type::Str` (`foo --help | lines`), opt-out tĩnh khi `cmd` tự khai `--help`/`-h`, dừng ở `--`, không quét vào `CmdGroup`/`CmdClosure`, parity 100% interp ≡ VM (+8 test E2E `cli_it/cmd_help.rs`).
  - **`#119` `GoiKhoa.deps` per-package trong `vis.lock`** (`ST-392c`, test 0-deps `17181b74`, [`ADR-003`](docs/adr/ADR-003-cmd-help-and-v11-scope.md)): lưu phụ thuộc từng gói vào `packages[].deps`, ẩn hoàn toàn khi rỗng (byte-identical `v1.0.0` cho gói 0 phụ thuộc), giữ nguyên `LOCK_PHIEN_BAN = 2` (+4 test trong `net_pkg_it/pkg_lock.rs`); đóng `#119` trong `agent/SO-NO.md`.
  - **Nền nội bộ `ADR-002` `spawn_cpu_batch`** (`ST-392a`, `ST-393a`, vá `is_parallel`/clone `3ab21151`): `#[doc(hidden)]`, 0 `unsafe`, đo `pool4_none 15,0 → 3,5 ms` (−77%); **chưa nối** vào `vis-interp`/`vis-vm` (dời sang Track `v1.2.0` để bảo vệ độ ổn định `v1.1.0`).
  - **Chuẩn bị Track `v1.2.0`**: đồng bộ `docs/SPEC.md` §8.2/§12.1; A0 biên soạn & ký `ACCEPTED` [`ADR-004`](docs/adr/ADR-004-http-landlock-v12.md) (`#83`/`#127`) và [`ADR-005`](docs/adr/ADR-005-strict-caps-audit-v12.md) (`#43`/`#120`/`#33` opt-in, kèm số đo corpus thật `conformance` 573/573, `sem` 518/525) — chỉ mở mã sau khi cắt tag `v1.1.0`.
- **Sóng 83 (`ST-394a..d`, Luật 2 Pha Pre-Freeze `VD-444` §2)**:
  - `ST-394a` (`17181b74`, `3ab21151`, `efe54e15`): bump `1.1.0-dev → 1.1.0`, re-pin `cache::PHIEN_BAN` (`v110-2026-12-01`) + `assert_ne!` với `1.1.0-dev`/`1.0.0`, vá kiểm toán `cmd_help.rs`/`pkg_lock.rs`/`pool.rs`.
  - `ST-394b`: đồng bộ `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md` cho `v1.1.0`.
  - `ST-394c`/`ST-394d` *(Pha 2 — đang chờ `mps` rảnh)*: Pre-Freeze 3-OS lượt 1 + staging `SHA256SUMS` + WASI + bench yên tĩnh + `R44` + `tag-v110.md`.

## v1.0.0 — 2026-12-01 (GA — Sóng 77–79, **ĐÃ TAG `v1.0.0` GA**, `VD-440`..`VD-446`)

> **Phát hành chính thức `v1.0.0` GA (`VD-446`, 2026-12-01)**: A0 ký GO Q1–Q6 trên bằng chứng
> Sóng 79 (Pre-Freeze 3-OS lượt 1 xanh 3/3 OS trên đúng `H_code 1.0.0` `015bcd18`, **`R43`** PASS
> 41/660) và cắt & đẩy tag annotated **`v1.0.0`** (0 byte mã đổi từ `015bcd18`). Hợp đồng ổn định
> SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](docs/COMPATIBILITY-v1.md)) chính thức có hiệu lực:
> **0 đổi** `API-STD` (167 hàm), `API-CODES` (56 mã), `API-VBC1` (53 opcode nền + `Span.file_id`),
> `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN = 2`, exit `0/1/2/101/130`, `cap[*]`; `BLOCK_COUNT = 31`,
> R8 **39/40**, `ST-309 = DONE`. Tag trước: `v1.0.0-rc1`. Mốc kế tiếp: track **`v1.1.0`** (ADR-gated).

- **Sóng 77 (`ST-388a..d`, `VD-440`/`VD-441`, gate **4002**, không P0/P1 ở mã lõi)**:
  - `ST-388a`: vá dứt điểm flake loopback Windows `os error 10053` với `set_nonblocking(false)`
    ở `net_http.rs` (2 chỗ) — 20/20 PASS trên Linux và `psvn` Windows thật.
  - `ST-388b`: `bin/vis-release` hỗ trợ `.exe` Windows/MINGW + sinh & tự verify `SHA256SUMS`.
  - `ST-388c`: +5 ca dogfooding end-to-end `v1.0.0` trong aggregator `cli_it` (interp ≡ VM).
  - `ST-388d`: `docs/MIGRATION-v06-to-v1.md` + dọn `docs/COMPATIBILITY-v1.md`.
- **Sóng 78 (`ST-389a..d`, `VD-442`/`VD-443` → NO-GO tạm `VD-444`)**:
  - `ST-389a`: bump `1.0.0-rc1 → 1.0.0` (`Cargo.toml`, 2 `Cargo.lock`, `cache::PHIEN_BAN`
    `1.0.0+` re-pin + `assert_ne!` rc1, version tests, README/vscode); diff 100k `lech=0`.
  - `ST-389b` phát hiện 6 mục kỳ vọng MINGW lỗi thời ở `test/release/run.sh` trên `psvn` (chưa chạy
    trên `H_code 1.0.0`); `ST-389c` smoke `fuzz_mutate` 5p **1.256.990 ca `vi_pham=0`** +
    `security_it` **79/79**; `ST-389d` nộp `R42` (40/656) ⇒ A0 chốt NO-GO tạm 1 Sóng & ban hành
    **Luật 2 Pha Pre-Freeze (`VD-444` §2)**.
- **Sóng 79 (`ST-390a..d`, `VD-444`/`VD-445`, Luật 2 Pha tuần tự trên đúng `H_code 1.0.0` `015bcd18`)**:
  - `ST-390a` (PHA 1 — FIX THẬT): sửa `test/release/run.sh` (`HOST_EXE`, `! ls -A | grep -qx 'vis'`,
    regex `SHA256SUMS` `' [ *]'`) & fallback Python `bin/vis-release:316` (`split(None,1)` + strip `*`);
    PASS 100% trên `ps` và `psvn` (`--- release: OK`, **0 mục sai**).
  - `ST-390b` (PHA 1 — FIX THẬT): đồng bộ `test/csv-join-smoke.sh` theo hợp đồng exit `1.0`
    (`VD-241 §3/T5` & `VD-259`), giữ 100% stdout + `cmp -s`; **22/22 PASS** trên `vis 1.0.0`.
  - `ST-390c` (PHA 2 — Pre-Freeze 3-OS lượt 1 duy nhất, `.exit` thật, không re-run):
    - Linux `ps` **4002/4** (`exit 0`, `release: OK`, `rustdoc: OK`); staging `./bin/vis-release`
      thật sinh `vis` (12.071.712 B) + 2 license + `SHA256SUMS` verify **3/3 OK**, `vis --version == vis 1.0.0`.
    - macOS `mps` **3973/3** (`exit 0`, `release: OK`, `st289_version` PASS).
    - Windows `psvn` **3916/3** (`exit 0` lượt 1, `release: OK` **0 mục sai**, `st289_version` PASS, **0 flake `10053`**).
    - `vis-targets` core 47 + sqlite 45 PASS; WASI **400 ca × 2 engine** / sem **390/390**; `vis-diff 100k lech=0`.
    - Bench yên tĩnh tuần tự (`loadavg 0,12..0,48`, pin `taskset -c 6`, 5 vòng A `v0.6.0` vs B
      `vis 1.0.0` thật): **0/10 ca vi phạm ngưỡng `VD-444` Q4** (8/10 ca `0,0%`, `mapbench/vm −1 ms`,
      `trim-matches/interp +1 ms` nhưng wall giảm `48,215→48,183 ms`); không tuyên bố cải thiện.
  - `ST-390d` (PHA 2): nộp **`R43-viscript.{md,json,.json.license}`** PASS (**41 báo cáo / 660 hàng QUEUE**).
- **Chốt GA (`VD-446`)**: `SO-NO.md` **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**,
  `ST-309 = DONE`, 0 `unsafe`, DAG 23 crate / 5 tầng, R8 **39/40**, `BLOCK_COUNT = 31`.

## v1.0.0-rc1 — 2026-11-30 (Release Candidate dòng `1.x`, Hợp đồng Ổn định `1.x`, **ĐÃ TAG `v1.0.0-rc1`**, `VD-435`..`VD-439`)

- **Bump phiên bản & vô hiệu cache (`ST-386a`)**: workspace `0.6.0 → 1.0.0-rc1` (`Cargo.toml` +
  cả 2 `Cargo.lock`); `cache::PHIEN_BAN = "1.0.0-rc1+v100-rc1-2026-11-30"`, re-pin
  `khoa_cache_ghim` + `assert_ne!` với khoá `0.6.0` ⇒ cache cũ tự vô hiệu. `vis --version`
  và `vis version --json` đều trả `1.0.0-rc1`; giữ nguyên `VERSION` VBC1, `API-STD`,
  `API-CODES`, `VIS_PLUGIN_ABI_V1`.
- **Gia cố fuzz/diff hậu-`ST-311` (`ST-386b`)**: 5 ca crafted/boundary/truncated VBC1 cho bảng
  tệp nguồn + `Span.file_id` (`#99`) decode/verify **0 panic** (đăng ký `#[path]` trong
  aggregator `bytecode_it`, **0 `.rs` cấp 1 mới**, giữ R8 **39/40**); sinh ngẫu nhiên phủ
  `int(x)`/`float(x)` (gồm `bool`, biên tràn/NaN `VS0507`) và pattern `Shape.Circle(r)`,
  xác nhận `interp ≡ VM`. `vis-diff 100k lech=0`.
- **Tài liệu người dùng & editor (`ST-386c`)**: đồng bộ `README.md`, `CHEAT-SHEET-ViScript.md`,
  `editors/vscode/package.json` (`0.1.0 → 1.0.0-rc1`) cho `int()`/`float()`, `Shape.Circle(r)`,
  LSP completion sau `.`; `readme-examples` 20/20, `doc-examples` giữ `BLOCK_COUNT = 31`.
- **Hợp đồng ổn định dòng `1.x` (`ST-386d`, `docs/COMPATIBILITY-v1.md`)**: đóng băng
  `API-STD` **167** hàm, `API-CODES` **56** mã, `API-VBC1` **53 opcode nền + mở rộng
  `Span.file_id`** (55 thẻ hiện tại), `VIS_PLUGIN_ABI_V1`, `LOCK_PHIEN_BAN = 2`, mã thoát
  `0/1/2/101/130`, mô hình `cap[Dir/Net/Env/Proc]`; tách biệt chi tiết nội bộ không cam kết
  (cache `.visc`, lời nhắn chẩn đoán phi-mã, thứ tự `Map`, `vis fmt`) và danh sách hoãn
  `v1.1+`/VS4. `doc-examples` PASS (`BLOCK_COUNT = 31`), `rules` R1..R10 OK.
- **Kiểm chứng RC1 (Sóng 76, `ST-387a..d`, `VD-438`/`VD-439`)**:
  - `ST-387a` 3-OS full gate (`.exit` thật): Linux `ps` **3997/4** exit `0`, macOS `mps`
    **3968/3** exit `0`, Windows `psvn` **3911/3** exit `0` (sau 1 re-run; lượt 1 flake
    loopback `os error 10053`, đã xác định root cause `set_nonblocking(false)` ở `net_http.rs`
    để vá dứt điểm ở Sóng 77); WASI `400×2` / sem `390/390`; `vis-release --dry-run` exit `0`
    (`SHA256SUMS` + `.exe` Windows chuyển Sóng 77).
  - `ST-387b` smoke bảo mật/độ bền: `st309_fuzz_verify` **200.000 ca `vi_pham=0`**,
    `fuzz_mutate` 5 phút **636.997 ca `vi_pham=0`**, `worker_leak_it` 2/2 (50k task, 0 rò),
    `landlock` 20/20 (ABI::V3 kernel-enforced), `security_it` 79/79 (sau `cargo build -p vis-cli --bins`).
  - `ST-387c` bench: lượt đo chịu nhiễu tải nền (`ST-387a/b` chạy đồng thời, load `6,68 → 10,56`)
    nên không dùng chứng nhận 0 hồi quy; `rc1` kế thừa `ST-383b` (0 dòng mã engine đổi từ `v0.6.0`),
    và bench yên tĩnh tuần tự bắt buộc chạy lại ở Pre-Freeze **`v1.0.0` GA** (Sóng 78).
  - `ST-387d`: nộp **`R41-viscript.{md,json,.json.license}`** PASS (`39 báo cáo / 648 hàng QUEUE`).
- **Chốt mốc (`VD-439`)**: A0 ký Go Q1–Q7, cắt & đẩy tag annotated **`v1.0.0-rc1`** trên commit
  `[ST-00]` `VD-439` (0 byte mã đổi từ `e5294ccd`), chuyển **`ST-309`: `BLOCKED → DONE`**;
  giữ bất biến `SO-NO.md` **215 = 0/195/16/3/1**, 0 `unsafe`, DAG 23 crate / 5 tầng, R8 **39/40**.
  Kích hoạt feature-freeze dòng `1.x` cho **`v1.0.0` GA** (Sóng 77–78). Tag trước: **`v0.6.0`**.

## v0.6.0 — 2026-11-30 (Kiến trúc 5 Tầng DAG, 0 Nợ Mở, 3-OS Xanh — **ĐÃ TAG `v0.6.0`**, `VD-434`)

- **Kiến trúc 5 Tầng DAG & Vệ sinh kho (`ST-312a..ST-327d`, `VD-289`..`VD-316`)**:
  **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **0 `unsafe`**
  toàn workspace; **0 tệp > 1.000 dòng** (R1 max 958); **R8 = 39/40** (`vis-cli/tests` 8/15);
  `vis-host-linux` vào chung workspace chính (`Landlock ABI::V3`, đóng `#197`); `Value` nén
  **64 → 32 B** + true O(1) CoW `Rc::ptr_eq` (**writebench ~240×**, **listbench 13–21×**);
  `vis-runtime::value_ops` & `worker::orchestrate` một nguồn; `StdId` đóng băng **167** hàm;
  lowering `O(N²) → O(N)` (`#199`, 25k `const` 1,604 → 0,196 s); đóng `#193`/`#195`/`#196`/`#198`–`#215`.
- **Đóng sạch 100% nợ mở (`ST-328..ST-375`, `VD-318`..`VD-413`)**: sổ `SO-NO.md` đạt
  **`215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`** (`VD-403`); gồm các bản vá lớn:
  `#66` cache `ThanhVien` trong `AnalysisHost` (DOT completion **`55,73× → 1,28×`**, `VD-390`),
  `#9` `map.get_or`/`remove` `Var(1)` (`VD-392`), `#99` `Span.file_id` trong VBC1 (`VD-397`,
  trap VM đa tệp chính xác `util.vis:3:5`), `#25` HTTP header cap 64 KiB + `#65` LSP receiver (`VD-352`),
  và 3 bản vá race đường dẫn tạm trong script cổng (`VD-411`/`VD-413`).
- **Tối ưu & Công thái học Ngôn ngữ Sóng 68–69 (`ST-379..ST-380`, `VD-419`..`VD-423`)**:
  - `ST-379a`: khoá vĩnh viễn `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` vào `bin/vis-dev`.
  - `ST-379b`: VM `CallBuiltin` pre-resolved `StdId`/tag 1 lần trong `Vm::new` (0 đổi VBC1/API-STD).
  - `ST-380a`: ép kiểu lõi `int(x)` / `float(x)` cho `int`/`float`/`bool` (`VS0412` cho `str`, `VS0507` cho `NaN`/tràn).
  - `ST-380b`: pattern enum có tiền tố `Shape.Circle(r)` trong `match`/`if let`/`while let` (tương thích ngược 100%).
  - `ST-380c`: LSP completion sau `.` cho phương thức `std.str`/`list`/`map` từ `vis_hir::stdlib::FUNCS`.
  - `ST-379d`/`VD-434`: đồng bộ `docs/SPEC.md` §12 và ranh giới `v1.0` vs `v1.1+` (16 mục VS3 hoãn `v1.1+`).
- **Kiểm chứng 3-OS tươi & Báo cáo (`ST-381..ST-385`, `R40`, `VD-425`..`VD-434`)**:
  - Vá 3 lỗi cross-OS thật: 5 doc-link `vis-host-linux` (`ST-382a`), `TMPDIR` canonicalize Darwin cho `cap[Dir]` (`ST-384a`), `vis_release_canon()` trên Windows (`ST-384b`).
  - **4/4 tiêu chí thoát `VD-289` ĐẠT** (`VD-431`): sổ `0 mở`; 3-OS full gate tươi — Linux `ps`
    **3989/3989 (4 skip)**, macOS `mps` **3960/3960 (3 skip)**, Windows `psvn` **3903/3903 (3 skip)**
    (`rustdoc: OK`, `release: PASS`, exit `0` từ tệp `.exit` thật) + WASI `400×2` / sem `390/390`;
    bench yên tĩnh `ST-383b` 10 ca **0 hồi quy `> +1%`** (load phẳng `1.42 → 1.43`, không tuyên bố cải thiện);
    `vis-diff 100k lech=0`; `R40-viscript.{md,json}` PASS (`38 báo cáo / 640 hàng QUEUE`).
- **Phiên bản**: `0.6.0` (`Cargo.toml` workspace một nguồn, `PHIEN_BAN` `0.6.0+...`); tag trước **`v0.5.5`** @ `3d85bd2`.
  Mốc kế tiếp: **`v1.0.0-rc1`** (Sóng 75–76, `VD-434`/`VD-435`).

## v0.6.0 — 2026-11-24 (Tiền nghiệm thu: ST-311a–d — lịch sử trước VD-289)

- **ST-311a** `525f5054`: vá `#195` — `Frame::loop_ends` O(1) + `MAX_ITER_DEPTH=1.024` +
  `Vm::deadline` `VS0501-TIME` + watchdog `fuzz_mutate`; đóng `#190`; tách `vm/exec.rs`.
- **ST-311b** `0e7532b`: metadata FS Unix theo **fd** (`statat`/`openat`/`readlinkat`), đóng
  **`#194`**; race 100.000 vòng **0 rò** Linux+macOS; `quyen/mod.rs` 1.197→675.
- **ST-311c** `a320e027`: gom test fixture TLS, chuyển http-cancel, gỡ 7 dev-dep, test binary
  78→37, R8≤40.
- **ST-311d** `7b7144b`: gom 6 `builtin_*` vào `builtin/`; chia **10 tệp >1.150 LOC** về ≤1.150;
  thử `-zstack-size` WASI cho `#193` (chưa đóng).
- Gate Linux **3782/4**; Phase C trước đó: 3-OS full PASS, verifier 100M/0, diff 5×100k=0,
  soak 10/10, fuzz parser 2h 861M/0.
- **Chưa tag `v0.6.0`**: chờ ma trận 3-OS + watchdog 2h + soak 24h/fuzz 8h và A0 duyệt `R37`.

## v0.5.5 — 2026-11-23 (Giai đoạn 4.5 — Refactor kiến trúc 4 tầng & tối ưu cấu trúc kho, Pha B)

> **Chưa tag.** Mốc `v0.5.5` nằm trên nhánh `plan/v055-prep` tạo từ `b591e4d` (tích hợp Phase B
> `ST-310a..f` + `main` `8906c70`); **chưa merge `main`**. `v0.5.0` vẫn **chưa tag** — macOS arm64
> Tier 1 còn chờ bằng chứng của mốc đó (3× `bin/vis-gate-macos --full` + soak 4 h + `vis-wasm-sem`).

- **ST-310a** (`23b91df`, merge `4746799`): tách **`crates/vis-core`** (`value/`, `json/` với **một**
  bộ `json_esc` đóng **`#112`**, `host/`, `reactor/`, `http_client/`); **4 crate** `vis-lsp`/
  `vis-loader`/`vis-host-native`/`vis-pkg` **0 dep `vis-interp`**; `interp.rs` 1.460 → **423**,
  `rt.rs` 1.338 → **152**; 0 `unsafe`; diff 100k `lech=0`; `vis-host-wasm` xanh.
- **ST-310b** (`5219f9b`, merge `71138de`): **`vish-term`** là tầng Terminal/Render duy nhất
  (`raw.rs` giữ raw mode); `vis-interp/src/render.rs` chỉ chuyển `Value` → `Table`/`Record`;
  `vish-edit` render qua `AnsiPosix`/`Terminal`; `vis-cli` nối `vish-edit` + `vish-term`
  (`vis repl` TTY dùng editor, non-TTY pipe sạch, `--format text|viterm`); gate Linux **3766/4**.
- **ST-310c** (`3c919f6`, merge `bed9582`): `vis-plugin-abi` còn **350 LOC, 0 dep** (build
  `wasm32-wasip1` **0,22 s**); tách **`crates/vis-plugin-host`** (`wasi/{protocol,runner,sandbox}`,
  `static_reg`, `convert`; tệp lớn nhất **601** < 650); **xoá `cap_fs.rs`** trùng lặp, plugin tĩnh
  dùng duy nhất `vis_host_native::quyen` (0 bản sao `openat2`); gate Linux **3761/0/4**.
- **ST-310d** (`f59ebd8`, merge `29b819b`): `crates/vis-cli/Cargo.toml` còn **12 crate nội bộ**,
  **0 dep OS/TLS/SQLite trực tiếp** (`rusqlite`/`rustls`/`webpki-roots`/`h2`/`tokio`/`mio`/`rustix`
  rời `[dependencies]`, chỉ feature-forwarding); 12/12 tổ hợp feature xanh; gate **3754/4**.
- **ST-310e** (`c08cea5`, merge `dfd3bcf`): gom `vis-cli/tests/` **27 → 8 binary** (`async_it`,
  `cli_it`, `host_conformance`, `host_it`, `lang_it`, `lsp_it`, `sig_it`, `vs3_plugin`); suite
  chuyển về crate chủ (`vis-lsp`, `vis-pkg`, `vis-loader`, `vis-plugin-host`, `vis-host-native`);
  thêm **R8** (≤ 15 binary) + **R9** (cấm bản sao `openat2` ngoài `vis-host-native`) trong `bin/vis-dev`.
- **ST-310f** (`2dbf110`, merge `46a3425`; tích hợp `f0ff9cc` + `b591e4d`): chia thư mục con
  `vis-lsp/src/` & `vis-host-native/src/` (`quyen/`, `async_net/`, `net/`); `bin/vis-targets` phủ
  **100% crate workspace** (18/18); hợp nhất script báo cáo vào `test/report/gen_report_json.py`;
  dọn `agent/JOURNAL/` + archive `CHANGELOG` tiền-`v0.1.0` (VD-142).
- **Nợ**: **`#194` mở** (race metadata-only FS `size`/`list`/`exists`/`walk`, từ
  `JOURNAL/st309-security.md` §4 — ST-310c chỉ thống nhất `openat2`, 0 đổi semantics);
  **`#195` đề xuất** (VM back-edge O(n²)/fuel, chưa cấp số chính thức).
- **Version** 0.5.5 (`version.workspace` một nguồn); `vis --version` ⇒ **`vis 0.5.5`**; cache
  `PHIEN_BAN` thêm `+v055-release-2026-11-23`, khoá
  `903995a78ed8585f360005df18a81a0be3a970c5fdaf2a3f7401cc90ec2100d9`; `assert_ne` khoá 0.5.0
  `fc20a811…` ⇒ cache cũ tự vô hiệu; `Cargo.lock` + `vis-host-wasm/Cargo.lock` đồng bộ 0.5.5.
  Gate Linux **3773/4**. **Tag `v0.5.5`: CHƯA** (và `v0.5.0` cũng chưa).

## v0.5.0 — 2026-11-23 (Giai đoạn 3 — Pha 2 ngôn ngữ, ViShell MVP, macOS Tier 1)

> **Chưa tag.** Mốc `v0.5.0` mới ở trạng thái **prep** trên `main` `f2d3e73`; macOS arm64 Tier 1
> còn **chờ kết quả `ST-300m3`** (3× `bin/vis-gate-macos --full` + soak 4 h + `vis-wasm-sem`).

- **ST-302** (`d3ea467`, merge `b79ae3a`): Pha 2b — `async fn` trong `impl` (`self`/`var self`) +
  `async cmd` (đóng `#13`, giữ `--flag` riêng của `cmd`); `derives Json` sinh **mã thật**
  `to_json`/`from_json` cho `type`/`enum` (từ chối `cap`/`Chan`/`Task`/`fn` bằng `VS0412`, đóng `#8`);
  15 + 3 ca; gate Linux **3676/4**; diff 100k `lech=0`.
- **ST-302b** (`204af84`, merge `6bc4ac3`): `spawn obj.m(args)` / `spawn self.m(args)` cho method
  `async` (method đồng bộ ⇒ `VS0412`), 12 + 1 ca, snapshot formatter; gate Linux **3689/4**.
- **ST-304** (`6e0675a`, merge `8e73e81`): `crates/vish-edit` — soạn dòng đa nền, raw mode
  `rustix::termios` (Unix/macOS) + `crossterm` (Windows), đa dòng tự thụt lề, lịch sử append-only +
  tìm mờ, tô màu CST, Ctrl-C ⇒ 130; 0 `unsafe`; 8/8 + 9 Windows; gate Linux **3679/4**.
- **ST-304b** (`426d636`, merge `1eb2768`): completion theo kiểu (record field/enum variant/`cmd`
  flag/path) + POSIX job control (`&`, `jobs`/`fg`/`bg`/`kill`) + PTY giả; `vish-edit` **17/17**;
  gate Linux **3688/4**.
- **ST-305** (`fa1a70b`..`f2d3e73`, merge `374b4e8`): LSP hover in tham số generic + completion sau
  `std.`; extension `editors/vscode/` (language client `vis lsp --stdio`, TextMate grammar);
  `lsp_it` **155/155**, `vis-lsp` **29/29**; Windows quick **PASS**; refresh `agent/` + docs.
- **ST-306** (`90b2964`, merge `6093aef`): Plugin **tĩnh** Native Rust — `VIS_PLUGIN_ABI_V1`,
  `vis-plugin-abi` (`PluginValue`/`PluginCtx` chỉ quyền host cấp) + `vis-plugin-macros`
  (`#[vis::module]`/`#[vis::func]`), parity interp↔VM; 0 `unsafe`; gate Linux **3680/4**;
  Windows **8/8** + quick **91/91**.
- **ST-307** (`3d247c4` + hardening `f291152`, merge `ab6beb7`/`b5aa40b`): Plugin **động**
  WASI/WASM — `PluginWasi::nap` kiểm magic/version/`_start`/marker ABI trước khi chạy, sandbox chỉ
  preopen `cap` được trao, tắt cứng `--strict-caps`/`--sandbox`; mẫu `test/plugin-wasi` parity qua
  `node:wasi`; **10/10**; gate Linux **3690/4**; Windows quick **91/91**.
- **ST-308** (`79a6d52`, merge `a9eef01`): `crates/vish-term` — `Terminal` trait,
  `AnsiPosix`/`WinConsole`/`ViTermFramed` (JSON Lines `vish-term/1`), `Capabilities`/`Style`/SGR
  16-256-truecolor, `Table`/`Diagnostic`, `display_width` NFC; workspace **16 crate**; gate Linux
  **3691/4**.
- **ST-300m2** (`101a4ad`, merge `5741d23`): đo độc quyền `mps` arm64 — đóng **`#147`** (soak 10
  vòng: `mps` **379,7 s** / `ps` **517,1 s = 0,73×**; gate **0,93×**) và **`#152`** (24 cặp A/B:
  interp **1,0385**, VM **1,0626**).
- **macOS arm64 Tier 1**: **CHƯA công bố** — `ST-300m3` (3× `vis-gate-macos --full` + soak 4 h +
  `vis-wasm-sem` ≥ 388/390) **đang chạy/chờ kết quả**; chỉ tuyên bố khi đủ bằng chứng.
- **Version** 0.5.0 (`version.workspace` một nguồn); `vis --version` ⇒ **`vis 0.5.0`**; cache
  `PHIEN_BAN` `+v050-release-2026-11-23`, khoá
  `fc20a81123cdb432a976e7d3d1fa15b7f4a2dd3b2276241bd0888e55bda53117`; `assert_ne` khoá 0.4.5
  `d92f31c2…` ⇒ cache cũ tự vô hiệu; `vis-host-wasm/Cargo.lock` đồng bộ 0.5.0. **Tag `v0.5.0`:
  CHƯA** (trước: `v0.4.5` @ `3daff62`, `v0.4.1` @ `90844bc`, `v0.4.0` @ `c2accdf`).

## v0.4.5 — 2026-11-23 (Giai đoạn 2 — Platforms)

- **ST-297** (`f4cb136`): đóng `#149`; LSP URI UNC/Windows + `--grant` path; Windows 3× full **3611/0/3**;
  Linux 10× `vis-lsp` 29/29 + `path_impl` 2/2.
- **ST-298** (`f4cb136`): Windows **3× `vis-gate-windows --full` PASS 3611/0/3**; soak 4h
  **985 vòng, fail 0, flake 1**, free RAM 8204–8766 MB; proc/threads 0/0 sau mỗi vòng; fd/handle không đo được sau soak (NO_PROC; không còn tiến trình vis/cargo/rustc); dirty cuối 0; **Windows Tier 1** công bố (caveat `FsGuard`,
  uỷ quyền `VD-283`).
- **ST-299a/299b**: `WasiHost` + `vis-loader` đa tệp trên WASI; native **29/29**, wasm **28/28**.
- **ST-300**: `bin/vis-wasm-sem` **388/390 eligible = 99,5%** (VM 100%), suite **28/28**, nợ `#193`
  (2 ca stack-overflow interp); row `wasm32-wasip1 (runtime)` trong `vis-targets`.
- **Version** 0.4.5; cache `PHIEN_BAN` `+v045-release-2026-11-23`, khoá
  `d92f31c28ed5e97a07976b83be0fb6a3c4c3914120e4e8f98e9fc832685418ce`; fix `bin/vis-dev` fuzz theo
  `CARGO_TARGET_DIR`. **Tag `v0.4.5` trên commit R35 này**; trước: `v0.4.1 @ 90844bc`, `v0.4.0 @ c2accdf`.

## v0.4.1 — 2026-11-23 (Giai đoạn 1.5)

- **Phiên bản**: workspace **0.4.1** (`version.workspace = true`); `vis --version` ⇒ **`vis 0.4.1`**;
  `PHIEN_BAN` thêm `+v041-release-2026-11-23`, khoá cache ghim lại (VD-129) — cache 0.4.0 tự vô
  hiệu; `VERSION` VBC1/ABI không đổi.
- **ST-296a** (`53990c0`): gom test binary — `vis-cli` **280 → 22** binary; gate **352 → 92**
  binary; gate **3656/4**; wall **304 → 210,77 s**.
- **ST-296b** (`067e1a5`/merge `1b27cb8`): tách **`vis-loader`** + **`vis-lsp`**, gom
  `[workspace.dependencies]`; gate **3656/4**; Windows post-merge **3607/0/3**; `lsp` **27/27**,
  `loader` **29/29**, targets core **18/18**.
- **ST-296c** (`ab8d393`): tách tệp sát R1 — `vis-types/stdlib.rs` **1456 → 23 + 11 module**;
  sqlite tests **1495 → 68 + 3**; `lower/expr.rs` **1456 → 702 + 2**; `lower.rs` **1446 → 420 + 2**;
  interp stdlib **68 → 17 tệp**; gate **3656/4**, diff 100k **0 lệch**.
- **ST-296d** (`a1730c5`): **63 tệp R100** vào `agent/archive/`, `DECISIONS-INDEX` **271 VD**;
  `agent/` rời **77 → 19**; **report-check PASS 33/329**.
- **Lock fix final QA** (`11e8120`): `vis-host-wasm/Cargo.lock` ghim **0.4.1** (trước đó 0.4.0 làm
  `bin/vis-targets` bẩn cây trên Windows) — đã xác nhận chạy lại sạch.
- **Final QA Linux @ `5d7791c`**: fresh-clone gate **3656/4**; release **3661/0/4** (445 s);
  **soak 10/10 = 530 s** (3× gate 3656/4, 3× diff 100k `lech=0`, host 54/54, cache 5/5).
- **Final QA Windows @ `5d7791c` + `11e8120`**: full **3607/0/3** (478 s); release **3606/0/3**
  (384 s); worker_frame 12/12+6/6, P1/P2/P3 8/14/10, select 25, h2 33, cancel 8, lsp 27, loader 29;
  `vis 0.4.1`, khoá cache `42f53893…7c0f`.
- **ST-297** (`f4cb136`, merged sau tag): LSP URI/UNC + `--grant` Windows (**`#149` đóng**); gate
  **3660/4** (4 ca mới UNC/mixed/percent + `--grant` Windows), Windows **3× full 3611/0/3**, host
  54/54, targets **18/18 + 17/1**; Linux **10×** `vis-lsp` **29/29**, `path_impl` **2/2** (`8b03077`).
- **ST-299b** (`3b8049c`, merged): `vis-loader` vào `vis-wasm-run` — nạp **đa tệp + `use`** trên
  WASI; native **29/29**, wasm **28/28**.
- **ST-300** (`3581c9a` + `8286caf`, merged): harness `bin/vis-wasm-sem` **388/390 eligible =
  99,5%** (2 stack-overflow interp, VM pass); suite cũ **28/28**, native **29/29**, row
  **`wasm32-wasip1 (runtime)`** trong `vis-targets`.
- **Final Linux soak** (`45122b7`/`84e8eb6`): **10/10** (759 s), 3× diff 100k `lech=0`, host
  54/54, cache 5/5, wasm **28/28**.
- **P2b-3/4** (`16fba3a`, merged): **NO-GO** — bench tỉ lệ **4,0×**, không đạt ≤1,5×; **không đổi
  production**.
- **Flake fix** (`044b289`, test-only): `vs3_worker::spawn_shared_stress_rounds_read_only` poll
  **2 s** sau join (T-INFRA; **0/60** đỏ dưới tải).
- **ST-298** @ `f4cb136`: **3× `vis-gate-windows --full` PASS 3611/0/3** (host 54/54, targets
  18/18 + 17/1, dirty 0); **soak 4h đang chạy** — `985` vòng, `0` fail,
  fd/RSS `free RAM 8204–8766 MB; proc/threads 0/0 sau mỗi vòng; fd/handle không đo được sau soak (NO_PROC; không còn tiến trình vis/cargo/rustc); dirty cuối 0`; **chưa** tuyên bố Windows Tier 1.
- **Tag `v0.4.1` @ `90844bc`** (annotated, pushed); tag trước **`v0.4.0` @ `c2accdf`**.

## v0.4.0 — 2026-11-23

- **Phiên bản**: workspace **0.4.0** (`version.workspace = true` cho mọi crate thành viên);
  `vis --version` ⇒ **`vis 0.4.0`**; `PHIEN_BAN` thêm nhãn `+v040-release-2026-11-23`, khoá cache
  ghim lại (VD-129) — cache 0.3.6 tự vô hiệu, `VERSION` VBC1/ABI không đổi.
- **ST-290** (`3627f3bc`, merge `a48d5b8`): ngân sách ngữ nghĩa mặc định **40M** interp↔VM,
  `VS0509`/`VS0510` (sổ **56** mã), cache VM có trailer `VFEE`; workspace **3594/0/3**, diff 0.
- **ST-291** (`269ff71`, merge `8cc3588`): P2b-1/2 lazy/batched submit + compact `Vec` proxy;
  batch 10k **29,1 ms** interp / **28,6–29,7 ms** VM; gate **3638/4**, Windows verify **3588/0/3**.
- **ST-292** (`eca4e82`, merge `e47b3ca`): P4a/P4b frame + worker pump, `VS0509`/`VS0510` cho
  cross-write/budget, CLI `vis run --workers <N>` (mặc định 1); 12+6 ca frame; gate Linux
  **3656/4**, diff 100k **0 lệch**.
- **ST-293** (`82064e9`, merge `6d6bfe9`): `select_recv*`/`select_send*` trên frame runtime;
  **25 ca**, fairness/waiter, interp↔VM byte-identical; gate **3632/4**, diff 0.
- **ST-294** (`39cc81cc`, merge `e35dcf6`): `async-h2` bỏ giới hạn Unix, chạy Windows qua
  `Nguon`/`mio` và bật **mặc định non-wasm**; Windows h2 **33/33**, Linux gate **3607/4**.
- **ST-295** (`ba4023f`, merge `cd76da5`): `rustix =1.1.6` `openat2(RESOLVE_BENEATH|
  RESOLVE_NO_SYMLINKS)` + fallback `O_NOFOLLOW`; ca đua ghi **100/100 → 0/100**; Landlock `#125`
  (Execute + libs) **18/18**; gate **3613/4**, diff 0.
- **ST-296d** (`b36f8a5` + `4b2484f`): luật **R7** (log >50 KB phải ngoài repo/legacy), nextest
  `retries=0`, `bin/vis-{gc-targets,jobs,status,gate-windows}`; Windows quick **pkg 25 / h2 33 /
  cancel 8 / select 25**.
- **ST-299a** (`5cc1903`, merge `060a744`): `WasiHost` thật cho `wasm32-wasip1` + `vis-wasm-run`;
  native **27/27**, wasm **26/26** trên wasmtime 51 + Node 26; binary **3.430.132 B**.
- **Timing fix** `6c7e188`: `vd270_test_slowest` chịu tải (không `#[ignore]`), giữ kiểm regression.
- **Linux final QA @ `e47b3ca`**: gate **3656 passed / 4 skipped** (352 binary, 195,84 s);
  release **3661/0/4** (445,18 s); **2× soak 10/10** (531 s + 642 s; mỗi soak 3× gate 3656/4,
  3× diff 100k seed `20261115` `lech=0`, 2× host 54/54, 2× cache 5/5); diff ngoài soak seed
  `202611230230` **0 lệch** (100.000; 69,2 s); worker_frame **12/12**, frame_vm **6/6**, P1 **8/8**,
  P2 **14/14**, P3 **10/10**, h2 **34+1**, cancel **8/8**, select **25/25**, pkg **25/25**, host
  **54/54**; budget `--workers 4 --max-budget 5000` → **101 + VS0506/VS0510**.
- **Windows final QA @ `e47b3ca`**: full **3607/0/3** (361 block, 700 s); release **3606/0/3**
  (534 s); worker_frame 12/12 + 6/6, P1 8, P2 14, P3 10, select 25, h2 33, cancel 8, host 54/54,
  targets **18/18 + 17/1**. Release **0.4.0 @ `8696edc`**: `vis.exe` **11.530.240 B**, sha256
  `3813a1b3e7aa2f8608aaf0a168e2dffbc0d904554bf0a096fee5927a821cb065`, `vis 0.4.0`; version 2/2,
  cache 3/3 (khoá `22572d0b…3a8b`), budget parity 101/VS0510, `--workers 0` rc 2.
- **Tag `v0.4.0` trên commit R33** (sau `./vis-dev check` xanh); tag trước **`v0.3.6` @
  `8fa2c09`**. Nhánh **READY chưa merge**, xét sau tag: `plan/w4-st296a-tests` @ `f961b83`
  (gom test binary) và `plan/w3-st296b-crates` @ `7c4c205` (tách `vis-loader`/`vis-lsp`).

## v0.3.6 — 2026-11-22

- **Stage 0 — R0 refactor 0 đổi hành vi**: `vm.rs` **1240**, `frame.rs` **1042**, `value.rs` **1186**, `codegen.rs` **1045**, `tyck/expr.rs` **1064**, `interp/goi.rs` **1155** dòng (ngưỡng ≤1.250); tách `vm/host.rs`, `frame/worker.rs`, `value/show_eq.rs`, `codegen/cau.rs`, `tyck/expr/goi.rs`, `interp/goi_ham.rs`; 0 đổi API/ABI/cache/golden.
- **Gói**: `VS0708` (xác minh chữ ký/khoá tin cậy registry; vi/en/ja; sổ **54** mã, **8** mã module); `pkg update <tên>` dùng **soft pin** — đóng **#142**; `pkg gc --root` lặp/lồng dedupe lock/workspace, không tạo `.vis`.
- **HTTP cancel h1/h2**: `FrameReactorBackend::cancel_task_handles` + safe point `frame_cancel_one` — h1 đóng socket, h2 `RST_STREAM` đúng stream/giữ session dùng chung; `vs3_http_cancel` **5/5** mặc định, **8/8** feature `async-h2`; soak 1 giờ fd/RSS/threads phẳng. Windows fix: test fixture `accept` thừa nonblocking → server blocking + trigger byte; product guard `cancelled` + close order (deregister trước drop socket).
- **Phiên bản**: **0.3.6** (`version.workspace = true` cho 8 crate); `vis --version` = `vis 0.3.6`.
- **Linux — fresh-clone `4c5dec6`**: gate **3581 passed / 3 skipped**; `cargo test --release --workspace --no-fail-fast` **3586 passed / 0 failed / 3 ignored**; P2 **14/14**, P1 **8/8**, P3 **10/10**; h2 **19/19**, feature **34+1**; `pkg` **25/25**, `vs3_registry_sig` **10/10**, `vs3_http_cancel` **5+8**, host **54/54**; diff 100k seed `202611221700` **0 lệch**; **2× soak 10/10 = 20/20 vòng** (593 s + 602 s); `./vis-dev check` PASS.
- **Windows ST-287 fix @ `6b2a2161`**: `vs3_http_cancel` serial **20/20**, default **10/10**, exact lap **20/20** (trước: serial 2/10 pass, default 8/10); workspace **355 block, 3538 passed / 0 failed / 3 ignored**, dirty 0; root cause test fixture (`accept` thừa nonblocking trên Windows; scheduler log không có `cancelreq`/`cancel:1`). Feature h2 **BLOCKED-ENV** (Unix-only). **`v0.3.6` đã tag @ `8fa2c09`** (code `0645700`; Linux 3581/3, Windows 3538/0).

## v0.3.5 — 2026-11-22

- **Fix race cancel-before-run**: `WorkerPool` đặt cờ huỷ **trước** khi enqueue (`spawn_inner`, `spawn_cancelled`, `spawn_shared_with_cancel`); `spawn_parallel` truyền `cancel_before`, bỏ `handle.cancel()` sau spawn. 20.000 vòng sau fix 0 fail; P2 **10× = 140/140**, cancel-before **1.000/1.000**.
- **Windows**: workspace **3528/0/3**, P2 10× 14/14, P1 8/8, P3 10/10 debug+release; release 11.205.120 B; host 54/54.
- **Test-only**: nới biên `net::tcp_het_gio_doc` 400 ms → **3 s** (đo wall-clock cả process 87–130 ms ấm / 1,41 s nguội); 50/50 dưới tải.
- Linux gate **3571/3**; `vis-dev check` PASS. Tag `v0.3.4` chứa race cancel-before, **v0.3.5 thay thế**.
- Không GitHub Actions; macOS ngoài phạm vi.

## v0.3.4 — 2026-11-22

- **Windows async net/TLS/HTTP-1.1**: backend `mio::Source` trực tiếp (IOCP/AFD), `Nguon`, invariant `host_poll`, mã lỗi 10035/10036; psvn **22/22 + 22/22 ×10**, soak **420 vòng / 18.024 test**, workspace **3528/0/3** debug+release, host 54/54, targets 18/18 + 17/1; flake test-only `tcp_explain_tong` (10053) fixed. Async-h2 vẫn **Unix-only**.
- **Async HTTP/2 (feature `async-h2`, default-off)**: `H2Core` dùng chung sync+async; `H<n>` nhiều frame/1 session; cold-start **1.000 vòng** 4 stream/1 connection, cap **10.000 vòng**, soak **2 giờ / 11.052 vòng** (fd 9, RSS 5,9 MB, threads 6), Set-Cookie h1+h2; sync **19/19**, feature **34+1**; cancel task giữa request còn mở.
- **Evaluator worker P1/P2/P3 (opt-in hidden)**: `WorkerMode::{Local,Parallel}`, `run_workers_*` interp+VM; W=1/2/4, snapshot, budget, cancel, cross-write; 10k task **byte-identical**; P2 soak **69.362.370 task**, P3 soak **38.342.130 task**; VM nhanh **~2,3×**; CPU non-frame, frame/P4 chưa, 10k task nhỏ còn <1×.
- **Worker `spawn_shared` (opt-in/test-only)**: `Arc<SendValue>` read-only; map1k **5,62 ms** vs producer 24,63 ms; 100 vòng/6M spawn, Arc về 1.
- **Linux**: gate **3571/3**; fuzz **1.385.002.208 ca** (seed 20261121) + **987.234.956 ca** (seed 20261122), **0 vi phạm**; diff 100k **0 lệch** (nhiều seed); soak **20/20** (fresh-clone b37aa41) + **30/30**.
- **Windows**: workspace **3528/0/3** debug+release; release `vis.exe` **11.205.120 B**; `vis --version`/doctor/smoke OK.
- **Fresh-clone `b37aa41`**: gate **3571/3**, host 54/54, diff 0.
- Không GitHub Actions; macOS ngoài phạm vi.

## v0.3.3 — 2026-11-21

- **Fix HTTP/2 flow-control**: release capacity sau mỗi chunk; body >64 KiB không còn timeout; 8 MiB cap đúng, header 64 KiB, trailer/GOAWAY/timeout.
- Linux gate **3535/3**; Windows psvn **3469/0**; `vs3_http2` **19/19** debug+release; fresh-clone PASS; host 54/54.
- Không GitHub Actions; macOS ngoài phạm vi.

## v0.3.2 — 2026-11-21

- **Async HTTP/1.1 cooperative** (Unix): state machine trên reactor, GET/HEAD/redirect/chunked/EOF, TLS nonblocking, cap 8 MiB; sync giữ nguyên.
- h2 stress 100 request/4 authority; worker stress 50k; TaskId prototype.
- Linux gate **3528/3**; Windows psvn **3462/0** (fix test-only clippy); fresh-clone PASS; host 54/54.
- Windows async HTTP/net chưa có backend. Không GitHub Actions; macOS ngoài phạm vi.
- CLI: `vis --version`/`-V`; `vis doctor` liệt kê đủ `sqlite,tls,pkg-sig,http2`.
- Windows test flake `net::tcp_explain_tong` (RST 10054) fixed test-only; psvn 3/3 3464/0.

## v0.3.1 — 2026-11-21

- **Async net production** (mio) + **async TLS** (rustls nonblocking) trên Unix; loopback read/accept/connect/write/HTTPS.
- **HTTP/2 hardening**: GOAWAY/RST/trailer/204/header cap 64 KiB, retry một lần.
- **Worker stress** 5×10k/50k task, cancel/budget/print/cross-write; 12 ca; h2 soak 5×100 request.
- **h2 multiplex prototype** 4 stream/1 connection, test-only; production vẫn queue tuần tự.
- **TaskId/Value prototype** (feature `taskid-proto` default-off) + proxy completion; ABI mặc định giữ nguyên.
- Linux gate **3512/3**, nightly 18,99M fuzz 0; Windows psvn **3463/0**; fresh-clone PASS; host 54/54.
- Windows async net chưa có backend (test gated).
- Không GitHub Actions; macOS ngoài phạm vi.

## v0.3.0 — 2026-11-21

- **HTTP/2 default-on** (h2 + ALPN, fallback HTTP/1.1, queue reuse 4 authority, idle 15 s); `http2` vào default non-wasm.
- Async `chan(n≥1)` wait-set trên frame (W1f); worker-copy payload lớn (list10k 3,18×, map1k 3,14×).
- Linux gate **3496/3**; Windows psvn **3452/0**; fresh-clone `0d26527` PASS; host 54/54; targets 18/18.
- Sau tag: async net production reactor (mio) đã merge main, vào `v0.3.1`. Không GitHub Actions; macOS ngoài phạm vi.

## v0.2.0 — 2026-11-21

- **Async default** cho chương trình có `async fn` (interp + VM); sync giữ nguyên; Pipe parity; guard 200k.
- **Timeout kênh**: `recv_timeout(ms)->T?`, `send_timeout(ms,v)->bool`; 17 ca.
- **Worker opt-in**: TaskId/proxy, snapshot W>1, print merge, budget atomic; B7 CPU-only 2,59–2,69×.
- HTTP/2 có feature `http2` **default-off**; TLS/keep-alive/cookie/auth, registry HTTP(S)/Ed25519/GC, LSP tệp phụ/incremental.
- Linux gate **3480/3**; nightly 14.728.191 fuzz 0 vi phạm; diff 100k 0 lệch; host 54/54; targets 18/18.
- Windows psvn **3436 passed / 0 failed / 3 ignored**; `vis-dev check` PASS; host 54/54; targets 18/18 + 17/1.
- Fresh-clone `42b700c` PASS; **macOS ngoài phạm vi**; **không GitHub Actions**.
- Còn mở: async net production, worker evaluator, HTTP/2 default-on.

## v0.1.0 — 2026-11-21

- Baseline sau pha 1 + VS3 wave 1: async frame test path (budget/cancel/chan0), TLS/keep-alive/cookie/auth,
  registry HTTP(S) + Ed25519 + GC/migrate, LSP tệp phụ/incremental, Windows fixes.
- Linux gate **3448 passed / 3 skipped**; Windows `cargo test --workspace` **3404 passed / 0 failed**
  (cây tương đương `777af63`); host suite **54/54**.
- **macOS ngoài phạm vi/chưa verify**. Cross-target wasm/Linux trên psvn **BLOCKED-ENV** (thiếu std target).
- Runtime mặc định vẫn single-thread; async default **chưa flip**; HTTP/2 chưa có.

| Đợt | HEAD (mac) | Cổng `--fast` | Số task trong báo cáo |
|---|---|---|---|
| R1 | `b4d7d469` | PASS | 11 |
| R2 | `43107a40` | PASS | 20 |
| R3 | `d971db57` | PASS | 27 |
| R4 | `0463512b` | PASS | 36 |
| R5 | `10353111` | PASS | 49 |
| R6 | `e0f6c234` | PASS | 49 |
| R7 | `29c13395` | PASS | 53 |
| R8 | `bb8393fe` | PASS | 58 |
| R9 | `d3b11346` | PASS | 61 |
| R10 | `8e57eef2` | PASS | 85 |
| R11 | `2f490b41` | PASS | 86 |
| R12 | `8b234a1f` | PASS | 92 |
| R13 | `c1228f1c` | PASS | 100 |
| R14 | `5f068f77` | PASS | 104 |
| R15 | `d012624a` | PASS | 108 |
| R16 | `005b12a8` | PASS | 112 |
| R17 | `e446481c` | PASS | 117 |
| R18 | `637bbebb` | PASS | 121 |
| R19 | `4bb3d0c7` | PASS | 125 |
| R20 | `536f802d` | PASS | 127 |
| R21 | `fcf3ae63` | PASS | 130 |
| R22 | `87fd4f9d` | PASS | 134 |
| R23 | `37d57145` | PASS | 153 |
| R24 | `5e364155` | PASS | 156 |
| R25 | `43b19dfe` | PASS | 164 |
| R26 | `b1c07802` | PASS | 171 |
| R27 | `dd088322` | PASS | 174 |
| R28 | `fdb21d15` | PASS | 177 |
| R29 | `39041b3f` | PASS | 197 |
| R30 | `0d5e0e57` | PASS | 223 (222 DONE) |
| R31 | `31b51d2e` | PASS | 249 (baseline VD-242) |

> Ghi chú (2026-11-21): số API trong từng mục dưới đây là số tại **nhánh lúc viết**; sau merge lấy
> `agent/API-STD.txt` (hiện **163** mục). **R32 chưa có** — đợt A0 đã dừng @ `fc01b9a`;
> nhật ký đầy đủ ở `agent/archive/journal-pre-v040/vd260-report.md`; **VS3 mở** theo VD-271.

## Mốc đáng chú ý

Phần lịch sử **trước `v0.1.0`** (mốc phát triển, đo lường và quyết định cũ) đã tách sang
[`agent/archive/CHANGELOG-pre-v0.1.0.md`](agent/archive/CHANGELOG-pre-v0.1.0.md) — ST-310f,
giữ nguyên nội dung theo **VD-142**; không sửa bản lưu.
