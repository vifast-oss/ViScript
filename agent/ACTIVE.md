<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-527` · **HOÀN TẤT SÓNG 130 `ST-444a..b` · PHÁT HÀNH `v0.2.0` · 9 ASSET · E2E `ps`+`psvn` · API-STD 258 · `826` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-527` | **ỔN ĐỊNH** | Sóng 130 ghép `--ff-only` từ `plan/release-v020-tag`; `ST-444a..b` `DONE`. **Tag/Release `v0.2.0` @ `215610b7`** (9 asset, Latest); `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/release-v020-tag`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 258`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.2.0+v020-2026-12-09` (ghim `42f748a5...`); cache `0.1.x` tự vô hiệu.

## 2. Sóng 130 đã hoàn tất (`VD-527` — phát hành `v0.2.0`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-527`) · [`reports/R64-viscript.md`](reports/R64-viscript.md) · [`JOURNAL/release-v020-e2e.md`](JOURNAL/release-v020-e2e.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-444a`** | **DONE** | Tag `v0.2.0` @ `215610b7`; 9 asset; `SHA256SUMS` 8/8; Release `Latest`; E2E cài thật `ps`+`psvn` PASS; `visup` rebuild với `--features net-sig`. |
| **`ST-444b`** | **DONE** | `VD-527` + 826 hàng QUEUE + R64/ACTIVE/STATE/ROADMAP; quy tắc `visup --features net-sig`; nợ `install.sh --from-dir`. |

- **Release**: https://github.com/vifast-oss/ViScript/releases/tag/v0.2.0 — 9 asset, `channel-stable.json` 2 target.
- **E2E**: `visup update stable` → `0.2.0`; `vis --version` = `0.2.0`; file/`-e`/shebang/`--interp` parity.
- **Bài học**: `visup` phát hành phải có `net-sig`; sau khi thay asset, GitHub CDN giữ byte cũ ~5 phút — verify bằng tải thật.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 131 (`plan/std-bytes-json`, dự kiến)**: Chặng 2 — `std.bytes` + helper `std.json` (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null`), hướng `v0.3.0`.
