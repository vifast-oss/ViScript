<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Hoàn thiện & Phát hành ViScript (`v0.6.0 DONE → Pha 4A DONE (R175) → Pha 4B ĐÃ XONG (ST-872b..877, R176, VD-896..901) · Pha 5 ST-878..882 DONE (VD-904..912, R177..R183) · ST-882 DONE → v0.7.0 ĐÃ PHÁT HÀNH LATEST · Sóng cứng hoá hậu v0.7.0 ST-993..1166 DONE (R185/VD-926..927) · Kế hoạch v0.8.0 chốt (VD-927) · Tạm hoãn Hiệu năng`)

> **Vai trò tệp**: Bản điều phối tổng thể cho **Agent 2** sau phát hành **`v0.7.0` Latest** (`VD-912`, 2026-12-15) và Pha 7 bổ sung (`ST-863..867`, `R173`/`R174`, `VD-888..891`).
> **Ưu tiên hiện hành (`VD-892..927`, khung phê duyệt gốc 2026-12-15, mở rộng 2026-12-16)**:
> 1. **ĐÃ XONG (`v0.6.0` + bổ sung)** — **Pha 3 Async v2 (`ST-842..845b`, `R167..R170`)**, **Pha 7 Hiệu năng (`ST-857..867`, `R171..R174`, 9/12 bài thắng Python runtime, R1-mềm 0 mục)**, **Pha 4A Ngôn ngữ & DX (`ST-868..872`, `R175`/`VD-895`)**, **`ST-872b`** (`081f63bd`, Module v2.1 `/` + `pub use`/`pub from`), **toàn bộ Pha 4B (`ST-873..877`, `VD-897..901`/`ADR-027..031`, `API-STD 456/29`, đã đóng `R176`)**, **`ST-878`** (`85d8cf87`, `VD-904`/`ADR-032`, `API-STD 457/29`), **`ST-879`** (`810baa66`, `VD-905`, `R177`), **`ST-880`** (`fcf2a6ce`, `VD-906`, `R178`), **`ST-880b`** (`ebfa1175`, `VD-907`, `R179`), **`ST-880c`** (`c5f94b95`, `VD-908`, `R180`), **`ST-880d`** (`15f08a52`, `VD-909`/`VD-910`, `R181`), và **`ST-881`** (`311a18e9`, `VD-911`, `R182`: Pre-Freeze `v0.7.0`, 3-OS gates + soak/fuzz/WASI xanh), **`ST-882`** (`568efd4b`, `VD-912`, `R183`: build 4 host + VSIX, 13 asset `visup-channel2`, tag annotated + GitHub Release Latest, smoke 3 máy, web `build-20261215185757` 5 ngữ `v0.7.0` 457 hàm).
> 2. **TẠM HOÃN HIỆU NĂNG THÊM** — không mở chiến dịch tối ưu vi mô mới trong đợt này (chỉ giữ chốt không hồi quy >2% khi sửa VM/runtime).
> 3. **ĐÃ PHÁT HÀNH `v0.7.0` (`ST-881 DONE → ST-882 DONE`, `VD-909..912`)** — Agent 2 đã đóng **`ST-881`** (`311a18e9`, `R182`/`VD-911`: Pre-Freeze `v0.7.0`) và **`ST-882`** (`568efd4b`, `R183`/`VD-912`: build 3-OS + VSIX, 13 asset `visup-channel2`, tag annotated `v0.7.0` + GitHub Release Latest, smoke 3 máy Linux + macOS arm64/Rosetta + Windows PASS, web `build-20261215185757` 5 ngữ `v0.7.0` 457 hàm) — chưa nhảy `v1.0.0`; dừng chờ Agent 0/chủ dự án duyệt hậu phát hành.
> 4. **ĐIỀU KIỆN DỪNG AN TOÀN**: nếu bất kỳ cổng 3-OS (`ps`/`mps`/`psvn`), soak/fuzz, xác thực chữ ký hoặc smoke máy thật nào đỏ ⇒ **DỪNG NGAY**, không tạo tag/Release công khai và báo lỗi ngay cho chủ dự án.

---

## 0. Mốc đã hoàn thành (`R159..R175` + `v0.6.0`, `1420` hàng `QUEUE`, cuối `DONE` `ST-877`)

- **Pha 1 Core Soundness (`ST-806..ST-813`)**: `SO-NO = 0 mở / 246 đóng`, `self` thật mọi `impl`, đóng `#235`/`#249`, `list[float]` rỗng `.sum()` = `0.0`, K3 `push`, `const` nâng `Option`.
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 method `Option`/`Result` + vá soundness HOF, sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng chấm, format spec mở rộng, nối dòng `.method()`, `in`/`not in`, cắt lát `xs[a..b]`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId`, LSP inlay + goto xuyên gói + VSIX closure.
- **Phát hành `v0.5.0` & Sóng W/W2 (`ST-827..ST-841d`, `VD-850..874`)**: `v0.5.0` + `v0.5.1` Latest; WASI **390/390**; 5 ngôn ngữ (`vi`/`en`/`ja`/`zh`/`ko`) cho web/docs/chẩn đoán; máy chủ dogfood [`web/server/main.vis`](../web/server/main.vis) + URL sạch + markdown runtime.
- **Pha 4A Ngôn ngữ & DX (`ST-868..872`, `VD-892..895`, `R175`) — DONE**:
  - Module v2 lõi + di chuyển sạch: cô lập `mod_id`, namespace mặc định, `as`, `from ... use`, `../`, 0 `{}`/`*`; đồng bộ `vis fmt`/`doc`/`LSP`/`check`/`new`, migrate `web/server/**`, `test/**`, `docs/SPEC.md`, examples; vá `da_tep` WASI (`73201ec9`).
  - `vis test` giữ ngữ cảnh module gốc + `pub(test)`; Warning `VS0417`/`VS0418`, `MsgId` 100% 5 ngôn ngữ, `long_help` `zh`/`ko`, `API-CODES 57→59`.
  - Generic: derives `Eq/Show/Json` theo instantiation, `Node[T]?` đệ quy, `from_json[T]`, audit HOF `#237`; upcast cụ thể/bound `T → dyn Trait` qua container/hàm generic; `pub`/`pub(test)` cho `const`/alias/newtype/enum xuyên module.
- **Async v2 + Pha 7 + `v0.6.0` (`ST-842..867`, `VD-875..891`, `R167..R174`)**:
  - Async v2: `http.resp_bytes` (`API-STD 420/27`), HTTP server đa kết nối event loop, 7 HTTP client method async (kể cả h2 body), timer hợp tác `time.sleep_ms`, `scope:` có cấu trúc (W=1/2/4), `spawn` closure + capture tĩnh `VS0413`, `async fn` trong `trait` + `spawn d.m()`.
  - **`v0.6.0` Latest** (`2026-12-14`, `6bd68c8e`): 13 asset, smoke 3 máy PASS, web `build-20261215022302`.
  - Pha 7 (`ST-857..867`): **9/12 bài benchmark thắng Python runtime** (`str_transform` 0,48×, `fib_rec` 0,90×, `stream_pipeline` 0,97×, `sort_records` 0,96×); R1-mềm allowlist **0 mục** (`max src/` 998 `lenh.rs`, `fast_exec.rs` 991, `fast_ops.rs` 994, `FastOp ≤ 32 B`).

---

## 1. Ưu tiên 1 — Pha 4A: Hoàn thiện Ngôn ngữ, Module DX, Generic & Đa ngữ (`ST-868..872` + **`ST-872b DONE`**)

*`ST-868..872` đã **DONE** (`R175`/`VD-895`). **`ST-872b` DONE** (`081f63bd`, `VD-896`, [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md) §6) chốt đường dẫn `/` thống nhất + `pub use`/`pub from` facade và migrate sạch 0 legacy.*

| Task | Mục tiêu & Chỗ sửa chính xác | Tiêu chí xong & Cổng bắt buộc |
|---|---|---|
| **ST-868** | **(DONE `e7b45994`)** Module v2 lõi: cô lập `mod_id`, namespace mặc định, `as`, `from ... use`, `../`, 0 `{}`/`*`. | DONE `R175`. |
| **ST-868b** | **(DONE `faeb903b` + `73201ec9`)** Tooling (`fmt`/`doc`/`LSP`/`check`/`new`) & di chuyển sạch toàn repo. | DONE `R175`. |
| **ST-869** | **(DONE `bb4343dc`)** Vá `vis test` ngữ cảnh tệp gốc (`--test-entry`) + `pub(test)`. | DONE `R175`. |
| **ST-870** | **(DONE `c46c5a63` + `ca8a70ee`)** Warning `VS0417`/`VS0418`, `MsgId` 100% 5 ngữ, `long_help` `zh`/`ko`, `API-CODES 57→59`. | DONE `R175`. |
| **ST-871** | **(DONE `0517db55`)** Generic `derives Eq/Show/Json` theo instantiation, đệ quy `Node[T]?`, `from_json[T]`, audit `#237`. | DONE `R175`. |
| **ST-872** | **(DONE `b2fb125b`)** Upcast cụ thể/bound `T → dyn Trait`, tầm nhìn `pub`/`pub(test)` `const`/alias/newtype/enum. | DONE `R175`. |
| **ST-872b** | **(DONE `081f63bd` · Module v2.1 · `ADR-024` §6 / `VD-896`)** (a) **Thống nhất `/` cho mọi đường dẫn `use`/`from`** (`std/fs`, `pkg/web/router`, `./lib/db`, `../lib/auth`; cú pháp cũ `use std.fs`/`use pkg.x` ⇒ `VS0201` gợi ý `/`). (b) **Bổ sung `pub use` & `pub from ... use`** đóng gói mặt tiền thư viện (hỗ trợ chuỗi sub-namespace `web.router.get()`, chỉ re-export mục `pub`, chặn `private`/`pub(test)` ⇒ `VS0301`, cấm `pub(test) use` ⇒ `VS0201`, hiện đủ trên `vis doc --public-only` & LSP). (c) Chuyển sạch 0 legacy toàn repo (`web/server/**`, `test/**`, `docs/SPEC.md`, `doc-examples`, `examples/`, `vis new`, `vis lsp` quickfix, `bin/vis-wasm-suite`). | Test đỏ-trước theo `ADR-024` §6.3: đường dẫn `/` (`std/`, `pkg/`, `./`, `../`), cũ `.` ⇒ `VS0201`; facade `pub use`/`pub from` 1 & 2 tầng, không truyền bắc cầu khi bỏ `pub`, chặn `pub from` private/`pub(test)` ⇒ `VS0301`; `vis fmt` idempotent; `vis doc --public-only`; `gate --fast` + `vis-targets --wasm` + `vis-diff 100k lech=0`. |

---

## 2. Ưu tiên 2 — Pha 4B: Thư viện chuẩn Sản xuất & Nền tảng (`ST-873`..`ST-877` **DONE** — Pha 4B ĐÃ XONG)

*Agent 2 soạn ADR ngắn cho từng sóng/lát thêm `API-STD` và tách `[ST-00]` regen `API-STD.txt` sau khi chốt code; đã được `VD-892` phê duyệt tổng thể.*

- **ST-873 — CSPRNG Windows + Chuẩn hoá API di sản — DONE (`b153395b`, `VD-897`/`ADR-027`, `API-STD 424/27`)**: bật CSPRNG trên Windows (`ring::rand::SystemRandom` feature `windows-csprng`, 0 `unsafe`/0 package mới), gỡ hạn chế `VS0604` của `crypto.random_bytes`/`random_token`/`uuid_v4` trên Windows; thêm `fs.read_raw`/`fs.write_raw` dùng `bytes` thật; thêm `proc.run_out`/`proc.run_with_out` trả bản ghi `ProcOut{code, stdout, stderr}`.
- **ST-874 — Streaming I/O O(1) RAM — DONE (`af2c5ab5`, `VD-898`/`ADR-028`, `API-STD 427/27`)**: `fs.read_lines_stream(p) -> Result[stream[str], Error]`, `csv.stream(p) -> Result[stream[list[str]], Error]`, `json.decode_lines_stream(p) -> Result[stream[Json], Error]` qua `FsGuard`/openat2/`O_NOFOLLOW` + `BufReader<File>`/máy trạng thái lười; 0 nạp toàn tệp; giữ sandbox/capability.
- **ST-875 — `std/bit` & nhị phân — DONE (`7887144a`, `VD-899`/`ADR-029`, `API-STD 446/28`)**: module thứ 28 `std/bit` (7 phép bit `band/bor/bxor/bnot/shl/shr/ushr`, `n ∈ 0..=63`) + 12 hàm `bytes.read/write_u16/32/64_le/be` (`None`/`Err` khi vượt biên, `u64` bit pattern `i64`).
- **ST-876 — `sqlite.transaction` & tiện ích DB — DONE (`133c4a53`, `VD-900`/`ADR-030`, `API-STD 449/28`)**: `sqlite.transaction(str, fn() -> Result[T, Error]) -> Result[T, Error]` tự `COMMIT`/`ROLLBACK` (kể cả trap; chặn lồng), `sqlite.as_bool(SqlValue) -> bool?` nghiêm 0/1, `sqlite.row_map(RowSet, int) -> map[str, SqlValue]?` (âm/vượt biên ⇒ `None`).
- **ST-877 — CLI / DevOps — DONE (`dd8f66d0`, `VD-901`/`ADR-031`, `API-STD 456/29`)**: `fs.temp_dir`/`temp_file` độc quyền 0700/0600 dùng chung helper `vis-core::host::temp`, `proc.spawn` streaming stdout theo dòng (reap/kill con), module 29 `std/term` (4 hàm tái dùng `vish-term`, tôn trọng `NO_COLOR`).

---

## 3. Ưu tiên 3 — Pha 5: Kiểm thử người dùng, Công cụ & Hệ sinh thái sạch 0-legacy / Đóng gói **`v0.7.0`** (`ST-878`..`ST-880` DONE, `ST-880b..882`, `ADR-026` + `VD-902`/`VD-903`/`VD-904`/`VD-905`)

*Đã đóng báo cáo **`R176`** cho trọn `ST-872b + Pha 4B (ST-873..877)`.*

- **ST-878 — DONE (`85d8cf87`, `VD-904`/`ADR-032`, `API-STD 457/29`) — Kiểm thử & Benchmark người dùng**:
  - `assert_eq(a, b)` / `assert_ne(a, b)` / `assert_err(r)` là **built-in sẵn dùng không cần `use`** (parity interp≡VM, diff cấu trúc đệ quy theo đường dẫn tối đa 8 mục, trap `VS0501`; không đổi `API-STD`);
  - `bench` là **từ khoá theo ngữ cảnh** (`bench fn`, giữ nguyên 40 `KEYWORDS`, CST `BenchDecl`/`FnKind::Bench`), bị bỏ qua khi `vis run`/`vis test`, thực thi bằng `vis bench [path] [--filter ...] [--iters N] [--warmup N] [--samples N] [--json]` (min/median/p95/max/mean ns/vòng tất định, đo trong tiến trình bằng `time.monotonic_ns()`);
  - thêm `time.monotonic_ns() -> int`; test `st878_assert_bench` 2 ca parity interp≡VM; `gate --fast` + `vis-diff 100k lech=0` + clippy + WASI xanh.
- **ST-879 — DONE (`810baa66`, `VD-905`, đã đóng `R177`) — Hoàn thiện Công cụ (`REPL`/`fmt`/`LSP`/`tmLanguage`/`bin`)**:
  - `vis repl` state bền qua `if`/`elif`/`while`/`for` lồng (test hồi quy, không sửa code REPL);
  - `vis fmt --normalize-use` (opt-in) chuẩn hoá/gom `use`/`from`/`pub use`/`pub from` + `pub(test)` chuẩn hoá mặc định;
  - `vis lsp` completion/goto/references/highlight cho Module v2.1 và `pub(test)` (lọc visibility theo `test fn`/`bench fn`, alias `from … as`);
  - Cập nhật **`editors/vscode/syntaxes/viscript.tmLanguage.json`** (`from`, `as`, `pub(test)`, `bench`, `assert_eq`/`assert_ne`/`assert_err`, `ProcOut`/`SqlValue`/`RowSet`, `weak`; regex `test fn`/`bench fn`; gỡ `alias`/`newtype`) + allowlist `vis-vscode-check` và dogfood `use std:` gọn trong `web/server/{main,lib/*}.vis`;
  - `bin-hardening` đợt 3 (B): `set -e` an toàn 14 script cổng + fail-injection fixtures 47..57, `vis-targets` chốt cuối.
- **ST-880 (`READY` · `ADR-026` Pha A + `VD-903`) — `vis.toml` duy nhất, `$VIS_HOME` Atomic Store, `vis.lock` v4 gọn (0 `files[]`), Strict Loader & `vis bundle` v2**:
  - Parser `vis.toml` sạch (`[package]` + `include`/`exclude`, `[toolchain]`, `[dependencies]` hỗ trợ `path`/`registry`/`url`/`package`, `[dev-dependencies]`, `[caps]`, `[trust]`, `[diagnostics]` đủ 5 ngữ, `[workspace]` + `[workspace.dependencies]`);
  - **Một gốc duy nhất `$VIS_HOME` (`~/.vis`) — xoá hoàn toàn `VISUP_HOME`, `~/.visup`, `manifest.json`, `.vis/store`, `.vis/pkg`**; Global Store bất biến ghi nguyên tử (`$VIS_HOME/store/tmp/ -> rename` + `.vis-tree.sha256` + read-only, an toàn đa tiến trình);
  - **`vis.lock` v4 TOML nhiều dòng siêu gọn**: chỉ lưu `archive_sha256` + `tree_sha256` + đồ thị `[root]`/`deps = ["alias = name@ver"]` (**bỏ hoàn toàn `files[]`**, JSON 1 dòng, v1/v2/v3/`migrate`);
  - **`vis-loader` v2**: **Strict Dependency Isolation** (cấm phantom dep ⇒ `VS0706`; chặn `[dev-dependencies]` trong mã sản phẩm ⇒ `VS0301`), **Multi-Major Coexistence** (cô lập `pkg/<name>@<ver>/...` theo `mod_id`), đọc thẳng live `path` dep / `./vendor/` / Global Store;
  - Nâng cấp **`vis bundle` v2** (`crates/vis-cli/src/cli/bundle.rs`): đóng `vis.toml` + gọi `vis bundle` không tham số, gom mọi gói vào `vendor/<name>@<ver>/...` trong `.visb` (kiểm `tree_sha256`) để `vis run app.visb` tự chứa 100% ngoại tuyến;
  - Thêm `vis init`, nâng `vis new` sinh `vis.toml`, bật chạy không tham số `vis run` / `check` / `fmt` / `test` / `bench` / `doc` theo `vis.toml` (kèm `-p <member>` cho `[workspace]`).
- **ST-880b (`DONE` `ebfa1175`/`VD-907` · `ADR-026` Pha B + `VD-903`) — CLI 2 từ, MVS Multi-Major, `url`/`github:` + Sparse Index `.tar.gz`, Auto-sync & `pack`/`publish`/`vendor`**:
  - Đưa lệnh hằng ngày lên cấp 1 (2 từ): **`vis add`**, **`vis remove`**, **`vis sync`** *(alias `vis install`)*, **`vis update`** (giữ chuyển tiếp mỏng `vis pkg add|remove|install|sync|update`); đồng bộ 2 chiều nguyên tử `vis.toml` ↔ `vis.lock`;
  - Nâng MVS hỗ trợ **Multi-Major Coexistence** theo `(name, compat_major)` (cùng major chọn 1 bản MVS nhỏ nhất; khác major cùng tồn tại không vỡ kim cương);
  - Hỗ trợ 4 nguồn đồng nhất: `path`, **`url` `.tar.gz` trực tiếp + viết tắt `github:owner/repo@tag`** (tự strip thư mục gốc GitHub, ghim `archive_sha256` + `tree_sha256`, chia sẻ thư viện ngay ngày đầu không cần server registry), **Sparse Index (`vispkg-sparse2`, ETag 304) + `.tar.gz`** (`flate2` đã có, 0 dep mới, bỏ `index.json` & `.tar.b64`), và Sparse Index cục bộ;
  - **Auto-sync minh bạch** khi `vis run`/`test`/`check`/`bench` (tự tải gói thiếu vào Global Store trừ khi đặt `--offline`/`--frozen`/`--locked`);
  - Thêm `vis pkg pack` (đọc thẳng `vis.toml`, **0 `manifest.json`**), `publish`, `vendor`, `outdated`, `verify`, `keygen`, `gc`; gỡ cờ legacy `--vm`; thêm `vis.toml` + unit test `vis test` đầy đủ cho `web/server/lib/*.vis`.
- **ST-880c (`DONE` `c5f94b95`/`VD-908` · `ADR-026` Pha C + `VD-903`) — `visup` v2 sạch 0-legacy, `visup-channel2`, Release Packaging & Viết lại sạch Tài liệu**:
  - `visup` v2 thuần `$VIS_HOME` (**bỏ hoàn toàn `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`**), phân giải 4 bậc từ `vis.toml [toolchain]`; **`visup install <ver|channel>` tải trực tuyến**, `visup update` idempotent không lỗi 404, `visup check`, `visup self update` 1 lệnh mặc định, `auto_install` tuỳ chọn;
  - Tách **`visup doctor`** (và tuỳ chọn `vis doctor --env`) khỏi hợp đồng compile-time tất định của `vis doctor [--json]`; `visup --version` hiển thị `(+net-sig)`;
  - Khoá kín dây chuyền đóng gói: `bin/vis-release-assets` sinh định dạng kênh sạch **`visup-channel2`** (đủ `vis` + `visup` theo từng target, giữ `"version"` cấp 1) + kiểm `net-sig` binary host; `bin/vis-release --with-visup` build tự động `vis-up --features net-sig`; chuẩn hoá `install.sh`/`install.ps1` (thuần `$VIS_HOME`, `$SHELL` PATH trên macOS/Linux, thay `.old` trên Windows, gọi thẳng `visup install`) và VS Code `extension.js` (thuần `$VIS_HOME` → `PATH` + cập nhật `bin/vis-vscode-check`);
  - Viết lại sạch toàn bộ tài liệu đồng bộ Module v2.1 + Hệ sinh thái v2: `docs/SPEC.md` §8–§9, `docs/VISUP.md`, `README.md`, hướng dẫn 5 ngôn ngữ trên web.
  - Kết quả: `visup` 48 ca default/50 ca `net-sig` PASS; `test/visup/install_test.sh`, `test/release/run.sh`, `vis-release-assets --self-test`, `vis-vscode-check`, `vis-targets --wasm` (sem 390/390, suite 30, conformance 404×2), `gate --fast`, clippy workspace `-D warnings`, `vis-docs-check`/`vis-state-check` PASS; báo cáo `R180`/`VD-908`.
- **ST-880d (`DONE` `15f08a52`/`R181` · `ADR-033`/`VD-909`/`VD-910`) — Thay `pub(test)` → `pub(pkg)` & Khoá cổng `entry` (Phương án A)**:
  - **Hệ 3 mức tầm nhìn sạch (`private` / `pub(pkg)` / `pub`)**: đổi `Visibility::TestOnly` thành `Visibility::Package` (`pkg` theo ngữ cảnh trong `pub_pkg_opt`, giữ 40 `KEYWORDS`), từ chối `pub(test)` bằng **`VS0201`**; bỏ toàn bộ nhánh động `cho_pub_test` trong lower/LSP (đổi cờ bật `[dev-dependencies]` trong `vis-loader`/CLI sang `cho_dev_deps` để không làm gãy `vis test`).
  - **Quy tắc `pub(pkg)` & `pub(pkg) use/from`**: thấy khi `!from_pkg && (importer_owner == target_owner)` theo `ChuSoHuu` (`Goc`/`ThanhVien`/`Goi`); ẩn tuyệt đối xuyên `pkg/` và giữa các thành viên workspace (`VS0301`); cấm `pub from` nâng `Private`/`Package` thành `Public` (`VS0301`); siết biên `use ../` cho `ChuSoHuu::ThanhVien` chỉ trong thư mục thành viên (`VS0701`).
  - **Phương án A (khoá cổng `entry` qua `pub use`)**: mọi `use pkg/<alias>/<s1>[/<s2>...]` chỉ giải theo chuỗi **`pub use` mức `Public`** bắt đầu từ `entry` của gói (hỗ trợ bí danh `as`); tệp nội bộ không được `pub use` ở `entry` ⇒ **`VS0301`**.
  - **Đồng bộ công cụ & tài liệu**: `vis fmt` (`pub(pkg)`, `--normalize-use`), `vis-lsp` (bỏ `trong_test_fn`, lọc theo `ChuSoHuu`), `vis doc --public-only` (ẩn `pub(pkg)` kể cả `pub (pkg)` và `pub(pkg) use/from`), `editors/vscode/syntaxes/viscript.tmLanguage.json` + `bin/vis-vscode-check`, `docs/SPEC.md`, `docs/cli.md`, `ADR-032`, README/web 5 ngữ; xuất **`R181`** (DONE).
- **ST-881 (`DONE` `311a18e9`/`625b9918`/docs `e3a859fc`/`R182`/`VD-911` — Pre-Freeze `v0.7.0` theo `VD-909`/`VD-288`)**: bump đồng bộ `0.6.0 → 0.7.0` (`Cargo.toml` + `editors/vscode/package.json` + `vis-host-wasm` + `web/server/vis.toml`), cập nhật `PHIEN_BAN` cache key, viết lại `docs/COMPATIBILITY.md` + `CHANGELOG.md` `v0.7.0` (breaking 0-legacy), tài liệu/web 5 ngữ, rà soát Module v2.1 (23 tệp/42 dòng), vá cổng 3-OS/WASI + trap dọn TMPDIR read-only `bin/vis-soak` (`311a18e9`); `gate --fast`/clippy/`vis-diff 100k lech=0`/WASI 390+30+404×2, 3-OS `ps`/`mps`/`psvn` PASS tại `311a18e9`, soak 10/10 vòng PASS exit 0, fuzz parser 300s+60s 0 vi phạm (ghi trung thực thời lượng thực tế); đóng băng `H_code`.
- **ST-882 (`DONE` `568efd4b`/`R183`/`VD-912` — Phát hành `v0.7.0` theo `VD-909`/`VD-288`)**: build/stage 4 host `vis-release --with-visup` + VSIX `0.7.0`, `vis-release-assets` 13 asset `visup-channel2` 4 target SHA256 12/12; Ed25519 `sig_it` 7/7 + `visup_it` 50/50 + self-test; tag annotated `v0.7.0` tại `568efd4b` + GitHub Release Latest 13 asset; smoke 3 máy Linux/macOS arm64+Rosetta/Windows PASS; `vis-web-build --apply` + deploy `build-20261215185757` 5 ngữ `v0.7.0` 457 hàm; báo cáo `R183`.
- **ST-883..984 (DONE, R184/VD-913..925 — Sóng cứng hoá hậu v0.7.0)**: 70 commit vá đúng đắn/bảo mật, trần tài nguyên, cache lớp 1, memo DAG, siết ST-935/939 (VD-917), ghi nguyên tử gói ST-949 (VD-918), HTTP/chẩn đoán/proc.run/API gap/nội suy/GC/ST-984; hai hàng mở ST-950b/972 chờ duyệt khung và thi công.
- **ST-993..1166 (DONE, R185/VD-926..927 — Sóng cứng hoá hậu v0.7.0 + kế hoạch v0.8.0)**: 172 ID, 185 commit vá đúng đắn/bảo mật/HTTP/TOML/LSP/fs/gói/chẩn đoán/history/archive/CTL, rà soát cặp Muse+Iceman PASS; `VD-927` chốt kế hoạch sạch nợ `v0.8.0` (5 sóng 0.8-A..E), mở khoá hai hàng ST-950b/972.

---

## 4. Pha 7+ Hiệu năng — **TẠM HOÃN** (`VD-892`)

- Đã đạt **9/12** bài benchmark thắng Python runtime (`R174`, `ST-867`).
- Giữ nguyên chuẩn bảo trì **không hồi quy > 2%** (`bench-compare` khi chạm VM/runtime), **chưa** mở tối ưu thêm cho `set_ops` / `json_roundtrip` / `map_build` cho đến sau khi phát hành **`v0.7.0`**.

---

## 4b. Hậu `v0.7.0` → kế hoạch `v0.8.0` (ĐÃ CHỐT bởi `VD-927`, 2026-12-16)

`VD-927` chốt `v0.8.0` là **bản sạch nợ và chín công thái học trước `1.0`**: ưu tiên nhất quán hơn số
lượng tính năng, xoá legacy hơn giữ shim, một nguồn sự thật hơn nhiều parser trùng; phá vỡ tương
thích `0.7` được phép (chỉ có thể có `vis migrate --from 0.7` tạm thời, xoá ở `0.9`).

- **Quyết định mở khoá**: `ST-950b` (`proc.spawn` timeout tổng/idle, `stderr` 3 chế độ, kill nhóm +
  reap, mã lỗi ổn định); `ST-972` (HTTP/1.1 server chunked/keep-alive/pipelining có trần,
  timeout/size cap, HEAD/204/304, TLS native non-goal); cache v3 bỏ nợ class-2 MAC + kiểm biên/hash
  nguồn/phiên bản/tuỳ chọn; store lock bằng `std::fs::File::lock()` + thư mục gói bất biến atomic;
  stdlib trả `Result`/`Option` cho lỗi dữ liệu/người dùng/giới hạn, trap chỉ cho bất biến ngôn ngữ,
  bảng trần tập trung ở `vis-core`; `MsgId` phủ 100% VS01..VS08 + VS05xx ở 5 ngôn ngữ; chữ ký
  Ed25519 bắt buộc cho release/sidecar/sparse metadata; non-goal TLS server native, registry tự
  host, sandbox OS, FFI/`unsafe`, mô phỏng cú pháp Python/JS.
- **Năm sóng**: **0.8-A** gom helper fs/parser, xoá code chết/shim, chia file sát R1, chỉnh luật
  R1/R8 theo kiến trúc; **0.8-B** runtime/giao thức (HTTP/1.1, `proc.spawn`, cache v3 + lock,
  plugin ABI/VISB, cap, fuzz); **0.8-C** DX (global flags/exit code/help/completion, `check --json`
  v2, `explain` mọi mã, fix/migrate, REPL/LSP/test/bench); **0.8-D** ngôn ngữ/stdlib (Module v2.1,
  tên/kênh lỗi, xoá API trùng, docs/web 5 ngữ một nguồn); **0.8-E** phát hành (pkg add/remove/update
  dry-run/verify, lock/store atomic, chữ ký bắt buộc, migration guide, 3-OS/soak/fuzz/vis-diff 100k/
  WASI/VSIX/web rồi mới tag `v0.8.0`; sau 0.8 đóng băng API/format/diagnostics tiến tới `1.0`).

---

---

## 5. Nhắc việc vận hành cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/examples-smoke.sh`.
- **Kiểm đồng bộ sổ bằng máy trước khi push `[ST-00]`**: `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all` (hoặc `--file agent/reports/R<n>-viscript.md` trên shallow clone).
- **Tách bạch `[ST-00]` & `[ST-###]` (`VD-279`)**: commit `[ST-00]` chỉ chứa sổ/ADR/`API-STD`/`API-CODES`/`R<n>`; commit `[ST-###]` chỉ chứa mã nguồn & test. Mọi commit viết **tiếng Việt có dấu đầy đủ** (`VD-453`).
- **Tự chủ đến phát hành `v0.7.0` (`VD-909`/`VD-912`)**: Agent 2 đã đóng **`ST-878..882` (`R176..R183`)** và phát hành **`v0.7.0` Latest** (2026-12-15); sóng cứng hoá hậu phát hành ST-993..1166 đã đóng (R185/VD-926..927); `VD-927` chốt kế hoạch `v0.8.0` (mở khoá ST-950b/972), không nhảy `v1.0.0`.
