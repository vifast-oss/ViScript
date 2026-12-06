<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-476` · **GitHub Release `v1.4.1` ĐÃ XUẤT BẢN · Mở Sóng 100B `ST-409e..f` Hoàn thiện Pha 1 `track/v2.0`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-476`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **HOÀN TẤT 100% (`ST-408a..c` `DONE`)** | GitHub Release **`v1.4.1`** đã xuất bản đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), kiểm chứng E2E tải thật `install.sh`/`install.ps1` + `visup update stable` PASS trên `ps` & `psvn`; `http148` đã sửa đo nội bộ (`psvn` exit 0). macOS `mps` bổ sung sau khi rảnh. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`333e7cba`) | **MỞ SÓNG 100B (`ST-409e`, `ST-409f`)** | Nhánh cách ly tuyệt đối cho Major `v2.0.0` (CẤM trộn vào `main`). `ST-409a` (`2.0.0-alpha.1`/cache), `ST-409c` (`#115`/`vis.toml`/`LOCK_PHIEN_BAN = 3`), và `#109a`/`#116`/`#113`/`BUILTIN_VALUE_NAMES=14` đã xong. Sóng 100B khép nốt `#143`/`#33` + `chan(0)` qua `hir_can_frame` + 7/7 cổng xanh. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176** (`1.x`), `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, QUEUE **736 hàng** (`R44` 42 báo cáo).

## 2. Sóng 100B Đang mở trên `origin/track/v2.0` ([`JOURNAL/huong-dan-song100b-hoan-thien-track-v20.md`](JOURNAL/huong-dan-song100b-hoan-thien-track-v20.md))

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 100B** | **`ST-409e`** (`ADR-014` Pha 1 `#143` + `#33` + tinh chỉnh `vis_toml.rs`) | **READY** | Vá 3 chỗ `lower/expr.rs` (`chan`/callee/field) + bật `NamePolicy::Strict`; bật `--strict-caps` mặc định cho `vis run` & `vis test`, cập nhật test bảo mật & helper `chay(...)` (dứt 9 lỗi `vistest` + 81 test cũ); thêm `USERPROFILE`/`edition`/`vis`/`[caps]`/inline table cho `vis_toml.rs`. |
| **`track/v2.0` · Sóng 100B** | **`ST-409f`** (`ADR-012` Pha 1 `chan(0)` qua `hir_can_frame` + 7/7 cổng Sóng 100) | **READY** | Giữ `Scheduler::default().frame.enabled = false`; mở rộng `hir_can_frame` (`is_async \| ChanNew \| Spawn \| Await`) tại `run_cmd/ho_tro.rs:137`; +≥ 4 ca E2E `kenh_cap0.rs`; xanh trọn 7/7 cổng (`ps`, `clippy`, `dag`, `rules`, WASI, `vis-diff 100k lech=0`, `psvn` Windows) → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 101**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
