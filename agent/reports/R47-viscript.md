<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R47 — Báo cáo chính thức ViScript (Sóng 113 · phát hành v0.1.1)

- **Round:** R47
- **HEAD (nguồn sự thật báo cáo):** `5b1e15b8e59795324945575f2647308aaa74aae3` (tag annotated `v0.1.1`, `origin/main`)
- **Ngày:** 2026-12-09
- **Phạm vi:** Sóng 113 (`ST-425..427` trên `plan/dx-v011`): mặc định CLI chuyển sang VM, CLI DX nhanh (`-e`, tự định tuyến, shebang), phát hành `v0.1.1`.

## 1. Tóm tắt điều hành

Sóng 113 đổi mặc định `vis run`/`vis test` sang **máy ảo bytecode (+cache)** — thắng lợi người dùng thấy ngay vì VM nhanh hơn engine thông dịch **4–19×**; `--interp` giữ làm engine tham chiếu, `--vm` vẫn tương thích. Đồng thời bổ sung `vis run -e '<mã>'`, tự định tuyến `vis <tệp.vis> [-- args…]`, bỏ qua shebang dòng 1, và vá hồi quy VM chưa hỗ trợ tham số variadic `...rest` (gom tại call-site, **không đổi VBC1**). Bản `v0.1.1` được phát hành `Latest` với 9 asset; E2E tải thật `ps`/`psvn` PASS; tag/Release `v0.1.0` giữ nguyên.

## 2. Mốc phát hành

| Mốc | Giá trị |
|---|---|
| Tag/commit | `v0.1.1` @ `5b1e15b8e59795324945575f2647308aaa74aae3` |
| GitHub Release | https://github.com/vifast-oss/ViScript/releases/tag/v0.1.1 (**Latest**, 9 asset) |
| `gh release list` | `v0.1.1` — `Latest`; `v0.1.0` — giữ nguyên |
| `gh api .../releases/latest` | `v0.1.1` |

## 3. Bảng số liệu tái lập được

| Chỉ số | Giá trị |
|---|---|
| Hàng QUEUE (phủ đủ báo cáo) | 786 |
| SO-NO | `0 mở / 211 đóng / 0 chuyển VS3 / 3 không làm / 1 điều hướng = 215` |
| Kiến trúc | 24 crate / 5 tầng DAG |
| `unsafe` | 0 |
| R8 (tệp test .rs cấp 1 workspace) | 37/40 |
| BLOCK_COUNT (doc-examples khối vis/vish) | 31 |
| API-STD / API-CODES | 176 / 57 |
| VBC1 VERSION / ABI plugin | 2 / V2=2 (tương thích V1) |
| `size_of::<Value>()` | 32 |
| Cache label | `0.1.1+v011-2026-12-09` (cache `0.1.0` tự vô hiệu) |
| Tệp `src/` lớn nhất | 996 dòng (0 tệp > 1.000) |

## 4. Nội dung kỹ thuật chính (ST-425..427)

- **ST-425 (`51308e7b`, `3228efcc`)**: `vis run`/`vis test` mặc định **VM (+cache)**, thêm `--interp`, giữ `--vm`; `vis repl` giữ interp. Test CLI chứng minh đường mặc định ghi `.vbc` còn `--interp` không. Phát hiện + vá hồi quy **VM variadic**: codegen gom đối số vị trí còn lại thành `list` cho `...rest` tại call-site, giữ nguyên định dạng VBC1; cách ly cache trong test `extern` và sửa test đối chiếu interp dùng `--interp`.
- **ST-426 (`83d63618`)**: `vis run -e '<mã>'` (chung cờ `--vm`/`--interp`/`--time`/`--strict-caps`/`-- args`), tự định tuyến `vis <tệp.vis|.vish> [-- args…]`, shebang `#!...` dòng 1 là comment `#`; 3 test CLI parity VM ≡ interp.
- **ST-427 (`5b1e15b8`)**: bump `0.1.0 → 0.1.1` đồng bộ `Cargo.toml` + 2 `Cargo.lock` + `editors/vscode/package.json` + `PHIEN_BAN` (`0.1.1+v011-2026-12-09`) + re-pin khoá cache `e8937de8...`; cập nhật `CHANGELOG.md`/`README.md`/`docs/COMPATIBILITY.md`/`docs/VISUP.md`/`docs/SPEC.md`; cắt tag annotated, phát hành Release `Latest` 9 asset, E2E `ps`/`psvn`.

## 5. Cổng nghiệm thu

| Cổng | Kết quả |
|---|---|
| `gate --fast` (`ps`) | PASS |
| `gate --fast` (`psvn`) | PASS (`GATE_EXIT=0`, `DIRTY=0`, `C:` 46G) |
| `clippy --workspace --all-targets -D warnings` | PASS |
| `vis-dag-check` / `vis-vscode-check` / `vis-dev rules` | PASS (24 crate / 5 tầng; 0 `unsafe`) |
| WASI sem / suite / conformance | `390/390` · `28/28` · `400×2` — 0 hỏng |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | `lech=0` (95.471 chương trình chạy, 65,9 s) |
| `fuzz_mutate` / `worker_leak_it` | PASS (0 vi phạm; 0 rò) |
| `test/release/run.sh` / `test/visup/install_test.sh` | PASS |
| Staging + SHA256SUMS | `vis-release --channel stable` PASS; `vis-vscode-pack --verify` PASS; 8/8 hash khớp |

## 6. E2E phát hành (v0.1.1)

- **ps (Linux x86_64)**: `install.sh --version 0.1.1 --no-modify-path` từ Release thật PASS; `visup 0.1.1`; `visup update stable --dist-server .../v0.1.1` PASS; `visup default stable`; `vis 0.1.1`; `vis <tệp>` mặc định VM → `ok`, `vis run -e 'print(1 + 2)'` → `3`, shebang → `7`; `--interp` cùng stdout — parity PASS.
- **psvn (Windows x86_64)**: `install.ps1 -Version 0.1.1 -HomeDir <temp> -NoModifyPath` PASS; `visup.exe 0.1.1`; update/default PASS; `vis.exe 0.1.1`; chạy mặc định VM + `-e` + shebang + `--interp` cùng stdout; `DIRTY=0`, `C:` 46G.
- **mps (macOS)**: chưa đóng gói trong đợt này; bổ sung sau.

Chi tiết asset/SHA và log: `agent/JOURNAL/release-v011-e2e.md`.

## 7. Ghi chú

- Báo cáo này chỉ tổng kết; nguồn sự thật là code/test + SPEC + DECISIONS.
- Không rewrite/xoá tag `v0.1.0` và Release `v0.1.0`; không đổi `VBC1 VERSION = 2`, `API-STD`, `API-CODES`, `LOCK_PHIEN_BAN`.
- Không bump version, không sửa QUEUE/DECISIONS/ACTIVE/ROADMAP/STATE trong chính commit R47.
