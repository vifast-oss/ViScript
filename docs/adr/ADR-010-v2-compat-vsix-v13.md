<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-010 — Cơ chế tư vấn di trú `vis check --v2-compat`, đóng gói `.vsix` tái lập ngoại tuyến và khép trọn track `v1.3.0`

## Tóm tắt

Văn bản này ghi nhận quyết định kiến trúc cho hành lang tự trị `ST-401d` và Sóng 92 (`ST-402a..d`) trên nhánh cách ly `track/v1.3`. Quyết định phê duyệt ba cấu phần bổ sung, đều thuộc phạm vi phát hành `1.x` và có tính chất chỉ thêm mới (additive-only): (1) cơ chế tư vấn di trú `v2.0.0` ở chế độ opt-in thông qua `vis check --v2-compat`; (2) quy trình đóng gói `.vsix` ngoại tuyến, tái lập được 100% bằng `bin/vis-vscode-pack`; và (3) bộ kiểm thử E2E dogfooding cho dự án đa module cùng tài liệu nâng cấp `docs/MIGRATION-v1-to-v13.md`. Quyết định không làm thay đổi hành vi mặc định của `vis check` khi không truyền `--v2-compat`, không bổ sung phụ thuộc Cargo mới, không đưa vào `unsafe`, không thay đổi `API-STD` (176), và không thay đổi `API-CODES` (56).

| Trường | Giá trị |
|---|---|
| Trạng thái | `ACCEPTED` (`VD-464`, Agent 0, 2026-12-01) |
| Phạm vi hiệu lực | Hành lang Tự trị `ST-401d` + Sóng 92 (`ST-402a..d`), nhánh cách ly `track/v1.3` |
| Căn cứ quyết định | `VD-464`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1–§3, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3–§4 |
| Phạm vi SemVer | `1.x` additive-only; 0 phụ thuộc Cargo mới; 0 `unsafe`; 0 đổi `API-STD` (176); 0 đổi `API-CODES` (56); 0 đổi hành vi mặc định của `vis check` khi không truyền `--v2-compat` |

## Bối cảnh

Sau khi Sóng 89 (`ADR-007`, LSP v2), Sóng 90 (`ADR-008`, `std.time` UTC + `std.crypto`, 176 hàm) và Sóng 91 (`ADR-009`, `vis fmt --normalize-space` và `vis doc` thư mục/`--public-only`) đã được đưa vào mã trên `origin/track/v1.3`, track `v1.3.0` vẫn còn ba cấu phần cuối cùng cần hoàn tất trước giai đoạn chờ hợp nhất sau các mốc gắn thẻ `v1.1.0`/`v1.2.0`.

Ba nhu cầu kỹ thuật được xác định như sau:

1. **Tư vấn di trú `v2.0.0` ở chế độ opt-in (`vis check --v2-compat`)**: cung cấp cơ chế giúp người dùng dòng `1.x` nhận diện sớm các điểm có khả năng chịu ảnh hưởng khi nâng cấp lên `v2.0.0`/VS4 (theo `ROADMAP-LONG-TERM.md`, Chân trời 4), đồng thời không phá vỡ hành vi hiện hành của `vis check` và không bổ sung mã lỗi mới vào `API-CODES.txt` (56).
2. **Đóng gói `.vsix` ngoại tuyến có khả năng tái lập 100% (`bin/vis-vscode-pack`)**: thay thế nhu cầu phụ thuộc `npm`/`vsce` và kết nối mạng bằng một script Python stdlib tạo tệp `.vsix` theo chuẩn OPC (Open Packaging Conventions), với mốc thời gian cố định (`1980-01-01 00:00:00`) và thứ tự entry được sắp xếp, sao cho hai lần đóng gói cho giá trị SHA-256 giống hệt ở mức từng byte.
3. **Dogfooding E2E cho dự án đa module và tài liệu nâng cấp (`cli_it/v13_e2e.rs`, `docs/MIGRATION-v1-to-v13.md`)**: xác nhận chuỗi tính năng `v1.1 + v1.2 + v1.3` phối hợp ổn định trên dự án nhiều module ở cả Linux `ps`, WASI `400×2`, và Windows `psvn` (`gate --fast` thoát `0` trọn vẹn sau khi sửa `bin/vis-release`).

## Quyết định

Quyết định được phê duyệt cho `ST-402a..d` với các ràng buộc: 0 crate mới, 0 `unsafe`, và bảo toàn các hợp đồng tương thích đã công bố của dòng `1.x`.

### 2.1. Cơ chế `vis check --v2-compat` (`ST-402a`)

- **Điểm nối triển khai**: `crates/vis-cli/src/cli/check.rs` (`run_check`, `run_check_stdin`, `run_check_json`) và module con mới `crates/vis-cli/src/cli/v2_compat.rs` (nhằm giữ `check.rs < 600` dòng).
- **Hợp đồng tương thích**:
  - Khi **không** truyền `--v2-compat`: đầu ra TAP, `--json`, stderr và mã thoát giữ nguyên trạng, tương đương byte-identical 100% so với hành vi hiện hành.
  - Khi truyền `--v2-compat`: **không** thay đổi mã thoát (tệp hợp lệ `1.x` vẫn thoát `0`; tệp lỗi biên dịch vẫn thoát `1`; trường hợp dùng sai cú pháp/đối số vẫn thoát `2`).
  - Trong chế độ TAP (mặc định và `--stdin`): mỗi cảnh báo được in ra `stderr` theo dạng `[v2-compat] <file>:<line>:<col> <rule>: <message>` (không ghi vào TAP stdout).
  - Trong chế độ `--json`: bổ sung trường `"v2_compat":[{"file":"...","line":n,"col":n,"rule":"V2-...","message":"..."}]` vào object JSON đầu ra (giữ `stderr` rỗng).
- **Bốn quy tắc quét tất định trên CST/token `vis_syntax::lex` (bỏ qua chuỗi và chú thích)**:
  1. **`V2-CAPS`** *(báo 1 lần/tệp tại dòng `use std.{fs|net|http|sqlite}` hoặc `extern cmd` đầu tiên)*: tệp có `use std.fs`/`net`/`http`/`sqlite` hoặc `extern cmd` nhưng không khai báo `cap[` nào trong tệp; gợi ý chuẩn bị cho `#33` (`v2.0.0` bật `--strict-caps` mặc định; chạy thử `vis run --audit-caps`).
  2. **`V2-CHAN0`**: phát hiện chuỗi token `Ident("chan")` + `Punct("(")` + `Int("0")` + `Punct(")")`; nhắc `#71` (`v2.0.0` đổi `chan(0)` sang kênh rendezvous đồng bộ thay vì `VS0505`).
  3. **`V2-ERRSPAN`**: phát hiện `Punct(".")` + `Ident("span")`; nhắc `VD-231` (`Error.span` dự kiến đổi từ `str?` sang kiểu `Span` có cấu trúc ở `v2.0.0`).
  4. **`V2-SET`**: phát hiện `Ident("set") | Kw("set")` + `Punct("{")`; nhắc định hướng tách kiểu `set[T]` khỏi `list[T]` ở `v2.0.0`.

### 2.2. Đóng gói `.vsix` ngoại tuyến có khả năng tái lập (`bin/vis-vscode-pack`, `ST-402c`)

- **Giao diện lệnh**:
  ```text
  bin/vis-vscode-pack [--out <path.vsix>] [--verify]
  ```
- **Quy trình thực hiện**:
  1. Gọi `./bin/vis-vscode-check` trước; nếu lỗi thì thoát `2` và không sinh `.vsix` hỏng.
  2. Đọc `editors/vscode/package.json` (`name`, `version`, `publisher`, `displayName`, `description`). Mặc định `--out` là `/tmp/viscript-<version>.vsix` (đặt ngoài repo, tuân thủ luật R7).
  3. Tạo tệp ZIP chuẩn OPC bằng Python stdlib `zipfile` (`ZIP_DEFLATED`, timestamp cố định `(1980, 1, 1, 0, 0, 0)`, quyền Unix cố định `0o644`, sắp xếp entry theo đường dẫn ASCII), gồm:
     - `[Content_Types].xml`
     - `extension.vsixmanifest` (khai báo đúng `Identity Id`, `Version`, `Publisher`, `InstallationTarget Id="Microsoft.VisualStudio.Code"`)
     - `extension/<file>` cho mọi tệp trong `editors/vscode/` (gồm `package.json`, `extension.js`, `language-configuration.json`, `syntaxes/viscript.tmLanguage.json`, `README.md`, 3 tệp `.license`, sắp xếp tất định).
  4. Khi truyền `--verify`: mở lại tệp `.vsix`, xác nhận sự hiện diện của `[Content_Types].xml`, `extension.vsixmanifest`, `extension/package.json`, `extension/extension.js`, `extension/syntaxes/viscript.tmLanguage.json`, và in SHA-256 (`vis-vscode-pack: OK <path> sha256=<64-hex>`).

### 2.3. Dogfooding dự án đa module và tài liệu nâng cấp (`ST-402b`, `ST-402d`)

- **`crates/vis-cli/tests/cli_it/v13_e2e.rs`** (`#[path]` trong `cli_it.rs`, giữ `R8 = 39/40`): tối thiểu 6 ca E2E, bao phủ `--v2-compat` (TAP + `--json` + `--stdin`, không đổi hành vi mặc định), kịch bản dự án đa module kết nối `std.crypto` + `std.time` + `use ./lib/*` + `cmd` + `vis fmt --normalize-space` + `vis doc <dir> --public-only` + `vis run`/`--vm`/`--audit-caps` + `vis lsp`, và kiểm chứng tính tái lập bằng hai lần chạy `bin/vis-vscode-pack` cho SHA-256 giống hệt nhau.
- **`docs/MIGRATION-v1-to-v13.md`**: tổng hợp lộ trình nâng cấp `v1.0 → v1.1 → v1.2 → v1.3` (không dùng khối ` ```vis ` để bảo toàn `BLOCK_COUNT = 31`; dùng ` ```text `). Tài liệu này **không** sửa `docs/SPEC.md` (việc đồng bộ do A0 thực hiện sau nghiệm thu theo `AGENTS.md` §1).

## Lý do và phương án thay thế

1. **Chọn cơ chế tư vấn opt-in thay vì bật mặc định**.  
   *Lý do*: mục tiêu di trú sớm phải được đáp ứng mà không làm xê dịch hợp đồng vận hành của `vis check` trên dòng `1.x`.  
   *Phương án thay thế bị loại bỏ*: tích hợp cảnh báo vào luồng mặc định hoặc thay đổi mã thoát; phương án này bị loại vì vi phạm yêu cầu byte-identical và có nguy cơ phá tương thích công cụ hạ nguồn.

2. **Chọn quét CST/token tất định, không bổ sung mã lỗi mới thay vì mở rộng `API-CODES.txt`**.  
   *Lý do*: các quy tắc `V2-*` mang tính tư vấn cho lộ trình `v2.0.0`, không phải lỗi ngữ nghĩa của dòng `1.x`; do đó cần tách biệt khỏi hệ mã lỗi ổn định.  
   *Phương án thay thế bị loại bỏ*: phát hành mã lỗi/chẩn đoán mới trong `API-CODES` (56); phương án này bị loại vì làm thay đổi hợp đồng mã lỗi của `1.x`.

3. **Chọn script Python stdlib đóng gói OPC ngoại tuyến thay vì phụ thuộc `npm`/`vsce`**.  
   *Lý do*: yêu cầu tái lập bit-identical và vận hành ngoại tuyến được đáp ứng trực tiếp bằng kiểm soát timestamp, quyền tệp và thứ tự entry trong ZIP.  
   *Phương án thay thế bị loại bỏ*: dùng chuỗi công cụ Node.js/`vsce`; phương án này bị loại vì phát sinh phụ thuộc mạng/hệ sinh thái và làm giảm tính tất định của artefact.

4. **Chọn đầu ra `.vsix` mặc định ngoài repo và kiểm tra trước khi đóng gói**.  
   *Lý do*: tuân thủ luật R7 (không ghi artefact sinh ra vào repo) và giảm nguy cơ phát hành gói hỏng.  
   *Phương án thay thế bị loại bỏ*: ghi trực tiếp vào cây mã nguồn hoặc bỏ bước `vis-vscode-check`; phương án này bị loại vì trái quy ước kho và làm yếu chuỗi bảo đảm chất lượng.

5. **Chọn xác nhận bằng E2E đa module và tài liệu di trú tổng hợp**.  
   *Lý do*: track `v1.3.0` chỉ có ý nghĩa nghiệm thu khi các cấu phần `v1.1 + v1.2 + v1.3` được chứng minh phối hợp trên kịch bản thực tế và có hướng dẫn nâng cấp rõ ràng.  
   *Phương án thay thế bị loại bỏ*: chỉ dựa vào kiểm thử đơn vị cục bộ hoặc không cung cấp tài liệu nâng cấp; phương án này bị loại vì không đủ bằng chứng tích hợp liên phiên bản.

## Hệ quả

### Tác động tích cực
- Cung cấp tín hiệu di trú sớm cho người dùng `1.x` đối với các điểm nhạy cảm của `v2.0.0` mà không làm gián đoạn luồng `vis check` hiện có.
- Thiết lập quy trình đóng gói `.vsix` có tính tất định, có thể kiểm chứng bằng SHA-256 và không phụ thuộc mạng.
- Tăng độ tin cậy của track `v1.3.0` thông qua kiểm chứng E2E đa module trên nhiều môi trường thực thi và tài liệu nâng cấp tập trung.

### Hệ quả và ràng buộc vận hành
- Các quy tắc `V2-*` là cơ chế quét heuristic dựa trên CST/token; do đó có thể tồn tại dương tính giả hoặc bỏ sót, nhưng tác động được giới hạn vì chế độ này chỉ chạy khi người dùng bật `--v2-compat` và không đổi mã thoát.
- Hợp đồng tương thích `1.x` được giữ nguyên: không đổi `API-STD` (176), không đổi `API-CODES` (56), không đổi hành vi mặc định.
- Việc triển khai phải tôn thủ các ràng buộc kho: không thêm phụ thuộc Cargo, không dùng `unsafe`, giữ `check.rs < 600` dòng bằng tách module, giữ `R8 = 39/40`, và đặt artefact `.vsix` mặc định ngoài repo (R7).
- Tài liệu di trú được bổ sung nhưng `docs/SPEC.md` không bị sửa trong phạm vi quyết định này; việc đồng bộ SPEC thuộc trách nhiệm của A0 sau nghiệm thu theo `AGENTS.md` §1.

## Trạng thái

Quyết định này được **chấp nhận** (`ACCEPTED`).

- Mã quyết định: `VD-464` (Agent 0, 2026-12-01).
- Phạm vi áp dụng: hành lang tự trị `ST-401d` và Sóng 92 (`ST-402a..d`) trên nhánh cách ly `track/v1.3`.
- Hiệu lực kỹ thuật: cho phép triển khai các cấu phần `ST-402a..d` theo đúng ràng buộc tương thích và quy trình nghiệm thu đã nêu.

## Tham chiếu

- `VD-464`, `VD-449` (căn cứ quyết định trong hồ sơ gốc).
- [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1–§3.
- [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3–§4.
- `docs/MIGRATION-v1-to-v13.md` (tài liệu nâng cấp được nêu trong quyết định).
- `crates/vis-cli/src/cli/check.rs`, `crates/vis-cli/src/cli/v2_compat.rs` (điểm nối triển khai `--v2-compat`).
- `bin/vis-vscode-pack`, `./bin/vis-vscode-check`, `editors/vscode/package.json` (quy trình đóng gói `.vsix`).
- `crates/vis-cli/tests/cli_it/v13_e2e.rs` (ca E2E dogfooding đa module).
