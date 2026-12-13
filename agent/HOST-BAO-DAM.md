<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Mức bảo đảm host của ViScript

> **Tổng hợp hiện hành — ViScript `v0.2.0` (2026-12-09, đọc khối này trước)**:
> - **Kiến trúc**: 24/24 workspace crate nằm trong `crates/` (gồm `crates/vis-host-linux`), kèm workspace độc lập `vis-host-wasm`; 0 `unsafe`, `--strict-caps` bật mặc định (`--no-strict-caps` tắt tường minh).
> - **Linux x86_64 (Tier 1)**: `FsGuard`/`NetGuard` (`openat2`/`statat`, đóng khe đua đọc/ghi/metadata) + Landlock đàm phán mềm `[ABI::V5, ABI::V3]` (`crates/vis-host-linux`, **21/21** ca).
> - **Windows x86_64 (Tier 1)**: cùng mã `FsGuard`/`NetGuard` (caveat: chỉ kiểm theo đường dẫn, không danh tính tệp, không Landlock); cổng `psvn` & phát hành `.zip`/`visup.exe` PASS (`JOURNAL/release-v010-e2e.md`).
> - **macOS arm64 (Tier 1)**: `openat`/`statat` + `FsGuard`/`NetGuard`, không Landlock, chỉ chứng nhận `aarch64-apple-darwin`.
> - **`wasm32-wasip1`**: runner thật `WasiHost` có phạm vi preopen (`vis-wasm-suite` **30/30**, `vis-wasm-sem` **390/390**, `vis-wasm-conformance` **404×2**); `wasm32-unknown-unknown` chỉ `cargo check`.
> - Các khối trích dẫn ghi ngày tháng 11/2026 ở tệp lưu trữ là **bằng chứng lịch sử** được giữ nguyên theo `VD-142` *(các log tiền `v0.4.0` lưu trong lịch sử git)*.

## Bảng nền tảng ↔ bảo đảm

| Nền tảng | Cưỡng chế **runtime** (ST-72b) | Landlock (kernel) | Bằng chứng |
|---|---|---|---|
| macOS (mps) — **Tier 1 arm64** (`aarch64-apple-darwin`) | **Có theo mã** — `FsGuard`/`NetGuard`, `VS0604`, `--grant` | **Không có** — nhân Darwin không có Landlock; suite `vis-host-linux` **cfg-out** (0 ca, ST-173) | **Darwin 27.0.1 arm64 @ `7930e90`, 2026-11-24**: 3× gate full PASS (220/216/210 s; nextest 3.745/3/0, doc-test 5/0/1, host-wasm 29/29, WASI 28/28); soak 4 h **1.878 vòng / 0 fail**, RSS/fd phẳng; `vis-wasm-sem` **388/390**; `JOURNAL/st300m3-macos-tier1.md`. |
| Linux | **Có** — cùng mã `vis-cli` (host native ở `vis-host-native`) | **Có** — crate `landlock =0.4.7` cưỡng chế bằng kernel (ST-132); suite **18/18 ca** trên `ps` (ST-295 thêm 3 ca `Execute`/lib) | `cargo test -p vis-host-linux --test landlock` → `18 passed` (log `agent/archive/journal-pre-v040/st295-verify.log`) |
| Windows x86_64 — **Tier 1** | **Có theo mã** — `FsGuard`/`NetGuard`, `VS0604`, `--grant`; **chỉ kiểm theo đường dẫn**, không danh tính tệp | **Không có** | **3× full 3611/0/3** @ `f4cb136` (chứng nhận `v0.4.5`); đo lại `a7cf2533c` 3729/0/4; `933dce82` 3730/0/4; **mới nhất @`577405f1`: 3742/0/0** (90 binary, HEAD guard + corpus 544 gồm `.skip-windows`); soak 4 h **985 vòng / 0 fail**; host 54/54; caveat `FsGuard` (`VD-283`/`ST-298`) |
| wasm32-wasip1 | **Có** — `WasiHost` preopen; từ chối `net`/`proc`/`sqlite` | **Không áp dụng** | suite **30/30**, `vis-wasm-sem` **390/390**, conformance **404×2** (`#193` đóng 2026-11-25: stack 12 MiB + node 4096; ST-828: oracle 5 dòng); vẫn không tuyên bố full host (`ST-299a/b`, `ST-300`, `ST-313d`) |

> **Windows (VD-186/VD-283)**: `FsGuard` **có chạy** trên Windows nhưng **chỉ kiểm theo đường dẫn** và **không có
> danh tính tệp** ⇒ mức bảo đảm **thấp hơn** macOS/Linux. Từ `v0.4.5`, Windows là **Tier 1** (mức hỗ trợ sản phẩm),
> **không** phải sandbox kernel; caveat `FsGuard` giữ nguyên.

> **Lịch sử & chi tiết kỹ thuật** — các khối ngày 11/2026, HTTP/Landlock/macOS chi tiết được giữ
> nguyên văn tại [`agent/archive/proposals/HOST-BAO-DAM-lich-su-2026-12-09.md`](archive/proposals/HOST-BAO-DAM-lich-su-2026-12-09.md).
