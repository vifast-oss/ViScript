# ViScript cho VS Code (mỏng)

Extension tối thiểu: TextMate grammar + client LSP gọi `vis lsp --stdio`. Khớp `1.1.0` (hợp đồng tương thích `1.x` — xem [hướng dẫn nâng cấp `v0.6 → v1.0`](../../docs/MIGRATION-v06-to-v1.md) và [`docs/COMPATIBILITY-v1.md`](../../docs/COMPATIBILITY-v1.md)).

- `package.json`: khai báo language `viscript` (`.vis`, `.vish`), grammar, cấu hình `viscript.serverPath` (mặc định `vis`); version `1.1.0`.
- `syntaxes/viscript.tmLanguage.json`: grammar cơ bản (comment `#`, string, số, keyword, type, tên hàm).
- `extension.js`: `LanguageClient` nối JSON-RPC tới `vis lsp --stdio`; completion sau `.` cho `std.str`/`list`/`map` (`ST-380c`) và chẩn đoán đa tệp (`Span.file_id`) đi qua cùng phiên LSP.
- Không build/publish trong repo. Muốn chạy thử: `npm install` trong thư mục này (cần `vscode-languageclient`), rồi F5 trong VS Code.
- Server `vis` phải có trên `PATH` hoặc đặt `viscript.serverPath` tới binary đã build (xem mục cài đặt trong hướng dẫn nâng cấp).
