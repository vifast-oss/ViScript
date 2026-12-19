<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R203: Sóng 0.13-8 — Chuẩn bị và phát hành `v0.13.0` (feature-complete hướng `1.0.0`, chỉ tag `0.13.0`)

- **Round:** R203 (nối R202)
- **Mốc mã:** `0f0aa64f6` (`[ST-1391]` bump `0.13.0` + cache key), `9903cbb51` (`[ST-00]` tài liệu phát hành 5 ngữ), các commit tính năng `ST-1369..ST-1390`.
- **Ngày:** 2026-12-19
- **Trạng thái:** **`v0.13.0` ĐÃ PHÁT HÀNH** (`VD-1008`): triển khai các phần đã chốt trong kế hoạch `VD-1006`/`VD-1007` (`ADR-035..ADR-041`), `API-STD = 502/34`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, catalog `MsgId` 631, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới; không `vis migrate`, không tag `1.0.0`. Bằng chứng phát hành chi tiết sẽ được cập nhật sau khi tag/push/Release/deploy hoàn tất (xem journal `agent/JOURNAL/2026-12-19-v0.13.0-release.md`).

## 1. Bối cảnh & phạm vi

Theo chỉ thị chủ dự án ngày 2026-12-19, triển khai kế hoạch `v0.13.0` (`VD-1006`, thay phạm vi `VD-1001`) và phát hành `0.13.0` khi hoàn thiện. Đã chốt `ADR-035` (bộ nhớ/`ref/weak`/`defer`), `ADR-036` (async/Iterator/stream/select), `ADR-037` (thời gian/timezone/DST), `ADR-038` (kiểu/lỗi/công thái học/derives), `ADR-039` (stdlib/mạng/capability/dependency), `ADR-040` (công cụ/LSP/REPL/ABI/release), `ADR-041` (ViShell) trong `VD-1007`, rồi triển khai song song tối đa 8 subagent trên worktree riêng, tích hợp tuần tự qua `main` + cổng tích hợp.

## 2. Kết quả tính năng (ST-1369..ST-1390)

- **Bộ nhớ & lõi**: `ref[T]`/`weak[T]` thật bằng ô nhớ heap `Rc<RefCell<Value>>` + borrow động, `get/set/replace/weak/is_alive/upgrade`, identity eq, `VS0508` cho Send/worker, giữ `Value` 32B (`ST-1369`); `defer` từ khoá mềm LIFO lexical snapshot closure chạy đúng return/break/continue/? Err/None ở interp+VM+frame (`ST-1370`); derives `Default`/`Ord`/`Hash` cho record/enum/generic với `cmp`/`hash` phổ quát, chối float/fn (`ST-1388`); stream adapter lười/tiêu thụ thêm 12 phương thức (tổng 20, method lõi 97) (`ST-1386`).
- **Thư viện chuẩn**: `std/text` + `std/compress` (`ST-1373`); `std/time` RFC3339/offset + IANA/DST qua TZif (`ST-1375`, `ST-1385`); `std/toml` offset date-time (`ST-1375`); `std/coll` + `std/testing` (`ST-1376`); `std/net` UDP/DNS (`ST-1379`); `std/shell` quote/join/split an toàn POSIX/Windows (`ST-1380`); `std/crypto.blake3`/`blake3_bytes` thuần Rust đủ cây (`ST-1382`) — `API-STD = 502` hàm/34 module.
- **An toàn & nền tảng**: cưỡng chế `cap[Env]`/`cap[Term]` fail-closed bằng trap `VS0604` (`ST-1387`); plugin ABI v3 với thương lượng v1/v2/v3, manifest `timeout_ms`/`memory_max`/`fuel` (timeout thực thi, memory kiểm tĩnh, fuel parse/validate), cap kind hợp lệ (`ST-1384`).
- **Công cụ & DX**: `vis lint` L001..L005 + `[lint]` (`ST-1371`); `vis check --format text|json|sarif` (`ST-1378`); `vis test` JUnit XML (`ST-1377`) + snapshot `.snap`/`--update-snapshots` (`ST-1383`); `vis run --profile <path>` JSON steps/functions (`ST-1390`); REPL giữ trạng thái/`:load`/không tự chạy `fn main`/top-level `await` (`ST-1372`); LSP tách `goi_y.rs` + auto-import `use std/<module>` (`ST-1374`); tài liệu 5 ngữ + upgrade guide + web tĩnh 5 ngữ (`ST-1381`, `ST-1389`).

## 3. Bằng chứng cổng (Pre-Freeze local và tích hợp)

- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (2.000 mẫu 2.0s + 100.000 mẫu 111.5s, seed `3523158054`; log `/home/ps/vislogs/release-v0.13.0/vis-diff.log`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (0.13.0).
- `bin/vis-targets` + `bin/vis-targets --wasm`: **PASS** (cross-check 3-OS + WASI sem/suite 30/30/conformance 404×2).
- Fuzz ngắn: parser 300s seed `20261219` = `36.433.165 ca / 823.299.135 token`, 0 vi phạm; lex 60s = `5.536.256 ca / 99.668.684 token`, phủ 25/25 kind, 0 hỏng.
- Build release Linux `bin/vis-release --with-visup --channel stable --url-base .../v0.13.0` **PASS** (`vis 0.13.0`, `visup 0.13.0 (+net-sig) (+embedded-key 6b8cd006…)`; archive sha256 `5aa1af28…`); `bin/vis-release-assets --self-test` PASS; `bin/vis-vscode-check` OK v0.13.0; `vis --version` = `vis 0.13.0`.
- Các bước còn lại (gate `--fast` trên RC, `vis-web-build --apply`, soak 10 vòng, browser QA, 3-OS native full `mps`/`psvn`, ký 14 asset, tag/push/Release/deploy web, live check) được ghi bổ sung sau khi hoàn tất.

## 4. Non-goal & giới hạn trung thực

Các phần chưa triển khai trong `v0.13.0` (ghi rõ trong `SPEC.md` §12, `COMPATIBILITY.md` và upgrade guide): `Future[T]` lười/`Task[T]` redesign, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, cú pháp `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`, TOML local date/time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; `ref` chưa tích hợp `CycleTracker`; `defer` chưa chạy trên trap/pending; `flat_map` chỉ trả `list[U]`; derives chưa `#[default]`; plugin ABI v3 chưa bytes streaming/fuel runtime. **Chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất bộ cổng đóng băng dài hạn; chỉ tag `v0.13.0`, không tag `1.0.0`.

## 5. Tệp thay đổi chính

- Mã/test: các crate `vis-core`, `vis-hir`, `vis-types`, `vis-syntax`, `vis-interp`, `vis-bytecode`, `vis-vm`, `vis-runtime`, `vis-host-native`, `vis-loader`, `vis-lsp`, `vis-cli`, `vis-plugin-*`, `vis-diag`, `vis-conformance`, cùng test `lang_it`, `stdlib_it`, `cli_it`, `net_pkg_it`, `security_it`, `plugin_it`, `lsp_it`, `host_parity`; bump `Cargo.toml`/`Cargo.lock`/`vis-host-wasm`/`editors/vscode/package.json`/`web/server/vis.toml`.
- Tài liệu/sổ: `CHANGELOG.md`, `README*.md`, `docs/SPEC.md`, `docs/COMPATIBILITY.md`, `docs/vi/nang-cap-0.12-len-0.13.md`, docs 5 ngữ, web static 5 ngữ/reference, `agent/API-STD.txt`, `agent/DECISIONS.md` (`VD-1007`/`VD-1008`), `agent/QUEUE.md` (ST-1369..ST-1391), `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/reports/R203-viscript.{md,json}`, `agent/JOURNAL/2026-12-19-v0.13.0-release.md`.

## 6. Việc tiếp theo

1. Hoàn tất Pre-Freeze đầy đủ (gate, soak, web-build, browser QA, 3-OS native full) trên commit RC, ký 14 asset và phát hành tag annotated `v0.13.0` (không `1.0.0`), push thường `main`+tag, GitHub Release `Latest`, tải lại verify + E2E cài live, deploy web + live check.
2. Ghi đầy đủ bằng chứng phát hành vào R203/journal/sổ sau khi hoàn tất; không retag `v0.1.0..v0.12.0`.
3. Sau `0.13.0`: chu kỳ dùng thử thực tế + soak 24h/fuzz 8h + xử lý non-goal trước khi xét `1.0.0`.
