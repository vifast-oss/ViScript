<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `0.8` lên `0.9.0`

`v0.9.0` (2026-12-18) là bản **sạch nợ kiến trúc & đóng băng bề mặt công khai tiến tới `1.0`**
theo `VD-929`. Đây là bản kế tiếp tương thích API với `v0.8.0`: **không thêm, không xoá, không đổi
chữ ký** hàm `std.*` (`API-STD = 461` hàm / **29 module**), giữ `API-CODES = 59`,
`VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`),
`size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới. **Không có `vis migrate`** vì
không có thay đổi phá vỡ cần di chuyển; chỉ cần làm mới cache bytecode (CLI tự vô hiệu do nhãn
`PHIEN_BAN` đổi sang `0.9.0+v090-2026-12-18-0.9-arch-freeze-msgid-catalog-error-model`).

## 1. Thay đổi hành vi có thể gặp

### 1.1 Error model stdlib (`ST-1245`)

- Các hàm trả `Result` giờ trả `Err(Error)` **dữ liệu** thay vì trap `VS0501` khi container chứa
  phần tử/khoá/giá trị sai kiểu: `args.parse`, `csv.column`, `csv.encode_with`, `http.request`,
  `http.request_timeout`, `log.with_fields`, `proc.run`, `proc.run_out`, `proc.run_with`,
  `proc.run_with_out`, `proc.spawn`, `proc.spawn_with`, `str.from_chars`.
- `kiem_sig` hoãn kiểm phần tử container cho mọi hàm trả `Result`, nên `base64.encode`,
  `base64.encode_url`, `sqlite.execute`, `sqlite.query`, `sqlite.query_one`, `sqlite.explain` cũng
  đi đúng đường `Err(Error)` sẵn có của dispatch/host khi phần tử sai kiểu.
- `sqlite.transaction` rollback rồi trả `Err(Error)` nếu callback trả không phải `Result`.
- Hàm **không** trả `Result` (kể cả **6** ngoại lệ `Option`; tổng **56 + 6** hàm theo kiểm toán ST-1245)
  vẫn giữ trap `VS0501`/`VS0507` cho đối số/trần/tràn đã ghi trong tài liệu (ví dụ `list.chunk/windows/take/drop`, `rand.bytes` quá 1 MiB, `str.pad_*`/`str.repeat`
  quá 10^7, `math.abs_int(i64::MIN)`); lỗi giữa luồng khi kéo `stream` vẫn trap tại điểm kéo.
- `list.repeat([], n)` trả `[]` ngay thay vì treo với `n` khổng lồ.

### 1.2 `proc.spawn_with` & dọn process group (`ST-1243`)

- Bốn nhãn lỗi ổn định cho `proc.spawn_with`: `[proc.spawn.bad-arg]`, `[proc.spawn.timeout]`,
  `[proc.spawn.idle-timeout]`, `[proc.spawn.output-limit]` (đi cùng `VS05xx` tương ứng).
- `giet_ca_nhom` gọi trực tiếp `/bin/kill -s TERM/KILL/0 -- -pid` trên Unix (không qua `/bin/sh -c`);
  Windows tiếp tục dùng `taskkill /T /F`. Chữ ký/ngữ nghĩa `proc.run*`/`proc.spawn*` không đổi.

### 1.3 `vis doc --std --lang` (`ST-1245`)

- `vis doc --std` nhận `--lang vi|en|ja|zh|ko` (hoặc `VIS_LANG`): tiêu đề/nhãn `md`/`html` và
  `<html lang>` đổi theo ngôn ngữ; JSON trung lập ngôn ngữ và giống nhau cả 5 ngữ. Mặc định `vi`
  giữ nguyên byte-identical với `v0.8.0`.
- Công cụ đang dò tiêu đề tiếng Việt của `vis doc --std` hãy truyền `--lang vi` tường minh nếu
  môi trường có `VIS_LANG` khác `vi`.

### 1.4 `vis completion powershell` (`ST-1244`)

- `vis completion` nhận thêm `powershell` (`Register-ArgumentCompleter -Native -CommandName vis`,
  sinh từ cùng bảng lệnh/cờ với `bash`/`zsh`/`fish`). Cài nhanh:
  `vis completion powershell | Out-String | Invoke-Expression`.

### 1.5 Chẩn đoán đa ngữ & kiến trúc nội bộ (`ST-1233..ST-1242`)

- Tier-1 (`vis-types`/`vis-syntax`/`vis-loader` và trap runtime/VM/interp) dùng `MsgId::Catalog(u16)`
  với **625 mẫu câu 5 ngôn ngữ**; không còn điểm phát raw-string ở Tier-1. `vis explain` vẫn đủ
  **59 mã × 5 ngôn ngữ**; câu tiếng Việt mặc định giữ nguyên.
- Nội bộ gom `vis_core::host::fsio`, `vis_core::limits`, `vis_core::parse`, TOML dùng chung và tách
  tệp >850 dòng — **không đổi hành vi công khai/ABI/VBC1**.

### 1.6 Gói & chữ ký (`ST-1243`)

- `vis-pkg` tải sparse metadata qua HTTPS đã bắt buộc kiểm chữ ký Ed25519 **mặc định**
  (`--allow-unsigned-local` chỉ còn tác dụng với registry thư mục cục bộ/loopback); có test xoay
  khoá `active_key` → `next_key` cho cả `vis-pkg` và `vis-up`.

## 2. Việc cần làm khi nâng cấp

1. Không cần sửa `vis.toml`, `vis.lock` hay mã nguồn `.vis`; chạy `vis check`/`vis test` như bình thường.
2. Xoá cache cũ nếu muốn giải phóng đĩa (`vis cache --clear`); không xoá cũng không sao vì khoá cache
   `PHIEN_BAN` đã đổi và cache cũ tự bỏ qua.
3. Nếu chương trình/tooling dựa vào trap `VS0501` của hàm `Result` khi phần tử container sai kiểu,
   chuyển sang xử lý `Err(e)` dữ liệu (xem §1.1).
4. Cập nhật shell completion Windows bằng `vis completion powershell`; các shell cũ giữ nguyên lệnh.

## 3. Đóng băng bề mặt tiến tới `1.0.0`

`v0.9.0` đóng băng các hợp đồng công khai: `API-STD 461/29`, `API-CODES 59`, `VBC1 VERSION = 2`,
`VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, mã thoát CLI, ngữ nghĩa
`Option`/`Result`/lỗi dữ liệu của stdlib, cú pháp Module v2.1 + ba mức tầm nhìn và định dạng bundle
`.visb` v2. Thay đổi phá vỡ sau `0.9.0` chỉ được thực hiện qua quyết định mới (`VD`) và chỉ tiến tới
`v1.0.0` khi có phê duyệt của Agent 0/chủ dự án; chi tiết hợp đồng tại
[`COMPATIBILITY.md`](../../COMPATIBILITY.md).
