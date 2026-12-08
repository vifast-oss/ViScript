# ViScript cho VS Code (mỏng)

Extension tối thiểu: TextMate grammar + client LSP gọi `vis lsp --stdio`. Khớp bản `v0.1.0` (xem [`docs/COMPATIBILITY.md`](../../docs/COMPATIBILITY.md), [`docs/SPEC.md`](../../docs/SPEC.md)).

- `package.json`: khai báo language `viscript` (`.vis`, `.vish`), grammar, cấu hình `viscript.serverPath` (mặc định `vis`); version `0.1.0`.
- `syntaxes/viscript.tmLanguage.json`: grammar cơ bản (comment `#`, string, số, keyword, type, tên hàm) và cú pháp `dyn`/`set`/`stream`/`bytes`/`Error`/`Span`/`Chan`/`Task`.
- `extension.js`: `LanguageClient` nối JSON-RPC tới `vis lsp --stdio`; completion/hover/definition/references/rename/semantic tokens/inlay hint/type definition. Hàm `resolveVisCommand()` (`ADR-011`) ưu tiên `viscript.serverPath` (khi khác `vis`) → `<VISUP_HOME>/bin/vis(.exe)` (mặc định `~/.visup/bin/vis`) → `vis` trên `PATH`.
- Ghi chú toolchain: `std.time` UTC + `std.crypto` (`ADR-008`), `vis fmt --normalize-space` & `vis doc` (`ADR-009`), `visup` (`ADR-011`), `set`/`stream`/`dyn Trait`/`chan(0)`/strict-caps mặc định.
- Không build/publish trong repo. Muốn chạy thử: `npm install` trong thư mục này (cần `vscode-languageclient`), rồi F5 trong VS Code. Kiểm định ngoại tuyến: `./bin/vis-vscode-check`; đóng gói `.vsix` tái lập SHA-256: `./bin/vis-vscode-pack --verify`.
- Server `vis` phải có trên `PATH`, hoặc đặt `viscript.serverPath`, hoặc cài qua `visup` (xem [`docs/VISUP.md`](../../docs/VISUP.md)).
