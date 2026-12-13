<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript cho VS Code

Extension VS Code cho **ViScript `v0.5.0` (đã đóng băng, chờ tag)** (bản công khai hiện hành vẫn là `v0.4.0` tới khi Release): tô màu TextMate + client LSP nối tới `vis lsp --stdio` (xem [`docs/COMPATIBILITY.md`](../../docs/COMPATIBILITY.md), [`docs/SPEC.md`](../../docs/SPEC.md)).

- `package.json`: khai báo language `viscript` (`.vis`, `.vish`), grammar, cấu hình `viscript.serverPath` (mặc định `vis`), version `0.5.0`.
- `syntaxes/viscript.tmLanguage.json`: tô màu cú pháp (chú thích `#`, chuỗi/nội suy, số/đơn vị, từ khoá, kiểu dựng sẵn và `dyn`/`set`/`stream`/`bytes`/`Error`/`Span`/`Chan`/`Task`).
- `extension.js`: `LanguageClient` nối JSON-RPC tới `vis lsp --stdio` (completion gồm `std.*` và sau dấu `.`, hover, definition, references, rename, codeAction, semantic tokens, inlay hint, type definition, implementation, documentSymbol, codeLens kèm lệnh `vis.test.run`, foldingRange, workspaceSymbol, formatting, documentHighlight, selectionRange, signatureHelp, prepareRename và diagnostics). Hàm `resolveVisCommand()` ưu tiên `viscript.serverPath` (khi khác `vis`) → `<VISUP_HOME>/bin/vis(.exe)` (mặc định `~/.visup/bin/vis`) → `vis` trên `PATH`.
- **Cài đặt từ phát hành**: tải `viscript-0.4.0.vsix` từ [GitHub Release `v0.4.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.4.0) rồi chạy:
  ```sh
  code --install-extension viscript-0.4.0.vsix
  ```
- **Phát triển & kiểm định**: chạy `npm install` trong thư mục này rồi nhấn `F5` trong VS Code; kiểm định ngoại tuyến bằng `./bin/vis-vscode-check` và đóng gói `.vsix` tái lập SHA-256 bằng `./bin/vis-vscode-pack --verify`.
- Server `vis` cần có trên `PATH`, hoặc cấu hình qua `viscript.serverPath`, hoặc cài bằng `visup` (xem [`docs/VISUP.md`](../../docs/VISUP.md)).
