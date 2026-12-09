<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-523` · **HOÀN TẤT SÓNG 126 `ST-440a..b` · `std.proc.run` · API-STD 253 · 8/8 CỔNG `ps`+`psvn` · `818` QUEUE · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-513`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main`** | commit chốt `[ST-00]` `VD-523` | **ỔN ĐỊNH** | Sóng 126 ghép `--ff-only` từ `plan/std-proc`; `ST-440a..b` `DONE`. Tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. |
| **`plan/std-proc`** | đã ghép & **xoá** (local + `origin`) | **DONE** | Dọn theo `VD-288`. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 996 dòng**, `BLOCK_COUNT = 31`, `API-STD = 253`, `API-CODES = 57`, `VBC1 VERSION = 2`, `SO-NO = 0/211/0/3/1 = 215`.
- **Khoá cache**: `0.1.1+v011-2026-12-09` (ghim `e8937de8...`); cache `0.1.0` tự vô hiệu.

## 2. Sóng 126 đã hoàn tất (`VD-523` — `std.proc.run`)

> Chi tiết: [`DECISIONS.md`](DECISIONS.md) (`VD-523`) · [`reports/R60-viscript.md`](reports/R60-viscript.md)

| Task | Trạng thái | Kết quả chính |
|---|---:|---|
| **`ST-440a`** | **DONE** | `std.proc.run(cmd,args,stdin)` qua `Host::ngoai_day_du`; map `stdout/stderr/code/ok` (code/ok chuỗi), exit ≠ 0 vẫn `Ok`; guard frame async; `co_ngoai` mọi chế độ trừ `--no-extern`; API-STD 253, MODULES 20. |
| **`ST-440b`** | **DONE** | Tài liệu 253/20 + `std.proc.run`; VD-523 + 818 hàng QUEUE; ghi chú audit frame async/strict-caps. |

- **API-STD**: 252 → **253 hàm**; `stdid_tests` 253/253; `api_dong_bang` 3/3.
- **Audit**: Beam bắt lỗi thiếu guard frame async (đã vá + test); Iceman xác nhận docs/Ty khớp, nêu 3 nợ cổng cho Sóng 127.
- **Test**: unit map/exit 7/lỗi/thiếu host/frame + CLI parity + strict-caps; 8/8 cổng.

## 3. Luật Cứng & Sóng kế tiếp

- **Bất biến phát hành `v0.1.0`/`v0.1.1`**: KHÔNG rewrite/xoá tag/Release; giữ `origin/plan/st309-qa@623f3ba5`; KHÔNG đổi `VBC1 VERSION = 2`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ duy nhất `regex-lite` — ADR `VD-521`), **`Value` 32B**, **0 tệp `src/` > 1.000 dòng**, `R8 ≤ 40`, `BLOCK_COUNT = 31`, R7 log ngoài repo, giữ đĩa `ps` ≥ 10G (`VD-288`).
- **Subagent** (`VD-511`, `AGENTS.md` §7): mỗi task hiệu năng/kiến trúc dùng Beam `opencode-go/beam-contributor#max` + Iceman `opencode-go/iceman-contributor-free`, free, chỉ đọc; phiên chính implement/merge.
- **Sóng 127 (`plan/qa-debt`, dự kiến)**: sửa comment 167→253, tempdir RAII, dời test đếm thread sang `worker_leak_it`; kèm `time.parse_duration/format_duration` nếu còn thời gian. Sau đó mốc `v0.2.0`.
