<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-009 — Chuẩn hoá khoảng trắng biểu thức (opt-in) cho `vis fmt` và thế hệ mới của `vis doc` trong `v1.3.0`

## Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc cho Track `v1.3.0` (Sóng 91) trên nhánh cách ly `track/v1.3`, nhằm mở rộng hai công cụ `vis fmt` và `vis doc` theo hướng cộng thêm (additive-only), không phá vỡ tương thích ngược. Quyết định được phê duyệt gồm: (1) bổ sung tuỳ chọn `FmtOptions::normalize_space` và cờ CLI `--normalize-space` để chuẩn hoá khoảng trắng biểu thức ở chế độ Script theo cơ chế opt-in; (2) mở rộng `vis doc` để hỗ trợ thư mục, lọc `--public-only`, trích xuất tài liệu `cmd`, và liên kết chéo phụ thuộc nội bộ `use ./<mod>`; (3) chốt bộ kiểm thử tích hợp tương ứng. Toàn bộ thay đổi tuân thủ ràng buộc SemVer `1.x`: không thêm phụ thuộc Cargo, không dùng `unsafe`, không thay đổi hành vi mặc định của `vis fmt` và không thay đổi lược đồ đầu ra hiện hữu của `vis doc` đối với trường hợp một tệp.

## Bối cảnh

Quyết định này được xây dựng trên đối chiếu hiện trạng mã nguồn thực tế tại thời điểm phê duyệt (VD-463). Các quan sát chính như sau.

| Thành phần | Hiện trạng đã xác nhận | Dẫn chứng mã nguồn |
|---|---|---|
| Vòng 1 của `vis-fmt` | `vis_fmt::format` / `format_mode` chỉ chuẩn hoá thụt lề khối (`INDENT`/`DEDENT` = 4 dấu cách), chuyển tab thành 4 dấu cách, loại bỏ khoảng trắng cuối dòng, bảo đảm đúng một ký tự `\n` ở cuối tệp và chuẩn hoá NFC; đồng thời giữ nguyên văn khoảng trắng trong dòng (được khoá bởi kiểm thử đơn vị `trong_dong_giu_nguyen`). | `crates/vis-fmt/src/lib.rs:41-247` |
| CLI `vis fmt` | Hỗ trợ `<tệp|thư-mục>`, `--write`, `--check`, `--json`, `--list`, `--diff`, `--stat`, `--stdin`, `--mode`, `--indent-report`; chưa có cờ opt-in để chuẩn hoá khoảng trắng biểu thức hoặc gom dòng trống. | `crates/vis-cli/src/cli/fmt.rs:79-120` |
| CLI `vis doc` | Chỉ nhận đúng một tệp (từ chối khi truyền thư mục); chưa hỗ trợ `--public-only`, chưa tự trích xuất mô tả cờ/tham số của `cmd`, chưa tạo liên kết chéo `use ./<mod>` giữa các tệp trong dự án đa mô-đun. | `crates/vis-cli/src/cli/doc.rs:79-187`, `crates/vis-cli/tests/cli_it/st303_cli_dev.rs:88-114` |

Bối cảnh kỹ thuật đặt ra hai yêu cầu đồng thời: (i) nâng cấp khả năng định dạng và sinh tài liệu để phục vụ nhịp `v1.3.0`; (ii) bảo toàn tuyệt đối tính tương thích hành vi mặc định của chuỗi `1.x`, nhằm không làm thay đổi kết quả trên các tệp đã được định dạng ở `v1.0.0` khi người dùng không chủ động bật tuỳ chọn mới.

## Quyết định

Quyết định được phê duyệt cho Sóng 91 (`ST-401a..c`) với các ràng buộc triển khai: không tạo crate mới, không sử dụng `unsafe`.

### 1. `vis-fmt`: tuỳ chọn opt-in `FmtOptions::normalize_space` và cờ CLI `--normalize-space` (`ST-401a`)

#### 1.1. API cộng thêm trong `crates/vis-fmt/src/lib.rs`

- Giữ nguyên `format(text)` và `format_mode(text, mode)` với hành vi byte-identical so với `v1.0.0` (kể cả trường hợp đã được khoá bởi `trong_dong_giu_nguyen`).
- Bổ sung API:

```text
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmtOptions {
    pub normalize_space: bool,
}
pub fn format_mode_opts(text: &str, mode: Mode, opts: FmtOptions) -> Result<String, FmtError>
```

- Quy tắc kích hoạt:
  - Khi `!opts.normalize_space` hoặc `mode == Mode::Command`: sử dụng nguyên đường xử lý cũ (không tác động lên `.vish`).
  - Khi `opts.normalize_space && mode == Mode::Script`: áp dụng chuẩn hoá khoảng trắng theo các bất biến và quy tắc dưới đây.

#### 1.2. Bất biến bắt buộc khi chuẩn hoá

- Nếu đầu vào có lỗi cú pháp, trả về `Err(FmtError)` và không thực hiện sửa đổi.
- Mọi token non-trivia (theo `vis_syntax::lex`) trước và sau biến đổi phải bằng nhau từng token (bảo toàn lossless 100%, không thay đổi nội dung chuỗi/chú thích).
- Phép biến đổi phải lũy đẳng: `f(f(x)) == f(x)`.

#### 1.3. Quy tắc chuẩn hoá

- **Gom dòng trống**: nếu có nhiều hơn một dòng trống liên tiếp (`n >= 3` ký tự `\n` trong khoảng cách), gom còn đúng một dòng trống (`\n\n`).
- **Chuẩn hoá khoảng trắng giữa hai token trên cùng dòng** (chỉ khi khoảng cách `gap` không chứa `\n` và token sau không phải `Comment`/`DocComment`, nhằm bảo toàn căn cột chú thích cuối dòng):
  - Bỏ khoảng trắng sau dấu mở ngoặc `(`, `[`, `{` và trước dấu đóng/phan tách `)`, `]`, `}`, `,`, `;`.
  - Trước `:`: bỏ khoảng trắng. Sau `:` (khi không ở cuối dòng): đúng một dấu cách (ví dụ `a: int`, `{k: v}`).
  - Sau `,` (khi không ở cuối dòng): đúng một dấu cách.
  - Quanh toán tử hai ngôi/mũi tên không nhập nhằng với toán tử một ngôi (`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `==`, `!=`, `<=`, `>=`, `&&`, `||`, `|>`, `->`, `=>`, `??`): đúng một dấu cách hai bên. Cố ý không ép khoảng trắng quanh `-`, `*`, `/`, `<`, `>`, `+` khi chưa phân tích biểu thức sâu, nhằm tránh làm hỏng các dạng như `-1`, `list[int]`, `Result[int, Error]`, hay `a..b`.
  - Sau từ khoá cấu trúc khi đi với token kế tiếp (và token kế tiếp không phải `:`, `(`, `)`, `,`, `]`): đúng một dấu cách (`let`, `var`, `fn`, `pub`, `cmd`, `type`, `enum`, `alias`, `const`, `trait`, `impl`, `use`, `if`, `elif`, `for`, `while`, `match`, `return`, `and`, `or`, `in`, `not`, `as`, `with`, `async`, `await`, `spawn`).
  - Giữa các cặp token khác trên cùng dòng: nếu `gap` có >= 2 dấu cách hoặc có tab thì gom thành đúng một dấu cách; nếu `gap` rỗng thì giữ nguyên rỗng để không tách các dạng như `f(x)`, `a.b`, `x?`, `a[0]`.

#### 1.4. Tích hợp CLI `crates/vis-cli/src/cli/fmt.rs`

- Bổ sung cờ opt-in `--normalize-space`, tương thích với mọi chế độ vận hành của `vis fmt` (`stdout`, `--write`, `--check`, `--stdin`, `--diff`, `--list`, `--stat`, `--json`).
- Cập nhật `usage_fmt()` để phản ánh cờ mới.

### 2. `vis doc` thế hệ mới: thư mục, `--public-only`, trích xuất tài liệu `cmd` và liên kết chéo `use ./` (`ST-401b`)

#### 2.1. Tương thích ngược cho trường hợp một tệp

- `vis doc <file.vis> [--format md|json]` (không truyền `--public-only`) giữ nguyên 100% đầu ra Markdown/JSON, bao gồm cấu trúc `{"path":...,"items":[{"line":...,"signature":...,"doc":[...]}]}`.
- Trường hợp đường dẫn không tồn tại vẫn in `"không đọc được"` và thoát với mã `2`.

#### 2.2. Mở rộng additive trong `crates/vis-cli/src/cli/doc.rs`

- **Hỗ trợ thư mục (`vis doc <dir> [--format md|json] [--public-only]`)**:
  - Khi `<path>` là thư mục, duyệt đệ quy một cách tất định các tệp `.vis`/`.vish` (bỏ qua `.git`/`target`/`.vis`), sắp xếp theo đường dẫn tương đối đã chuẩn hoá `/`.
  - Thư mục không chứa tệp nguồn nào: in thông báo rỗng sạch và thoát `0`.
  - Nếu bất kỳ tệp nào lỗi cú pháp: báo lỗi và thoát `2` (đúng hợp đồng `vis doc`).
  - `--format md`: in `# <dir>`, mục lục `## Mục lục` với các mục `- [<rel>](#<anchor>)` theo thứ tự bảng chữ cái, sau đó là tài liệu từng tệp; với các dòng `use ./<m>` của tệp, in dòng `Phụ thuộc nội bộ: [./<m>](#<anchor>)` nếu mô-đun đích nằm trong cùng thư mục được tài liệu hoá.
  - `--format json`: in một đối tượng JSON nén `{"dir":"...","files":[{"path":"...","uses":[...],"items":[...]}]}`; mỗi tệp dùng đúng cấu trúc `items` như trường hợp một tệp.
- **Cờ opt-in `--public-only`**: chỉ giữ các mục công khai (`pub ...`, `cmd ...`, và `extern ...`), ẩn các hàm/kiểu nội bộ không có `pub`.
- **Trích xuất tài liệu `cmd` (`NodeKind::CmdDecl`)**: trích dòng đầu chữ ký `cmd ...` và mọi dòng khai báo tham số/cờ nằm ngay trong phần header CST của `CmdDecl` (nếu viết đa dòng), để hiển thị rõ dưới `## cmd ...` kể cả khi `cmd` chỉ có chữ ký hoặc có kèm chú thích `##`.
- Cập nhật `usage()` của `vis doc` và dòng `vis doc` trong `crates/vis-cli/src/main.rs`.

### 3. Bộ kiểm thử tích hợp và đóng băng kiểm định (`ST-401c`)

- Kiểm thử đơn vị trong `crates/vis-fmt/src/lib.rs` / `crates/vis-fmt/tests/fmt.rs`: bảo toàn token (lossless), lũy đẳng (`fmt(fmt(x)) == fmt(x)`), không sửa chuỗi/chú thích/`list[int]`/`-1`/`a..b`, gom dòng trống, và bảo toàn hành vi mặc định của `format()`.
- Kiểm thử CLI đầu-cuối (E2E) trong `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs` (khai báo qua `#[path]` trong `cli_it.rs`, giữ giới hạn R8 = 39/40): tối thiểu 6 ca bao phủ `vis fmt --normalize-space` (`--stdin`, `--check`, `--diff`, an toàn với `.vish`) và `vis doc <dir>` (`--format md`, `--format json`, `--public-only`, tài liệu `cmd`, liên kết chéo `use ./`, tương thích ngược cho tệp đơn).

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Bảo toàn tương thích ngược là ràng buộc ưu tiên hàng đầu**: hành vi mặc định của `vis fmt` và lược đồ đầu ra hiện hữu của `vis doc` cho trường hợp một tệp được giữ nguyên, do đó các dự án đã định dạng ở `v1.0.0` không bị thay đổi ngoài ý muốn.
2. **Cơ chế opt-in giảm rủi ro triển khai**: chuẩn hoá khoảng trắng chỉ được kích hoạt khi người dùng truyền `--normalize-space` và chỉ áp dụng cho `Mode::Script`, giúp cô lập phạm vi ảnh hưởng.
3. **Bất biến an toàn được định nghĩa rõ**: lỗi cú pháp không gây sửa đổi; biến đổi lossless ở mức token non-trivia; tính lũy đẳng được yêu cầu tường minh. Các quy tắc né trường hợp nhập nhằng cú pháp (`-1`, `list[int]`, `Result[int, Error]`, `a..b`) được chốt ngay trong quyết định.
4. **Mở rộng `vis doc` đáp ứng nhu cầu dự án đa mô-đun** nhưng vẫn giữ hợp đồng cũ cho tệp đơn, đồng thời bổ sung khả năng lọc bề mặt công khai (`--public-only`) và trích xuất tài liệu `cmd` phục vụ sử dụng thực tế.
5. **Tuân thủ ràng buộc phát hành `1.x`**: không thêm phụ thuộc Cargo mới, không dùng `unsafe`, không tạo crate mới.

### Phương án thay thế đã cân nhắc và lý do không chọn

| Phương án | Đánh giá | Lý do không chọn / chỉ áp dụng hạn chế |
|---|---|---|
| Thay đổi hành vi mặc định của `vis fmt` để luôn chuẩn hoá khoảng trắng | Đơn giản về giao diện người dùng nhưng phá vỡ kỳ vọng ổn định đầu ra | Bị loại vì mâu thuẫn với cam kết byte-identical cho tệp đã định dạng ở `v1.0.0` và với phạm vi additive-only của `1.x`. |
| Áp dụng chuẩn hoá khoảng trắng cho cả `Mode::Command` (`.vish`) | Mở rộng phạm vi đồng nhất | Bị loại trong phạm vi này; quyết định hiện hành chỉ bật cho Script khi opt-in, còn Command đi đường cũ để tránh tác động ngoài phạm vi đã kiểm chứng. |
| Ép khoảng trắng quanh mọi toán tử (`-`, `*`, `/`, `<`, `>`, `+`) theo quy tắc hình thức | Cải thiện tính nhất quán bề mặt | Bị loại ở Sóng 91 vì chưa có phân tích biểu thức sâu; có nguy cơ làm hỏng các dạng hợp lệ như `-1`, `list[int]`, `Result[int, Error]`, `a..b`. |
| Thay đổi lược đồ đầu ra `vis doc` cho trường hợp một tệp đơn | Có thể hợp nhất mô hình dữ liệu | Bị loại vì phá tương thích; thay vào đó bổ sung chế độ thư mục với cấu trúc JSON/Markdown riêng, giữ nguyên lược đồ tệp đơn. |
| Bổ sung phụ thuộc mới hoặc crate mới để xử lý định dạng/tài liệu | Có thể rút ngắn triển khai | Bị loại do ràng buộc phát hành: 0 phụ thuộc Cargo mới, 0 crate mới, 0 `unsafe`. |

## Hệ quả

### Tác động tích cực

- Người dùng có thêm cơ chế chuẩn hoá khoảng trắng biểu thức có kiểm soát (opt-in), phù hợp cho mã Script mà không làm xáo trộn các tệp hiện hữu.
- `vis doc` hỗ trợ tốt hơn dự án đa mô-đun thông qua duyệt thư mục tất định, lọc phần tử công khai, trích xuất tài liệu `cmd`, và liên kết chéo `use ./<mod>`.
- Hợp đồng tương thích của `1.x` được giữ nguyên ở bề mặt mặc định.

### Chi phí và ràng buộc phát sinh

- Độ phức tạp triển khai tăng tại `vis-fmt` (phân biệt đường cũ/đường mới theo `FmtOptions` và `Mode`) và tại `vis doc` (duyệt thư mục, gom tài liệu, liên kết chéo).
- Cần duy trì bộ kiểm thử đủ mạnh để khoá các bất biến: lossless token, lũy đẳng, không sửa chuỗi/chú thích, và không phá các mẫu cú pháp nhạy cảm.
- Việc mở rộng tài liệu `cmd` phụ thuộc vào khả năng trích xuất từ CST header của `CmdDecl`; hành vi phải nhất quán với hợp đồng lỗi hiện hữu (lỗi cú pháp/đọc tệp vẫn cho mã thoát `2`).

### Tác động tương thích

- Không có thay đổi phá vỡ cho người dùng không bật `--normalize-space`.
- Không có thay đổi phá vỡ cho `vis doc <file>` khi không dùng `--public-only` và vẫn dùng một tệp đầu vào.
- Mọi mở rộng đều thuộc nhóm additive trong phạm vi SemVer `1.x`.

## Trạng thái

- **Trạng thái quyết định**: `ACCEPTED` (VD-463, Agent 0, 2026-12-01).
- **Hiệu lực triển khai**: Track `v1.3.0` (Sóng 91) trên nhánh cách ly `track/v1.3`.
- **Phạm vi phiên bản**: SemVer `1.x`, additive-only.
- **Ràng buộc triển khai**: 0 phụ thuộc Cargo mới, 0 `unsafe`, 0 crate mới; không đổi hành vi mặc định của `vis fmt` và `vis doc <file>`.

## Tham chiếu

- Quyết định và căn cứ phê duyệt: `VD-463`, `VD-449`.
- Tài liệu tương thích: [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1–§2.
- Lộ trình/nguồn quy chiếu: [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3.
- Mã nguồn và kiểm thử được dẫn chiếu trong quyết định:
  - `crates/vis-fmt/src/lib.rs:41-247`
  - `crates/vis-cli/src/cli/fmt.rs:79-120`
  - `crates/vis-cli/src/cli/doc.rs:79-187`
  - `crates/vis-cli/tests/cli_it/st303_cli_dev.rs:88-114`
  - `crates/vis-fmt/src/lib.rs` / `crates/vis-fmt/tests/fmt.rs`
  - `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs`
  - `crates/vis-cli/src/main.rs` (dòng `vis doc` trong usage tổng)
- Các định danh lịch sử được giữ nguyên từ bản gốc: `ST-401a..c`, `VD-463`, `VD-449`, `ST-303`.
