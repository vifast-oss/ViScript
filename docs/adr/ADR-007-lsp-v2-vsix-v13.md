<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-007 — LSP v2 (Cross-File `references`, Scope/Cross-File `rename`, Quick-Fix `codeAction`) & Kiểm định VS Code Extension cho `v1.3.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-461`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.3.0` (Sóng 89)** trên nhánh cách ly **`track/v1.3`** (rẽ từ `track/v1.2` đã đóng đủ tính năng + SPEC `v1.2.0`). |
| **Căn cứ** | `VD-461`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, 0 đổi `API-STD` (167), 0 đổi `API-CODES` (56), 0 đổi `VBC1`/`LOCK_PHIEN_BAN`. |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật (`crates/vis-lsp/` + `editors/vscode/`)

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **Nền tảng LSP đã có** | `vis-lsp` (7.387 dòng / 31 tệp) đã cài sẵn `AnalysisHost`, `hover`, `definition` (có `workspace::tra_loi_definition` khi không thấy trong tệp), `typeDefinition`, `implementation`, `inlayHint` (679 dòng), `semanticTokens` (514 dòng), `completion`, `signatureHelp`, `documentSymbol`, `workspaceSymbol`, `codeLens`, `foldingRange`, `documentHighlight`, `selectionRange`, `formatting`, `prepareRename`. | `crates/vis-lsp/src/server/khoi_tao.rs:10-60`, `crates/vis-lsp/src/analysis/host.rs:55-135`, `crates/vis-lsp/src/features/dinh_nghia.rs:265-305` |
| **Khoảng hở thật #1 — `references` đơn tệp** | `textDocument/references` chỉ gọi `dinh_nghia::tra_loi_references(&kq, &uri, byte, &id)` quét trong đúng tệp đang mở; **chưa** tìm tham chiếu của ký hiệu `pub` xuyên qua các tệp `.vis`/`.vish` khác trong workspace (`host.root()` + các tài liệu đang mở trong `AnalysisHost`). | `crates/vis-lsp/src/server/run.rs:409-424`, `crates/vis-lsp/src/features/dinh_nghia.rs:240-264` |
| **Khoảng hở thật #2 — `rename` đơn tệp & chưa tôn trọng phạm vi (scope)** | `doi_ten::tra_loi_rename` chỉ duyệt mọi token `Kind::Ident` trùng tên trong đúng 1 tệp đang mở ⇒ (a) đổi tên biến cục bộ `x` trong `fn a()` làm đổi nhầm cả biến cục bộ `x` trong `fn b()` khác hàm; (b) đổi tên ký hiệu cấp tệp `pub fn foo` không lan sang các tệp workspace dùng `foo`. | `crates/vis-lsp/src/features/doi_ten.rs:30-77`, `crates/vis-lsp/src/server/run.rs:328-355` |
| **Khoảng hở thật #3 — `codeAction` chưa có `quickfix`** | `code_action::tra_loi` hiện chỉ trả 1 action duy nhất `source.fixAll` ("Định dạng tài liệu"), bỏ qua chẩn đoán hiện tại; chưa có `quickfix` cho lỗi hay gặp như gọi `fs.*`/`str.*`/`json.*`/`http.*`/`path.*`/`list.*`/`map.*`/`time.*`/`net.*`/`sqlite.*` khi quên `use std.<mod>` (`VS0401`/`VS0402`). | `crates/vis-lsp/src/features/code_action.rs:21-48`, `crates/vis-lsp/src/server/run.rs:558-578` |
| **Khoảng hở thật #4 — kiểm định đóng gói VS Code** | `editors/vscode/` đã có `package.json`, `extension.js`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json`, `README.md`, nhưng chưa có script kiểm định tự động tính nhất quán manifest/grammar/phiên bản/cú pháp (chạy được ngoại tuyến, 0 cần `npm install`/`vsce` mạng). | `editors/vscode/package.json:1-42`, `editors/vscode/extension.js` |

---

## 2. Thiết kế Phê duyệt cho Track `v1.3.0` (Sóng 89 · 0 phụ thuộc Cargo mới · 0 `unsafe`)

### 2.1 Quyết định A — `textDocument/references` Xuyên Workspace (`ST-399a`)
1. Thêm helper trên `AnalysisHost` (`crates/vis-lsp/src/analysis/host.rs`): `pub(crate) fn cac_tai_lieu_mo(&self) -> Vec<(String, String)>` trả danh sách `(uri, text)` đang mở (sắp theo `uri` để tất định).
2. Mở rộng `dinh_nghia::tra_loi_references` (hoặc thêm `tra_loi_references_workspace`) nhận thêm `root: Option<&Path>` và `tai_lieu_mo: &[(String, String)]`:
   - Luôn giữ toàn bộ vị trí trong tệp hiện hành `uri` (tương thích 100% với mọi test `lsp_it` hiện có).
   - Khi ký hiệu tại con trỏ là **ký hiệu cấp tệp** (hoặc không có khai báo cục bộ trong thân hàm — vd `fn`/`type`/`enum`/`const`/`trait`/`alias` cấp tệp, hoặc lời gọi ký hiệu import): quét thêm các tệp đang mở trong `tai_lieu_mo` và các tệp `.vis`/`.vish` dưới `root` (dùng cùng giới hạn quét tệp như `analysis/workspace.rs`, ưu tiên nội dung overlay của `tai_lieu_mo` nếu tệp đang mở, bỏ qua thư mục `.git`/`target`/`.vis`), thu thập mọi token `Kind::Ident` trùng tên bằng `vis_syntax::lex` (bỏ chuỗi/chú thích), sắp thứ tự tất định theo `(uri, span.start)` và giữ cap an toàn (200).
   - Khi ký hiệu tại con trỏ là **tham số / biến cục bộ** bên trong một hàm cụ thể: chỉ tìm trong đúng phạm vi thân hàm đó (không trộn với biến cùng tên ở hàm khác hay tệp khác).

### 2.2 Quyết định B — `textDocument/rename` Tôn trọng Phạm vi & Xuyên Workspace (`ST-399b`)
1. Trong `crates/vis-lsp/src/features/doi_ten.rs`, nâng cấp `tra_loi_rename` (nhận thêm `root: Option<&Path>`, `tai_lieu_mo: &[(String, String)]`):
   - Giữ nguyên kiểm tra `ten_hop_le(ten_moi)` (không rỗng, không từ khoá, định danh hợp lệ; sai hoặc `ten_cu == ten_moi` ⇒ `result:null`).
   - **Phân loại phạm vi ký hiệu từ HIR (`kq.hir`)**:
     - Nếu con trỏ nằm trên **tham số hoặc biến cục bộ** trong một hàm `HItem::Fn`/`HItem::Test` cụ thể (`fn_span` chứa `byte` và tên đó được khai báo là tham số/binder cục bộ trong hàm đó): **CHỈ đổi các token `Kind::Ident` nằm trong khoảng `fn_span` của đúng hàm đó** (tránh hỏng biến trùng tên ở hàm khác!).
     - Nếu con trỏ nằm trên **ký hiệu cấp tệp** (hoặc ký hiệu nhập từ module khác): ngoài tệp hiện tại, nếu có `root` hoặc `tai_lieu_mo` khác, áp dụng edit đa tệp `changes: { uri1: [...], uri2: [...] }` cho các tệp khác trong workspace có chứa token `Kind::Ident == ten_cu` (tôn trọng overlay tài liệu đang mở, bỏ các hàm trong tệp khác có biến cục bộ che khuất cùng tên, cap 200 edit/tệp, thứ tự URI sắp tăng dần tất định).
   - Giữ nguyên hành vi trả `result:null` khi không có edit nào hoặc tên không hợp lệ.

### 2.3 Quyết định C — Quick-Fix `textDocument/codeAction` & Script Kiểm định VS Code (`ST-399c`)
1. **`codeAction` Quick-Fix (`crates/vis-lsp/src/features/code_action.rs`)**:
   - Cập nhật `provider()` quảng cáo `codeActionKinds: ["source.fixAll", "quickfix"]` và cập nhật đồng bộ đúng 8 snapshot hằng `INIT` / `assert_eq!(kinds, ...)` trong `crates/vis-lsp/tests/lsp_it/` (`lsp_code_action.rs`, `lsp/lsp_part1.rs`, `lsp_implementation.rs`, `lsp_type_definition.rs`, `lsp_hover_builtin.rs`, `lsp_hover_method.rs`, `lsp_semantic_tokens.rs`, `lsp_inlay_hint.rs`).
   - Giữ nguyên action `source.fixAll` ("Định dạng tài liệu") khi tài liệu chưa chuẩn format.
   - Bổ sung nhánh **`quickfix`** sinh từ `kq.chan_doan` (các chẩn đoán lỗi tĩnh của tệp đang mở):
     - Nhận diện các tên module stdlib tiêu chuẩn (`fs`, `path`, `str`, `list`, `map`, `json`, `time`, `net`, `http`, `sqlite`) xuất hiện trong chẩn đoán chưa khai báo (`VS0401` / thông điệp chưa định nghĩa tên `<mod>`) mà đầu tệp chưa có `use std.<mod>`.
     - Sinh action `kind: "quickfix"`, `title: "Thêm `use std.<mod>`"`, chèn dòng `use std.<mod>\n` tại dòng đầu sau khối comment SPDX (nếu có) hoặc dòng 0, cột 0; khử trùng theo `<mod>` và sắp theo tên tăng dần để tất định.
     - Hỗ trợ tôn trọng `context.only` nếu client truyền rõ mảng `only` (ví dụ chỉ hỏi `["quickfix"]` hoặc chỉ `["source.fixAll"]`); nếu không truyền `only` ⇒ trả cả hai loại (tương thích ngược hoàn toàn với `lsp_code_action.rs`).
2. **Script kiểm định VS Code Extension ngoại tuyến (`bin/vis-vscode-check`)**:
   - Thêm script tự chứa `bin/vis-vscode-check` (bash + python3, chạy được 0 cần mạng/`npm`/`vsce`, tương thích Linux/macOS/Windows Git Bash) kiểm tra:
     1. `editors/vscode/package.json`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json` là JSON hợp lệ, đủ khoá bắt buộc (`name`, `version`, `publisher`, `engines.vscode`, `main`, `contributes.languages`, `contributes.grammars`).
     2. Mọi tệp tham chiếu (`main`, `configuration`, `grammars[].path`) thực sự tồn tại; mọi tệp `.license` tương ứng có mặt.
     3. `editors/vscode/extension.js` tồn tại, chứa cấu hình gọi `lsp` + `--stdio` (và nếu `node` có sẵn trên PATH thì chạy `node --check editors/vscode/extension.js`).
     4. Phiên bản `editors/vscode/package.json` khớp `workspace.package.version` trong `Cargo.toml`.

---

## 3. Tiêu chí Nghiệm thu (Sóng 89 trên `track/v1.3`)
- **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 giữ 39/40** (test mới đặt trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` khai `#[path]` ở `crates/vis-lsp/tests/lsp_it.rs`).
- Bộ test `lsp_v2` (≥ 6 ca) kiểm đủ:
  1. `references` xuyên 2 tệp trong workspace (tìm thấy ở cả tệp định nghĩa lẫn tệp gọi).
  2. `references` cục bộ chỉ tìm trong đúng hàm (không lẫn biến trùng tên ở hàm khác).
  3. `rename` cục bộ chỉ đổi biến trong đúng hàm, KHÔNG chạm biến cùng tên ở hàm khác.
  4. `rename` ký hiệu cấp tệp tạo `WorkspaceEdit` đa tệp (`changes` chứa đủ ≥ 2 URI, bỏ qua biến cục bộ che khuất).
  5. `codeAction` sinh `quickfix` `"Thêm \`use std.fs\`"` khi tệp dùng `fs.read(...)` mà thiếu `use std.fs` (và áp edit sinh ra tệp qua được `vis check`).
  6. `codeAction` tôn trọng `context.only = ["quickfix"]` vs `["source.fixAll"]`.
- `./bin/vis-vscode-check` exit `0`, toàn bộ `cargo test -p vis-lsp` + `./vis-dev gate --fast` + `clippy --all-targets -D warnings` + `psvn` Windows PASS (restore `DIRTY=0`).
