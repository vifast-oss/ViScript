<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp ViScript `v1.0.x` → `v1.3.0` (và chuẩn bị `v2.0.0`)

> **Phạm vi**: tài liệu này tổng hợp các thay đổi **additive-only** (tương thích ngược)
> của dòng `1.x` từ `v1.0.0` đến `v1.3.0`. Không có breaking change trong `1.x`.
> Track `v1.3.0` đang được hoàn tất trên nhánh `track/v1.3` và **chưa** được gộp vào `main`.

## 1. Cam kết SemVer `1.x`

- Mọi phát hành `1.x` đều **bổ sung** (additive-only): mã `1.0.x` hợp lệ vẫn biên dịch/chạy
  trên `1.1/1.2/1.3` với cùng hành vi quan sát được, trừ khi tài liệu tương thích đã ghi rõ
  là “không cam kết”.
- **Không đổi**: `API-STD` `167→176` chỉ tăng thêm ở v1.3 (`176` mục, giữ nguyên 167 mục cũ),
  `API-CODES` giữ `56` mã, VBC1/lock không đổi phá vỡ.
- Các cờ/đường mới trong `1.x` đều **opt-in** (mặc định giữ hành vi cũ): `--strict-caps`,
  `--audit-caps`, `--normalize-space`, `--v2-compat`.

## 2. `v1.0.0` → `v1.1.0` (Sóng 80–82, Track `v1.1`)

| Hạng mục | Thay đổi | Ghi chú |
|---|---|---|
| `#31` `vis.lock` parent-walk | `vis run`/`check`/`test` tìm `vis.lock` từ thư mục hiện tại đi lên cha có biên an toàn; `vis pkg add/remove` thao tác ở thư mục làm việc hiện tại. | Giảm lỗi chạy từ thư mục con. |
| `cmd --help` / `-h` | Lệnh `cmd` tự sinh trợ giúp từ chữ ký tham số/cờ; CLI nhận `--help`/`-h` (thoát `0`). | Theo ADR-003. |
| `#119` `GoiKhoa.deps` | Khoá phụ thuộc trong `vis.lock` (`LOCK_PHIEN_BAN = 2`) ghi quan hệ phụ thuộc giữa các gói. | Additive trong lock/schema. |

Kiểm tra nhanh:

```bash
vis check main.vis
vis run main.vis -- --help
```

## 3. `v1.1.0` → `v1.2.0` (Sóng 84–87, Track `v1.2`)

| Hạng mục | Thay đổi | Ghi chú |
|---|---|---|
| `#83` HTTP | Hỗ trợ giải nén `Content-Encoding: gzip` có trần chống zip-bomb và HTTP/1.1 keep-alive pool theo phiên cho `std.http` (sync + async). | ADR-004, 0 đổi API ViScript. |
| `#127` Landlock | Nâng Landlock đàm phán mềm `[ABI::V5, ABI::V3]` (Linux ≥ 6.10, `IOCTL_DEV`) và hiển thị `ABI=V<n>` ở `--sandbox-check`. | ADR-004, không đổi API ViScript. |
| `#43`/`#120` Strict caps | `--strict-caps` hỗ trợ tường minh cho `vis run`, `--sandbox-check`, `--dry`, `vis test`. | ADR-005, opt-in; mặc định 1.x chỉ siết khi có `use pkg.*`. |
| `#33` pha 1 `--audit-caps` | Ghi nhận ra stderr các truy cập thiếu `cap` mà không chặn thực thi (mâu thuẫn với `--strict-caps`). | ADR-005, chuẩn bị cho v2.0.0. |
| `#114` Cache integrity | Đối chiếu `source_hash` VBC1 khi nạp cache để chặn tráo artifact `.vbc`; lệch ⇒ tự biên dịch lại. | ADR-006. |
| `#118` pha 1 pkg | Hỗ trợ trường tuỳ chọn `"yanked"` trong manifest/resolver và lệnh ngoại tuyến `vis pkg tree [--json]`, `vis pkg verify`. | ADR-006. |

Kiểm tra nhanh:

```bash
vis run --audit-caps main.vis
vis run --strict-caps main.vis
vis pkg tree
vis pkg verify
```

## 4. `v1.2.0` → `v1.3.0` (Sóng 89-92, Track `v1.3`)

### 4.1 LSP v2 & VS Code (`ADR-007`)

- `textDocument/references` và `textDocument/rename` nhận diện theo scope/workspace (không
  nhầm trùng tên khác scope; không chạm chuỗi/chú thích).
- `textDocument/codeAction` quickfix chèn `use std.*` đúng dòng, không trùng, tôn trọng
  `context.only`.
- `bin/vis-vscode-check` kiểm gói VS Code tối thiểu (package.json, grammar, language config,
  extension.js, `vis lsp --stdio` smoke).
- `bin/vis-vscode-pack` tạo `.vsix` ngoại tuyến tái lập 100% (timestamp cố định, thứ tự
  entry ổn định, SHA-256 giống hệt khi đóng gói lại).

```bash
./bin/vis-vscode-check
./bin/vis-vscode-pack --out /tmp/viscript.vsix --verify
```

### 4.2 Thư viện chuẩn (`ADR-008`, `API-STD 167→176`)

Thêm 9 hàm thuần, không thêm crate ngoài, không `unsafe`, không đổi 167 hàm cũ:

| Module | Hàm mới |
|---|---|
| `std.time` | `format_utc(ms: int) -> Result[str, Error]`, `parse_utc(s: str) -> Result[int, Error]`, `from_utc(y:int,m:int,d:int,hh:int,mm:int,ss:int,ms:int) -> Result[int, Error]` |
| `std.crypto` | `sha256(s: str) -> str`, `sha256_bytes(b: list[int]) -> Result[str, Error]`, `hmac_sha256(key: str, msg: str) -> str`, `ct_eq(a: str, b: str) -> bool`, `hex_encode(s: str) -> str`, `hex_decode(s: str) -> Result[str, Error]` |

```text
use std.time
use std.crypto

fn main():
    let ms = match time.parse_utc("2026-12-01T00:00:00.000Z"):
        Ok(v): v
        Err(_): 0
    print(time.format_utc(ms))
    print(crypto.hmac_sha256("khoa", "hi"))
```

### 4.3 `vis fmt` và `vis doc` (`ADR-009`)

- `vis fmt --normalize-space`: opt-in, **mặc định không bật**; `vis fmt` không cờ giữ
  byte-identical với hành vi cũ. Khi bật, chỉ chuẩn hoá khoảng trắng biểu thức an toàn
  (không phá chuỗi/comment/generic/`-1`/`0..10`/gọi hàm/chấm/`?`), gom dòng trống tối đa 1,
  idempotent.
- `vis doc <dir>`: sinh tài liệu cho thư mục (đệ quy `.vis/.vish`, bỏ `.git/target/.vis`,
  sắp theo đường dẫn POSIX `/`). `--public-only` ẩn mục nội bộ. Trích chữ ký `cmd` theo CST
  (không nuốt thân lệnh). Trích `use ./...` và tạo liên kết nội bộ. `--format json` trả
  `{"dir","files":[{"path","uses","items"}]}`. Tệp đơn giữ tương thích ngược.

```bash
vis fmt --normalize-space --check main.vis
vis fmt --normalize-space --write main.vis
vis doc . --public-only
vis doc . --format json --public-only
```

### 4.4 Tư vấn di trú `v2.0.0` (`ADR-010`, opt-in)

`vis check --v2-compat` quét cảnh báo di trú **không đổi mã thoát** và **không thêm mã vào
`API-CODES.txt`**. Khi không truyền cờ, đầu ra `vis check` giữ byte-identical.

| Rule | Ý nghĩa | Chuẩn bị v2.0.0 |
|---|---|---|
| `V2-CAPS` | Có `use std.fs/net/http/sqlite` hoặc `extern cmd` nhưng chưa khai `cap[...]`. | `v2.0.0` dự kiến bật `--strict-caps` mặc định (`#33`). Chạy thử `vis run --audit-caps`. |
| `V2-CHAN0` | Thấy `chan(0)`. | `v2.0.0` dự kiến đổi `chan(0)` sang rendezvous đồng bộ (`#71`), thay vì `VS0505`. |
| `V2-ERRSPAN` | Thấy `.span` (truy cập trường). | `Error.span` dự kiến đổi từ `str?` sang kiểu `Span` có cấu trúc (`VD-231`). |
| `V2-SET` | Thấy `set{...}`. | Định hướng tách kiểu `set[T]` khỏi `list[T]` ở `v2.0.0`. |

```bash
vis check --v2-compat src/main.vis
vis check --json --v2-compat src/main.vis
vis run --audit-caps main.vis
```

## 5. Lưu ý nâng cấp

1. **Không cần sửa mã 1.x**: các tính năng mới đều additive/opt-in.
2. **Cache**: khi nâng cấp toolchain, cache module có thể tự vô hiệu theo `source_hash`/phiên bản; đây là hành vi an toàn.
3. **Cờ mới nên bật dần**: `--strict-caps` và `--v2-compat` nên chạy trong CI trước khi bắt buộc.
4. **Tài liệu `.vsix`**: dùng `bin/vis-vscode-pack --verify` để đóng gói ngoại tuyến tái lập, không cần `npm`/`vsce`.

## 6. Chuẩn bị cho `v2.0.0`

Trước khi nâng lên `v2.0.0` (khi phát hành):

1. Chạy `vis check --v2-compat` trên toàn bộ mã nguồn và xử lý cảnh báo.
2. Chạy `vis run --audit-caps` và `vis test --strict-caps` để rà quyền thực tế.
3. Rà các chỗ dùng `chan(0)`, `.span` trên Error, và `set{...}` theo cảnh báo V2.
4. Xem `docs/COMPATIBILITY-v1.md` và `docs/ROADMAP-LONG-TERM.md` để biết ranh giới cam kết.
