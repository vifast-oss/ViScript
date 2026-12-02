<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-468` · **HOÀN TẤT 100% TOÀN BỘ 4 TRACK DÒNG `1.x`** — `v1.1.0`, `v1.2.0`, `v1.3.0`, `v1.4.0` `visup` đều đã đóng băng)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh `1.x` Đã Hoàn tất & Đóng băng (`VD-457` → `VD-468`)

| Nhánh | Mốc | Trạng thái | Tóm tắt bàn giao |
|---|---|---|---|
| **`main`** | **`v1.1.0`** | **ĐÓNG BĂNG (`176926ba`)** · chờ `mps` Đợt 2B | `#31` `vis.lock` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`); Đợt 2A (`ps`+`psvn`) PASS 9/9. |
| **`track/v1.2`** | **`v1.2.0`** | **HOÀN TẤT 100% & ĐÓNG BĂNG (`0f920703`)** | `ADR-004`/`005`/`006` (`#83` gzip/keep-alive, `#127` Landlock `ABI::V5`, `#43`/`#120`/`#33` `--audit-caps`, `#114` `source_hash`, `#118` `yanked`/`tree`/`verify`), `SPEC.md`, `SO-NO.md` (`202/9`). |
| **`track/v1.3`** | **`v1.3.0`** | **HOÀN TẤT 100% & ĐÓNG BĂNG (`2602cfb5`)** | `ADR-007`/`008`/`009`/`010` (LSP v2 `179/179`, `std.time` UTC + `std.crypto` `API-STD` 176/`HOST_69`, `vis fmt --normalize-space`, `vis doc` đa tệp/CST `Suite`, `vis check --v2-compat`, `bin/vis-vscode-pack` `.vsix` tái lập, `MIGRATION-v1-to-v13.md`, `SPEC.md`). |
| **`track/v1.4`** | **`v1.4.0`** | **HOÀN TẤT 100% & ĐÓNG BĂNG (`VD-468`)** | `ADR-011` **`visup`** (crate `crates/vis-up` Tầng 4 DAG `24 crate / 5 tầng`, multi-call proxy 5 bậc, `vis-toolchain.toml`/`.vis-version`, archive `.tar.gz`/`.zip` + Ed25519 `visup-sig1` + HTTPS `net-sig` fail-closed + vá sạch `S1..S7`, `install.sh`/`install.ps1`, VS Code `resolveVisCommand`, `components`, `docs/VISUP.md`, `SPEC.md` §9.11). |

- **Kiến trúc & Chất lượng toàn workspace (`track/v1.4`)**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40** (`vis-cli/tests` 8/15, `vis-up` 1 aggregator `visup_it.rs`), `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, `vis-targets --wasm` PASS `24 crate × 2 target` + WASI `400×2`, `psvn` Windows `gate --fast` exit `0` (`DIRTY=0`), đĩa `ps` 15 GB trống, QUEUE **719 hàng**.

## 2. Trình tự Phát hành & Hạng mục Kế tiếp

1. **Pha Phát hành dòng `1.x` (tuần tự khi máy macOS `mps` rảnh)**:
   - `main`: chạy Đợt 2B (`ST-394c`+`d`) trên `mps` → A0 ký GO & cắt tag **`v1.1.0`**.
   - Ghép `track/v1.2` → Pre-Freeze 2 Pha 3-OS (`R45`) → tag **`v1.2.0`**.
   - Ghép `track/v1.3` → Pre-Freeze 2 Pha 3-OS (`R46`) → tag **`v1.3.0`**.
   - Ghép `track/v1.4` → Pre-Freeze 2 Pha 3-OS (`R47`) → tag **`v1.4.0`** (`visup`).
2. **Chân trời 4 — `v2.0.0` / VS4 *(Major Breaking — chưa mở, cần Major ADR được A0 + Người dùng phê duyệt)***:
   - `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 3. Luật Cứng Vĩnh viễn

- **Cách ly 4 nhánh**: cả 4 nhánh `main`, `track/v1.2`, `track/v1.3`, `track/v1.4` đều **ĐÓNG BĂNG**; **CẤM tự cắt `git tag`**, **CẤM** đẩy/merge khi chưa có quyết định VD của Agent 0.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **R8 ≤ 40**, `BLOCK_COUNT = 31`, đĩa `ps` ≥ 12 GB.
