<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.12` lên `0.13.0` — bản đang phát triển (chưa phát hành)

> **Trạng thái:** `0.13.0` **chưa phát hành**. Bản phát hành công khai hiện hành vẫn là `v0.12.0`
> (2026-12-19, `VD-1000`); nhánh `main` đã hợp nhất một phần kế hoạch `0.13.0` (`VD-1006`/`VD-1007`;
> `ADR-035`..`ADR-041` đã chốt `ACCEPTED`). Tài liệu này chỉ liệt kê những thay đổi **đã hợp nhất trên `main`** tính tới
> commit `cc9b1621e` (`ST-1371`, `ST-1372`, `ST-1373`, `ST-1374`, `ST-1377`, `ST-1378`); các phần
> còn lại của kế hoạch chưa hợp nhất không được mô tả như tính năng đã có và sẽ được cập nhật khi
> `0.13.0` phát hành.
>
> Dòng `0.x` không có `vis migrate`; `0.13.0` dự kiến là bản **phá vỡ tương thích có kiểm soát** theo
> kế hoạch (`docs/COMPATIBILITY.md`, [`../agent/KE-HOACH-0.13.0.md`](../../agent/KE-HOACH-0.13.0.md)),
> nên hãy đọc lại tài liệu này khi bản phát hành chính thức được chốt.

## 1. Thay đổi đã hợp nhất trên `main`

### 1.1 `vis lint` — lint tĩnh mới (`ST-1371`, `0.13-6a`)

- Lệnh mới `vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>...`.
- Rule ổn định `L001`..`L005`:
  - `L001 unused-var`: biến ràng buộc bởi `let`/`var` không dùng (**chỉ** `let`/`var`, kể cả destructuring
    trong `let`; không kiểm tham số hàm/lambda, biến `for`, mẫu `match`/`if let`; tên bắt đầu `_` bỏ qua).
  - `L002 unreachable-code`: câu lệnh sau `return`/`break`/`continue`/`panic` hoặc sau nhánh `if`/`match`
    luôn thoát.
  - `L003 unused-import`: mục `use`/`from ... use` không dùng (bỏ qua `pub use`/`pub(pkg) use`).
  - `L004 trailing-whitespace`: khoảng trắng/tab cuối dòng — rule duy nhất có gợi ý sửa, nên `--fix` hiện
    chỉ sửa `L004`.
  - `L005 must-use`: bỏ giá trị trả về của lời gọi/phương thức thuần — lấy trực tiếp từ chẩn đoán
    `VS0417` của bộ kiểm kiểu (không có phân tích must-use riêng).
- `--json` (= `--format json`, `schema_version: 1`), `--format sarif` (SARIF 2.1.0 một dòng, driver
  `vis-lint`); text có dạng `tệp:dòng:cột: mức[mã tên-rule]: thông điệp`.
- `--allow`/`--deny` nhận mã `L001`..`L005`, tên rule hoặc `all` (hỗ trợ danh sách phân tách bằng dấu
  phẩy); lặp lại thì cờ sau thắng; cờ CLI thắng `[lint] allow/deny` trong `vis.toml` gần đường dẫn đầu vào.
- `--fix` áp sửa an toàn rồi lint lại, in số lỗi đã sửa ra stderr; không đi với `--json`/`--format json|sarif`.
- `--lang` theo thứ tự `--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`; thông điệp rule có vi/en
  (ngôn ngữ khác rơi về vi), chẩn đoán trình biên dịch đủ 5 ngữ. Tệp có lỗi cú pháp/kiểu báo `VSxxxx`
  (rule `compile`, mức `error`) và không chạy rule HIR.
- Thư mục được duyệt đệ quy `.vis`/`.vish` (bỏ thư mục ẩn, `vendor`, `target`, `node_modules`; không đi
  symlink). Mã thoát: `0` sạch, `1` có chẩn đoán, `2` dùng sai/rule lạ/không đọc được tệp hoặc
  `vis.toml`/thư mục không có tệp `.vis`/`.vish`.

### 1.2 `vis test` xuất JUnit XML (`ST-1377`, `0.13-6d`)

- `--reporter tap|json|junit` mở rộng nhận `junit`; thêm bí danh `--junit` và cờ `--junit-out <tệp>`
  (`--junit-out=<tệp>`).
- JUnit XML gồm một `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">`,
  mỗi ca một `<testcase name="…" time="…">` (giây, 3 chữ số lẻ), ca đỏ có
  `<failure message="…">…</failure>`; exit vẫn `0`/`1`/`2`.
- `--junit-out` ghi XML ra tệp độc lập với reporter stdout (mặc định stdout vẫn TAP; kết hợp được với
  `--reporter`/`--json-out`). `--junit`/`--junit-out` không đi với `--list`; `--reporter` lặp/giá trị lạ,
  `--junit` hoặc `--reporter junit` đi với `--json`, và `--junit-out` rỗng/lặp đều exit `2`.

### 1.3 `vis check --format text|json|sarif` (`ST-1378`, `0.13-6d`)

- `--format text` (mặc định, TAP 13), `--format json` (tương đương `--json`, schema v2), `--format sarif`
  xuất **SARIF 2.1.0 một dòng JSON** (`$schema` sarif-2.1.0, `runs[0].tool.driver.name = "vis"`, `rules`
  có `shortDescription`, `results` có `ruleId`/`level`/`message`/`locations`, kèm `fixes` khi chẩn đoán có
  `suggestion`). Hỗ trợ cả đường tệp lẫn `--stdin` (artifact `uri` là `-`), giữ quy ước exit/`--lang`.
- Từ chối bằng exit `2` (stdout rỗng): giá trị `--format` lạ, `--format` lặp lại, `--json` đi với
  `--format text|sarif`, `--with-help` ngoài JSON, `--fix` đi với `--json`/`--format sarif`.

### 1.4 REPL: trạng thái, `:load`, `fn main` và `await` cấp tệp (`ST-1372`)

- REPL giữ trạng thái cấp tệp qua lượt, kể cả đột biến trong `if`/`for`/biểu thức/gọi hàm; initializer
  `let`/`var` không chạy lại.
- `:load <tệp>` nạp cả tệp như một khối nguyên tử vào cùng phiên; lỗi kiểu/runtime không phá biến đã có
  và đột biến của lượt lỗi không được commit.
- `fn main` chỉ là hàm thường, không tự chạy mỗi lượt (gọi `main()` thủ công nếu cần).
- Top-level `await` chạy được trong REPL, kể cả task tạo ở lượt trước.

### 1.5 LSP auto-import `use std/<module>` (`ST-1374`)

- Completion gợi ý tên module chuẩn trần và hàm sau `<module>.`, kèm `additionalTextEdits` chèn
  `use std/<module>` vào sau pragma/comment `#` đầu tệp; không thêm trùng nếu đã `use`, tên module lạ
  không gợi ý (quy ước `use std/<module>` + `<module>.<fn>`).
- `codeAction` quick-fix dùng chung helper, phủ HIR và chẩn đoán `VS0301`; `goi_y.rs` được tách thành
  module nhỏ hơn (hành vi/API cũ giữ nguyên, không cần cấu hình client mới).

### 1.6 `std/text` và `std/compress`; `API-STD = 469 / 31` (`ST-1373`, `ADR-039`)

- `API-STD` tăng từ `461/29` lên **`469` hàm / `31` module** (`API-CODES = 59`, `VBC1 VERSION = 2`,
  `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32` giữ nguyên; 0 `unsafe`, không thêm
  dependency Cargo ngoài workspace — dùng `unicode-normalization` và `flate2` đã có trong workspace/Cargo.lock).
- `use std/text` (4 hàm):
  - `text.normalize(s, form) -> Result[str, Error]`: NFC/NFD/NFKC/NFKD; `form` lạ trả `Err(Error)`.
  - `text.casefold(s) -> str`: **xấp xỉ** full casefold (lowercase Unicode + `ß`/`ẞ` → `ss`, `ς` → `σ`);
    không phải Unicode CaseFolding đầy đủ (chưa gộp ligature `ﬁ`/`ﬀ`, một số ký hiệu tương thích/lớp hiếm).
  - `text.graphemes(s) -> list[str]`: **xấp xỉ** UAX #29 (combining mark, variation selector, emoji
    modifier/tag, ZWJ, cặp regional indicator, CRLF); giới hạn đã biết: không đủ Hangul jamo, Indic
    conjunct viết lại, keycap tổ hợp lạ hay GB9c — có thể tách nhiều cụm hơn chuẩn.
  - `text.word_count(s) -> int`: đếm từ theo khoảng trắng Unicode, không dùng từ điển/word-break.
- `use std/compress` (4 hàm, trên `bytes`): `compress.gzip_encode`, `compress.gzip_decode`,
  `compress.zlib_encode`, `compress.zlib_decode`; gzip decode dùng `MultiGzDecoder` (nhận nhiều member
  nối tiếp), trần giải nén **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) chống zip-bomb; dữ liệu hỏng/vượt
  trần trả `Err(Error)`, không panic.

## 2. Việc cần làm khi thử `main` / khi `0.13.0` phát hành

1. Không có `vis migrate`; các thay đổi đã hợp nhất ở §1 là bổ sung/additive cho mã nguồn `.vis` hiện có.
   Không cần sửa `vis.toml`/`vis.lock` cho các tính năng này (tuỳ chọn thêm `[lint] allow/deny`).
2. Trong CI có thể dùng `vis lint --format sarif`, `vis check --format sarif` và
   `vis test --reporter junit` (hoặc `--junit-out`) song song với TAP/JSON hiện có.
3. Nếu dùng `vis lint`: lưu ý `L001` chỉ quét `let`/`var`, `L005` phụ thuộc `VS0417`, và `--fix` hiện
   chỉ an toàn cho `L004` (trailing whitespace).
4. Với LSP: không cần cấu hình client mới; client hỗ trợ `additionalTextEdits` sẽ tự chèn
   `use std/<module>` khi chấp nhận completion/quick-fix.
5. Với REPL: nếu trước đây dựa vào việc `fn main` tự chạy, hãy gọi `main()` thủ công; lỗi trong `:load`
   hoặc một lượt không còn làm mất biến đã có.
6. Với `std/text`: kiểm lại nếu so khớp casefold cần đầy đủ Unicode hoặc tách grapheme đúng chuẩn UAX #29
   cho Hangul/Indic/keycap; `std/compress` trả `Err` khi dữ liệu hỏng hoặc đầu ra vượt 64 MiB.
7. Các hạng mục còn lại của kế hoạch `0.13.0` chưa hợp nhất tại mốc này; khi phát hành, bản nâng cấp đầy
   đủ (kể cả thay đổi phá vỡ tương thích có kiểm soát theo `ADR-035`..`ADR-041`) sẽ được bổ sung vào tài
   liệu này và `docs/COMPATIBILITY.md`.

## 3. Tài liệu liên quan

- Hợp đồng tương thích & trạng thái `main`: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
- Đặc tả ngôn ngữ/CLI: [`../SPEC.md`](../SPEC.md), §8.3 (thư viện chuẩn) và §9 (CLI)
- Sổ tay CLI: [`cli.md`](cli.md)
- Thư viện chuẩn: [`thu-vien-chuan.md`](thu-vien-chuan.md)
- LSP JSON-RPC: [`lsp-jsonrpc.md`](lsp-jsonrpc.md)
- ADR liên quan: [`ADR-039`](../adr/ADR-039-stdlib-mang-cap-va-dependency.md),
  [`ADR-040`](../adr/ADR-040-cong-cu-lsp-abi-va-phat-hanh.md)
- Kế hoạch `0.13.0` (chưa hoàn tất): [`../../agent/KE-HOACH-0.13.0.md`](../../agent/KE-HOACH-0.13.0.md)
- Hợp đồng/chữ ký chuẩn: [`../../agent/API-STD.txt`](../../agent/API-STD.txt)
