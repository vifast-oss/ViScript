<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành (CHANGELOG)

Tóm tắt theo mốc phát hành. Chi tiết kỹ thuật nằm ở `docs/SPEC.md`, `docs/COMPATIBILITY.md` và lịch sử commit.

## v0.1.1 — đang phát triển (Sóng 113)

- **CLI/DX**: `vis run`/`vis test` mặc định chạy **máy ảo bytecode** (+cache), nhanh hơn engine thông dịch **4–19×**; `--interp` giữ engine tham chiếu/debug, `--vm` vẫn được nhận để tương thích script cũ; `vis repl` giữ interp.
- `vis run -e '<mã>'` chạy một đoạn mã ngay; `vis <tệp.vis|.vish> [-- args…]` tự định tuyến như `vis run`; dòng shebang `#!…` ở dòng 1 được bỏ qua.
- **VM**: hỗ trợ tham số variadic `...rest` (gom đối số vị trí còn lại thành `list` tại call-site, không đổi định dạng VBC1).

## v0.1.0 — 2026-12-08 (Phát hành công khai đầu tiên)

Bản phát hành công khai đầu tiên của ViScript. Hợp đồng công khai: `docs/COMPATIBILITY.md` (SemVer `0.x`).

- **Ngôn ngữ lõi**: kiểu tĩnh (`int/float/bool/str/()/list/map/set/Option/Result/Error/Span/chan/stream/dyn Trait`), hàm/closure/generic/trait/impl/enum/match, module `use`, kiểm tra kiểu, bytecode VBC1 (`VERSION=2`, 55 thẻ) và VM/interpreter tương đương.
- **Kiểu & dữ liệu v0.1.0**: `set[T]` (8 phương thức lõi), `stream[T]` kéo lười (9 phương thức lõi), `dyn Trait` dispatch vtable 0 `unsafe`, `Error.span: Span?`.
- **Đồng thời & bộ nhớ**: `async/await`, `chan(0)` rendezvous + `chan(n)` đệm hữu hạn, `SendValue`/`SharedChan` thuần `std::sync`, bộ lập lịch M:N `StealPool` (`VIS_WORKERS`), `CycleTracker` thu hồi chu trình cục bộ (0 `unsafe`), `size_of::<Value>() == 32`.
- **An ninh mặc định**: `--strict-caps` bật mặc định (`--no-strict-caps` để tắt tạm), `NamePolicy::Strict` mặc định, sandbox/capability cho fs/net/proc.
- **Gói & phân phối**: `vis.toml` (parser thuần Rust), MVS, `vis.lock` v3 (`LOCK_PHIEN_BAN=3`, `manifest_hash/sig/checksum_db/deps`), xác minh Ed25519 + SumDB fail-closed (`VS0708`), `vis pkg` (`add/install/update/list/remove/gc/lock/tree/verify/migrate`), `visup` quản lý toolchain.
- **Công cụ**: `vis` (run/check/test/fmt/doc/lsp/repl/pkg/plugin/doctor/version/new), LSP + extension VS Code (grammar, inlay/completion/hover/diagnostic/type_definition), WASI + Plugin ABI V2 (tương thích V1).
- **Bất biến**: 0 `unsafe`, 0 dependency Cargo ngoài mới, DAG 24 crate / 5 tầng, `API-STD=176`, `API-CODES=57`.
