<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-526` · **HOÀN TẤT SÓNG 129 `ST-443a..b` · bump `v0.2.0` · API-STD 258 · 8/8 CỔNG `ps`+`psvn` · `824` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-526` | **ỔN ĐỊNH** | Sóng 129 ghép `--ff-only` từ `plan/release-v020`; `ST-443a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên; `v0.2.0` chờ tag ở Sóng 130. |
| **`plan/release-v020`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 258`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 129 đã hoàn tất (`VD-526` — bump `v0.2.0`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-526`) · [`reports/R63-viscript.md`](reports/R63-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-443a`** | **DONE** | Workspace + `vis-host-wasm` + VS Code + `Cargo.lock` (24 crate) lên `0.2.0`; `PHIEN_BAN = 0.2.0+v020-2026-12-09`; ghim lại khoá cache `42f748a5…`; test phiên bản. |
| **`ST-443b`** | **DONE** | `CHANGELOG v0.2.0` (176→258 hàm, 11 nhóm API); SPEC/COMPAT/README/VISUP/CHEAT-SHEET/thiết kế; VS Code `0.2.0`; VD-526 + 824 hàng QUEUE. |

- **Phiên bản**: `vis 0.2.0`, `visup 0.2.0`; `vis-vscode-check` OK (`viscript v0.2.0`).
- **Bất biến**: `API-STD = 258`, `API-CODES = 57`, `VBC1 VERSION = 2`, `Value` 32 B, 0 `unsafe`, 0 dep mới.
- **Bài học**: bump phiên bản phải commit cả `editors/vscode/package.json` và `vis-host-wasm/Cargo.lock`; thiếu một tệp là `psvn` đỏ `vscode_pack_tai_lap_sha256`.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 130 (`plan/release-v020`, dự kiến)**: tag annotated `v0.2.0`, build 9 asset (Linux/Windows `vis` + `visup`, VSIX, `install.sh`, `install.ps1`, `channel-stable.json`, `SHA256SUMS`), GitHub Release draft → upload → publish, E2E cài thật trên `ps` và `psvn`.
