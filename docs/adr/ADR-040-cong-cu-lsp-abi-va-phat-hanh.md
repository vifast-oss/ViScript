<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-040 — Công cụ, LSP/REPL/test, ABI v3 và phát hành `0.13.0`

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **`vis lint`**: rule deny/warn/hint, cấu hình, `@allow(id)`, `--fix` (rule an toàn), `--json`/`--format sarif`, exit code rõ; rule ưu tiên bug thật (`Future` unused, borrow `ref` qua await, `Result` bị bỏ, `select` không cancel-safe, shell/SQL injection).
2. **`vis fmt`**: canonical ổn định, comment-preserving, idempotent, `--check`, normalize-use/space có chính sách rõ; test vòng tròn parse↔fmt↔parse.
3. **LSP**: tách `crates/vis-lsp/src/features/goi_y.rs` (985 dòng) trước khi thêm; auto-import `use std/<module>` (không có `std.*`), diagnostics 100% 5 ngữ gồm lexical/trap, semanticTokens full, inlay/signature, rename xuyên file gồm named arg, code actions, call/type hierarchy (theo ADR), go-to package/std; golden test JSON-RPC; VS Code extension/VSIX.
4. **REPL/test/CI**: sửa state đột biến trong `if`/`for`/biểu thức; `:load`, history, multiline, `:type/:doc`, top-level `await` nếu khả thi; test runner snapshot/property/tags/sharding/jobs/timeout/coverage lcov/doctest/JUnit-JSON; `vis check --json/--format sarif`; `vis bench --compare`; `vis doc` 5 ngữ/cross-ref.
5. **Debug/profiler**: mức subset (launch/breakpoint/step/stack/locals + JSON CPU trace/alloc counter); full remote attach/heap UI/branch-MC-DC coverage **non-goal** nếu không kịp.
6. **ABI/gói/version**: plugin ABI v3 (version negotiation, capability manifest, lỗi cấu trúc, fuel/bộ nhớ/timeout, bytes streaming, conformance native/WASI); `vis.lock`/VBC1/cache/schema mới nếu ADR-035/036/038 yêu cầu; `visup`/installer/VSIX/release assets cập nhật; `@cfg`/workspace/offline/frozen; asset embed/`vis bundle`/exit code contract.
7. **Phát hành**: tag annotated `v0.13.0` (không `1.0.0`), push thường `main`+tag, GitHub Release `Latest` 14 asset ký Ed25519, tải lại verify + E2E cài live, deploy web + live check 5 ngữ/wasm/healthz; tài liệu 5 ngữ/upgrade guide `0.12→0.13`; không retag `v0.1.0..v0.12.0`.

## Hệ quả & kiểm chứng

- Test CLI/LSP/REPL/PTY/VS Code; CI JSON/JUnit/SARIF/lcov; 3-OS + WASI + browser QA; Pre-Freeze đầy đủ; các mục fallback ghi `VD` + non-goal trong `SPEC.md` §12.
