<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.11` lên `0.12.0`

`v0.12.0` (2026-12-19) là bản phát hành tiếp theo của dòng `0.x` (chưa phải `1.0.0`):
**không thêm, không xoá, không đổi chữ ký** hàm `std.*` (`API-STD = 461` hàm / **29 module**), giữ
`API-CODES = 59`, `VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4
(`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới.
**Không có `vis migrate`**; chỉ cần làm mới cache bytecode (CLI tự vô hiệu do nhãn `PHIEN_BAN` đổi sang
`0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl`).

## 1. Ngôn ngữ, đường dẫn & an toàn

- **Kiểu `path` và `path(x)`** (ST-1292): `path("a/b")` tạo giá trị `path`; toán tử/chuẩn hoá đường dẫn
  dùng kiểu `path`, vẫn tương thích `str` ở các đối số `PathLike = str | path`.
- **`PathLike` cho stdlib** (ST-1297, ST-1304, ST-1306, ST-1309, ST-1319): `std/fs`, `std/path`,
  `sqlite.open`/`open_with`, `proc.*` (cả `cwd` và `cmd`) nhận `str | path`; truyền kiểu khác bị chối
  `VS0412`. Thêm method sugar `std/path.*` trên `path` (`p.basename()`, `p.join(...)`,
  `p.with_extension(...)`…) (ST-1300).
- **An toàn tệp**: vá TOCTOU đọc `fsio` khi kiểm kích thước/tệp (ST-1290); giữ trần kích thước và chính
  sách symlink như cũ.
- **Runtime/VM**: reset fuel an toàn theo từng request HTTP để server chạy dài không cạn ngân sách
  (ST-1296); tối ưu fast-path nối chuỗi/format (ST-1293) và các điểm nóng benchmark có đo A/B
  (`set_ops`, `json_roundtrip`, `map_lookup`, `map_build`; ST-1299, `docs/BENCHMARKS.md`).

## 2. Tài liệu, web & công cụ tra cứu

- **Website render toàn bộ `docs/`** (ST-1287): mọi tài liệu Markdown trong `docs/` có route động theo
  5 ngôn ngữ + fallback `vi`, canonical/hreflang/sitemap/SSR; nội dung guide vẫn một nguồn tại
  `docs/<lang>/guide/*.md`. Thêm tìm kiếm tĩnh 5 ngữ (`ST-1298`, trang `/search` và
  `search-index.json`).
- **`vis doc`**: `--std --search` hỗ trợ nhiều từ AND không phân biệt hoa/thường (ST-1317);
  `--std --methods` xuất 85 phương thức lõi (`ST-1321`) và `--module <receiver>` lọc nhóm receiver
  (ST-1322); `vis doc <path> --search <từ khoá>` lọc item tài liệu nguồn theo đường dẫn/chữ ký/chú thích
  `##` (ST-1347).
- **`vis explain`**: `--search` tìm theo mã, mô tả ngắn, mô tả dài `--long` và nhiều từ AND (ST-1316,
  ST-1318).
- **Bộ lọc CI/AND**: `vis test --filter` (ST-1337), `vis bench --filter` (ST-1332) và
  `workspace/symbol` của LSP (ST-1323, ST-1342) không phân biệt hoa/thường, nhiều từ khoảng trắng là AND.
- **`vis fmt`**: thông điệp lỗi `MsgId` 5 ngữ và tài liệu LSP đồng bộ (ST-1294).

## 3. LSP, REPL & trải nghiệm biên tập

- **LSP mở rộng**: `documentLink` module địa phương (ST-1307, ST-1314); `semanticTokens/range`
  (ST-1310); `codeAction` `source.organizeImports` (ST-1311); `foldingRange` gộp cụm chú thích
  (ST-1324), khối điều khiển nhiều dòng (ST-1336), nhánh `elif`/`else`/`match arm` (ST-1343);
  `definition` cho đường dẫn module (ST-1328), trường bản ghi trong literal (ST-1356), biến thể enum
  (ST-1359); completion đường dẫn module (ST-1320), hàm/item sau `from ... use` (ST-1338/ST-1339),
  biến thể enum sau `Enum.` (ST-1348), trường bản ghi trong literal (ST-1354); hover tên module
  std/địa phương/alias/namespace/thành viên/item nhập (ST-1326, ST-1333, ST-1334, ST-1341, ST-1344,
  ST-1345, ST-1345), `extern cmd` (ST-1349), tham số `--tên`/`...rest` (ST-1352), trường literal
  (ST-1355), biến thể enum có trường (ST-1358); `signatureHelp` cho hàm std/phương thức lõi/hàm nhập
  từ module/`panic`/`cmd`/`async fn`/`extern cmd` và hàm dựng biến thể enum (ST-1313, ST-1325,
  ST-1335, ST-1340, ST-1346, ST-1349, ST-1352, ST-1357); `workspace/symbol` trả cả ký hiệu lồng
  (ST-1342). Chi tiết hợp đồng tại `docs/vi/lsp-jsonrpc.md`.
- **REPL**: `:doc` tra khai báo trong phiên (ST-1312), `:doc <receiver>.` liệt kê hàm std/method/trường/
  biến thể enum theo alphabet (ST-1327, ST-1350), `:doc Type.field`/`Enum.Variant` (ST-1330),
  `:doc std.` liệt kê 29 module kèm số hàm (ST-1353), `:doc std.<module>[.<fn>]` là bí danh tương ứng
  (ST-1360), `:doc <extern cmd>` giữ `--tên`/`...rest: T` (ST-1351); Tab hoàn thành tên/trường/biến thể
  trong `:doc` (ST-1315, ST-1331). REPL giữ nguyên trạng thái khi lỗi như trước.

## 4. Việc cần làm khi nâng cấp

1. Không cần sửa `vis.toml`, `vis.lock` hay mã nguồn `.vis`; chạy `vis check`/`vis test` như bình thường.
2. Cache bytecode tự vô hiệu qua nhãn `PHIEN_BAN` mới; có thể chạy `vis cache --clear` nếu muốn giải
   phóng đĩa.
3. Một số bộ lọc (test/bench/doc/explain) nay không phân biệt hoa/thường và nhiều từ là AND — kiểm lại
   lệnh CI nếu trước đây dựa vào phân biệt hoa/thường.
4. Với LSP/REPL, không cần cấu hình client mới; các tính năng mới tự bật theo method chuẩn LSP.

## 5. Bất biến tiến tới `1.0.0`

`v0.12.0` giữ nguyên bề mặt công khai đã đóng băng ở `v0.9.0`: `API-STD 461/29`, `API-CODES 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI,
ngữ nghĩa `Option`/`Result`/lỗi dữ liệu của stdlib, Module v2.1 + ba mức tầm nhìn và bundle `.visb` v2.
Chi tiết hợp đồng tại [`COMPATIBILITY.md`](../COMPATIBILITY.md). Các chủ đề lớn để lại sau `0.12.0`
(`ref[T]`/`weak[T]`, `datetime`/`instant`, `Future`/`Iterator` tổng quát, `select {}`) sẽ được lên kế
hoạch riêng cho `0.13.0`; không có `vis migrate`.
