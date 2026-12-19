<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Giao thức JSON-RPC/LSP của `vis lsp --stdio`

**Tiếng Việt** · [Sổ tay CLI](cli.md) · [Đặc tả ngôn ngữ](../SPEC.md) · [Tương thích](../COMPATIBILITY.md)

Trang này là nguồn sự thật độc lập cho giao thức mà `vis lsp --stdio` phơi ra với trình soạn thảo.
Nội dung được đối chiếu trực tiếp với mã trong [`crates/vis-lsp/src/`](../../crates/vis-lsp/src/) và
bộ test tích hợp [`crates/vis-lsp/tests/lsp_it/`](../../crates/vis-lsp/tests/lsp_it/). Khi tài liệu và
mã mâu thuẫn, mã + test thắng; hãy cập nhật trang này cùng thay đổi giao thức.

## 1. Khởi chạy và khung truyền tải

```sh
vis lsp --stdio       # mặc định cũng là stdio
vis lsp --help        # in cách dùng, exit 0
```

- Chỉ có transport **stdio**: `stdin` nhận frame JSON-RPC 2.0, `stdout` chỉ ghi frame. Mọi chẩn đoán
  vận hành/giao thức của server ghi ra `stderr`; `stdout` không bao giờ chứa log rời.
- Mọi đối số khác `--stdio` bị từ chối: in `vis lsp: cờ lạ \`…\` (dùng --stdio)` ra `stderr` và thoát
  mã `2`. `--help`/`-h` do tầng CLI bắt trước khi vào server.
- Mã thoát: `0` khi EOF sạch trên stdin hoặc sau `shutdown` + `exit`; `1` khi `exit` chưa có
  `shutdown`, khi frame/header/body lỗi, hoặc ghi stdout thất bại; `2` khi cờ sai.
- **EOF sạch**: EOF trước khi bắt đầu frame mới (chưa nhận byte nào của frame kế) ⇒ thoát `0`. EOF
  giữa header hoặc giữa header và body là lỗi ⇒ thông điệp ra `stderr`, thoát `1`.

### 1.1. Định dạng frame

Mỗi frame theo chuẩn LSP:

```text
Content-Length: <N>\r\n
\r\n
<N byte body JSON UTF-8>
```

- `Content-Length` là **bắt buộc**, giá trị chỉ gồm chữ số thập phân (cho phép số 0 ở đầu, nhưng
  không nhận dấu `+`, dấu `-`, khoảng trắng bên trong hay tiền tố `0x`). Header không phân biệt
  hoa/thường; `Content-Type` và mọi header khác bị bỏ qua. Dòng trống kết thúc header.
- Header trùng `Content-Length` cùng giá trị được chấp nhận; hai giá trị khác nhau là lỗi.
- Trần an toàn: tổng header một frame **64 KiB** (`65 536` byte), thân frame **16 MiB**
  (`16 777 216` byte). Vượt trần hoặc thiếu `Content-Length` ⇒ lỗi ra `stderr`, thoát `1` (không
  cố đọc tiếp vô hạn).
- Body phải là UTF-8 hợp lệ. `Content-Length` tính bằng **byte** của body, không phải ký tự.
- Server ghi mỗi frame dạng `Content-Length: <N>\r\n\r\n<body>` và flush ngay. JSON đầu ra là
  **nén, một dòng** (`separators` không khoảng trắng), thứ tự khoá ổn định theo hàm dựng.

## 2. JSON-RPC 2.0 và lỗi giao thức

- Request: `{"jsonrpc":"2.0","id":<id>,"method":"…","params":…}` → server trả
  `{"jsonrpc":"2.0","id":<id>,"result":…}` hoặc `{"jsonrpc":"2.0","id":<id>,"error":{"code":…,"message":…,"data":…}}`.
- Notification: không có `id` → không có response, kể cả khi lỗi/thành công.
- `id` được phản chiếu nguyên dạng (số, chuỗi, …). Không hỗ trợ batch JSON-RPC (mảng): một mảng là
  `"request không phải object"` với `id:null`.
- Lỗi JSON/frame hỏng **không** làm sập phiên nếu đọc được frame: server trả error rồi tiếp tục.
  Lỗi header/EOF giữa frame làm server thoát `1`.

| Mã | Khi nào | `error.message` | `data` |
|---:|---|---|---|
| `-32700` | Body không phải UTF-8 hoặc JSON decode lỗi | `JSON không hợp lệ` | chuỗi chi tiết |
| `-32600` | Không phải object JSON; object thiếu `method` (có `id`); `initialize` lần hai; request sau `shutdown` | `request không phải object` / `thiếu \`method\`` / `đã initialize` / `server đã shutdown` | `null` (riêng `request` sai kiểu là `null`) |
| `-32601` | Method lạ sau `initialize` (request có `id`) | `method không tồn tại` | tên method |
| `-32602` | Thiếu/sai `params` bắt buộc; `semanticTokens/full|range` hoặc `codeAction` trên tài liệu chưa mở | `tham số không hợp lệ` / `tài liệu chưa mở` | `null` / `uri` |
| `-32002` | Request trước `initialize` (kể cả `shutdown`/method lạ có `id`) | `chưa \`initialize\`` | `null` |

- Object có `id` nhưng thiếu `method` (hoặc `method` không phải chuỗi) ⇒ `-32600`; notification
  thiếu `method` bị bỏ qua. Notification lạ sau `initialize` bị bỏ qua im lặng.
- **Sau `shutdown`**: chỉ còn `exit`; request khác trả `-32600` (`server đã shutdown`), notification
  khác bị bỏ qua. `exit` trả mã `0` nếu đã `shutdown`, ngược lại `1`.
- `initialize` gửi lần thứ hai (request có `id`) trả `-32600` (`đã initialize`); root/locale của
  phiên đầu được giữ nguyên.
- Các chuỗi `error.message`/`data` hiện cố định tiếng Việt; locale phiên chỉ áp cho chẩn đoán/UI
  (xem §3.3).

## 3. Vòng đời phiên và `initialize`

### 3.1. Thứ tự chuẩn

1. Client gửi `initialize` (request) → server trả `InitializeResult`.
2. Client gửi notification `initialized`.
3. Client mở tài liệu (`textDocument/didOpen`) và gọi các method tài liệu/workspace; server tự đẩy
   `textDocument/publishDiagnostics`.
4. Client gửi `shutdown` (request) → server trả `result:null`; rồi `exit` (notification) → server
   thoát.

Notification `textDocument/didOpen`, `didChange`, `didClose` hiện được xử lý ngay khi tới (kể cả nếu
client gửi sớm); client chuẩn nên luôn `initialize` trước. Mọi **request** có `id` trước `initialize`
đều nhận `-32002`.

### 3.2. Kết quả `initialize`

Server trả capabilities **cố định** (không phụ thuộc `clientCapabilities`, không đổi trạng thái ngoài
root/locale):

```json
{"jsonrpc":"2.0","id":1,"result":{"capabilities":{"textDocumentSync":{"openClose":true,"change":2},"positionEncoding":"utf-16","hoverProvider":true,"definitionProvider":true,"implementationProvider":true,"documentSymbolProvider":true,"codeLensProvider":{"resolveProvider":false},"foldingRangeProvider":true,"workspaceSymbolProvider":true,"documentFormattingProvider":true,"codeActionProvider":{"codeActionKinds":["source.fixAll","source.organizeImports","quickfix"]},"documentLinkProvider":{"resolveProvider":false},"referencesProvider":true,"documentHighlightProvider":true,"selectionRangeProvider":true,"inlayHintProvider":true,"typeDefinitionProvider":true,"renameProvider":{"prepareProvider":true},"signatureHelpProvider":{"triggerCharacters":["(",","]},"completionProvider":{"triggerCharacters":["."]},"semanticTokensProvider":{"legend":{"tokenTypes":["keyword","type","function","variable","string","number","comment","operator","parameter"],"tokenModifiers":[]},"full":true,"range":true}},"serverInfo":{"name":"vis"}}}
```

- `textDocumentSync: {openClose: true, change: 2}` = đồng bộ incremental (kèm full khi `range` vắng).
- `positionEncoding` chỉ là `"utf-16"`; mọi `line`/`character` trong request/response là **0-based
  UTF-16 code unit**, tab = 1 cột.
- `serverInfo` chỉ có `name: "vis"` (không có `version`).

### 3.3. `rootUri` và locale của phiên

`initialize.params` (tuỳ chọn) được đọc như sau:

- **Root** theo thứ tự ưu tiên: `params.rootUri` (chuỗi URI `file://…`) → phần tử đầu của
  `params.workspaceFolders[].uri` có URI hợp lệ → `params.rootPath` nếu là chuỗi đường dẫn tuyệt
  đối. Không có root hợp lệ ⇒ phiên không có gốc workspace (`workspace/symbol` trả `[]`, các fallback
  quét workspace không chạy).
- **Locale** theo thứ tự ưu tiên: `initializationOptions.lang` → `initializationOptions.locale` →
  `params.locale` → biến môi trường `VIS_LANG` → `vi`. Mỗi giá trị được lấy **subtag đầu**
  (`en-US` → `en`, `ja_JP` → `ja`), bỏ khoảng trắng, không phân biệt hoa/thường với
  `vi|en|ja|zh|ko`; giá trị lạ bị bỏ qua để thử nguồn kế tiếp.
- Locale phiên áp cho: `message` trong `textDocument/publishDiagnostics`, nhãn hover/field/method/
  variant/keyword/core method, nhãn CodeLens `Chạy test` (`Run test`, `テストを実行`, `运行测试`,
  `테스트 실행`) và tiêu đề `codeAction` có mẫu dịch (`vis_diag::dich_tieu_de_goi_y`). Mặc định `vi`
  giữ nguyên văn.

## 4. Đồng bộ tài liệu và chẩn đoán

### 4.1. `textDocument/didOpen`

`params.textDocument.{uri, text}` (các trường `languageId`, `version` bị bỏ qua):

- Lưu buffer theo URI, đăng ký buffer làm **overlay** cho loader (thắng nội dung trên đĩa khi phân
  tích chuỗi `use ./…`), xoá cache phân tích của URI.
- Tính lại và gửi `textDocument/publishDiagnostics` cho URI, rồi publish lại cho mọi tài liệu đang
  mở khác phụ thuộc URI vừa đổi (sắp theo URI, không trùng, trừ chính URI).

### 4.2. `textDocument/didChange`

`params.textDocument.uri` + `params.contentChanges[]` (`version` bị bỏ qua). Mỗi phần tử có `text`
(bắt buộc) và `range` (tuỳ chọn):

- `range` vắng hoặc `null` ⇒ thay **toàn bộ** tài liệu bằng `text`.
- `range` có `start`/`end` (`line`, `character` 0-based UTF-16) ⇒ thay vùng đó trong trạng thái **sau**
  các thay đổi trước trong cùng mảng `contentChanges` (áp tuần tự đúng LSP).
- Dòng kết thúc hỗ trợ `\n`, `\r\n`, `\r`; `character` vượt quá dòng được kẹp về trước dấu xuống dòng
  (hoặc cuối tệp); `character` rơi giữa cặp surrogate UTF-16 được kẹp về đầu ký tự đó.
- Sự kiện có `range` sai kiểu, `start`/`end` thiếu, `end < start`, hoặc range không rơi trên biên ký
  tự UTF-8 đều bị **bỏ qua**: giữ buffer cũ, không panic, không publish. `contentChanges` sai cấu
  trúc hoặc thiếu `textDocument.uri` cũng bị bỏ qua.
- Thay đổi không làm đổi byte nào (`mới == cũ`) ⇒ không publish thừa.
- Thay đổi hợp lệ ⇒ cập nhật buffer/overlay, xoá cache, publish chẩn đoán cho URI rồi cho các tài
  liệu mở phụ thuộc (cùng thứ tự như `didOpen`).

### 4.3. `textDocument/didClose`

`params.textDocument.uri`: bỏ buffer + overlay, xoá cache của phiên, gửi
`textDocument/publishDiagnostics` với `diagnostics: []` cho URI vừa đóng, rồi publish lại cho các
tài liệu mở phụ thuộc (lúc này chúng được phân tích lại theo nội dung đĩa). File/cache không bị xoá
trên đĩa.

### 4.4. `textDocument/publishDiagnostics`

Server chủ động gửi notification (không có `id`):

```json
{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///tmp/a.vis","diagnostics":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"severity":1,"code":"VS0201","source":"vis","message":"mong định danh, thật `1`"}]}}
```

- `params` chỉ gồm `uri` và `diagnostics[]` — **không** có `version`.
- Phần tử chẩn đoán chỉ gồm `range`, `severity` (`1` lỗi, `2` cảnh báo), `code` (`VSxxxx`),
  `source` luôn là `"vis"`, `message` đã dịch theo locale phiên qua `MsgId`/catalog 5 ngữ. Không có
  `tags`, `relatedInformation`, `codeDescription` hay `data`.
- Với URI trỏ tệp thường tồn tại trên đĩa: phân tích **module-aware** (nạp cả cây `use` với overlay
  các buffer đang mở) nhưng chỉ giữ chẩn đoán của chính tệp đang mở (lỗi thiếu module được gán cho
  tệp chính). Với URI chưa có trên đĩa/non-file: phân tích một buffer.
- Server không theo dõi thay đổi hệ tệp ngoài giao thức (không có `didChangeWatchedFiles`), không
  publish cho tài liệu chưa mở.

## 5. Phương thức request

Mọi `params` dưới đây nằm trong object `params`; vị trí luôn là `{"line": u32, "character": u32}`
**0-based UTF-16**. Thiếu/sai trường bắt buộc (hoặc số âm/vượt `u32`) trả `-32602` (`tham số không
hợp lệ`). Trừ khi ghi khác, tài liệu phải đã mở bằng `didOpen`; gọi trên URI chưa mở trả kết quả
rỗng/null như bảng.

| Method | Params bắt buộc | Kết quả | Tài liệu chưa mở |
|---|---|---|---|
| `textDocument/completion` | `textDocument.uri`, `position` | `CompletionItem[]` | `[]` |
| `textDocument/hover` | `textDocument.uri`, `position` | `Hover \| null` | `null` |
| `textDocument/definition` | `textDocument.uri`, `position` | `Location[] \| null` | `null` |
| `textDocument/typeDefinition` | `textDocument.uri`, `position` | `Location[] \| null` | `null` |
| `textDocument/implementation` | `textDocument.uri`, `position` | `Location[] \| null` | `null` |
| `textDocument/signatureHelp` | `textDocument.uri`, `position` | `SignatureHelp \| null` | `null` |
| `textDocument/prepareRename` | `textDocument.uri`, `position` | `{range, placeholder} \| null` | `null` |
| `textDocument/rename` | `textDocument.uri`, `position`, `newName` | `WorkspaceEdit \| null` | `null` |
| `textDocument/references` | `textDocument.uri`, `position` | `Location[]` | `[]` |
| `textDocument/documentHighlight` | `textDocument.uri`, `position` | `DocumentHighlight[]` | `[]` |
| `textDocument/selectionRange` | `textDocument.uri`, `positions[]` | `SelectionRange[]` | `[]` |
| `textDocument/documentSymbol` | `textDocument.uri` | `DocumentSymbol[]` | `[]` |
| `textDocument/codeLens` | `textDocument.uri` | `CodeLens[]` | `null` |
| `textDocument/documentLink` | `textDocument.uri` | `DocumentLink[]` | `[]` |
| `textDocument/semanticTokens/full` | `textDocument.uri` | `{data: int[]}` | `-32602` |
| `textDocument/semanticTokens/range` | `textDocument.uri`, `range` | `{data: int[]}` | `-32602` |
| `textDocument/inlayHint` | `textDocument.uri` | `InlayHint[] \| null` | `null` |
| `textDocument/foldingRange` | `textDocument.uri` | `FoldingRange[]` | `[]` |
| `workspace/symbol` | (không bắt buộc) | `SymbolInformation[]` | — |
| `textDocument/codeAction` | `textDocument.uri` | `CodeAction[]` | `-32602` |
| `textDocument/formatting` | `textDocument.uri` | `TextEdit[]` | `[]` |
| `shutdown` | — | `null` | — |

### 5.1. Completion, hover

- **`textDocument/completion`**: trả `CompletionItem` gồm `label`, `kind` (số LSP), và `detail` khi
  có. Nguồn: item cấp tệp, biến/tham số, tên dựng sẵn, từ khoá, gợi ý sau dấu `.` — thành viên của
  kiểu người nhận/phương thức lõi `str`/`list`/`map`/`set`/`stream`/`Option`/`Result`/`chan`, method
  sugar `std/path.*` trên `path` (`ST-1301`; kể cả phương thức trait của `dyn Trait`), biến thể
  enum sau `TenEnum.` (kind `20` EnumMember, `detail` dạng `Enum.Variant`, lọc theo tiền tố; `ST-1348`/
  `VD-987`), trường bản ghi trong literal `Ten { ...` (kind `5` Field, `detail` dạng `x: int`; chỉ ở vị trí
  tên trường, không sau `:` giá trị; `ST-1354`/`VD-993`), thành viên namespace đã `use`, `module.` ⇒ hàm
  `std/<module>` (quy ước `use std/<module>` + `<module>.<fn>`, không có `std.*`; dạng cũ `std.` vẫn gợi ý
  module để tương thích); trong lời khai `use`/`from` (kể cả `pub`/`pub(pkg)`), sau `std/` gợi
  ý tên module trong `MODULES`, còn đường dẫn tương đối (`./...`, `../...`/tên trần) gợi ý mục con trong thư
  mục tệp hiện tại (file `.vis`/`.vish` bỏ đuôi, thư mục giữ `/`) và trả **đoạn cuối** để client thay đúng
  phần đang gõ (`ST-1320`/`VD-960`); sau `from std/<module> use ` (kể cả tiền tố `pub`/`pub(pkg)` và
  nhiều mục sau dấu phẩy) gợi ý tên hàm của module trong `FUNCS` (trả phần tên sau dấu chấm,
  `kind=3`, `detail` dạng chữ ký; `ST-1338`/`VD-977`, tối đa 200); sau `from <module-địa-phương> use `
  (`./util`, `../lib`, tên trần; tệp `.vis`/`.vish`) đọc tệp nguồn và gợi ý item cấp tệp
  `pub`/`pub(pkg)` (fn/cmd `kind=3`, type `22`, enum `13`, alias/newtype `25`, const `21`, trait `11`;
  `detail` dạng `<module>: <dòng-khai-báo>`; `ST-1339`/`VD-978`; bỏ `pkg/`/đường tuyệt đối).
  Khử trùng theo `label`, lọc theo tiền tố tại con trỏ, sắp theo byte của `label`, tối đa **200** mục.
  Không có `textEdit`/`insertText`/`filterText`. **Auto-import `use std/<module>`** (`ST-1374`): gợi ý
  module chuẩn trần (`f` ⇒ `fs`, `kind=9`, `detail="std/fs"`) và các hàm sau `<module>.` khi chưa có
  `use std/<module>` mang `additionalTextEdits` = một `TextEdit` chèn `use std/<module>` sau
  pragma/comment `#` đầu tệp (hợp lệ, không thêm trùng khi đã `use`; tên module lạ không gợi ý).
- **`textDocument/hover`**: trả `{contents: {kind: "markdown", value}, range}` với `range` đúng từ
  tại con trỏ, hoặc `null`. Thứ tự tra: tên module địa phương trong `use`/`from` (token nằm trong
  liên kết module `file://`; trả ``**`<module>`** — module địa phương (<tệp>)`` theo 5 ngôn ngữ;
  `ST-1341`/`VD-980`) → namespace alias `use … as` (item kind 9 với detail `./util`/`std/str`/`pkg/...`:
  `**alias** — namespace của module ...` 5 ngôn ngữ; `ST-1345`/`VD-984`) → item cấp tệp (kể cả item
  nhập từ module `from`: tách tiền tố `nguồn: ` thành chữ ký sạch + `thành viên của module ...` 5 ngôn
  ngữ; `ST-1344`/`VD-983`; detail giữ đúng loại khai báo `cmd`/`async fn`/`test fn`/`bench fn` thay vì
  luôn `fn`; `ST-1346`/`VD-985`; tham số có tên giữ `--tên`, variadic giữ `...rest: T` (không in
  `list[T]` của HIR); `ST-1352`/`VD-991`; `extern cmd` hiển thị đủ `extern cmd tên(tham-số)` với
  `--tên` và `...rest: T`; `ST-1349`/`VD-988`) → biến → thành viên namespace đã `use` (`use
  ./util as u` ⇒ `u.tinh`; `ST-1334`/`VD-973`, chữ ký + nguồn module, mô tả 5 ngôn ngữ; bỏ qua nếu
  `recv` là biến có kiểu) → trường (kể cả nhãn trường trong literal `Ten { x: ... }`, xác định đúng chủ
  bản ghi ngay cả khi nhiều bản ghi trùng tên trường; `ST-1355`/`VD-994`) → biến thể enum có trường
  trong lời gọi dựng `Mau.Cap(...)` (chữ ký `Mau.Cap(r: int, ...)` + `biến thể của Mau` 5 ngôn ngữ;
  `ST-1358`/`VD-997`) → ký hiệu (variant/field) →
  tên module chuẩn trong `use std/<module>` hoặc trước `.hàm` có trong `FUNCS` (`str.trim`, `fs.read`;
  `ST-1333`/`VD-972`, mô tả 5 ngôn ngữ kèm số hàm + gợi ý `vis doc --std --module <module>`) →
  giá trị dựng sẵn (builtin có chữ ký như `panic` hiển thị `panic(str) -> never` + mô tả 5 ngôn ngữ;
  `ST-1340`/`VD-979`; còn lại `<builtin …>`) → từ khoá → phương thức `impl`/`trait` → phương thức lõi/sugar của hàm `std/<module>` → hàm
  `std/<module>` gọi qua module (`str.trim`, `fs.read`; receiver trước dấu chấm là tên module trong
  `MODULES`, chữ ký từ `FUNCS`; `ST-1326`/`VD-965`, mô tả 5 ngôn ngữ). Không rõ người nhận/trùng
  tên ⇒ `null`. Nhãn mô tả theo locale phiên.

### 5.2. Điều hướng và tìm kiếm

- **`textDocument/definition`**: `Location[]` hoặc `null`. Nếu con trỏ nằm trên đường dẫn module
  **địa phương** trong `use`/`from` (`use ./lib`, `use ./lib: db`) trỏ tới tệp có thật, trả một
  `Location` tới tệp module ở `0:0` (dùng chung `documentLink`; `ST-1328`/`VD-967`). Nhãn trường
  trong literal `Ten { x: ... }` trỏ đúng khai báo trường của `Ten` dù bản ghi khác trùng tên trường
  (`ST-1356`/`VD-995`); `Mau.Cap(...)` trỏ đúng biến thể `Cap` của enum `Mau` dù enum khác trùng tên biến
  thể (`ST-1359`/`VD-998`). Còn lại ưu tiên khai báo trong tệp (sắp gần con trỏ trước, tối đa **20** vị trí; theo bí danh
  `from … use gốc as bí_danh` về item gốc), tiếp theo khai báo cấp tệp của module đã nạp (tối đa 20),
  cuối cùng quét workspace dưới root (tối đa 20).
- **`textDocument/typeDefinition`**: `Location[]` cùng tệp (tối đa **50**) tại khai báo kiểu người
  dùng (bản ghi/enum/trait) của từ/biểu thức tại con trỏ, hoặc `null` nếu không phải kiểu người dùng.
- **`textDocument/implementation`**: `Location[]` (tối đa **50**) tại các phương thức `impl` trùng
  tên; lọc theo kiểu người nhận khi suy được (hoặc tại khai báo `impl`); tại khai báo `trait` trả
  mọi `impl` cùng tên; không rõ chủ với phương thức trait ⇒ `null`.
- **`textDocument/references`**: `Location[]` (tối đa **200**, sắp theo `(uri, vị trí byte)`). Nếu từ
  là biến/tham số cục bộ thì chỉ quét phạm vi cục bộ trong tệp; nếu là **biến cấp kịch bản**
  (`let`/`var` trong `hir.stmts`) thì phân giải theo `sym` HIR, chỉ trả binder + use thật trong tệp
  hiện tại (không lẫn trường record, nhãn `P{x:}` hay `p.x`, không quét tệp khác — `ST-1295`); còn
  lại quét tệp hiện tại, các buffer đang mở và tệp `*.vis`/`*.vish` dưới root (tối đa 200 tệp).
  `context.includeDeclaration` hiện được bỏ qua; khai báo (token định danh trùng tên) vẫn nằm trong
  kết quả.
- **`textDocument/documentHighlight`**: `DocumentHighlight[]` dạng `{range, kind: 1}` (Text), tối đa
  **200**; tôn trọng phạm vi cục bộ, bỏ truy cập sau dấu `.`; biến cấp kịch bản dùng cùng phân giải
  `sym` HIR như references (`ST-1295`); không phân biệt đọc/ghi.
- **`textDocument/selectionRange`**: trả mảng cùng độ dài/thứ tự `positions[]`. Mỗi phần tử là chuỗi
  `parent` lồng từ **trong ra ngoài**: token định danh tại vị trí (hoặc range rỗng nếu trên khoảng
  trắng) → dòng vật lý → khai báo nhỏ nhất bao vị trí (nếu có) → toàn tệp. Range liền trùng nhau
  được gộp; `parent` luôn bao `range` con.
- **`textDocument/documentSymbol`**: `DocumentSymbol[]` phân cấp từ HIR: `name`, `kind`, `range` phủ
  khai báo, `selectionRange` thu về đúng tên, `children[]` khi có. Mã `kind` LSP đang dùng: `12`
  Function (`fn` cấp tệp/extern), `23` Struct (bản ghi), `10` Enum, `22` EnumMember (variant), `26`
  TypeParameter (alias), `14` Constant (`const`), `11` Interface (`trait`), `6` Method (phương thức
  `impl`/`trait`), `8` Field (trường/variant field). `use`/`from` không sinh ký hiệu.
- **`textDocument/documentLink`**: trả `DocumentLink[]` dạng `{range, target}` cho (a) các đường dẫn
  module **địa phương** trong `use`/`from` trỏ tới tệp có thật trên đĩa (`ST-1307`/`VD-953`) và (b) URL
  `http://`/`https://` trong **chú thích và literal chuỗi** (`ST-1314`/`VD-956`; cắt dấu câu cuối URL
  như `.`, `,`, `;`, `:`, `!`, `?` và ngoặc đóng không cân bằng). Với module: chỉ nhận đường dẫn không
  bắt đầu bằng `std`/`pkg`; giải theo thư mục tệp hiện tại, ưu tiên `.vis` ở script mode và `.vish` ở
  command mode (thử nốt đuôi còn lại); tệp thiếu bị bỏ qua; nhóm `use ./lib: db` cho `range` phủ token
  mục con (`db`) và `target` là `lib/db.vis`/`.vish`; hậu tố `as` không nằm trong `range`. Mọi `range`
  phủ đúng token/vùng URL (0-based UTF-16, tab = 1), `target` là URI tuyệt đối hoặc URL, giữ thứ tự
  nguồn, tối đa **200** liên kết; không hỗ trợ `documentLink/resolve` (`resolveProvider: false`).
- **`workspace/symbol`**: `params.query` (chuỗi, mặc định `""`) lọc không phân biệt hoa/thường; nhiều
  từ cách nhau bởi khoảng trắng là AND (mỗi từ phải là chuỗi con của tên ký hiệu; query rỗng/toàn
  khoảng trắng không lọc; `ST-1323`/`VD-962`); trả `SymbolInformation[]` dạng `{name, kind, location: {uri, range}}` cho
  **mọi ký hiệu trong cây `ky_hieu` theo thứ tự nguồn**, gồm cả children: item cấp tệp, phương thức
  `impl` (kind 6), trường bản ghi/variant (kind 8), variant enum (kind 22) và phương thức trait
  (`ST-1342`/`VD-981`). Quét root `*.vis`/`*.vish`: tối đa
  **2 000 tệp**, độ sâu **8**, mỗi tệp tối đa **16 MiB**, bỏ qua `.git`/`target`/`node_modules` và
  symlink, trả tối đa **200** ký hiệu (trần toàn cục). Không có root ⇒ `[]`.

### 5.3. Đổi tên và gợi ý chữ ký

- **`textDocument/prepareRename`**: `{range, placeholder}` nếu từ tại con trỏ là token định danh hợp
  lệ (không phải từ khoá); ngược lại `null`.
- **`textDocument/rename`**: yêu cầu `newName` là định danh hợp lệ (chữ cái/`_` đầu, chữ/số/`_` sau,
  không phải từ khoá, khác tên cũ; nếu không ⇒ `null`). Trả `WorkspaceEdit` dạng
  `{"changes": {uri: [{range, newText}]}}` (không dùng `documentChanges`). Phạm vi cục bộ ⇒ chỉ sửa
  trong phạm vi đó; biến cấp kịch bản (`let`/`var` trong `hir.stmts`) ⇒ chỉ sửa binder + use thật
  trong tệp hiện tại theo `sym` HIR (`ST-1295`, không sửa trường/nhãn record/`p.x`, không lan tệp
  khác); phạm vi cấp tệp/toàn cục ⇒ sửa tệp hiện tại, các buffer đang mở và tệp dưới root (tối đa
  200 tệp); tối đa **200** `TextEdit` mỗi tệp. Không chạm chuỗi/chú thích/từ khoá.
- **`textDocument/signatureHelp`**: `SignatureHelp` hoặc `null`. Hỗ trợ **hàm cấp tệp** (gọi trần;
  kể cả `cmd`/`async fn`/`extern cmd`; `ST-1346`/`VD-985`, `ST-1349`/`VD-988`; tham số có tên/variadic
  giữ `--tên`/`...rest: T`; `ST-1352`/`VD-991`), hàm dựng biến thể enum có trường (`Mau.Cap(` ⇒
  `Mau.Cap(r: int, g: int, b: int)`, `activeParameter` theo trường; `ST-1357`/`VD-996`),
  **phương thức `impl`/trait** đã có trong HIR (`phuong`, `ST-1313`/`VD-956`), **hàm `std/<module>`
  gọi qua module** (`str.trim(`, `fs.read(`, `ST-1325`/`VD-964`), **hàm nhập từ module**
  (`from ./util use cong` ⇒ `cong(`; `use ./util as u` ⇒ `u.cong(`; tách tiền tố `nguồn: ` khỏi
  `detail` thành chữ ký chuẩn, `ST-1335`/`VD-974`) và **phương thức lõi/sugar trên biến
  đã khai báo kiểu** (`let s: str`; `s.upper(`, `s.center(`, `p.basename(`; tra `kq.bien` rồi
  `phuong_loi`, `ST-1325`/`VD-964`). Có thể trả nhiều chữ ký `impl`/trait khớp tên đã khử trùng,
  `activeSignature = 0`; builtin có chữ ký như `panic(` trả `panic(str) -> never` (`ST-1340`/`VD-979`),
  còn builtin trần không có chữ ký (vd `print(`) và tên không khớp trả `null`.
  Dạng: `{"signatures":[{"label":"fn …","parameters":[{"label":"a: int"},…]}],"activeSignature":0,"activeParameter":N}`
  (với std/method lõi `label` không có tiền tố `fn `, vd `str.upper(str) -> str`);
  `activeParameter` đếm dấu phẩy độ sâu 0 giữa `(` và con trỏ, kẹp vào số tham số − 1; với lời gọi
  phương thức có `self` hoặc receiver hiển thị đứng đầu (`str.upper(str)`), giá trị này được bù số
  tham số receiver để trỏ đúng phần tử trong `parameters` hiển thị (ví dụ `p.cong(2` ⇒
  `activeParameter = 1` cho `y`; `s.center(5, ` ⇒ `activeParameter = 2` cho tham số `str` thứ ba).

### 5.4. CodeLens, semantic tokens, inlay hint, folding

- **`textDocument/codeLens`**: mỗi `test fn <tên>` cấp tệp ⇒ một `CodeLens` (tối đa **200**, giữ thứ
  tự nguồn): `range` đúng token tên, `command: {title: "<nhãn locale> <tên>", command: "vis.test.run",
  arguments: [uri, tên]}`. Nhãn locale là `Chạy test`/`Run test`/`テストを実行`/`运行测试`/`테스트 실행`.
  Server không xử lý `workspace/executeCommand`; lệnh do phía client (VS Code extension) chạy.
- **`textDocument/semanticTokens/full`**: trả `{"data": [...]}` — mảng phẳng **5 số/token**:
  `deltaLine`, `deltaStartChar` (0-based UTF-16; token đầu `deltaLine` tuyệt đối, sau là hiệu), `length`
  (UTF-16), `tokenType`, `tokenModifiers` (luôn `0`). Legend cố định 9 loại theo đúng thứ tự:
  `keyword`(0), `type`(1), `function`(2), `variable`(3), `string`(4), `number`(5), `comment`(6),
  `operator`(7), `parameter`(8); `tokenModifiers: []`. Chuỗi nhiều dòng được cắt theo dòng, token
  rỗng/chồng lấn bị bỏ.
- **`textDocument/semanticTokens/range`** (`ST-1310`/`VD-954`): params `range.{start,end}` (0-based
  UTF-16, `start <= end`) lọc **token giao cắt** khoảng `[start, end)`; trả cùng cấu trúc `{data}` và
  cùng định dạng delta như `full` (token đầu tiên vẫn mang `deltaLine` tuyệt đối). Khoảng rỗng
  (`start == end`) ⇒ `{"data":[]}`; thiếu/sai `range`, số âm/vượt `u32`, `end < start` hoặc tài liệu
  chưa mở ⇒ `-32602` (`tài liệu chưa mở` kèm `data = uri`). Không có `semanticTokens/delta`.
- **`textDocument/inlayHint`**: trả `InlayHint[]` dạng `{position, label, kind: 1}` (Type), tối đa
  **200**, theo thứ tự nguồn. Chỉ sinh cho `let`/`var` tên đơn **không ghi nhãn kiểu** (và tham số
  lambda suy được kiểu); `label` là `": " + kiểu`; bỏ qua khai báo có `: T`, pattern giã, `var self`,
  hoặc kiểu không chắc.
- **`textDocument/foldingRange`**: `FoldingRange[]` dạng `{startLine, endLine, kind?}` (0-based) cho
  khai báo nhiều dòng (fn/type/enum/trait và trường/variant lồng), cụm **≥ 2 dòng chú thích
  `#`/`##` đứng riêng liên tiếp** (`kind: "comment"`; `ST-1324`/`VD-963`; `#` nằm trong chuỗi nhiều
  dòng không tính, dòng lẻ hoặc có dòng trống/dòng mã xen giữa không gộp) và **khối điều khiển nhiều
  dòng** từ CST (`if`/`for`/`while`/`loop`/`scope`/`match`, gồm `if`/`match` dạng biểu thức;
  `ST-1336`/`VD-975`; không gắn `kind`), kể cả nhánh `elif`/`else`/`match arm` nhiều dòng
  (`ST-1343`/`VD-982`), tối đa **500**, khử trùng và sắp theo
  `(startLine, endLine, kind)`; `endLine` của khai báo/khối là dòng cuối thực sự có token nội dung
  (bỏ `NEWLINE`/`INDENT`/`DEDENT`/`EOF`, span kết thúc ở đầu dòng kế thì lùi một dòng).

### 5.5. Code action và định dạng

- **`textDocument/codeAction`**: chỉ đọc `textDocument.uri`, `context.only` (mảng kind; rỗng/vắng =
  tất cả; khớp kind hoặc tiền tố cách nhau `.`) và `context.diagnostics` (dùng thêm mã/thông điệp
  `VS0301` để gợi ý `use std/<module>`); `range` hiện **không được dùng**. Trả `CodeAction[]` dạng
  `{title, kind, edit: {changes: {uri: [TextEdit]}}}` (không có `command`/`data`, không hỗ trợ
  `codeAction/resolve`). Ba `kind`:
  - `source.fixAll`: một action "Định dạng tài liệu" (theo locale) sửa toàn tệp bằng đúng formatter
    CLI (`vis_fmt::format_mode`), chỉ khi tài liệu thay đổi và parse được.
  - `source.organizeImports` (`ST-1311`/`VD-955`): action "Sắp xếp `use`" (theo locale) sửa toàn tệp
    bằng `vis_fmt::format_mode_opts` với `normalize_use: true` (gom/sắp/khử trùng `use`/`from`/`pub use`/
    `pub(pkg) use`), chỉ trả khi khác bản format thường (không trùng `source.fixAll`); `only` lọc theo
    kind như các action khác.
  - `quickfix`: (a) thêm `use std/<module>` khi thiếu (từ HIR — kể cả định danh module trần — hoặc
    chẩn đoán `VS0301` trong `context.diagnostics`; chèn sau pragma/comment `#` đầu tệp, không thêm
    trùng, tên module lạ ngoài `MODULES` không gợi ý); (b) thêm tham số `cap[Dir]`/`cap[Net]`/`cap[Proc]` còn thiếu vào `main`
    khi thân gọi `fs.*`/`net.*`/`proc.*` (và module đã `use`); (c) áp gợi ý cấu trúc
    `Diagnostic.suggestion` (thay vùng span); (d) thêm nhánh `match` còn thiếu cho `VS0402` (và `_` cho
    match chưa xác định) trên CST. Tiêu đề đi qua bộ dịch 5 ngữ, tiêu đề không có mẫu giữ nguyên.
  - Tài liệu chưa mở ⇒ lỗi `-32602` (`tài liệu chưa mở`, `data` = `uri`).
- **`textDocument/formatting`**: chỉ đọc `textDocument.uri`; `params.options` bị bỏ qua (luôn dùng
  formatter mặc định của `vis fmt` — NFC, CRLF→LF, tab thụt lề → 4 dấu cách, bỏ khoảng trắng cuối
  dòng, đúng một newline cuối; `.vish` dùng chế độ command). Trả `TextEdit[]` gồm **đúng một** edit
  phủ toàn tệp `{range: toàn tệp, newText}` khi có thay đổi, hoặc `[]` khi tệp đã đúng định dạng,
  chưa mở, hoặc có lỗi cú pháp/từ vựng (client giữ nguyên bản; không trả error frame).

## 6. Giới hạn hiện hành

- Transport chỉ `stdio`; không có TCP/socket/WebSocket, không đa workspace (chỉ root đầu tiên), không
  bật/tắt capability động theo `clientCapabilities`.
- Không hỗ trợ: batch JSON-RPC, `$/cancelRequest` (bị bỏ qua), pull diagnostics
  (`textDocument/diagnostic`), `workspace/executeCommand`, `codeAction/resolve`, `codeLens/resolve`,
  `documentLink/resolve`, `semanticTokens/delta`, `documentColor`, `workspace/didChangeWatchedFiles`,
  `workspace/didChangeConfiguration`, `workspace/willRenameFiles`, `window/showMessageRequest`,
  `completionItem/resolve`, `textDocument/onTypeFormatting`.
- `WorkspaceEdit` chỉ dùng `changes` (không `documentChanges`, không thao tác tệp).
- `rename`/`references`/`workspace/symbol` chỉ quét trong root phiên + buffer đang mở, loại symlink
  và thư mục `.git`/`target`/`node_modules`, có trần như bảng ở trên.
- `publishDiagnostics` không có `version`, không kèm `relatedInformation`/`tags`; server không theo
  dõi tệp ngoài `didOpen/didChange/didClose`.
- Locale cố định từ `initialize` (không có yêu cầu đổi locale giữa phiên).
- Server xử lý tuần tự trên một luồng: phân tích/tìm kiếm đồng bộ; `workspace/symbol` quét tối đa
  2 000 tệp và có thể tốn thời gian trên cây lớn.

## 7. Ví dụ phiên tối thiểu

Các body JSON dưới đây được bọc bởi `Content-Length: <số byte>\r\n\r\n` khi gửi qua stdio:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"rootUri":"file:///tmp/demo"}}
```

```json
{"jsonrpc":"2.0","method":"initialized","params":{}}
```

```json
{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///tmp/demo/a.vis","languageId":"viscript","version":1,"text":"fn main():\n\tprint(1)\n"}}}
```

Server tự gửi `textDocument/publishDiagnostics` (chẩn đoán nếu có), sau đó client có thể gửi ví dụ:

```json
{"jsonrpc":"2.0","id":2,"method":"textDocument/formatting","params":{"textDocument":{"uri":"file:///tmp/demo/a.vis"}}}
```

```json
{"jsonrpc":"2.0","id":3,"method":"shutdown"}
```

```json
{"jsonrpc":"2.0","method":"exit"}
```

## 8. Đối chiếu mã và kiểm chứng

- Khung/frame: [`crates/vis-lsp/src/protocol/khung.rs`](../../crates/vis-lsp/src/protocol/khung.rs)
- JSON-RPC/parse params: [`crates/vis-lsp/src/protocol/jsonrpc.rs`](../../crates/vis-lsp/src/protocol/jsonrpc.rs)
- Vòng lặp/dispatch/locale: [`crates/vis-lsp/src/server/run.rs`](../../crates/vis-lsp/src/server/run.rs)
- Capabilities: [`crates/vis-lsp/src/server/khoi_tao.rs`](../../crates/vis-lsp/src/server/khoi_tao.rs)
- Chẩn đoán: [`crates/vis-lsp/src/analysis/chan_doan.rs`](../../crates/vis-lsp/src/analysis/chan_doan.rs)
- Tính năng: [`crates/vis-lsp/src/features/`](../../crates/vis-lsp/src/features/)
- Test tích hợp: [`crates/vis-lsp/tests/lsp_it/`](../../crates/vis-lsp/tests/lsp_it/) (gồm
  `lsp_format.rs`, `lsp_semantic_tokens.rs`, `lsp_inlay_hint.rs`, `lsp_selection.rs`,
  `lsp_code_action.rs`, `lsp_codelens.rs`, `lsp_da_tep.rs`, `lsp_v2.rs`, …).

Chạy kiểm chứng cục bộ:

```sh
cargo test -p vis-lsp
```
