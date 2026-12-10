<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bắt đầu nhanh với ViScript

Từ cài đặt tới chương trình đầu tiên trong khoảng 5 phút. Mọi lệnh dưới đây đã được kiểm
chứng chạy thật (bộ kiểm `test/vi-du-smoke.sh` trong cổng `gate --fast`).

## 1. Cài đặt

Bộ cài **`visup`** tự tải bản phát hành chính thức, kiểm SHA-256 bắt buộc và đặt lệnh `vis`
vào `PATH` cho bạn (trừ khi truyền `--no-modify-path`). Không cần cài Rust.

### Linux (`x86_64`)

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/download/v0.2.0/install.sh | sh -s -- --version 0.2.0
```

Mở lại terminal mới (để nhận `PATH` mới), rồi kiểm tra:

```sh
vis --version     # vis 0.2.0
visup --version   # visup 0.2.0
```

Cập nhật lên bản mới nhất bất cứ lúc nào: `visup update stable`.

### Windows (`x86_64`, PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/download/v0.2.0/install.ps1 -OutFile install.ps1
.\install.ps1 -Version 0.2.0
```

Mở lại PowerShell để nhận `PATH` mới, rồi kiểm tra như trên (`vis --version`).

> **macOS:** bản phát hành hiện chưa có asset macOS — hãy [biên dịch từ mã nguồn](../README.md)
> (cần Rust) hoặc xem [hướng dẫn `visup`](VISUP.md). Cài ngoại tuyến bằng `--from-dir` /
> `-FromDir` khi đã có sẵn thư mục chứa binary của nền tảng tương ứng.

## 2. Chương trình đầu tiên

Tạo tệp `chao.vis`:

```python
let ten = "ViScript"
print("Xin chào, {ten}!")
```

Chạy:

```sh
vis run chao.vis
```

Kết quả mong đợi:

```text
Xin chào, ViScript!
```

Thử ngay không cần tạo tệp bằng REPL: `vis repl` (gõ `:type <biểu-thức>` để xem kiểu,
`:quit` để thoát) — hoặc không cần cài đặt gì: đóng gói playground bằng
`bin/vis-web-build --apply` rồi mở `web/dist/` trong trình duyệt (đã triển khai tại
<https://viscript.vifast.org/>).

Chạy ví dụ có sẵn trong repo (cần đã clone mã nguồn):

```sh
vis run vi-du/xin-chao.vis   # Xin chào, ViScript!
vis run vi-du/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 3. Lệnh thường gặp

| Lệnh | Việc |
|---|---|
| `vis run <tệp.vis>` | chạy chương trình |
| `vis check <tệp…>` | kiểm cú pháp + kiểu, không chạy |
| `vis fmt <tệp>` | định dạng lại mã nguồn |
| `vis test` | chạy bộ kiểm thử của thư mục/dự án |
| `vis new <thư-mục>` | tạo dự án mẫu |
| `vis explain <VSxxxx>` | giải thích một mã chẩn đoán |
| `vis --help` | trợ giúp (in ra stdout, exit 0) |

### Mã thoát

| Mã | Ý nghĩa |
|---:|---|
| `0` | chạy sạch |
| `1` | `main` trả `Result.Err` |
| `2` | lỗi dùng lệnh, lỗi cú pháp hoặc lỗi kiểu |
| `101` | trap runtime (ví dụ `assert` thất bại, chia cho 0) |

## 4. Giới hạn thật cần biết

- **Quyền truy cập mặc định bật siết (strict-caps):** chương trình chỉ đọc/ghi/tải mạng trong
  phạm vi đã khai bằng `cap`. Khi học tập với ví dụ đọc tệp tùy ý, chạy tạm bằng
  `vis run --no-strict-caps <tệp>` (chương trình dùng gói `use pkg.*` sẽ được cảnh báo).
- **Parser báo lỗi đầu tiên trước:** sửa xong lỗi được báo đầu tiên rồi chạy lại để xem lỗi kế.
- **macOS:** xem ghi chú ở mục 1.

## 5. Học tiếp

- Tour ví dụ chạy được ngay: thư mục [`vi-du/`](../vi-du/).
- Bảng cú pháp đối chiếu nhanh: [`CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md).
- Đặc tả ngôn ngữ: [`docs/SPEC.md`](SPEC.md); quản lý phiên bản/cài đặt nâng cao: [`docs/VISUP.md`](VISUP.md).
