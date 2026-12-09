<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-524` · **HOÀN TẤT SÓNG 127 `ST-441a..b` · QA debt + `time` duration · API-STD 255 · 8/8 CỔNG `ps`+`psvn` · `820` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-524` | **ỔN ĐỊNH** | Sóng 127 ghép `--ff-only` từ `plan/qa-debt`; `ST-441a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/qa-debt`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 255`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 127 đã hoàn tất (`VD-524` — QA debt + `time` duration)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-524`) · [`reports/R61-viscript.md`](reports/R61-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-441a`** | **DONE** | Dọn 3 nợ audit: comment 167→tra `StdId::COUNT`, `TamDir` RAII cho 7 ca test, dời test đếm thread sang `worker_leak_it`; thêm `time.parse_duration/format_duration`; host_parity 81; API-STD 255. |
| **`ST-441b`** | **DONE** | Tài liệu API-STD/SPEC/CHEAT-SHEET/README/COMPAT 255 hàm + duration; VD-524 + 820 hàng QUEUE. |

- **API-STD**: 253 → **255 hàm**; `stdid_tests` 255/255; `api_dong_bang` 3/3; host_parity 81/81.
- **Test**: unit duration + CLI parity; 8/8 cổng (lượt 2 sau flake `vis_test`).
- **Bài học**: `host_parity` tự bắt hàm `time.*` mới — thêm hàm là phải cập nhật bảng + `SRC_TIME`.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 128 (`plan/std-crypto512`, dự kiến)**: `crypto.sha512`, `crypto.sha512_bytes`, `crypto.hmac_sha512` dùng `sha2` sẵn có (không dep mới). Sau đó cân nhắc mốc `v0.2.0`.
