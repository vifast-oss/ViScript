<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `infra/linux/` — tái lập runner Linux (`ps`)

Runner Linux là **máy thật `ps`** (Ubuntu, truy cập qua ssh hoặc chạy tại chỗ). Thư mục này giữ
**script tái lập** để lần đo nào cũng bắt đầu từ cùng một môi trường toolchain.

## 1. Tệp

| Tệp | Vai trò |
|---|---|
| `setup.sh` | Kiểm + cài **thành phần toolchain** còn thiếu (`rustup target`), in **log môi trường + digest** mỗi lần chạy |
| `setup.md` | Tệp này: cách gọi, cái gì được cài, cái gì **không** |
| `Dockerfile` | Phương án container tham chiếu |

## 2. `setup.sh` cài gì

Chỉ hai **target của rustup** (thành phần toolchain, không phải phần mềm hệ thống):

```text
wasm32-unknown-unknown
x86_64-pc-windows-msvc
```

Script **không** làm gì khác: không `rustup update`, không đổi toolchain mặc định, không `sudo`,
không cài gói OS. Thiếu `rustup`/`rustc` ⇒ **exit 3** (`BLOCKED-ENV`).

## 3. Chạy

```bash
# từ máy dev (đồng bộ cây nguồn trước rồi chạy):
bash bin/vis-linux setup

# hoặc trực tiếp tại gốc repo trên runner:
bash infra/linux/setup.sh

# chỉ kiểm, không cài (CI/pre-flight):
VIS_SETUP_CHECK=1 bash infra/linux/setup.sh
```

`bin/vis-linux run` và `bin/vis-linux gate` **tự gọi** bước setup sau khi đồng bộ (idempotent: target
đã có thì chỉ in "đã cài (không cài lại)"). Tắt tự gọi bằng `VIS_LINUX_NO_SETUP=1` khi cần đo đúng
môi trường hiện có.

Mã thoát của `setup.sh`: **0** xanh · **1** thiếu target (chế độ `VIS_SETUP_CHECK=1`) · **3**
`BLOCKED-ENV` (không có `rustup`/`rustc`, hoặc `rustup target add` thất bại).

## 4. Log mỗi lần chạy

Script **luôn** in ra stdout và nối vào `${VIS_SETUP_LOG:-$HOME/.cache/vis-setup.log}` thông tin
hostname, OS, kernel, `rustc -Vv`, `cargo -V`, `rustup --version`, active toolchain, `git HEAD`,
SHA-256 của `setup.sh` và `digest-toolchain` trước/sau khi chạy.

## 5. Sau khi chạy: đo lại

```bash
./bin/vis-targets --wasm
```

Kỳ vọng: toàn bộ ma trận `cargo check --target` trên **24 crate workspace** (gồm `crates/vis-host-linux`)
và `vis-host-wasm` đều PASS, cùng suite WASI (`vis-wasm-suite` 28/28, `vis-wasm-sem` 390/390,
`vis-wasm-conformance` 400×2). `wasm32-unknown-unknown` chỉ ở mức kiểm biên dịch chéo.
