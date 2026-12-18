<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.9` lên `0.10.0`

`v0.10.0` (2026-12-18) là **bản vá ổn định/an toàn** sau `v0.9.0`: **không thêm, không xoá, không đổi
chữ ký** hàm `std.*` (`API-STD = 461` hàm / **29 module**), giữ `API-CODES = 59`,
`VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`),
`size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới. **Không có `vis migrate`**;
chỉ cần làm mới cache bytecode (CLI tự vô hiệu do nhãn `PHIEN_BAN` đổi sang
`0.10.0+v010-2026-12-18-0.10-conformance-safety`).

## 1. Thay đổi hành vi có thể gặp

### 1.1 Runtime, chuỗi & tệp

- `str.repeat("", n)` trả rỗng ngay với mọi `n ≥ 0` (không treo); `str.repeat` khác rỗng vẫn chặn
  trần `10^7` byte với thông điệp có byte count trên mọi kiến trúc.
- Phương thức `list.join`, `str.upper`, `str.lower` áp cùng trần `MAX_STR_BYTES` (`10^7` byte) như
  hàm `std/str` tương ứng; `str.repeat`/`csv.encode_records`/`proc.spawn_with`/`sqlite.transaction`
  vá các lỗi biên (xem `COMPATIBILITY.md` §4.3).
- `fs.read_lines` và `fs.read_lines_stream` khớp `str::lines()`: chỉ bỏ `\r` trong CRLF, giữ `\r`
  đơn ở cuối tệp thay vì cắt mất.
- `csv.encode_records` trả `Err(Error)` khi giá trị cột sai kiểu thay vì âm thầm ghi ô rỗng;
  `proc.spawn_with` dùng tag `[proc.spawn.bad-arg]` cho `args` sai kiểu; `sqlite.transaction` trả
  `Err` khi đã trong giao dịch thay vì bỏ qua callback.

### 1.2 HTTP & parser

- Header HTTP client/server chỉ cắt OWS ASCII (`SP`/`HTAB`); tên header có NBSP/khoảng trắng Unicode
  bị từ chối, giá trị `Content-Length`/`Transfer-Encoding` cũng vậy.
- Server HTTP từ chối request-line có dư dấu cách/tab, target chứa CTL hoặc `#`, absolute-form thiếu
  authority (`http:///x`, `http://?q=1`) — trả `400`. Client kiểm CTL trong trailer chunked như server.
- `doc_http_date` (cookie/HTTP-date) bắt buộc đúng IMF-fixdate: thứ `Mon..Sun` + dấu phẩy, ngày/năm
  4 chữ số, giờ `HH:MM:SS` 2 chữ số, đúng `GMT` và không có token thừa.
- `AsyncNet::accept(timeout_ms = 0)` chặn tới khi có kết nối (hợp đồng `NetHost`), không còn đổi thành
  hạn 1 ms.

### 1.3 LSP, REPL, CLI & đa ngữ

- LSP rename/references/documentHighlight phạm vi cục bộ không đổi tên trường sau `.` (`p.x`);
  `prepareRename` chỉ nhận token định danh thật (không nhận chữ trong chuỗi/chú thích).
- REPL không coi lỗi chuỗi một dòng/nội suy hở là chuỗi ba nháy đang chờ nên không nuốt các dòng sau.
- Tiêu đề gợi ý sửa/quickfix, nhãn hover/codeLens, `vis doc`/`vis bundle` footer và `vis check --fix`
  dùng 5 ngữ theo `--lang`/locale; mặc định `vi` byte-identical. CLI nhận `--lang=<mã>` ở
  `check`/`run`/`doc`/`bundle`/`test`/`bench`.

### 1.4 Gói, `visup`, phát hành & công cụ

- Registry thư mục cũ cũng tuân thủ `--require-sig`/khoá tin cậy; `kiem_path` chặn `:` (ổ đĩa/ADS
  Windows); path dep verify `entry` khớp `vis.toml`; `pkg publish` fail-closed khi index cũ hỏng;
  `pkg keygen` không đi theo symlink và dọn secret nếu ghi public lỗi.
- `visup` chỉ chấp nhận SHA256SUMS phủ đúng binary được chọn, so SemVer prerelease số đúng chuẩn
  (`rc.2 < rc.10`), ghi cache/kênh atomic từ chối symlink; `bin/vis-release-assets` dùng marker
  `VISUP_EMBEDDED_KEY_PRESENT_V1` + `--version` thay vì grep literal format.
- `install.sh`/`install.ps1 --from-dir` chọn đúng `visup-*-<target>`; `vis-gc-targets` validate từng
  tham số số; `bin/vis-bench-compare --self-test` tôn trọng `--bin`; deploy web fail-closed khi
  healthcheck lỗi; các script `--help` dừng trước phần code. VSIX closure chặn package lồng
  `node_modules`.
- Windows atomic-write dời đích cũ sang backup trước khi thay và khôi phục nếu lỗi, tránh mất dữ liệu.

## 2. Việc cần làm khi nâng cấp

1. Không cần sửa `vis.toml`, `vis.lock` hay mã nguồn `.vis`; chạy `vis check`/`vis test` như bình thường.
2. Cache bytecode tự vô hiệu qua nhãn `PHIEN_BAN` mới; muốn giải phóng đĩa có thể chạy `vis cache --clear`.
3. Nếu tooling dựa vào việc header HTTP chứa Unicode whitespace hoặc `doc_http_date` nhận ngày thiếu
   GMT/field thừa, hãy sửa dữ liệu đầu vào theo chuẩn RFC 9110/9112.
4. Với LSP/CLI đa ngữ, đặt `--lang`/locale như trước; mặc định `vi` không đổi.

## 3. Bất biến tiến tới `1.0.0`

`v0.10.0` giữ nguyên bề mặt công khai đã đóng băng ở `v0.9.0`: `API-STD 461/29`, `API-CODES 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI,
ngữ nghĩa `Option`/`Result`/lỗi dữ liệu của stdlib, Module v2.1 + ba mức tầm nhìn và bundle `.visb` v2.
Chi tiết hợp đồng tại [`COMPATIBILITY.md`](../../COMPATIBILITY.md).
