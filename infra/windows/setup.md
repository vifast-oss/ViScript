<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `infra/windows/` — tái lập máy kiểm chứng Windows (`psvn`)

Windows `x86_64-pc-windows-msvc` là nền tảng **Tier 1** của ViScript `v0.5.0` (bản chuẩn bị) (kiểm chứng trên máy
thật `psvn` — Windows 11, truy cập qua ssh; lưu ý caveat `FsGuard` chỉ kiểm theo đường dẫn, không
có Landlock). Thư mục này giữ **script tái lập** toolchain chuẩn để mỗi lần chạy cổng/đóng gói đều
tái lập được.

## 1. Tệp

| Tệp | Vai trò |
|---|---|
| `setup.ps1` | Kiểm + bảo đảm **đúng toolchain `1.100.1`** và **hai target std** của `bin/vis-targets`, in log môi trường; `-Check` thì chỉ kiểm, không cài |
| `setup.md` | Tệp này: cách gọi, cái gì được cài, cái gì **không**, và cấu hình tham chiếu |

## 2. Vì sao phải ghim toolchain

- Repo khai `rust-version = "1.100.1"` trong `Cargo.toml` và `channel = "1.100.1"` trong `rust-toolchain.toml`.
- Mọi lệnh đo/cổng vẫn đặt `RUSTUP_TOOLCHAIN` tường minh để không phụ thuộc kênh `stable` chuyển động:

```powershell
$env:RUSTUP_TOOLCHAIN = "1.100.1-x86_64-pc-windows-msvc"
$env:CARGO_TARGET_DIR = "C:\vis-target"
$env:CARGO_TERM_COLOR = "never"
```

## 3. `setup.ps1` cài gì / không cài gì

- **Cài:** toolchain `1.100.1-x86_64-pc-windows-msvc` **nếu thiếu** và **hai target std** (`wasm32-unknown-unknown`, `x86_64-unknown-linux-gnu`) phục vụ `bin/vis-targets`.
Chạy WASI suite cần cài thêm `rustup target add wasm32-wasip1` (script chưa tự cài).
- **Không:** `rustup update`, không đổi toolchain mặc định, không cài target khác, không `sudo`, không cài Build Tools/gói OS, không reboot. `-Check` chỉ kiểm, **không cài** (thiếu ⇒ exit 1).

## 4. Chạy

```powershell
# trên máy dev
ssh psvn

# trên psvn (tại gốc repo, ví dụ C:\Users\ps\viscript-moi)
powershell -NoProfile -ExecutionPolicy Bypass -File infra\windows\setup.ps1 -Log C:\vis-setup.log
# chỉ kiểm (thiếu ⇒ exit 1, không cài)
powershell -NoProfile -ExecutionPolicy Bypass -File infra\windows\setup.ps1 -Check
```

| Mã thoát | Nghĩa |
|---|---|
| `0` | xanh (đủ toolchain + đủ 2 target std) |
| `1` | `-Check` và thiếu thành phần |
| `3` | `BLOCKED-ENV` (không có `rustup` trong `PATH`) |

## 5. Cấu hình tham chiếu (`psvn`)

| Mục | Giá trị |
|---|---|
| Máy | `PSVN` · Microsoft Windows 11 Home 64-bit (`x86_64`) |
| Toolchain ghim | `1.100.1-x86_64-pc-windows-msvc` (`cargo`, `clippy`, `rust-std`, `rustc`, `rustfmt`) |
| Build Tools | VS 2022 Community (MSVC + Windows SDK) |
| Git Bash | `C:\Program Files\Git\bin\bash.exe` (không dùng bash WSL cho cổng Windows) |
| Repo / target | `C:\Users\ps\viscript-moi` (`core.autocrlf false`) · dọn `target/` sau mỗi đợt chạy (giữ trống `C:` ≥ 20 GB) |

Bằng chứng kiểm chứng `v0.1.0` trên Windows xem tại [`agent/JOURNAL/release-v010-e2e.md`](../../agent/JOURNAL/release-v010-e2e.md) và [`agent/HOST-BAO-DAM.md`](../../agent/HOST-BAO-DAM.md) *(số đo lịch sử tiền `v0.1.0` được lưu trong lịch sử git)*.
