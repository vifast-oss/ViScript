# ViScript cho VS Code (mỏng)

Extension tối thiểu: TextMate grammar + client LSP gọi `vis lsp --stdio`. Khớp `1.4.1` (hợp đồng tương thích `1.x` — xem [hướng dẫn nâng cấp `v0.6 → v1.0`](../../docs/MIGRATION-v06-to-v1.md) và [`docs/COMPATIBILITY-v1.md`](../../docs/COMPATIBILITY-v1.md)).

- `package.json`: khai báo language `viscript` (`.vis`, `.vish`), grammar, cấu hình `viscript.serverPath` (mặc định `vis`); version `1.4.1`.
- `syntaxes/viscript.tmLanguage.json`: grammar cơ bản (comment `#`, string, số, keyword, type, tên hàm).
- `extension.js`: `LanguageClient` nối JSON-RPC tới `vis lsp --stdio`; completion sau `.` cho `std.str`/`list`/`map` (`ST-380c`) và chẩn đoán đa tệp (`Span.file_id`) đi qua cùng phiên LSP. Hàm `resolveVisCommand()` ưu tiên `VIS_BIN` → `<VISUP_HOME>/bin` → `PATH` (ST-405c/ADR-011).
- LSP v2 (ADR-007): completion ngữ cảnh `.`/`::`, hover chữ ký built-in, format toàn tài liệu, semantic tokens, inlay hints, rename có `prepareRename`.
- Ghi chú toolchain `1.4.1`: `std.time` UTC + `std.crypto` (SHA-256/HMAC/`random_bytes`/`secure_eq`) (ADR-008), `vis fmt --normalize-space` & `vis doc` (ADR-009), `vis check --v2-compat` (ADR-010), `visup`/`vis dist` (ADR-011).
- Không build/publish trong repo. Muốn chạy thử: `npm install` trong thư mục này (cần `vscode-languageclient`), rồi F5 trong VS Code. Gói `.vsix` tái lập offline: `./bin/vis-vscode-pack --verify`.
- Server `vis` phải có trên `PATH`, hoặc đặt `viscript.serverPath`, hoặc cài qua `visup` (xem [`docs/VISUP.md`](../../docs/VISUP.md)).
