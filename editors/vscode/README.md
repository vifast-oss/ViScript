# ViScript cho VS Code (mỏng)

Extension tối thiểu: TextMate grammar + client LSP gọi `vis lsp --stdio`. Khớp `1.4.1` stable (hợp đồng `1.x` — xem [`docs/MIGRATION-v1-to-v13.md`](../../docs/MIGRATION-v1-to-v13.md), [`docs/COMPATIBILITY-v1.md`](../../docs/COMPATIBILITY-v1.md)); hỗ trợ cú pháp v2.0-beta.1 (`dyn`, `set/stream/bytes/Error/Span/Chan/Task`) — xem [`docs/COMPATIBILITY-v2.md`](../../docs/COMPATIBILITY-v2.md), [`docs/MIGRATION-v1-to-v2.md`](../../docs/MIGRATION-v1-to-v2.md).

- `package.json`: khai báo language `viscript` (`.vis`, `.vish`), grammar, cấu hình `viscript.serverPath` (mặc định `vis`); version `2.0.0-beta.1`.
- `syntaxes/viscript.tmLanguage.json`: grammar cơ bản (comment `#`, string, số, keyword, type, tên hàm).
- `extension.js`: `LanguageClient` nối JSON-RPC tới `vis lsp --stdio`; completion sau `.` cho `std.str`/`list`/`map` (`ST-380c`) và chẩn đoán đa tệp (`Span.file_id`) đi qua cùng phiên LSP. Hàm `resolveVisCommand()` (`ST-405b`/`ADR-011`) ưu tiên `viscript.serverPath` (khi khác `vis`) → `<VISUP_HOME>/bin/vis(.exe)` (mặc định `~/.visup/bin/vis`) → `vis` trên `PATH`.
- LSP v2 (`ADR-007`): `references` tôn trọng phạm vi hàm & xuyên workspace, `rename` tôn trọng phạm vi hàm & đa tệp, `codeAction` `quickfix` cho `use std.*`.
- Ghi chú toolchain `1.4.1`: `std.time` UTC (`format_utc`/`parse_utc`/`from_utc`) + `std.crypto` (`sha256`/`sha256_bytes`/`hmac_sha256`/`ct_eq`/`hex_encode`/`hex_decode`) (`ADR-008`), `vis fmt --normalize-space` & `vis doc` (`ADR-009`), `vis check --v2-compat` (`ADR-010`), `visup` (`ADR-011`).
- Không build/publish trong repo. Muốn chạy thử: `npm install` trong thư mục này (cần `vscode-languageclient`), rồi F5 trong VS Code. Kiểm định ngoại tuyến: `./bin/vis-vscode-check`; đóng gói `.vsix` tái lập SHA-256: `./bin/vis-vscode-pack --verify`.
- Server `vis` phải có trên `PATH`, hoặc đặt `viscript.serverPath`, hoặc cài qua `visup` (xem [`docs/VISUP.md`](../../docs/VISUP.md)).
