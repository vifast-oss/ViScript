<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-477` · **Sóng 100 `track/v2.0` `DONE` 100% · Đóng 8/9 Nợ VS3 · Mở Sóng 101 `ST-410a..c`: MVS + `Error.span` + `set[T]`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-477`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), E2E tải thật PASS `ps`/`psvn`, `http148` đã vá; giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`b8b01fd3`) | **SÓNG 100 `DONE` · MỞ SÓNG 101 (`ST-410a..c`)** | Nhánh cách ly tuyệt đối (CẤM trộn vào `main`). Sóng 100 (`ST-409a..f`) đã đóng **8/9 nợ `chuyển VS3`** (`#109a`, `#116`, `#113`, `#143`, `#33`, `#115`, `#71`, `#72` — chỉ còn `#12` cho Sóng 102!). Sóng 101 triển khai `ADR-013` Pha 2 (MVS + `vis pkg lock` + `manifest_hash`) & `ADR-014` Pha 2 (`Error.span: Span?`, `set[T]` + `VBC1 v3`). |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176** (`1.x`), `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` đã đóng 8/9 mục VS3, còn duy nhất `#12`), QUEUE **739 hàng** (`R44` 42 báo cáo).

## 2. Sóng 101 Đang mở trên `origin/track/v2.0` ([`JOURNAL/huong-dan-song101-mvs-errspan-set-track-v20.md`](JOURNAL/huong-dan-song101-mvs-errspan-set-track-v20.md))

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 101** | **`ST-410a`** (`ADR-013` Pha 2: MVS + `vis pkg lock` + `manifest_hash` + gia cố `ho_tro.rs`) | **READY** | Đổi `resolver.rs` sang MVS (nhỏ nhất không yanked + quay lui + `VS0704`), thêm `vis pkg lock` đọc `vis.toml` ghi `manifest_hash`, đối chiếu ở `install`/`verify`, `Spawn \| Await => true` trong `ho_tro.rs`. |
| **`track/v2.0` · Sóng 101** | **`ST-410b`** (`ADR-014` Pha 2A: `Span` dựng sẵn + `Error.span: Span?` + `Span.to_str()`) | **READY** | Bản ghi dựng sẵn `Span` (`RecId(2)`), đổi `Error.span` `str? → Span?`, `Span.to_str() -> "file:line:col"`, JSON encode & ≥ 5 ca E2E interp ≡ VM. |
| **`track/v2.0` · Sóng 101** | **`ST-410c`** (`ADR-014` Pha 2B: kiểu `set[T]` tách biệt + `Value::Set` 32B + `VBC1 v3` + 7/7 cổng) | **READY** | `Type::Set`, `Value::Set(Rc<Vec<Value>>)` giữ cứng `size_of::<Value>() == 32`, 8 phương thức + `for`, nâng `VBC1 VERSION = 2 → 3` + re-pin cache (`assert_ne!` `ca0787af...`), xanh trọn 7/7 cổng → **DỪNG CỨNG trình A0 kiểm toán trước Sóng 102 (`#12`)**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
