<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-009 — `vis fmt --normalize-space` (Chuẩn hoá Biểu thức Opt-in) & `vis doc` Thế hệ Mới cho `v1.3.0`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (`VD-463`, Agent 0, 2026-12-01)** — hiệu lực triển khai cho **Track `v1.3.0` (Sóng 91)** trên nhánh cách ly **`track/v1.3`**. |
| **Căn cứ** | `VD-463`, `VD-449`, [`docs/COMPATIBILITY-v1.md`](../COMPATIBILITY.md) §1–§2, [`docs/ROADMAP-LONG-TERM.md`](../../agent/DOC-QUY-CHIEU.md) §3 |
| **Phạm vi SemVer** | **100% `1.x` Additive-Only** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **0 đổi hành vi mặc định** của `vis fmt` (tệp đã format ở `v1.0.0` giữ byte-identical khi không truyền `--normalize-space`) và `vis doc <file>` (tệp đơn giữ nguyên JSON/Markdown schema). |

---

## 1. Đối chiếu Hiện trạng Mã nguồn Thật

| Thành phần | Hiện trạng | Dẫn chứng `tệp:dòng` |
|---|---|---|
| **`vis-fmt` vòng 1** | `vis_fmt::format` / `format_mode` chỉ chuẩn hoá thụt lề khối (`INDENT`/`DEDENT` = 4 dấu cách), tab→4 spaces, bỏ trailing space, đúng 1 `\n` cuối, NFC; giữ nguyên văn khoảng trắng trong dòng (khoá bởi unit test `trong_dong_giu_nguyen`). | `crates/vis-fmt/src/lib.rs:41-247` |
| **`vis fmt` CLI** | Hỗ trợ `<tệp|thư-mục>`, `--write`, `--check`, `--json`, `--list`, `--diff`, `--stat`, `--stdin`, `--mode`, `--indent-report`; chưa có cờ opt-in chuẩn hoá khoảng trắng biểu thức / gom dòng trống. | `crates/vis-cli/src/cli/fmt.rs:79-120` |
| **`vis doc` CLI** | Chỉ nhận **đúng 1 tệp** (`chỉ nhận một tệp`), lỗi nếu truyền thư mục; chưa có `--public-only`, chưa tự trích mô tả cờ/tham số `cmd`, chưa liên kết chéo `use ./<mod>` giữa các tệp trong dự án đa module. | `crates/vis-cli/src/cli/doc.rs:79-187`, `crates/vis-cli/tests/cli_it/st303_cli_dev.rs:88-114` |

---

## 2. Thiết kế Phê duyệt cho Sóng 91 (`ST-401a..c` · 0 crate mới · 0 `unsafe`)

### 2.1 `vis-fmt` Opt-in `FmtOptions::normalize_space` & CLI `--normalize-space` (`ST-401a`)
1. **API thuần cộng trong `crates/vis-fmt/src/lib.rs`**:
   - Giữ nguyên `format(text)` và `format_mode(text, mode)` 100% byte-identical với `v1.0.0` (`trong_dong_giu_nguyen` PASS không đổi!).
   - Thêm:
     ```text
     #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
     pub struct FmtOptions {
         pub normalize_space: bool,
     }
     pub fn format_mode_opts(text: &str, mode: Mode, opts: FmtOptions) -> Result<String, FmtError>
     ```
   - Khi `!opts.normalize_space` hoặc `mode == Mode::Command`: gọi thẳng đường cũ (không đụng `.vish`).
   - Khi `opts.normalize_space && mode == Mode::Script`:
     - **Bất biến tuyệt đối**: lỗi cú pháp ⇒ `Err(FmtError)` không sửa gì; mọi token non-trivia (`vis_syntax::lex`) trước và sau phải **bằng nhau từng token** (lossless 100%, không đụng nội dung chuỗi/chú thích); **idempotent 100%** (`f(f(x)) == f(x)`).
     - **Gom dòng trống**: nhiều hơn 1 dòng trống liên tiếp (`n >= 3` ký tự `\n` trong gap) ⇒ gom còn đúng 1 dòng trống (`\n\n`).
     - **Chuẩn hoá khoảng trắng giữa 2 token cùng dòng** (khi `gap` không chứa `\n`, và token sau không phải `Comment`/`DocComment` — giữ nguyên khoảng trắng trước comment cuối dòng để bảo toàn căn cột chú thích!):
       - Bỏ khoảng trắng sau `(`, `[`, `{` (mở ngoặc) và trước `)`, `]`, `}`, `,`, `;`.
       - Trước `:`: bỏ khoảng trắng (trừ khi đứng sau `)` hoặc kiểu? Thực tế ViScript luôn viết `fn f():`, `a: int`, `{k: v}`, `else:`, `Ok(x):` — không bao giờ cần khoảng trắng trước `:`!). Sau `:` (khi không cuối dòng): đúng 1 dấu cách (vd `a: int`, `{k: v}`).
       - Sau `,` (khi không cuối dòng): đúng 1 dấu cách.
       - Quanh toán tử hai ngôi/mũi tên rõ ràng không nhập nhằng với đơn ngôi (`=`, `+=`, `-=`, `*=`, `/=`, `%=`, `==`, `!=`, `<=`, `>=`, `&&`, `||`, `|>`, `->`, `=>`, `??`): đúng 1 dấu cách hai bên. *(Cố ý KHÔNG ép quanh `-`/`*`/`/`/`<`/`>`/`+` khi chưa phân tích biểu thức sâu, để tuyệt đối không làm hỏng `-1`, `list[int]`, `Result[int, Error]`, hay `a..b`!)*
       - Sau từ khoá cấu trúc khi đi với token kế tiếp (không phải `:`, `(`, `)`, `,`, `]`): đúng 1 dấu cách (`let`, `var`, `fn`, `pub`, `cmd`, `type`, `enum`, `alias`, `const`, `trait`, `impl`, `use`, `if`, `elif`, `for`, `while`, `match`, `return`, `and`, `or`, `in`, `not`, `as`, `with`, `async`, `await`, `spawn`).
       - Giữa các cặp token khác trên cùng dòng: nếu `gap` có ≥ 2 dấu cách hoặc tab ⇒ gom thành đúng 1 dấu cách (nếu `gap` rỗng thì giữ nguyên rỗng để không tách `f(x)`, `a.b`, `x?`, `a[0]`!).
2. **Nối vào CLI `crates/vis-cli/src/cli/fmt.rs`**:
   - Thêm cờ opt-in **`--normalize-space`** (tương thích với mọi chế độ `vis fmt`: stdout, `--write`, `--check`, `--stdin`, `--diff`, `--list`, `--stat`, `--json`), cập nhật `usage_fmt()`.

### 2.2 `vis doc` Thế hệ Mới: Thư mục, `--public-only`, Trích tài liệu `cmd` & Liên kết chéo `use ./` (`ST-401b`)
1. **Tương thích 100% tệp đơn**:
   - `vis doc <file.vis> [--format md|json]` không truyền `--public-only` giữ nguyên 100% đầu ra Markdown/JSON (`{"path":...,"items":[{"line":...,"signature":...,"doc":[...]}]}`), đường dẫn không tồn tại vẫn in `"không đọc được"` và thoát `2`.
2. **Mở rộng additive trong `crates/vis-cli/src/cli/doc.rs`**:
   - **Hỗ trợ thư mục (`vis doc <dir> [--format md|json] [--public-only]`)**:
     - Khi `<path>` là thư mục, duyệt đệ quy tất định các tệp `.vis`/`.vish` (bỏ `.git`/`target`/`.vis`, sắp theo đường dẫn tương đối chuẩn hoá `/`). Thư mục không có tệp nguồn nào ⇒ in thông báo rỗng sạch exit `0`. Nếu bất kỳ tệp nào lỗi cú pháp ⇒ báo lỗi và exit `2` (đúng hợp đồng `vis doc`).
     - `--format md`: in `# <dir>`, mục lục `## Mục lục` liệt kê `- [<rel>](#<anchor>)` theo thứ tự bảng chữ cái, theo sau là tài liệu từng tệp; với các dòng `use ./<m>` của tệp, in dòng `Phụ thuộc nội bộ: [./<m>](#<anchor>)` nếu module đích nằm trong cùng thư mục tài liệu hoá.
     - `--format json`: in một object JSON nén `{"dir":"...","files":[{"path":"...","uses":[...],"items":[...]}]}` (mỗi tệp dùng đúng cấu trúc `items` như tệp đơn).
   - **Cờ opt-in `--public-only`**: lọc chỉ giữ các item công khai (`pub ...`, `cmd ...`, và `extern ...`), ẩn các hàm/kiểu nội bộ không có `pub`.
   - **Tự trích tài liệu `cmd` (`NodeKind::CmdDecl`)**: trích đầu dòng chữ ký `cmd ...` và mọi dòng khai báo tham số/cờ nằm ngay trong phần header CST của `CmdDecl` (nếu viết đa dòng) để hiển thị rõ dưới `## cmd ...` kể cả khi `cmd` chỉ có chữ ký hoặc có kèm `##` doc comment.
   - Cập nhật `usage()` của `vis doc` và dòng `vis doc` trong `crates/vis-cli/src/main.rs`.

### 2.3 Bộ Kiểm thử Tích hợp & Đóng băng Kiểm định (`ST-401c`)
- Unit tests trong `crates/vis-fmt/src/lib.rs` / `crates/vis-fmt/tests/fmt.rs`: lossless token, idempotent (`fmt(fmt(x)) == fmt(x)`), không sửa chuỗi/chú thích/`list[int]`/`-1`/`a..b`, gom dòng trống, giữ mặc định `format()` nguyên vẹn.
- CLI E2E trong `crates/vis-cli/tests/cli_it/fmt_doc_v13.rs` (`#[path]` trong `cli_it.rs`, giữ **R8 = 39/40**): ≥ 6 ca phủ `vis fmt --normalize-space` (`--stdin`, `--check`, `--diff`, `.vish` an toàn) và `vis doc <dir>` (`--format md`, `--format json`, `--public-only`, `cmd` docs, `use ./` cross-link, tệp đơn giữ nguyên tương thích ngược).
