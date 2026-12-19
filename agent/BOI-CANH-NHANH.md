<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc repo). Nó tự chứa: bối cảnh, kiến trúc, trạng thái, bất biến, quyết định đã chốt. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-19 (`VD-945..VD-1008`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** **`v0.13.0` ĐÃ PHÁT HÀNH** (2026-12-19, chỉ tag `v0.13.0`, không `1.0.0`; phá vỡ tương thích có kiểm soát, không `vis migrate`); `v0.12.0` giữ lịch sử, không retag.
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0.

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, có đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript.
- **Bản công khai hiện hành**: **`v0.13.0`** (`VD-1008`, 2026-12-19): bản feature-complete hướng `1.0.0` nhưng **chỉ tag `0.13.0`**, phá vỡ tương thích có kiểm soát; `ST-1369..ST-1391` DONE. Bản trước `v0.12.0` (`9079e4735`, tag `a6e361d5…`, Release `Latest` 14 asset, web `build-20261219110823`) giữ lịch sử, không retag.
- **Bất biến `v0.13.0`**: `API-STD = 502` hàm / 34 module (`216 Result + 64 Option + 222 không kênh`), `API-CODES = 59`, catalog `MsgId` **631** mẫu 5 ngữ, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (dùng `unicode-normalization`/`flate2` có sẵn; ngoại lệ lịch sử `regex-lite`), `R8 = 37/40`, max `src/` 971 dòng (`crates/vis-runtime/src/stdlib/dispatch/time_json.rs`), 0 tệp >1.000 dòng, không `vis migrate`, không retag `v0.1.0..v0.12.0`.
- **Quy trình**: Agent 0 (Architect, chat-only handoff một tệp) + Agent 2 (Builder); Agent 1 (Gatekeeper) đã nghỉ; `antigravity-planner`/`agy` **không phải Agent 0** (`VD-945`), chỉ tham khảo khi chủ dự án gọi rõ, mặc định `gemini-helium-xhigh` (`VD-1002`), ghi model thực tế, override `AGY_PLAN_MODEL`. Commit tiếng Việt có dấu, tách `[ST-###]`/`[ST-00]`.
- **Cuốn sổ**: `agent/QUEUE.md` **1789** hàng (cuối `ST-1391` DONE), `agent/DECISIONS.md` tới `VD-1008` (`DECISIONS-INDEX` 997 mục), báo cáo mới nhất [`reports/R203-viscript.md`](reports/R203-viscript.md), nhật ký [`JOURNAL/2026-12-19-v0.13.0-release.md`](JOURNAL/2026-12-19-v0.13.0-release.md), kế hoạch [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md).

## 1. Dự án là gì

Workspace Rust gồm 24 crate xếp 5 tầng DAG: parser/CST (`vis-syntax`), HIR/kiểu (`vis-hir`, `vis-types`), bytecode/VM/interpreter/runtime (`vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`), loader/pkg/up/host/plugin, CLI/LSP/formatter/REPL (`vis-cli`, `vis-lsp`, `vis-fmt`, `vish-edit`, `vish-term`). Website nằm ở `web/server/` và viết bằng chính ViScript (`main.vis` + `lib/*.vis`).

## 2. Trạng thái `v0.13.0` (bản công khai hiện hành)

- **Ngôn ngữ & lõi**: `ref[T]`/`weak[T]` thật bằng ô nhớ heap `Rc<RefCell<Value>>` + borrow động (`get/set/replace/weak/is_alive/upgrade`, `weak(r)`, identity eq, `Show <ref>/<weak>`, `VS0508` cho Send/worker; giữ `Value` 32B; bỏ identity `ref(x)` cũ — breaking); `defer <expr>` từ khoá mềm LIFO lexical snapshot closure, chạy khi hết khối/return/break/continue/? Err/None ở interp+VM+frame, cấm return/break/continue/? trong biểu thức defer (`VS0412`), chưa chạy trap/pending; derives `Default`/`Ord`/`Hash` cho record/enum/generic (`T.default()`/`T.default[T]()`, `cmp(self,other)->int`, `hash(self)->int` FNV-1a 63-bit, set/map không phụ thuộc thứ tự chèn, chối float/fn `VS0403`, catalog `t0628..t0631`); stream adapter lười/tiêu thụ thêm 12 phương thức (`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`; tổng 20, method lõi 97).
- **Thư viện chuẩn (`API-STD = 502/34`)**: `std/text` (normalize/casefold xấp xỉ/graphemes xấp xỉ/word_count), `std/compress` (gzip/zlib, trần 64 MiB), `std/coll` (sorted_insert/remove/merge_sorted/rotate_left/right), `std/testing` (6 assert trả `Result[(),Error]`), `std/shell` (quote/join/split POSIX+Windows an toàn), `std/time` thêm RFC3339 + số học + IANA/DST qua `zone_offset`/`format_rfc3339_zone` (TZif, provider `/usr/share/zoneinfo`), `std/net` UDP + DNS resolve (handle `U<n>`, `cap[Net]`), `std/crypto.blake3*` (thuần Rust đủ cây), `std/toml` offset date-time RFC3339.
- **Công cụ/DX & an toàn**: `vis lint` L001..L005 (JSON/SARIF, allow/deny, fix L004 an toàn, `[lint]` vis.toml); `vis test` JUnit (`--reporter junit`/`--junit`/`--junit-out`) + snapshot `.snap`/`--update-snapshots`; `vis check --format text|json|sarif` (SARIF 2.1.0, `--stdin`); `vis run --profile <path>` JSON steps/functions; REPL giữ trạng thái/`:load`/không tự chạy `fn main`/top-level `await`; LSP tách `goi_y.rs` + auto-import `use std/<module>`; cưỡng chế `cap[Env]`/`cap[Term]` fail-closed (`VS0604`, lọc `env.vars` theo allowlist, không lộ secret); plugin ABI v3 (thương lượng v1/v2/v3, manifest `timeout_ms` thực thi/`memory_max` kiểm tĩnh/`fuel` parse-validate, cap kind hợp lệ).
- **Tài liệu/web**: 5 ngữ (`docs/{vi,en,ja,zh,ko}`) + `docs/archive`, `docs/SPEC.md`, `docs/COMPATIBILITY.md`, `docs/vi/nang-cap-0.12-len-0.13.md`, CHANGELOG/README 5 ngữ, reference 5 ngữ `502/34`, web tĩnh 5 ngữ `v0.13.0`; toàn bộ docs render động + tìm kiếm 5 ngữ.
- **Phát hành/Pre-Freeze**: `VD-1008`; local đã PASS `vis-diff 100k lech=0` (111.5s, seed `3523158054`), clippy workspace `-D warnings`, `vis-targets`/`--wasm` (WASI sem/suite 30/30/conformance 404×2), fuzz parser 300s `36.433.165 ca` + lex 60s `5.536.256 ca` 0 vi phạm/0 hỏng, build release Linux `vis 0.13.0`/`visup 0.13.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis-vscode-check` v0.13.0, `vis-release-assets --self-test`; gate `--fast`, web-build/soak/browser QA, 3-OS native full `mps`/`psvn`, ký 14 asset, tag/push/Release/deploy web cập nhật đầy đủ trong journal/R203.

## 3. Non-goal/giới hạn trung thực `v0.13.0`

- Chưa triển khai trong `0.13.0`: `Future[T]` lười/`Task[T]` redesign, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, cú pháp `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`, TOML local date/time/local date-time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; `ref` chưa tích hợp `CycleTracker`; `defer` chưa chạy trap/pending; `flat_map` chỉ callback trả list; derives chưa `#[default]`; plugin ABI v3 chưa bytes streaming/fuel runtime.
- **Chưa chạy soak 24h/fuzz 8h** — chỉ soak 10 vòng + fuzz 300s/60s; không tuyên bố hoàn tất bộ cổng đóng băng dài hạn; chỉ tag `v0.13.0`, không `1.0.0`.

## 4. Quyết định đã chốt (`VD-1000..1008`)

- **`VD-1008`**: phát hành `v0.13.0` (2026-12-19, chỉ tag `0.13.0`, không `1.0.0`, không `vis migrate`, phá vỡ tương thích có kiểm soát); ghi nhận phạm vi đã phát hành + non-goal; tag annotated/push/Release Latest 14 asset ký Ed25519/E2E live/deploy web.
- **`VD-1007`**: chủ dự án chấp thuận triển khai kế hoạch + `ADR-035..ADR-041` (`ACCEPTED`), mở sóng thực thi song song tối đa 8 subagent; giữ `v0.12.0` công khai tới khi phát hành `0.13.0`; không tag `1.0.0`; không retag `v0.1.0..v0.12.0`.
- **`VD-1006`** (thay phạm vi `VD-1001`): phân tích lại kế hoạch `0.13.0` thành feature-complete hướng `1.0.0`, 9 sóng `0.13-0..0.13-8`, ADR-035..041, phá vỡ tương thích có kiểm soát; `VD-1005` phát hành `v0.12.0`; `VD-1002` agy mặc định `gemini-helium-xhigh` (không phải Agent 0); `VD-1003`/`VD-1004` sửa flake macOS + tương thích Windows 0.12.

## 5. Việc tiếp theo

1. Hoàn tất phần bằng chứng phát hành `v0.13.0` (gate RC, web-build, soak, browser QA, 3-OS full, ký asset, tag/push/Release/deploy/live check) và ghi vào `R203`/journal/sổ.
2. Sau `0.13.0`: chu kỳ dùng thử thực tế + xử lý non-goal + soak 24h/fuzz 8h trước khi xét `1.0.0`; không retag `v0.1.0..v0.13.0`.
