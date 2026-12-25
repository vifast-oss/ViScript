<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn khởi đầu ViScript

**Tiếng Việt** · [English](../../en/guide/getting-started.md) · [日本語](../../ja/guide/getting-started.md) · [简体中文](../../zh/guide/getting-started.md) · [한국어](../../ko/guide/getting-started.md)

## 1. Mục tiêu và phạm vi

Tài liệu này trình bày quy trình cài đặt tối thiểu, cách biên dịch/chạy chương trình ViScript đầu tiên, các lệnh vận hành thường dùng và những giới hạn cần lưu ý khi bắt đầu. Nội dung áp dụng cho bản phát hành ổn định `v0.28.0` (2026-12-25; chỉ tag `v0.28.0`, không tag `1.0.0`).

## 2. Điều kiện tiên quyết

- Hệ điều hành: Linux, macOS hoặc Windows (PowerShell).
- Công cụ mạng để tải bộ cài (`curl` trên Linux/macOS; PowerShell trên Windows).
- Không bắt buộc cài đặt Rust toolchain để sử dụng bản phát hành nhị phân.
- Quyền ghi vào thư mục cài đặt mặc định của `visup` (`~/.vis/` trên Linux/macOS).

## 3. Quy trình cài đặt

Bộ cài `visup` tải bản phát hành chính thức, xác minh tổng kiểm SHA-256 bắt buộc, sau đó đặt lệnh `vis` vào `PATH` (trừ trường hợp truyền `--no-modify-path`).

### 3.1. Linux và macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Trình cài đặt thực hiện: (i) cài `visup`, (ii) tải toolchain mới nhất của kênh `stable`, (iii) đặt bản đó làm mặc định. Sau khi cài, mở một phiên terminal mới để nhận `PATH` (trình cài đặt chọn `~/.zshrc`, `~/.bashrc` hoặc `~/.profile` theo `$SHELL`), hoặc nạp biến môi trường cho phiên hiện tại:

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

Xác minh:

```sh
vis --version     # vis 0.28.0
visup --version   # visup 0.28.0
```

Để cập nhật lên bản mới nhất, có thể chạy lại dòng cài đặt ở trên (trình cài đặt tự cập nhật cả `visup` lẫn toolchain), hoặc thực hiện:

```sh
visup update stable
visup default stable
```

### 3.2. Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

Mở lại PowerShell để nhận `PATH`, sau đó xác minh bằng `vis --version`.

Ghi chú nền tảng: trên Windows, các hàm `crypto.random_bytes`/`random_token`/`uuid_v4` sử dụng `ring::rand::SystemRandom` (feature `windows-csprng`). Trên WASI hoặc khi không bật feature tương ứng, lời gọi phát sinh trap `VS0604`. Runtime WASI hiện chưa được đánh giá trên Windows.

> **macOS:** bản phát hành cung cấp asset `arm64` và `x86_64` dùng chung quy trình cài đặt ở trên. Binary chưa được Apple ký số chính thức; nếu Gatekeeper chặn khi tải qua trình duyệt, gỡ thuộc tính cách ly bằng `xattr -d com.apple.quarantine <đường-dẫn-vis>`. Trường hợp cài ngoại tuyến, dùng `--from-dir` / `-FromDir` với thư mục chứa binary phù hợp nền tảng.

## 4. Chương trình tối thiểu

Tạo tệp `chao.vis`:

```python
let ten = "ViScript"
print("Xin chào, {ten}!")
```

Thực thi:

```sh
vis run chao.vis
```

Kết quả kỳ vọng:

```text
Xin chào, ViScript!
```

### 4.1. Đặc điểm ngữ nghĩa cần nắm khi chuyển ngữ

- **Không có `null` ngầm định:** giá trị có thể vắng mặt được biểu diễn bằng kiểu `T?` và xử lý tường minh qua `Some`/`None`.
- **Mô hình dữ liệu/hành vi:** dữ liệu khai báo bằng `type`, hành vi gắn qua `impl`; không dùng lớp và kế thừa.
- **Đồng thời:** dùng `spawn`/`await` kết hợp kênh `chan`.
- **Định danh Unicode:** tên biến và hàm có thể dùng tiếng Việt có dấu.

Minh hoạ tương tác và bài học theo tác vụ có tại tour: <https://viscript.vifast.org/guide/tour>.

### 4.2. Thử nghiệm nhanh

- REPL (không cần tạo tệp): `vis repl` (gõ `:type <biểu-thức>` để xem kiểu, `:quit` để thoát).
- Playground trên trình duyệt: đóng gói bằng `bin/vis-web-build --apply` rồi mở `web/dist/` (bản triển khai công khai: <https://viscript.vifast.org/>).

Chạy ví dụ có sẵn trong kho mã nguồn (yêu cầu đã clone repository):

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 5. Lệnh vận hành thường dùng

| Lệnh | Chức năng |
|---|---|
| `vis run <tệp.vis>` | Biên dịch và thực thi chương trình. |
| `vis check <tệp…>` | Kiểm tra cú pháp và kiểu tĩnh, không thực thi. |
| `vis fmt <tệp>` | In dạng định dạng chuẩn (ghi đè bằng `--write`, kiểm tra bằng `--check`). |
| `vis test` | Chạy bộ kiểm thử của thư mục/dự án. |
| `vis watch <check\|run\|test> <tệp…>` | Tự chạy lại khi tệp/thư mục thay đổi (`--once` cho CI). |
| `vis bundle <tệp.vis> -o <ra.visb>` | Đóng gói nhiều tệp thành một `.visb` để phát hành. |
| `vis new <thư-mục>` | Khởi tạo dự án mẫu (`vis.toml`, `src/`, `tests/smoke.vis`). |
| `vis init [--lib\|--bin]` | Khởi tạo `vis.toml` + `.gitignore` trong thư mục hiện có. |
| `vis doc <đường-dẫn\|--std>` | Sinh tài liệu từ chú thích `##` hoặc tra cứu hàm `std/<module>` (dùng `use std/<module>` + `<module>.<fn>`). |
| `vis explain <VSxxxx>` | Giải thích mã chẩn đoán. |
| `vis --help` | Hiển thị trợ giúp (stdout, exit 0). |

## 6. Quy ước Mã thoát

| Mã | Ý nghĩa vận hành |
|---:|---|
| `0` | Hoàn thành thành công. |
| `1` | Có chẩn đoán (check/compiler), `main` trả `Result.Err`, kiểm thử thất bại, hoặc `fmt --check` phát hiện cần định dạng. |
| `2` | Dùng sai giao diện CLI (bao gồm lỗi cú pháp/kiểu khi `run`). |
| `3` | Không cưỡng chế được sandbox kernel (trường hợp bị từ chối quyền là `2`/`VS0604`). |
| `4` | `--sandbox-check` không đọc được trạng thái LSM. |
| `101` | Trap runtime (ví dụ `assert` thất bại, chia cho 0). |
| `130` | Người dùng ngắt bằng Ctrl-C trong REPL. |

## 7. Giới hạn đã biết (cần lưu ý)

- **Chế độ quyền nghiêm ngặt (strict-caps):** chương trình chỉ được đọc/ghi/tải mạng trong phạm vi đã khai báo bằng `cap`. Khi thử nghiệm nhanh với tệp tùy ý, có thể chạy tạm `vis run --no-strict-caps <tệp>`; chương trình dùng `use pkg/...` sẽ bị cảnh báo.
- **Phục hồi cú pháp theo câu lệnh:** trình phân tích có thể báo nhiều lỗi độc lập trong một lần chạy; nên sửa theo thứ tự lỗi được báo.
- **JSON trong chuỗi `"..."`:** ký tự `{` mở nội suy và `:` có thể bị hiểu là format spec; biểu thức `"{\"a\":1}"` có thể phát sinh `VS0412`. Khuyến nghị dùng chuỗi thô `r"""{"a":1}"""` hoặc escape ngoặc `"{{\"a\":1}}"`.
- **So sánh số thực `float`:** `0.1 + 0.2 == 0.3` cho kết quả `false`; nên so sánh theo sai số (`math.abs(a - b) < 1e-6`). `NaN == NaN` cũng cho `false`.
- **Tràn số nguyên `int`:** `vis check` có thể vẫn thành công; khi thực thi, tràn phát sinh trap `VS0507` (exit `101`). Cần kiểm tra biên trước phép tính.
- **Không có union type kiểu `int | str`:** dùng `enum`/`dyn Trait` hoặc tách hàm (xem [`han-che-ngon-ngu.md`](../han-che-ngon-ngu.md)).
- **Phạm vi duyệt của `for`:** chỉ duyệt `list`/`set`/`map`/`str`/`range`/`stream` (và tuple). Dạng `for i in n` báo `VS0412`; dùng `for i in 0..n:`.
- **macOS:** xem ghi chú ở mục 3.2/3.1.

## 8. Tài liệu tham chiếu tiếp theo

- Ví dụ chạy được: [`web/server/static/content/examples/`](../../../web/server/static/content/examples/) (mục lục theo tác vụ: [`README.md`](../../../web/server/static/content/examples/README.md)).
- Tổng quan thư viện chuẩn: [`docs/thu-vien-chuan.md`](../thu-vien-chuan.md).
- Tham chiếu lệnh CLI: [`docs/cli.md`](../cli.md).
- Xử lý lỗi: [`docs/xu-ly-loi.md`](../xu-ly-loi.md).
- Xử lý JSON: [`docs/xu-ly-json.md`](../xu-ly-json.md).
- Xử lý tệp và đường dẫn: [`docs/xu-ly-tep.md`](../xu-ly-tep.md).
- Lộ trình học theo cấp độ: [`docs/xu-ly-lo-trinh.md`](../xu-ly-lo-trinh.md).
- Dự án mẫu end-to-end (CLI CSV→JSON): [`docs/xu-ly-du-an-mau.md`](../xu-ly-du-an-mau.md).
- Tra cứu mã lỗi: [`docs/xu-ly-loi-thuong-gap.md`](../xu-ly-loi-thuong-gap.md).
- Cheat sheet: [`docs/xu-ly-cheat-sheet.md`](../xu-ly-cheat-sheet.md).

Các hướng dẫn chuyên đề khác (HTTP, SQLite, regex, async, bảo mật, chuyển ngữ từ Python/JS/Rust, v.v.) được liệt kê tại mục lục [`docs/README.md`](../../README.md).
