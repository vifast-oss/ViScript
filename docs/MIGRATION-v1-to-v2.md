<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Di trú từ v1.4.x lên v2.0.0

Tài liệu này hướng dẫn nâng cấp dự án ViScript từ nhánh ổn định `1.4.x` lên `2.0.0`.

> Lưu ý: tài liệu này cố ý **không** dùng khối mã fenced `vis`/`vish` để giữ cổng `doc-examples`/`BLOCK_COUNT` ổn định.

## 1. Thay đổi chính cần lưu ý

- **Quyền mặc định chặt hơn**: `v2.0.0` bật `--strict-caps` mặc định cho đường chạy có I/O nhạy cảm (`std.fs`, `std.net`, `std.http`, `std.sqlite`, `extern cmd`). Cần khai `cap[...]` rõ ràng.
- **`Error.span` có cấu trúc**: mã cũ đọc `.span` như chuỗi nên đổi sang `.span?.to_str()` (hoặc đọc các trường `.file/.line/.col/.end_line/.end_col` khi cần).
- **`set{...}` tách kiểu**: `set{...}` hướng tới kiểu `set[T]` riêng ở v2.0; kiểm tra chỗ đang giả định hành vi `list[T]`.
- **`chan(0)`**: hành vi rendezvous đồng bộ là mục tiêu v2.0; mã cũ nên chuyển sang `chan(n)` hoặc thiết kế lại đồng bộ.
- **Khoá gói**: `vis.lock` v2 di trú sang `vis.toml` + `vis.lock` v3.
- **Registry HTTPS**: nguồn HTTPS yêu cầu chữ ký Ed25519 tin cậy (fail-closed); không hạ cấp `https -> http`.

## 2. Quy trình di trú khuyến nghị

### Bước 1: Quét tương thích trên bản 1.4.x

```bash
vis check --v2-compat .
vis check --v2-compat --json .
```

### Bước 2: Chạy công cụ di trú tự động (xem trước)

```bash
vis migrate --dry-run .
vis migrate --dry-run --json .
```

`vis migrate` dùng token stream (không đụng comment/chuỗi). Các mã phát hiện:

- `V2-ERRSPAN`: `.span` -> gợi ý `.span?.to_str()`.
- `V2-CAPS`: thiếu `cap[...]` khi dùng `std.fs/net/http/sqlite` hoặc `extern cmd`.
- `V2-SET`: dùng `set{...}`.
- `V2-CHAN0`: dùng `chan(0)`.
- `V2-LOCK`: phát hiện `vis.lock` v2.

### Bước 3: Áp dụng sửa tự động an toàn

```bash
vis migrate --write .
```

Lệnh `--write` chỉ áp dụng các sửa an toàn/idempotent (ví dụ `.span` -> `.span?.to_str()`, chèn TODO cap cho `main` khi cần, di trú lock v2 -> v3). Chạy lại lần nữa sẽ không tạo diff mới.

### Bước 4: Khai báo quyền `cap[...]`

Ví dụ (minh hoạ dạng text, hãy chỉnh theo chương trình của bạn):

```text
fn main(d: cap[Dir]) -> ():
    # đọc/ghi file qua std.fs
    print("ok")
```

Gợi ý ánh xạ quyền:

```text
std.fs / std.io file  -> cap[Dir]
std.net / std.http    -> cap[Net]
std.sqlite            -> cap[Db]
extern cmd            -> cap[Proc]
```

### Bước 5: Cập nhật lock/package

```bash
vis pkg lock
vis pkg verify
```

Nếu có `vis.lock` v2 cũ, `vis migrate --write` hoặc `vis pkg migrate` sẽ tạo `vis.toml` + nâng lên `vis.lock` v3.

### Bước 6: Kiểm tra lại

```bash
vis check .
vis test
```

## 3. Ghi chú cho CI

- Chạy `vis check --v2-compat --json` trong CI để thấy cảnh báo di trú.
- Với nguồn registry HTTPS, cấu hình khoá tin cậy qua `--registry-key`, `VIS_PKG_KEYS`, hoặc `[trust].keys` trong `vis.toml`.
- Có thể dùng `--offline`/`VIS_SUMDB=off` khi cần chạy cô lập (theo chính sách dự án).
