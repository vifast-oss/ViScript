<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-007 — Nâng cấp LSP v2 (tham chiếu xuyên tệp, đổi tên theo phạm vi/xuyên tệp, hành động mã sửa nhanh) và kiểm định tiện ích mở rộng VS Code cho `v1.3.0`

## Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc nhằm mở rộng năng lực của `vis-lsp` trong Track `v1.3.0` (Sóng 89) trên nhánh cách ly `track/v1.3`. Trọng tâm của quyết định gồm ba nhóm năng lực: (i) hỗ trợ `textDocument/references` trên phạm vi toàn workspace; (ii) hỗ trợ `textDocument/rename` có xét đến phạm vi (scope) và có khả năng áp dụng xuyên workspace; (iii) bổ sung `quickfix` cho `textDocument/codeAction` đối với một số lỗi thiếu khai báo `use std.<mod>` thường gặp. Đồng thời, quyết định thiết lập cơ chế kiểm định ngoại tuyến cho gói tiện ích mở rộng VS Code tại `editors/vscode/`.

Quyết định được phê duyệt với trạng thái `ACCEPTED` (`VD-461`, Agent 0, 2026-12-01). Toàn bộ phạm vi thay đổi được giới hạn trong nguyên tắc tương thích ngược nhánh `1.x` (additive-only), không bổ sung phụ thuộc Cargo, không sử dụng `unsafe`, không làm thay đổi `API-STD` (167), `API-CODES` (56), `VBC1`/`LOCK_PHIEN_BAN`.

## Bối cảnh

### 1. Hiện trạng kỹ thuật đã được xác lập

Khảo sát đối chiếu với mã nguồn hiện hành (`crates/vis-lsp/` và `editors/vscode/`) cho thấy `vis-lsp` đã có nền tảng chức năng tương đối đầy đủ. Cụ thể, máy chủ LSP đã triển khai `AnalysisHost`, cùng các tính năng `hover`, `definition` (bao gồm nhánh `workspace::tra_loi_definition` khi không tìm thấy định nghĩa trong tệp hiện tại), `typeDefinition`, `implementation`, `inlayHint`, `semanticTokens`, `completion`, `signatureHelp`, `documentSymbol`, `workspaceSymbol`, `codeLens`, `foldingRange`, `documentHighlight`, `selectionRange`, `formatting`, `prepareRename`.

Các dẫn chứng mã nguồn tiêu biểu (theo văn bản nguồn):

| Hạng mục | Hiện trạng thực tế trong mã | Dẫn chứng `tệp:dòng` |
|---|---|---|
| Nền tảng LSP đã có | `vis-lsp` (7.387 dòng / 31 tệp) đã cài sẵn `AnalysisHost`, `hover`, `definition` (có `workspace::tra_loi_definition` khi không thấy trong tệp), `typeDefinition`, `implementation`, `inlayHint` (679 dòng), `semanticTokens` (514 dòng), `completion`, `signatureHelp`, `documentSymbol`, `workspaceSymbol`, `codeLens`, `foldingRange`, `documentHighlight`, `selectionRange`, `formatting`, `prepareRename`. | `crates/vis-lsp/src/server/khoi_tao.rs:10-60`, `crates/vis-lsp/src/analysis/host.rs:55-135`, `crates/vis-lsp/src/features/dinh_nghia.rs:265-305` |

### 2. Các khoảng hở kỹ thuật cần giải quyết

Phân tích hiện trạng xác định bốn khoảng hở chính, là cơ sở trực tiếp cho quyết định ở mục sau:

| Khoảng hở | Mô tả hiện trạng | Dẫn chứng `tệp:dòng` |
|---|---|---|
| Khoảng hở #1 — `references` đơn tệp | `textDocument/references` chỉ gọi `dinh_nghia::tra_loi_references(&kq, &uri, byte, &id)` và quét trong đúng tệp đang mở; chưa tìm tham chiếu của ký hiệu `pub` xuyên qua các tệp `.vis`/`.vish` khác trong workspace (`host.root()` + các tài liệu đang mở trong `AnalysisHost`). | `crates/vis-lsp/src/server/run.rs:409-424`, `crates/vis-lsp/src/features/dinh_nghia.rs:240-264` |
| Khoảng hở #2 — `rename` đơn tệp và chưa tôn trọng phạm vi (scope) | `doi_ten::tra_loi_rename` chỉ duyệt mọi token `Kind::Ident` trùng tên trong đúng một tệp đang mở; do đó (a) đổi tên biến cục bộ `x` trong `fn a()` có thể làm đổi nhầm biến cục bộ `x` trong `fn b()` khác hàm; (b) đổi tên ký hiệu cấp tệp `pub fn foo` không lan sang các tệp workspace sử dụng `foo`. | `crates/vis-lsp/src/features/doi_ten.rs:30-77`, `crates/vis-lsp/src/server/run.rs:328-355` |
| Khoảng hở #3 — `codeAction` chưa có `quickfix` | `code_action::tra_loi` hiện chỉ trả về một hành động duy nhất `source.fixAll` ("Định dạng tài liệu"), bỏ qua chẩn đoán hiện tại; chưa có `quickfix` cho các lỗi thường gặp như gọi `fs.*`/`str.*`/`json.*`/`http.*`/`path.*`/`list.*`/`map.*`/`time.*`/`net.*`/`sqlite.*` khi quên `use std.<mod>` (`VS0401`/`VS0402`). | `crates/vis-lsp/src/features/code_action.rs:21-48`, `crates/vis-lsp/src/server/run.rs:558-578` |
| Khoảng hở #4 — kiểm định đóng gói VS Code | `editors/vscode/` đã có `package.json`, `extension.js`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json`, `README.md`, nhưng chưa có kịch bản kiểm định tự động về tính nhất quán manifest/grammar/phiên bản/cú pháp (chạy được ngoại tuyến, không cần `npm install`/`vsce` qua mạng). | `editors/vscode/package.json:1-42`, `editors/vscode/extension.js` |

### 3. Ràng buộc chi phối

Quyết định phải thỏa đồng thời các ràng buộc sau: phạm vi SemVer `1.x` additive-only; không bổ sung phụ thuộc Cargo mới; không sử dụng `unsafe`; không thay đổi `API-STD` (167), `API-CODES` (56), `VBC1`/`LOCK_PHIEN_BAN`. Các ràng buộc này quy định biên độ cho phép của mọi phương án thiết kế.

## Quyết định

Quyết định được cấu trúc thành ba phương án kỹ thuật tương ứng với các khoảng hở #1–#4.

### Quyết định A — Mở rộng `textDocument/references` sang phạm vi workspace (`ST-399a`)

1. Bổ sung hàm hỗ trợ trên `AnalysisHost` (`crates/vis-lsp/src/analysis/host.rs`): `pub(crate) fn cac_tai_lieu_mo(&self) -> Vec<(String, String)>`, trả về danh sách `(uri, text)` đang mở, được sắp theo `uri` nhằm bảo đảm tính tất định.
2. Mở rộng `dinh_nghia::tra_loi_references` (hoặc bổ sung `tra_loi_references_workspace`) để nhận thêm `root: Option<&Path>` và `tai_lieu_mo: &[(String, String)]`, với các quy tắc sau:
   - Luôn giữ toàn bộ vị trí trong tệp hiện hành `uri` (bảo toàn tương thích 100% với các kiểm thử `lsp_it` hiện có).
   - Khi ký hiệu tại con trỏ là ký hiệu cấp tệp (hoặc không có khai báo cục bộ trong thân hàm — ví dụ `fn`/`type`/`enum`/`const`/`trait`/`alias` cấp tệp, hoặc lời gọi ký hiệu được nhập): quét thêm các tệp đang mở trong `tai_lieu_mo` và các tệp `.vis`/`.vish` dưới `root` (dùng cùng giới hạn quét tệp như `analysis/workspace.rs`, ưu tiên nội dung overlay của `tai_lieu_mo` nếu tệp đang mở, bỏ qua thư mục `.git`/`target`/`.vis`), thu thập mọi token `Kind::Ident` trùng tên bằng `vis_syntax::lex` (bỏ qua chuỗi/chú thích), sắp thứ tự tất định theo `(uri, span.start)` và áp dụng ngưỡng an toàn (cap) 200.
   - Khi ký hiệu tại con trỏ là tham số hoặc biến cục bộ bên trong một hàm cụ thể: chỉ tìm trong đúng phạm vi thân hàm đó (không trộn với biến cùng tên ở hàm khác hay tệp khác).

### Quyết định B — Mở rộng `textDocument/rename` để tôn trọng phạm vi và hỗ trợ xuyên workspace (`ST-399b`)

1. Trong `crates/vis-lsp/src/features/doi_ten.rs`, nâng cấp `tra_loi_rename` (nhận thêm `root: Option<&Path>`, `tai_lieu_mo: &[(String, String)]`) theo các quy tắc sau:
   - Giữ nguyên kiểm tra `ten_hop_le(ten_moi)` (không rỗng, không phải từ khóa, là định danh hợp lệ; nếu không hợp lệ hoặc `ten_cu == ten_moi` thì trả `result:null`).
   - Phân loại phạm vi ký hiệu dựa trên HIR (`kq.hir`):
     - Nếu con trỏ nằm trên tham số hoặc biến cục bộ trong một hàm `HItem::Fn`/`HItem::Test` cụ thể (`fn_span` chứa `byte` và tên đó được khai báo là tham số/binder cục bộ trong hàm đó): chỉ đổi các token `Kind::Ident` nằm trong khoảng `fn_span` của đúng hàm đó (tránh làm thay đổi biến trùng tên ở hàm khác).
     - Nếu con trỏ nằm trên ký hiệu cấp tệp (hoặc ký hiệu nhập từ module khác): ngoài tệp hiện tại, nếu có `root` hoặc `tai_lieu_mo` khác, áp dụng chỉnh sửa đa tệp `changes: { uri1: [...], uri2: [...] }` cho các tệp khác trong workspace có chứa token `Kind::Ident == ten_cu` (tôn trọng overlay tài liệu đang mở, bỏ qua các hàm trong tệp khác có biến cục bộ che khuất cùng tên, giới hạn 200 chỉnh sửa/tệp, thứ tự URI sắp tăng dần để bảo đảm tính tất định).
   - Giữ nguyên hành vi trả `result:null` khi không có chỉnh sửa nào hoặc tên không hợp lệ.

### Quyết định C — Bổ sung `quickfix` cho `textDocument/codeAction` và kịch bản kiểm định VS Code (`ST-399c`)

1. **`codeAction` Quick-Fix (`crates/vis-lsp/src/features/code_action.rs`)**:
   - Cập nhật `provider()` để quảng cáo `codeActionKinds: ["source.fixAll", "quickfix"]` và cập nhật đồng bộ đúng 8 snapshot hằng `INIT` / `assert_eq!(kinds, ...)` trong `crates/vis-lsp/tests/lsp_it/` (`lsp_code_action.rs`, `lsp/lsp_part1.rs`, `lsp_implementation.rs`, `lsp_type_definition.rs`, `lsp_hover_builtin.rs`, `lsp_hover_method.rs`, `lsp_semantic_tokens.rs`, `lsp_inlay_hint.rs`).
   - Giữ nguyên hành động `source.fixAll` ("Định dạng tài liệu") khi tài liệu chưa ở dạng định dạng chuẩn.
   - Bổ sung nhánh `quickfix` sinh từ `kq.chan_doan` (các chẩn đoán lỗi tĩnh của tệp đang mở):
     - Nhận diện các tên module stdlib tiêu chuẩn (`fs`, `path`, `str`, `list`, `map`, `json`, `time`, `net`, `http`, `sqlite`) xuất hiện trong chẩn đoán chưa khai báo (`VS0401` / thông điệp chưa định nghĩa tên `<mod>`) trong khi đầu tệp chưa có `use std.<mod>`.
     - Sinh hành động `kind: "quickfix"`, `title: "Thêm \`use std.<mod>\`"`, chèn dòng `use std.<mod>\n` tại dòng đầu sau khối comment SPDX (nếu có) hoặc tại dòng 0, cột 0; khử trùng theo `<mod>` và sắp theo tên tăng dần để bảo đảm tính tất định.
     - Tôn trọng `context.only` nếu client truyền rõ mảng `only` (ví dụ chỉ hỏi `["quickfix"]` hoặc chỉ `["source.fixAll"]`); nếu không truyền `only` thì trả cả hai loại (tương thích ngược hoàn toàn với `lsp_code_action.rs`).

2. **Kịch bản kiểm định tiện ích mở rộng VS Code ngoại tuyến (`bin/vis-vscode-check`)**:
   - Bổ sung kịch bản tự chứa `bin/vis-vscode-check` (bash + python3, chạy được mà không cần mạng/`npm`/`vsce`, tương thích Linux/macOS/Windows Git Bash) với các kiểm tra sau:
     1. `editors/vscode/package.json`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json` là JSON hợp lệ và có đủ khóa bắt buộc (`name`, `version`, `publisher`, `engines.vscode`, `main`, `contributes.languages`, `contributes.grammars`).
     2. Mọi tệp được tham chiếu (`main`, `configuration`, `grammars[].path`) thực sự tồn tại; mọi tệp `.license` tương ứng có mặt.
     3. `editors/vscode/extension.js` tồn tại, chứa cấu hình gọi `lsp` + `--stdio` (và nếu `node` có sẵn trên `PATH` thì chạy `node --check editors/vscode/extension.js`).
     4. Phiên bản trong `editors/vscode/package.json` khớp `workspace.package.version` trong `Cargo.toml`.

## Lý do và phương án thay thế

### Lý do lựa chọn

Quyết định trên được lựa chọn vì đáp ứng đồng thời các yêu cầu kỹ thuật và các ràng buộc quản trị phiên bản đã nêu:

- **Bảo toàn tương thích ngược nhánh `1.x`**: các thay đổi mang tính bổ sung (additive-only), giữ nguyên hành vi hiện hữu (ví dụ giữ toàn bộ vị trí tham chiếu trong tệp hiện hành; giữ `source.fixAll`; giữ `result:null` khi tên không hợp lệ hoặc không có chỉnh sửa).
- **Giảm rủi ro tích hợp**: không bổ sung phụ thuộc Cargo mới, không sử dụng `unsafe`, không làm thay đổi `API-STD` (167), `API-CODES` (56), `VBC1`/`LOCK_PHIEN_BAN`.
- **Tận dụng hạ tầng sẵn có**: thiết kế dựa trên `AnalysisHost`, HIR (`kq.hir`), và bộ phân tích cú pháp từ vựng `vis_syntax::lex` đã có trong mã nguồn, thay vì tạo thêm một tầng phân tích song song.
- **Tính đúng đắn ngữ nghĩa theo phạm vi**: việc phân loại ký hiệu cục bộ/cấp tệp dựa trên HIR và giới hạn chỉnh sửa trong `fn_span` tương ứng giúp tránh sai lệch ngữ nghĩa (đặc biệt là lỗi đổi nhầm biến cùng tên ở hàm khác).
- **Tính tất định và kiểm soát chi phí**: sắp xếp kết quả theo `(uri, span.start)`/URI tăng dần, khử trùng và áp dụng ngưỡng an toàn (200 mục/chỉnh sửa theo tệp) nhằm bảo đảm kết quả ổn định và giới hạn chi phí xử lý.
- **Khả năng kiểm định ngoại tuyến**: kịch bản `bin/vis-vscode-check` cho phép xác minh tính nhất quán đóng gói tiện ích mở rộng mà không phụ thuộc mạng hay công cụ đóng gói bên ngoài.

### Phương án thay thế

Văn bản nguồn không lập danh mục phương án thay thế một cách tường minh. Do đó, mục này chỉ nêu các hướng tiếp cận bị loại suy ra trực tiếp từ các ràng buộc đã được xác lập trong văn bản nguồn (không phải phương án đã được ghi nhận như một quyết định cạnh tranh riêng):

- **Đưa vào cơ chế lập chỉ mục/phụ thuộc bên ngoài để truy vấn tham chiếu xuyên tệp**: không phù hợp với ràng buộc "0 phụ thuộc Cargo mới" và mục tiêu thay đổi bổ sung tối thiểu.
- **Thực hiện đổi tên hoặc tìm tham chiếu bằng khớp chuỗi/token toàn cục mà không xét phạm vi HIR**: không phù hợp vì gây nguy cơ sai lệch ngữ nghĩa, đi ngược yêu cầu tôn trọng phạm vi (đặc biệt đối với biến cục bộ trùng tên ở các hàm khác nhau).
- **Sinh `quickfix` phụ thuộc công cụ/mạng ngoài trong quy trình kiểm định VS Code**: không phù hợp với yêu cầu kiểm định ngoại tuyến, tự chứa, chạy được trong môi trường không có `npm`/`vsce`.

## Hệ quả

### Hệ quả tích cực

- Nâng cao năng lực điều hướng và tái cấu trúc mã trong `vis-lsp` (tham chiếu xuyên tệp, đổi tên theo phạm vi/xuyên workspace) mà vẫn giữ hành vi tương thích với các tình huống đơn tệp hiện có.
- Cải thiện trải nghiệm sửa lỗi cho các trường hợp thiếu `use std.<mod>` thông qua `quickfix` có tính tất định và tôn trọng ngữ cảnh `context.only` của client.
- Tăng độ tin cậy của gói tiện ích mở rộng VS Code nhờ kịch bản kiểm định ngoại tuyến, có thể chạy trên Linux/macOS/Windows Git Bash.

### Hệ quả và chi phí triển khai

- Cần cập nhật đồng bộ chữ ký/hành vi nội bộ của các hàm liên quan (`AnalysisHost`, `dinh_nghia`, `doi_ten`, `code_action`) và điều chỉnh lời gọi tại `server/run.rs` theo thiết kế đã chốt.
- Cần cập nhật đồng bộ 8 snapshot hằng `INIT` / `assert_eq!(kinds, ...)` trong các kiểm thử `crates/vis-lsp/tests/lsp_it/` khi mở rộng `codeActionKinds`.
- Việc quét workspace phải tuân thủ giới hạn và quy tắc loại trừ (bỏ `.git`/`target`/`.vis`, ưu tiên overlay tài liệu đang mở, cap 200) để kiểm soát chi phí và bảo đảm tính tất định.
- Kịch bản `bin/vis-vscode-check` tạo thêm một điểm kiểm định bắt buộc trong quy trình nghiệm thu của track.

### Ràng buộc/điều kiện nghiệm thu (theo văn bản nguồn)

- **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 giữ 39/40** (test mới đặt trong `crates/vis-lsp/tests/lsp_it/lsp_v2.rs`, khai báo `#[path]` ở `crates/vis-lsp/tests/lsp_it.rs`).
- Bộ kiểm thử `lsp_v2` (≥ 6 ca) phải bao phủ tối thiểu:
  1. `references` xuyên 2 tệp trong workspace (tìm thấy ở cả tệp định nghĩa lẫn tệp gọi).
  2. `references` cục bộ chỉ tìm trong đúng hàm (không lẫn biến trùng tên ở hàm khác).
  3. `rename` cục bộ chỉ đổi biến trong đúng hàm, không chạm biến cùng tên ở hàm khác.
  4. `rename` ký hiệu cấp tệp tạo `WorkspaceEdit` đa tệp (`changes` chứa đủ ≥ 2 URI, bỏ qua biến cục bộ che khuất).
  5. `codeAction` sinh `quickfix` `"Thêm \`use std.fs\`"` khi tệp dùng `fs.read(...)` mà thiếu `use std.fs` (và chỉnh sửa áp dụng tạo ra tệp qua được `vis check`).
  6. `codeAction` tôn trọng `context.only = ["quickfix"]` so với `["source.fixAll"]`.
- `./bin/vis-vscode-check` thoát mã `0`; toàn bộ `cargo test -p vis-lsp` + `./vis-dev gate --fast` + `clippy --all-targets -D warnings` + `psvn` Windows PASS (restore `DIRTY=0`).

## Trạng thái

**`ACCEPTED` (`VD-461`, Agent 0, 2026-12-01)**.

Quyết định có hiệu lực triển khai cho **Track `v1.3.0` (Sóng 89)** trên nhánh cách ly **`track/v1.3`** (rẽ từ `track/v1.2` đã đóng đủ tính năng + SPEC `v1.2.0`).

## Tham chiếu

- `VD-461`, `VD-449` (căn cứ quyết định trong văn bản nguồn).
- [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1.
- [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3.
- Mã nguồn và kiểm thử liên quan (theo văn bản nguồn):
  - `crates/vis-lsp/src/server/khoi_tao.rs:10-60`
  - `crates/vis-lsp/src/analysis/host.rs:55-135`
  - `crates/vis-lsp/src/features/dinh_nghia.rs:240-264`, `265-305`
  - `crates/vis-lsp/src/features/doi_ten.rs:30-77`
  - `crates/vis-lsp/src/features/code_action.rs:21-48`
  - `crates/vis-lsp/src/server/run.rs:328-355`, `409-424`, `558-578`
  - `crates/vis-lsp/tests/lsp_it/` (`lsp_code_action.rs`, `lsp/lsp_part1.rs`, `lsp_implementation.rs`, `lsp_type_definition.rs`, `lsp_hover_builtin.rs`, `lsp_hover_method.rs`, `lsp_semantic_tokens.rs`, `lsp_inlay_hint.rs`)
  - `editors/vscode/package.json:1-42`, `editors/vscode/extension.js`, `editors/vscode/language-configuration.json`, `editors/vscode/syntaxes/viscript.tmLanguage.json`, `editors/vscode/README.md`
  - `bin/vis-vscode-check` (kịch bản kiểm định được quyết định bổ sung)
  - `crates/vis-lsp/tests/lsp_it/lsp_v2.rs` (vị trí kiểm thử mới theo điều kiện nghiệm thu)
- Tiêu chí/cổng nghiệm thu được nêu trong văn bản nguồn: `./bin/vis-vscode-check`, `cargo test -p vis-lsp`, `./vis-dev gate --fast`, `clippy --all-targets -D warnings`, `psvn` Windows PASS (restore `DIRTY=0`).