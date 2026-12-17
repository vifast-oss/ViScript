<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R189-viscript.md`](reports/R189-viscript.md); `ST-1241` DONE — chốt Sóng 0.9-A; `ST-1242..ST-1245` DONE — chốt Sóng 0.9-B (`R187`); `ST-1246` DONE — 0.9-C Pre-Freeze + phát hành `v0.9.0` (`R188`); `ST-1247`/`ST-1248` DONE — `0.10-0` tài liệu & hợp đồng; `ST-1249`/`ST-1250` DONE — `0.10-1` vá review & dọn drift ([`R190-viscript.md`](reports/R190-viscript.md)); `ST-1251`/`ST-1252`/`ST-1253` DONE — `0.10-2` vá lỗi biên & công cụ ([`R191-viscript.md`](reports/R191-viscript.md)); `ST-1254` DONE — `0.10-3` đa ngữ tiêu đề gợi ý CLI/LSP ([`R192-viscript.md`](reports/R192-viscript.md)); `ST-1255`/`ST-1256` DONE — `0.10-4` web examples + NIT ([`R193-viscript.md`](reports/R193-viscript.md)); `ST-1257`..`ST-1262` DONE — `0.10-5` LSP/REPL/CLI/editor/fmt/loader ([`R194-viscript.md`](reports/R194-viscript.md)); `ST-1263`..`ST-1265` DONE — `0.10-6` pkg/loader/vis-up/release-assets/CLI ([`R195-viscript.md`](reports/R195-viscript.md)); `ST-1266`..`ST-1270` DONE — `0.10-7` installer/scripts/doc_http/Windows atomic/VSIX closure ([`R196-viscript.md`](reports/R196-viscript.md)); `ST-1271`..`ST-1273` DONE — `0.10-8` Pre-Freeze 3-OS + phát hành `v0.10.0` ([`R197-viscript.md`](reports/R197-viscript.md))); [`QUEUE.md`](QUEUE.md) — hàng việc (`1671` hàng, cuối `ST-1273` DONE; hoàn tất gần nhất `ST-1273` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-939`, 928 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (lịch sử) + **đích hiện hành `v1.0.0`** (kế hoạch `v0.9.0` `VD-927/928/929` §4c đã DONE; `v0.9.0` phát hành 2026-12-18, tag annotated `v0.9.0`; trước đó `v0.8.0` phát hành 2026-12-17 `ffe0a462`).

> **Chế độ hiện hành (2026-12-18, `VD-939`)**: **`v0.10.0` đã phát hành** (tag annotated local `v0.10.0`, 2026-12-18; mốc mã `2c910475`). Toàn bộ `0.9-0`..`0.9-C` (`R186`..`R188`) và `0.10-0`..`0.10-8` (`ST-1247`..`ST-1273`, `R189`..`R197`) **DONE**; `ST-1271` bump `0.10.0` + cache, `ST-1272` audit runtime/http, `ST-1273` finding 3-OS Pre-Freeze; Pre-Freeze local + 3-OS (`ps`/`mps`/`psvn`) + soak/fuzz PASS; phát hành `v0.10.0`, push `main` + `v0.9.0` + `v0.10.0` theo uỷ quyền `AGENTS.md` §3; `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 unsafe, 1 dep ngoài `regex-lite`, R8=37/40, max `src/` 883 dòng (`vis-up/src/self_cmd.rs`), `1671` hàng QUEUE (cuối `ST-1273`). Đích kế tiếp: `0.10.1` (TOCTOU fsio/NIT HIR) → `1.0.0`; không retag `v0.1.0..v0.9.0`. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`DECISIONS.md`](DECISIONS.md) (`VD-927..939`), `R189`..`R197`.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
